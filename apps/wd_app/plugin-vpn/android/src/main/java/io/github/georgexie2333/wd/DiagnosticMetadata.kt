package io.github.georgexie2333.wd

/** Public metadata accepts fixed tokens and unsigned integers, never arbitrary text. */
internal object DiagnosticMetadata {
    private val sources = setOf("unknown", "config", "runtime", "platform", "active_probe", "frontend")
    private val availability = setOf("observed", "inferred", "unavailable", "stale", "not_applicable")
    private val instanceId = Regex("^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
    val transportStages =
        setOf(
            "endpoint_resolution",
            "socket_creation",
            "socket_protection",
            "socket_connect",
            "tls_handshake",
            "quic_handshake",
            "masque_connect",
            "peer_settings",
            "address_assignment",
            "tunnel_startup",
            "packet_send",
            "packet_receive",
            "dns_apply",
            "route_apply",
            "kill_switch_apply",
            "platform_recovery",
            "diagnostics",
        )

    fun unsigned(value: Any?): Long? =
        when (value) {
            is Byte, is Short, is Int, is Long -> (value as Number).toLong().takeIf { it >= 0 }
            else -> null
        }

    fun runtimeId(value: Any?): String? = (value as? String)?.takeIf(instanceId::matches)

    fun observation(value: Any?): Map<String, Any?>? {
        val raw = value as? Map<*, *> ?: return null
        val source = (raw["source"] as? String)?.takeIf(sources::contains) ?: return null
        val state = (raw["availability"] as? String)?.takeIf(availability::contains) ?: return null
        return mapOf(
            "source" to source,
            "availability" to state,
            "age_milliseconds" to unsigned(raw["age_milliseconds"]),
            "network_generation" to unsigned(raw["network_generation"]),
            "connection_instance_id" to runtimeId(raw["connection_instance_id"]),
        ).filterValues { it != null }
    }

    fun evidence(value: Any?): Map<String, Any?>? {
        val raw = value as? Map<*, *> ?: return null
        val key = raw["key"] as? String ?: return null
        val number = unsigned(raw["number"])
        val token = raw["token"] as? String
        if (number != null && token == null &&
            key in DiagnosticsContract.evidenceKeys
        ) {
            return mapOf("key" to key, "number" to number)
        }
        if (raw["number"] == null && key == "fact" &&
            token in DiagnosticsContract.evidenceTokens
        ) {
            return mapOf("key" to "fact", "token" to token)
        }
        return null
    }

    fun fromLegacy(value: String): Map<String, Any?>? {
        val legacyToken =
            when (value) {
                "network=present" -> "network_present"
                "network=absent" -> "network_absent"
                "kill_switch=active" -> "kill_switch_active"
                "kill_switch=inactive" -> "kill_switch_inactive"
                "kill_switch=notApplicable" -> "kill_switch_not_applicable"
                "kill_switch=unknown" -> "kill_switch_unknown"
                else -> value
            }
        if (legacyToken in DiagnosticsContract.evidenceTokens) return mapOf("key" to "fact", "token" to legacyToken)
        val split = value.split('=', limit = 2)
        if (split.size != 2 || split[1].isEmpty() || split[1].any { it !in '0'..'9' }) return null
        val key = if (split[0] == "generation") "network_generation" else split[0]
        return evidence(mapOf("key" to key, "number" to split[1].toLongOrNull()))
    }

    fun source(checkId: String): String =
        when {
            checkId in NetworkDiagnosticChecks.deepIds -> "active_probe"

            checkId == "engine.configuration" || checkId == "dns.direct_encrypted_configuration" -> "config"

            checkId.startsWith("physical.") || checkId.startsWith("protection.") ||
                checkId in setOf("tunnel.routes", "tunnel.dns", "tunnel.address_assignment") -> "platform"

            checkId.startsWith("engine.") || checkId.startsWith("frontend.") -> "frontend"

            else -> "runtime"
        }
}
