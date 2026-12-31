package io.github.georgexie2333.wd

import io.github.georgexie2333.wd.bridge.MethodCall
import io.github.georgexie2333.wd.bridge.MethodChannel
import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.security.MessageDigest
import java.util.Locale
import java.util.UUID
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicLong

/**
 * Flutter engine method dispatch: argument validation and coordination of
 * profile, identity, update, diagnostics, and clear-all commands.
 * VPN permission / Activity results remain on [MainActivity].
 */
internal class AndroidEngineMethodHandler(
    private val profileConfigPath: String,
    private val identityStore: IdentityStore,
    private val identityExecutor: Executor,
    private val mainScheduler: VpnControlClient.MainScheduler,
    private val controlClient: VpnControlClient,
    private val activityCommands: ActivityCommands,
    private val engineBridge: EngineBridge = DefaultEngineBridge,
    private val defaultIdentityProfile: String = DEFAULT_IDENTITY_PROFILE,
    private val warpSecretOkCode: Int = NativeEngine.OK,
    private val initialIdentityStateExecutor: Executor = identityExecutor,
    private val initialIdentityLease: () -> AutoCloseable? = { InitialIdentityCoordinator.acquire(profileConfigPath) },
    private val recoveryPolicy: (() -> AtomicPolicyStore)? = null,
) {
    companion object {
        const val DEFAULT_IDENTITY_PROFILE = "8c30b771-9ebd-457a-b67b-bbc74a1ddba6"

        /** The only messages of the native `config.json` import that may reach Flutter. */
        private val IMPORT_NATIVE_CODES =
            setOf(
                "IMPORT_CONFIG_INVALID",
                "IMPORT_CONFIG_TOO_LARGE",
                "IMPORT_ZERO_TRUST_TEAM_REQUIRED",
                "IMPORT_ZERO_TRUST_ENDPOINT_REQUIRED",
                "IMPORT_CREDENTIALS_REJECTED",
                "ZERO_TRUST_TEAM_INVALID",
            )
    }

    private val connectionIntent = AtomicLong(0)
    private val dataGeneration = AtomicLong(0)
    private val initialIdentityCoordinator by lazy {
        InitialIdentityCoordinator(
            command = { request ->
                JSONObject(
                    engineBridge.applyProfileCommand(profileConfigPath, request.toString())
                        ?: throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_STATE_FAILED"),
                )
            },
            lease = initialIdentityLease,
            ready = { catalog, profileId -> initialIdentityReady(catalog, profileId) },
            hasMaterial = ::hasIdentityMaterial,
            recover = { request, catalog, commit -> recoverInitialIdentityCandidate(request, catalog, commit) },
        )
    }

    /**
     * Activity-owned flows that require UI / permission surfaces.
     */
    interface ActivityCommands {
        fun cancelPendingVpnConnection(
            code: String,
            message: String,
        )

        fun connectAfterValidation(
            profileJson: String,
            mode: String,
            result: MethodChannel.Result,
        )

        fun retryAfterValidation(
            mode: String,
            result: MethodChannel.Result,
            onGranted: () -> Unit,
        ) {
            onGranted()
        }

        fun selectWarpSecretDestination(
            profileId: String,
            result: MethodChannel.Result,
        )

        fun copySensitiveText(
            label: String,
            value: String,
        )
    }

    /**
     * Identity vault surface — injectable for JVM tests.
     */
    interface IdentityStore {
        fun <T> withProxyLock(action: () -> T): T = action()

        fun put(
            profileId: String,
            record: SecureIdentityStore.Record,
            value: ByteArray,
        )

        fun putVerified(
            profileId: String,
            record: SecureIdentityStore.Record,
            value: ByteArray,
        ) {
            put(profileId, record, value)
            val actual = get(profileId, record)
            try {
                check(actual != null && actual.contentEquals(value)) { "Secure write could not be confirmed" }
            } finally {
                actual?.fill(0)
            }
        }

        fun get(
            profileId: String,
            record: SecureIdentityStore.Record,
        ): ByteArray?

        fun delete(
            profileId: String,
            record: SecureIdentityStore.Record,
        )
    }

    /**
     * Native engine surface — injectable for JVM tests.
     */
    interface EngineBridge {
        fun isLinked(): Boolean

        fun capabilities(): String? = null

        fun isReady(): Boolean

        fun applyProfileCommand(
            configPath: String,
            requestJson: String,
        ): String?

        fun registerConsumerWarp(
            locale: String,
            useP384: Boolean,
        ): ByteArray?

        fun registerConsumerWarpWithLicense(
            locale: String,
            licenseKey: String,
            useP384: Boolean,
        ): ByteArray?

        fun registerZeroTrustWarp(
            locale: String,
            team: String,
            callbackUri: String,
            useP384: Boolean,
        ): ByteArray?

        fun unbindConsumerWarp(warpSecret: ByteArray): Boolean

        fun validateWarpSecret(secret: ByteArray): Int

        fun inspectWarpSecret(secret: ByteArray): String? = null

        /**
         * Validates the bytes of a user-selected upstream `config.json` and
         * returns the identity envelope Kotlin commits. Null when the native
         * library is unavailable; any failure is an exception whose message is
         * a stable error code and never part of the file.
         */
        fun importUpstreamConfig(
            configuration: ByteArray,
            requestedTeam: String,
            boundProvider: String,
            boundOrganization: String,
        ): ByteArray? = null
    }

    private object DefaultEngineBridge : EngineBridge {
        override fun isLinked(): Boolean = NativeEngine.isLinked()

        override fun capabilities(): String? = NativeEngine.capabilities()

        override fun isReady(): Boolean = NativeEngine.isReady()

        override fun applyProfileCommand(
            configPath: String,
            requestJson: String,
        ): String? = NativeEngine.applyProfileCommand(configPath, requestJson)

        override fun registerConsumerWarp(
            locale: String,
            useP384: Boolean,
        ): ByteArray? = NativeEngine.registerConsumerWarp(locale, useP384)

        override fun registerConsumerWarpWithLicense(
            locale: String,
            licenseKey: String,
            useP384: Boolean,
        ): ByteArray? = NativeEngine.registerConsumerWarpWithLicense(locale, licenseKey, useP384)

        override fun registerZeroTrustWarp(
            locale: String,
            team: String,
            callbackUri: String,
            useP384: Boolean,
        ): ByteArray? = NativeEngine.registerZeroTrustWarp(locale, team, callbackUri, useP384)

        override fun unbindConsumerWarp(warpSecret: ByteArray): Boolean = NativeEngine.unbindConsumerWarp(warpSecret)

        override fun validateWarpSecret(secret: ByteArray): Int = NativeEngine.validateWarpSecret(secret)

        override fun inspectWarpSecret(secret: ByteArray): String? = NativeEngine.inspectWarpSecret(secret)

        override fun importUpstreamConfig(
            configuration: ByteArray,
            requestedTeam: String,
            boundProvider: String,
            boundOrganization: String,
        ): ByteArray? =
            NativeEngine.importUpstreamConfig(configuration, requestedTeam, boundProvider, boundOrganization)
    }

    internal class SecureIdentityStoreAdapter(
        private val store: SecureIdentityStore,
    ) : IdentityStore {
        override fun <T> withProxyLock(action: () -> T): T = store.withProxyLock(action)

        override fun put(
            profileId: String,
            record: SecureIdentityStore.Record,
            value: ByteArray,
        ) {
            store.put(profileId, record, value)
        }

        // SecureIdentityStore.put already syncs and reads back the exact
        // authenticated ciphertext. Avoid a second file and KeyStore read.
        override fun putVerified(
            profileId: String,
            record: SecureIdentityStore.Record,
            value: ByteArray,
        ) = store.put(profileId, record, value)

        override fun get(
            profileId: String,
            record: SecureIdentityStore.Record,
        ): ByteArray? = store.get(profileId, record)

        override fun delete(
            profileId: String,
            record: SecureIdentityStore.Record,
        ) {
            store.delete(profileId, record)
        }
    }

    fun handle(
        call: MethodCall,
        result: MethodChannel.Result,
    ) {
        if (controlClient.vpnGateRefreshPending && call.method == "saveNetworkSettings") {
            controlClient.requestVpnGate(
                """{"command":"refresh","cancel":true}""",
                object : MethodChannel.Result {
                    override fun success(value: Any?) {
                        handle(call, result)
                    }

                    override fun error(
                        code: String,
                        message: String?,
                        details: Any?,
                    ) {
                        result.error(code, message, details)
                    }

                    override fun notImplemented() {
                        result.error("VPN_GATE_UNAVAILABLE", "Catalogue cleanup could not be confirmed.", null)
                    }
                },
            )
            return
        }
        when (call.method) {
            "getInitialIdentityState" -> {
                getInitialIdentityState(call, result)
            }

            "initializeIdentity" -> {
                initializeIdentity(call, result)
            }

            "chainProfile" -> {
                val request =
                    JSONObject()
                        .put(
                            "command",
                            "chain_profile",
                        ).put("chain_profile", JSONObject(flutterValueToJson(call.arguments)))
                controlClient.requestVpnGate(request.toString(), result)
            }

            "listVpnGate", "refreshVpnGate", "vpnGateNode" -> {
                val values =
                    (call.arguments as? Map<*, *>)
                        ?.entries
                        ?.associate {
                            it.key.toString() to it.value
                        }.orEmpty()
                        .toMutableMap()
                values["command"] =
                    when (call.method) {
                        "listVpnGate" -> "list"
                        "vpnGateNode" -> "node"
                        else -> "refresh"
                    }
                controlClient.requestVpnGate(flutterValueToJson(values), result)
            }

            "saveNetworkSettings" -> {
                val request = flutterValueToJson(call.arguments)
                // Subscription bindings are resolved for the account tier.
                afterEntitlementSync(result) { controlClient.requestNetworkSettings(request, result) }
            }

            "getCapabilities" -> {
                val native = engineBridge.capabilities()
                result.success(
                    NetworkQualityFields.capabilities(native) +
                        mapOf(
                            "h3_congestion_control_algorithms" to CongestionControlSettings.capabilities(native),
                            "tls_fingerprints" to TlsFingerprintSettings.capabilities(native),
                            "max_masque_connections" to MasqueConnectionSettings.maximum(native),
                        ) + RoutingLimitSettings.capabilities(native),
                )
            }

            "snapshot" -> {
                controlClient.requestSnapshot(result)
            }

            "disconnect" -> {
                connectionIntent.incrementAndGet()
                activityCommands.cancelPendingVpnConnection(
                    "VPN_PERMISSION_CANCELLED",
                    "The VPN connection request was cancelled.",
                )
                controlClient.requestDisconnect(result)
            }

            "retry" -> {
                retry(call, result)
            }

            "connect" -> {
                connect(call, result)
            }

            "listProfiles" -> {
                listProfiles(result)
            }

            else -> {
                result.notImplemented()
            }
        }
    }

    private fun listProfiles(result: MethodChannel.Result) {
        identityExecutor.execute {
            try {
                val catalog = flutterCatalog(loadProfileCatalog())
                mainScheduler.post { result.success(catalog) }
            } catch (_: Exception) {
                mainScheduler.post {
                    result.error("PROFILE_STORE_FAILED", "The saved account could not be loaded.", null)
                }
            }
        }
    }

    /**
     * Mirrors verified Consumer entitlements into Rust storage, clearing a
     * value whose identity is no longer a valid Consumer license.
     * Subscription tiers are resolved from this value, so a downgrade or an
     * invalid identity must never keep a higher tier's binding usable.
     */
    private fun syncConsumerEntitlements(
        catalog: JSONObject = loadProfileCatalog(),
        onlyProfileId: String? = null,
    ): JSONObject {
        val profiles = catalog.optJSONArray("profiles") ?: return catalog
        for (index in 0 until profiles.length()) {
            val profile = profiles.optJSONObject(index) ?: continue
            val profileId = profile.optString("id")
            if (profileId.isBlank() || (onlyProfileId != null && profileId != onlyProfileId)) continue
            val provider = runCatching { storedIdentityProvider(profileId, profile) }.getOrNull() ?: continue
            if (provider.provider != "consumer") continue
            val desired =
                provider.entitlement
                    ?.takeIf { provider.valid && (it == "free" || it == "warp_plus") }
            val current = profile.optString("consumer_entitlement").takeIf { it.isNotEmpty() }
            if (current == desired) continue
            val refreshed =
                engineBridge.applyProfileCommand(
                    profileConfigPath,
                    JSONObject()
                        .put("command", "set_consumer_entitlement")
                        .put("profile_id", profileId)
                        .put("entitlement", desired ?: JSONObject.NULL)
                        .toString(),
                )
            if (onlyProfileId != null && refreshed != null) return JSONObject(refreshed)
        }
        return catalog
    }

    private fun consumerMetadataEntitlement(metadata: ByteArray?): String? =
        metadata
            ?.let { runCatching { JSONObject(it.toString(Charsets.UTF_8)).optString("entitlement") }.getOrNull() }
            ?.takeIf { it == "free" || it == "warp_plus" }

    /** Runs [action] on the main thread after a best-effort entitlement sync. */
    private fun afterEntitlementSync(
        result: MethodChannel.Result,
        action: () -> Unit,
    ) {
        val generation = dataGeneration.get()
        identityExecutor.execute {
            val _ = runCatching { syncConsumerEntitlements() }
            mainScheduler.post {
                if (generation != dataGeneration.get() || controlClient.isClosed) {
                    result.error("ENGINE_IPC_CLOSED", "The engine request was retired.", null)
                } else {
                    action()
                }
            }
        }
    }

    private fun hasIdentityMaterial(profileId: String): Boolean =
        SecureIdentityStore.Record.entries.any { record ->
            record != SecureIdentityStore.Record.PROXY_PASSWORD &&
                identityStore.get(profileId, record)?.also { it.fill(0) } != null
        }

    private fun readInitialIdentityCatalog(profileId: String): JSONObject =
        JSONObject(
            engineBridge.applyProfileCommand(
                profileConfigPath,
                JSONObject().put("command", "get_initial_identity_state").put("profile_id", profileId).toString(),
            )
                ?: throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_STATE_FAILED"),
        )

    private fun requireInitialIdentityFence(
        request: InitialIdentityCoordinator.Request,
        generation: Long,
    ) {
        if (generation != dataGeneration.get() ||
            controlClient.isClosed
        ) {
            throw InitialIdentityCoordinator.Failure("ENGINE_REQUEST_CANCELLED")
        }
        val catalog = readInitialIdentityCatalog(request.profileId)
        val operation = catalog.optJSONObject("initial_identity_operation")
        if (catalog.optString("active_profile_id") != request.profileId ||
            operation?.optString("operation_id") != request.operationId ||
            operation.optString("profile_id") != request.profileId || operation.optString("phase") != "pending"
        ) {
            throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_SUPERSEDED")
        }
    }

    private fun candidateRecordsMatch(
        candidate: InitialIdentityCandidate,
        writeMissing: Boolean,
    ): Boolean {
        for ((record, expected) in listOf(
            SecureIdentityStore.Record.WARP_SECRET to candidate.identity,
            SecureIdentityStore.Record.IDENTITY_METADATA to candidate.metadata,
            SecureIdentityStore.Record.LICENSE to candidate.license,
        )) {
            val actual = identityStore.get(candidate.request.profileId, record)
            try {
                if (actual == null && expected != null &&
                    writeMissing
                ) {
                    identityStore.putVerified(candidate.request.profileId, record, expected)
                } else if (actual == null && expected == null) {
                    continue
                } else if (actual == null || expected == null || !actual.contentEquals(expected)) {
                    return false
                }
            } finally {
                actual?.fill(0)
            }
        }
        return true
    }

    private fun recoverInitialIdentityCandidate(
        request: InitialIdentityCoordinator.Request,
        catalog: JSONObject,
        commit: (JSONObject) -> Unit,
    ): Boolean {
        val bytes =
            identityStore.get(request.profileId, SecureIdentityStore.Record.INITIAL_IDENTITY_CANDIDATE) ?: return false
        try {
            InitialIdentityCandidate.decode(bytes).use { candidate ->
                val operation = catalog.optJSONObject("initial_identity_operation")
                val intent = candidate.request
                val organization = operation?.optString("organization")?.takeIf { it.isNotEmpty() && it != "null" }
                if (intent.operationId != request.operationId || intent.profileId != request.profileId ||
                    operation?.optString("operation_id") != intent.operationId ||
                    operation.optString("profile_id") != intent.profileId ||
                    operation.optString("method") != intent.method || organization != intent.organization ||
                    catalog.optString("active_profile_id") != request.profileId ||
                    engineBridge.validateWarpSecret(candidate.identity) != warpSecretOkCode
                ) {
                    throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
                }
                val metadata = JSONObject(candidate.metadata.toString(Charsets.UTF_8))
                if (metadata.optInt("version") != 1 ||
                    (
                        intent.method == "zeroTrust" &&
                            (
                                metadata.optString("provider") != "zero_trust" ||
                                    metadata.optString("organization") != intent.organization
                            )
                    ) ||
                    (intent.method != "zeroTrust" && metadata.optString("provider") != "consumer")
                ) {
                    throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
                }
                when (operation.optString("phase")) {
                    "pending" -> {
                        val recoveryGeneration = dataGeneration.get()
                        val completion = recoveredCompletion(candidate)
                        if (identityStore
                                .get(
                                    request.profileId,
                                    SecureIdentityStore.Record.PENDING_CLEANUP_SECRET,
                                )?.also { it.fill(0) } !=
                            null
                        ) {
                            throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
                        }
                        requireInitialIdentityFence(intent, recoveryGeneration)
                        if (!candidateRecordsMatch(
                                candidate,
                                writeMissing = true,
                            )
                        ) {
                            throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
                        }
                        requireInitialIdentityFence(intent, recoveryGeneration)
                        commit(completion)
                    }

                    "completed" -> {
                        if (!candidateRecordsMatch(candidate, writeMissing = false) ||
                            !initialIdentityReady(catalog, request.profileId)
                        ) {
                            throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
                        }
                    }

                    else -> {
                        throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
                    }
                }
                val _ =
                    runCatching {
                        identityStore.delete(
                            request.profileId,
                            SecureIdentityStore.Record.INITIAL_IDENTITY_CANDIDATE,
                        )
                    }
                return true
            }
        } finally {
            bytes.fill(0)
        }
    }

    /**
     * What a recovered candidate commits: its stored endpoints, plus the tier its
     * metadata recorded. The commit writes the tier with the binding, so a tier
     * the candidate does not know clears any older one.
     */
    private fun recoveredCompletion(candidate: InitialIdentityCandidate): JSONObject {
        val completion = JSONObject(candidate.endpoints.toString())
        consumerMetadataEntitlement(candidate.metadata)?.let { completion.put("entitlement", it) }
        return completion
    }

    private fun initialIdentityReady(
        catalog: JSONObject,
        profileId: String,
    ): Boolean {
        if (catalog.optString("active_profile_id") != profileId) return false
        val candidateBytes = identityStore.get(profileId, SecureIdentityStore.Record.INITIAL_IDENTITY_CANDIDATE)
        try {
            if (candidateBytes != null) {
                InitialIdentityCandidate.decode(candidateBytes).use { candidate ->
                    if (!candidateRecordsMatch(candidate, writeMissing = false)) return false
                }
            }
        } finally {
            candidateBytes?.fill(0)
        }
        val cleanup = identityStore.get(profileId, SecureIdentityStore.Record.PENDING_CLEANUP_SECRET)
        try {
            if (cleanup != null) return false
        } finally {
            cleanup?.fill(0)
        }
        if (listOf(
                "pending_identity_deletions",
                "pending_identity_creations",
                "pending_identity_replacements",
                "armed_identity_replacements",
            ).any { key ->
                val entries = catalog.optJSONArray(key) ?: return@any false
                (0 until entries.length()).any { entries.optString(it) == profileId }
            }
        ) {
            return false
        }
        val profile = profileFromCatalog(catalog, profileId)
        val provider = storedIdentityProvider(profileId, profile)
        if (provider.provider == "zeroTrust" && profile.optString("identity_provider") != "zero_trust") return false
        appendIdentityStatuses(catalog)
        val states = catalog.getJSONArray("identity_statuses")
        return (0 until states.length()).any {
            val state = states.getJSONObject(it)
            state.optString("profile_id") == profileId && state.optString("state") == "ready"
        }
    }

    private fun getInitialIdentityState(
        call: MethodCall,
        result: MethodChannel.Result,
    ) {
        val profileId = call.argument<String>("profile_id")?.let(::canonicalAccountId)
        if (profileId.isNullOrBlank()) {
            result.error("INVALID_ARGUMENT", "The initial account identifier is missing.", null)
            return
        }
        try {
            initialIdentityStateExecutor.execute {
                try {
                    val state = initialIdentityCoordinator.status(profileId)
                    mainScheduler.post { result.success(state) }
                } catch (_: Exception) {
                    mainScheduler.post {
                        result.error(
                            "INITIAL_IDENTITY_STATE_FAILED",
                            "The initial account state is unavailable.",
                            null,
                        )
                    }
                }
            }
        } catch (_: Exception) {
            result.error("INITIAL_IDENTITY_STATE_FAILED", "The initial account state is unavailable.", null)
        }
    }

    private fun initializeIdentity(
        call: MethodCall,
        result: MethodChannel.Result,
    ) {
        val operationId = call.argument<String>("operation_id")?.let(::canonicalAccountId)
        val profileId = call.argument<String>("profile_id")?.let(::canonicalAccountId)
        val method = call.argument<String>("method")
        val team = call.argument<String>("team_name")?.trim()?.lowercase(Locale.ROOT)
        if (call.argument<Boolean>("terms_accepted") != true) {
            result.error("TERMS_NOT_ACCEPTED", "Cloudflare terms must be accepted before registration.", null)
            return
        }
        if (operationId == null || profileId == null || method == null ||
            runCatching {
                UUID.fromString(operationId)
                UUID.fromString(profileId)
            }.isFailure ||
            method !in setOf("register", "registerWithLicense", "zeroTrust", "importConfig")
        ) {
            result.error("INVALID_ARGUMENT", "The initial account request is malformed.", null)
            return
        }
        val resumeOnly = call.argument<Boolean>("resume_only") ?: false
        // The Tauri bridge carries JSON, so the file arrives as text there.
        val configuration =
            call.argument<Any>("configuration")?.let {
                it as? ByteArray ?: (it as? String)?.toByteArray(Charsets.UTF_8)
            }
        if ((method == "importConfig") != (configuration != null) || (method == "importConfig" && resumeOnly)) {
            // Only an import carries a file, and a resume never does.
            configuration?.fill(0)
            result.error("INVALID_ARGUMENT", "The initial account request is malformed.", null)
            return
        }
        if (configuration != null && configuration.isEmpty()) {
            result.error("IMPORT_FILE_REQUIRED", "Select a config.json file to import.", null)
            return
        }
        if (!engineBridge.isLinked()) {
            configuration?.fill(0)
            result.error("ENGINE_UNAVAILABLE", "The Rust identity engine is not linked in this build.", null)
            return
        }
        val generation = dataGeneration.get()
        val plannedRequest =
            InitialIdentityCoordinator.Request(
                operationId,
                profileId,
                method,
                if (method ==
                    "zeroTrust"
                ) {
                    team
                } else {
                    null
                },
                resumeOnly = resumeOnly,
            )
        try {
            identityExecutor.execute {
                var imported: ImportedIdentity? = null
                try {
                    if (generation != dataGeneration.get() || controlClient.isClosed) {
                        throw InitialIdentityCoordinator.Failure("ENGINE_REQUEST_CANCELLED")
                    }
                    // The file is read before any journal is reserved, so a bad file leaves
                    // no failed record behind. Its account type picks the journal's label.
                    val request =
                        if (configuration != null) {
                            val parsed = importUpstreamIdentity(configuration, team.orEmpty(), null)
                            imported = parsed
                            plannedRequest.copy(
                                method = parsed.journalMethod,
                                organization = parsed.organization,
                                imported = true,
                            )
                        } else {
                            plannedRequest
                        }
                    val state =
                        initialIdentityCoordinator.initialize(request) { commit ->
                            registerInitialIdentity(call, request, generation, commit, imported)
                        }
                    mainScheduler.post { result.success(state) }
                } catch (error: Exception) {
                    val code =
                        (error as? InitialIdentityCoordinator.Failure)?.code
                            ?: (error as? ImportFailure)?.code
                            ?: "INITIAL_IDENTITY_STATE_FAILED"
                    mainScheduler.post {
                        result.error(
                            code,
                            "The initial account could not be initialized safely.",
                            null,
                        )
                    }
                } finally {
                    imported?.close()
                    configuration?.fill(0)
                }
            }
        } catch (_: Exception) {
            configuration?.fill(0)
            result.error("INITIAL_IDENTITY_STATE_FAILED", "The initial account operation is unavailable.", null)
        }
    }

    /**
     * Stores and commits the first account. [imported] is a validated
     * `config.json` (its journal label is already in [request]); without it the
     * account is registered with Cloudflare. An import never registers a device,
     * so nothing is remote to clean up when it fails locally.
     */
    private fun registerInitialIdentity(
        call: MethodCall,
        request: InitialIdentityCoordinator.Request,
        generation: Long,
        commit: (JSONObject) -> Unit,
        imported: ImportedIdentity? = null,
    ) {
        var identity: ByteArray? = null
        var metadata: ByteArray? = null
        var licenseBytes: ByteArray? = null
        var stored = false
        var remoteRegistered = false
        val useP384 = call.argument<Boolean>("use_p384") == true
        val completion = JSONObject()
        try {
            if (request.method == "registerWithLicense" && call.argument<String>("license_key").isNullOrBlank()) {
                throw InitialIdentityCoordinator.Failure("INVALID_LICENSE_KEY")
            }
            if (imported == null && request.method == "zeroTrust" &&
                (request.organization.isNullOrBlank() || call.argument<String>("callback_uri").isNullOrBlank())
            ) {
                throw InitialIdentityCoordinator.Failure("ZERO_TRUST_LOGIN_REQUIRED")
            }
            val locale = call.argument<String>("locale")?.replace('-', '_') ?: Locale.getDefault().toString()
            when {
                imported != null -> {
                    identity = imported.warpSecret.clone()
                    metadata = imported.metadata.clone()
                    if (imported.zeroTrust) {
                        completion
                            .put("endpoint_ipv4", checkNotNull(imported.endpointIpv4))
                            .put("endpoint_ipv6", checkNotNull(imported.endpointIpv6))
                    } else {
                        imported.putConsumerEndpointsInto(completion)
                    }
                }

                request.method == "zeroTrust" -> {
                    val envelopeBytes =
                        engineBridge.registerZeroTrustWarp(
                            locale,
                            request.organization!!,
                            call.argument<String>("callback_uri")!!,
                            useP384,
                        )
                            ?: throw IllegalStateException("Registration returned no identity")
                    remoteRegistered = true
                    try {
                        val envelope = JSONObject(envelopeBytes.toString(Charsets.UTF_8))
                        identity = envelope.getString("warp_secret").toByteArray(Charsets.UTF_8)
                        metadata = envelope.getString("identity_metadata").toByteArray(Charsets.UTF_8)
                        completion
                            .put("endpoint_ipv4", envelope.getString("endpoint_v4"))
                            .put("endpoint_ipv6", envelope.getString("endpoint_v6"))
                    } finally {
                        envelopeBytes.fill(0)
                    }
                }

                request.method == "registerWithLicense" -> {
                    val license = call.argument<String>("license_key")!!.trim()
                    licenseBytes = license.toByteArray(Charsets.UTF_8)
                    identity = engineBridge.registerConsumerWarpWithLicense(locale, license, useP384)
                        ?: throw IllegalStateException("Registration returned no identity")
                    remoteRegistered = true
                    metadata = consumerIdentityMetadata(identity)
                }

                else -> {
                    identity = engineBridge.registerConsumerWarp(locale, useP384)
                        ?: throw IllegalStateException("Registration returned no identity")
                    metadata = consumerIdentityMetadata(identity)
                }
            }
            if (imported == null && request.method != "zeroTrust") {
                // The commit writes the tier with the binding, as the desktop engine does.
                consumerMetadataEntitlement(metadata)?.let { completion.put("entitlement", it) }
            }
            remoteRegistered = imported == null
            requireInitialIdentityFence(request, generation)
            val verifiedIdentity = checkNotNull(identity)
            if (engineBridge.validateWarpSecret(verifiedIdentity) != warpSecretOkCode) {
                throw InitialIdentityCoordinator.Failure("IDENTITY_INVALID")
            }
            // A first initialization never backs up or replaces an existing account.
            if (hasIdentityMaterial(request.profileId)) {
                throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_REPAIR_REQUIRED")
            }
            stored = true
            val encoded =
                InitialIdentityCandidate(
                    request,
                    verifiedIdentity,
                    checkNotNull(metadata),
                    licenseBytes,
                    completion,
                ).encode()
            try {
                identityStore.putVerified(
                    request.profileId,
                    SecureIdentityStore.Record.INITIAL_IDENTITY_CANDIDATE,
                    encoded,
                )
            } finally {
                encoded.fill(0)
            }
            identityStore.putVerified(request.profileId, SecureIdentityStore.Record.WARP_SECRET, verifiedIdentity)
            identityStore.putVerified(request.profileId, SecureIdentityStore.Record.IDENTITY_METADATA, metadata)
            licenseBytes?.let { identityStore.putVerified(request.profileId, SecureIdentityStore.Record.LICENSE, it) }
            requireInitialIdentityFence(request, generation)
            commit(completion)
            val _ =
                runCatching {
                    identityStore.delete(
                        request.profileId,
                        SecureIdentityStore.Record.INITIAL_IDENTITY_CANDIDATE,
                    )
                }
        } catch (error: Exception) {
            if ((error as? InitialIdentityCoordinator.Failure)?.uncertain == true) throw error
            val remoteCleanupFailed =
                request.method == "registerWithLicense" && remoteRegistered && identity != null &&
                    !runCatching { engineBridge.unbindConsumerWarp(checkNotNull(identity)) }.getOrDefault(false)
            if (stored) {
                for (record in listOf(
                    SecureIdentityStore.Record.WARP_SECRET,
                    SecureIdentityStore.Record.IDENTITY_METADATA,
                    SecureIdentityStore.Record.LICENSE,
                )) {
                    val expected =
                        when (record) {
                            SecureIdentityStore.Record.WARP_SECRET -> identity
                            SecureIdentityStore.Record.IDENTITY_METADATA -> metadata
                            else -> licenseBytes
                        }
                    val _ =
                        runCatching {
                            val actual = identityStore.get(request.profileId, record)
                            try {
                                if (actual != null && expected != null &&
                                    actual.contentEquals(expected)
                                ) {
                                    identityStore.delete(request.profileId, record)
                                }
                            } finally {
                                actual?.fill(0)
                            }
                        }
                }
                if (!remoteCleanupFailed) {
                    val _ =
                        runCatching {
                            identityStore.delete(
                                request.profileId,
                                SecureIdentityStore.Record.INITIAL_IDENTITY_CANDIDATE,
                            )
                        }
                }
            }
            if (remoteCleanupFailed) {
                val _ =
                    runCatching {
                        identityStore.putVerified(
                            request.profileId,
                            SecureIdentityStore.Record.PENDING_CLEANUP_SECRET,
                            checkNotNull(identity),
                        )
                    }
            }
            if (remoteCleanupFailed) throw InitialIdentityCoordinator.Failure("INITIAL_IDENTITY_COMMIT_FAILED")
            val code =
                (error as? InitialIdentityCoordinator.Failure)?.code ?: when {
                    // Nothing was registered remotely: a failure here is purely local.
                    imported != null -> {
                        "INITIAL_IDENTITY_COMMIT_FAILED"
                    }

                    request.method == "zeroTrust" -> {
                        zeroTrustErrorCode(error, remoteRegistered)
                    }

                    remoteRegistered -> {
                        "INITIAL_IDENTITY_COMMIT_FAILED"
                    }

                    request.method == "registerWithLicense" -> {
                        consumerRegistrationErrorCode(error, withLicense = true)
                    }

                    else -> {
                        "REGISTRATION_FAILED"
                    }
                }
            throw InitialIdentityCoordinator.Failure(code)
        } finally {
            identity?.fill(0)
            metadata?.fill(0)
            licenseBytes?.fill(0)
        }
    }

    /** `ready`, `missing`, or `invalid`: what the account's stored credentials allow. */
    private fun identityState(
        profileId: String,
        provider: StoredIdentityProvider,
        zeroTrustEndpointReady: Boolean,
        status: JSONObject? = null,
    ): String {
        if (profileId.isBlank()) return "invalid"
        var identity: ByteArray? = null
        return try {
            identity = identityStore.get(profileId, SecureIdentityStore.Record.WARP_SECRET)
            when {
                identity == null -> {
                    "missing"
                }

                engineBridge.validateWarpSecret(identity) == warpSecretOkCode &&
                    provider.valid &&
                    (provider.provider != "zeroTrust" || zeroTrustEndpointReady) -> {
                    if (status != null && provider.provider == "zeroTrust") {
                        val assignment =
                            runCatching {
                                engineBridge.inspectWarpSecret(identity)?.let(WarpAddressAssignment::parse)
                            }.getOrNull()
                        if (assignment != null) {
                            status.put("assigned_ipv4", assignment.ipv4.hostAddress)
                            status.put("assigned_ipv6", assignment.ipv6.hostAddress)
                        }
                    }
                    "ready"
                }

                else -> {
                    "invalid"
                }
            }
        } catch (_: Exception) {
            "invalid"
        } finally {
            identity?.fill(0)
        }
    }

    private fun appendIdentityStatuses(catalog: JSONObject) {
        val statuses = JSONArray()
        val pending = catalog.optJSONArray("pending_identity_replacements") ?: JSONArray()
        val profiles = catalog.optJSONArray("profiles") ?: JSONArray()
        for (index in 0 until profiles.length()) {
            val profile = profiles.getJSONObject(index)
            val profileId = profile.optString("id")
            var pendingCleanup: ByteArray? = null
            val provider = storedIdentityProvider(profileId, profile)
            val zeroTrustEndpointReady =
                !profile.has("zero_trust_endpoint_ready") ||
                    profile.optBoolean("zero_trust_endpoint_ready", true)
            val status = JSONObject()
            val state = identityState(profileId, provider, zeroTrustEndpointReady, status)
            try {
                if (profileId.isNotBlank()) {
                    pendingCleanup =
                        identityStore.get(
                            profileId,
                            SecureIdentityStore.Record.PENDING_CLEANUP_SECRET,
                        )
                }
            } catch (_: Exception) {
                // Identity state remains authoritative; optional account metadata degrades safely.
            }
            val (licenseState, accountType) =
                when {
                    provider.provider == "zeroTrust" -> "notApplicable" to "Zero Trust"
                    provider.entitlement == "warp_plus" -> "warpPlus" to "WARP+"
                    else -> "free" to "Free"
                }
            statuses.put(
                status
                    .put("profile_id", profileId)
                    .put("state", state)
                    .put("license_state", licenseState)
                    .put("account_type", accountType)
                    .put("provider", provider.provider)
                    .put("organization", provider.organization ?: "")
                    .put("registered_endpoint_ipv4", profile.optString("registered_endpoint_ipv4"))
                    .put("registered_endpoint_ipv6", profile.optString("registered_endpoint_ipv6"))
                    .put(
                        "cleanup_pending",
                        pendingCleanup != null || (0 until pending.length()).any { pending.optString(it) == profileId },
                    ),
            )
            pendingCleanup?.fill(0)
        }
        catalog.put("identity_statuses", statuses)
    }

    private data class StoredIdentityProvider(
        val provider: String,
        val organization: String? = null,
        val valid: Boolean = true,
        val repairable: Boolean = valid,
        val entitlement: String? = null,
    )

    /** A rejected `config.json` import; [code] is what Flutter maps to a message and carries no file content. */
    private class ImportFailure(
        val code: String,
    ) : Exception(code)

    /**
     * What a validated upstream `config.json` yields (see `config_transfer.rs`).
     * Only [warpSecret] and [metadata] are secret; [close] wipes them.
     *
     * A Zero Trust file always carries its own required pair. A Consumer file's
     * pair is optional and, when present, is saved as a scene bound to the
     * account in the same atomic commit that binds the identity. The shared
     * endpoint every Consumer account dials is not changed.
     */
    private class ImportedIdentity(
        val warpSecret: ByteArray,
        val metadata: ByteArray,
        val zeroTrust: Boolean,
        val organization: String?,
        val entitlement: String?,
        val endpointIpv4: String?,
        val endpointIpv6: String?,
    ) : AutoCloseable {
        /** The label the persisted first-run journal accepts for this account type. */
        val journalMethod: String get() = if (zeroTrust) "zeroTrust" else "register"

        override fun close() {
            warpSecret.fill(0)
            metadata.fill(0)
        }

        /**
         * The Consumer pair (if the file has one) and the verified tier, for a
         * commit command. The tier is sent whether or not there is a pair: the
         * commit replaces the account's tier, and an unverified one clears it.
         */
        fun putConsumerEndpointsInto(command: JSONObject) {
            if (zeroTrust) return
            endpointIpv4?.let { command.put("consumer_endpoint_ipv4", it) }
            endpointIpv6?.let { command.put("consumer_endpoint_ipv6", it) }
            entitlement?.let { command.put("entitlement", it) }
        }
    }

    /**
     * Validates the bytes of a user-selected file through the native parser and
     * decides the account type. [bound] is the provider boundary of the account
     * being repaired (null for a new account). Everything that can fail does so
     * here, before any journal, record, or profile exists.
     */
    private fun importUpstreamIdentity(
        configuration: ByteArray,
        requestedTeam: String,
        bound: StoredIdentityProvider?,
    ): ImportedIdentity {
        val envelopeBytes =
            try {
                engineBridge.importUpstreamConfig(
                    configuration,
                    requestedTeam,
                    bound?.provider.orEmpty(),
                    bound?.organization.orEmpty(),
                ) ?: throw ImportFailure("IMPORT_UNAVAILABLE")
            } catch (error: ImportFailure) {
                throw error
            } catch (error: Exception) {
                throw ImportFailure(error.message?.takeIf { it in IMPORT_NATIVE_CODES } ?: "IMPORT_UNAVAILABLE")
            }
        var secret: ByteArray? = null
        try {
            val envelope = JSONObject(envelopeBytes.toString(Charsets.UTF_8))
            val zeroTrust =
                when (envelope.getString("provider")) {
                    "zero_trust" -> true
                    "consumer" -> false
                    else -> throw ImportFailure("IMPORT_CONFIG_INVALID")
                }
            val organization = envelope.optString("organization").takeIf { it.isNotEmpty() }
            val ipv4 = envelope.optString("endpoint_v4").takeIf { it.isNotEmpty() }
            val ipv6 = envelope.optString("endpoint_v6").takeIf { it.isNotEmpty() }
            if (zeroTrust != (organization != null) || (zeroTrust && (ipv4 == null || ipv6 == null))) {
                throw ImportFailure("IMPORT_CONFIG_INVALID")
            }
            secret = envelope.getString("warp_secret").toByteArray(Charsets.UTF_8)
            val imported =
                ImportedIdentity(
                    secret,
                    envelope.getString("identity_metadata").toByteArray(Charsets.UTF_8),
                    zeroTrust,
                    organization,
                    envelope.optString("entitlement").takeIf { it == "free" || it == "warp_plus" },
                    ipv4,
                    ipv6,
                )
            secret = null
            return imported
        } catch (error: ImportFailure) {
            throw error
        } catch (_: Exception) {
            throw ImportFailure("IMPORT_CONFIG_INVALID")
        } finally {
            secret?.fill(0)
            envelopeBytes.fill(0)
        }
    }

    private fun consumerIdentityMetadata(identityJson: ByteArray?): ByteArray {
        val entitlement =
            runCatching {
                identityJson
                    ?.let { JSONObject(it.toString(Charsets.UTF_8)) }
                    ?.optString("entitlement")
            }.getOrNull()
        return when (entitlement) {
            "warp_plus" -> {
                """{"version":1,"provider":"consumer","entitlement":"warp_plus"}"""
            }

            "free" -> {
                """{"version":1,"provider":"consumer","entitlement":"free"}"""
            }

            else -> {
                """{"version":1,"provider":"consumer"}"""
            }
        }.toByteArray(Charsets.UTF_8)
    }

    private fun loadProfileCatalog(): JSONObject {
        val response =
            engineBridge.applyProfileCommand(
                profileConfigPath,
                JSONObject().put("command", "list_profiles").toString(),
            ) ?: throw IllegalStateException("Rust returned no profile catalog")
        return JSONObject(response)
    }

    private fun profileFromCatalog(
        catalog: JSONObject,
        profileId: String,
    ): JSONObject = CurrentAccountProfile.find(catalog, profileId) ?: error("Profile does not exist")

    private fun loadProfile(profileId: String): JSONObject = profileFromCatalog(loadProfileCatalog(), profileId)

    /** A profile catalog with each account's identity status, as Flutter reads it. */
    private fun flutterCatalog(catalog: JSONObject): Map<String, Any?> {
        appendIdentityStatuses(catalog)
        return jsonObjectToFlutterMap(catalog)
    }

    private fun zeroTrustErrorCode(
        error: Exception,
        remoteRegistered: Boolean,
    ): String {
        if (remoteRegistered) return "ZERO_TRUST_LOCAL_COMMIT_FAILED"
        val rawMessage = error.message.orEmpty()
        zeroTrustNativeErrorCode(rawMessage)?.let { return it }
        val message = rawMessage.lowercase(Locale.ROOT)
        return when {
            "team name is invalid" in message -> "ZERO_TRUST_TEAM_INVALID"
            "callback is invalid" in message -> "ZERO_TRUST_CALLBACK_INVALID"
            "login expired" in message -> "ZERO_TRUST_LOGIN_EXPIRED"
            "denied this device login" in message -> "ZERO_TRUST_LOGIN_DENIED"
            "contract changed" in message -> "ZERO_TRUST_CONTRACT_CHANGED"
            else -> "ZERO_TRUST_REGISTRATION_FAILED"
        }
    }

    private fun zeroTrustNativeErrorCode(message: String): String? {
        when (message) {
            "WD_ZT_TEAM_INVALID" -> return "ZERO_TRUST_TEAM_INVALID"
            "WD_ZT_CALLBACK_INVALID" -> return "ZERO_TRUST_CALLBACK_INVALID"
            "WD_ZT_LOGIN_EXPIRED" -> return "ZERO_TRUST_LOGIN_EXPIRED"
            "WD_ZT_LOGIN_DENIED" -> return "ZERO_TRUST_LOGIN_DENIED"
            "WD_ZT_CONTRACT_CHANGED" -> return "ZERO_TRUST_CONTRACT_CHANGED"
            "WD_ZT_LOCAL_COMMIT_FAILED" -> return "ZERO_TRUST_LOCAL_COMMIT_FAILED"
            "WD_ZT_REGISTRATION_FAILED" -> return "ZERO_TRUST_REGISTRATION_FAILED"
        }
        val parts = message.split(':')
        if (
            parts.size == 3 &&
            parts[0] == "WD_ZT_HTTP" &&
            parts[1] in setOf("device_registration", "masque_enrollment", "unknown") &&
            parts[2].toIntOrNull()?.let { it in 100..599 } == true
        ) {
            return "ZERO_TRUST_HTTP_${parts[1].uppercase(Locale.ROOT)}_${parts[2]}"
        }
        if (
            parts.size == 2 &&
            parts[0] == "WD_ZT_NETWORK" &&
            parts[1] in setOf("device_registration", "masque_enrollment", "unknown")
        ) {
            return "ZERO_TRUST_NETWORK_${parts[1].uppercase(Locale.ROOT)}"
        }
        val diagnosticReasons =
            setOf(
                "invalid_locale",
                "runtime_initialization",
                "http_client_initialization",
                "terms_not_accepted",
                "invalid_registration_options",
                "invalid_api_url",
                "invalid_device_id",
                "unexpected_license_error",
                "response_too_large",
                "invalid_api_response",
                "request_serialization",
                "identity_contract",
            )
        if (
            parts.size == 2 &&
            parts[0] == "WD_ZT_DIAGNOSTIC" &&
            parts[1] in diagnosticReasons
        ) {
            return "ZERO_TRUST_DIAGNOSTIC_${parts[1].uppercase(Locale.ROOT)}"
        }
        return null
    }

    private fun consumerRegistrationErrorCode(
        error: Exception,
        withLicense: Boolean,
    ): String {
        val nativeCode = error.message.orEmpty()
        if (
            withLicense &&
            (
                nativeCode == "WD_CONSUMER_INVALID_LICENSE_KEY" ||
                    nativeCode in
                    setOf(
                        "WD_CONSUMER_HTTP:400",
                        "WD_CONSUMER_HTTP:401",
                        "WD_CONSUMER_HTTP:403",
                    )
            )
        ) {
            return "INVALID_LICENSE_KEY"
        }
        return "REGISTRATION_FAILED"
    }

    private fun storedIdentityProvider(
        profileId: String,
        profile: JSONObject? = null,
    ): StoredIdentityProvider {
        if (profileId.isBlank()) return StoredIdentityProvider("consumer", valid = false)
        val storedProfile = profile ?: runCatching { loadProfile(profileId) }.getOrNull()
        val binding = storedProfile?.let(::profileIdentityBinding)
        var bytes: ByteArray? = null
        return try {
            bytes = identityStore.get(profileId, SecureIdentityStore.Record.IDENTITY_METADATA)
            if (bytes == null) {
                return binding ?: if (storedProfile == null) {
                    StoredIdentityProvider("consumer", valid = false)
                } else {
                    // Profiles created before identity metadata existed are
                    // legitimate Consumer identities. Endpoint/SNI values are
                    // user-editable and cannot identify an account provider.
                    StoredIdentityProvider("consumer")
                }
            }
            val metadata = JSONObject(bytes.toString(Charsets.UTF_8))
            val metadataProvider =
                if (metadata.optInt("version") != 1) {
                    StoredIdentityProvider("consumer", valid = false)
                } else {
                    when (metadata.optString("provider")) {
                        "consumer" -> {
                            StoredIdentityProvider(
                                "consumer",
                                entitlement =
                                    metadata.optString("entitlement").takeIf { value ->
                                        value == "free" || value == "warp_plus"
                                    },
                            )
                        }

                        "zero_trust" -> {
                            val organization = metadata.optString("organization")
                            val normalized =
                                runCatching { ZeroTrustCallbackSession.normalizeTeam(organization) }
                                    .getOrNull()
                            if (normalized == null || normalized != organization) {
                                StoredIdentityProvider("zeroTrust", valid = false)
                            } else {
                                StoredIdentityProvider("zeroTrust", organization)
                            }
                        }

                        else -> {
                            StoredIdentityProvider("consumer", valid = false)
                        }
                    }
                }
            if (
                binding != null &&
                (
                    !binding.repairable ||
                        binding.provider != metadataProvider.provider ||
                        binding.organization != metadataProvider.organization
                )
            ) {
                binding.copy(valid = false)
            } else {
                metadataProvider
            }
        } catch (_: Exception) {
            binding ?: StoredIdentityProvider("consumer", valid = false)
        } finally {
            bytes?.fill(0)
        }
    }

    private fun profileIdentityBinding(profile: JSONObject): StoredIdentityProvider? {
        val provider = profile.optString("identity_provider")
        val organization = profile.optString("identity_organization")
        return when (provider) {
            "" -> {
                null
            }

            "consumer" -> {
                if (organization.isEmpty()) {
                    StoredIdentityProvider("consumer", valid = false, repairable = true)
                } else {
                    StoredIdentityProvider("consumer", valid = false, repairable = false)
                }
            }

            "zero_trust" -> {
                val normalized =
                    runCatching { ZeroTrustCallbackSession.normalizeTeam(organization) }.getOrNull()
                if (normalized == null || normalized != organization) {
                    StoredIdentityProvider("zeroTrust", valid = false, repairable = false)
                } else {
                    StoredIdentityProvider(
                        "zeroTrust",
                        organization,
                        valid = false,
                        repairable = true,
                    )
                }
            }

            else -> {
                StoredIdentityProvider("consumer", valid = false, repairable = false)
            }
        }
    }

    private fun retry(
        call: MethodCall,
        result: MethodChannel.Result,
    ) {
        if (!engineBridge.isReady()) {
            result.error(
                "ENGINE_UNAVAILABLE",
                "The Rust data channel is not available; no VPN interface was created.",
                null,
            )
            return
        }
        val continuous = call.argument<Boolean>("continuous") == true
        val intent = connectionIntent.incrementAndGet()
        activityCommands.cancelPendingVpnConnection(
            "VPN_PERMISSION_CANCELLED",
            "A newer connection was requested.",
        )
        identityExecutor.execute {
            val mode =
                try {
                    val catalog =
                        requireNotNull(
                            engineBridge.applyProfileCommand(profileConfigPath, """{"command":"list_profiles"}"""),
                        )
                    val profileJson = requireNotNull(CurrentAccountProfile.read(catalog))
                    VpnReconfigure.canonicalMode(VpnReconfigure.tunnelFrontendEnabled(profileJson))
                } catch (_: Exception) {
                    null
                }
            mainScheduler.post {
                if (intent != connectionIntent.get() || controlClient.isClosed) {
                    result.error("ENGINE_REQUEST_CANCELLED", "The connection request was cancelled.", null)
                } else if (mode == null) {
                    result.error(
                        "PROFILE_STORE_FAILED",
                        "The saved account could not be loaded.",
                        null,
                    )
                } else {
                    activityCommands.retryAfterValidation(mode, result) {
                        if (intent != connectionIntent.get() || controlClient.isClosed) {
                            result.error("ENGINE_REQUEST_CANCELLED", "The connection request was cancelled.", null)
                        } else {
                            controlClient.requestRetry(result, continuous)
                        }
                    }
                }
            }
        }
    }

    private fun connect(
        call: MethodCall,
        result: MethodChannel.Result,
    ) {
        if (!engineBridge.isReady()) {
            result.error(
                "ENGINE_UNAVAILABLE",
                "The Rust data channel is not available; no VPN interface was created.",
                null,
            )
            return
        }

        val arguments = call.arguments
        if (arguments !is Map<*, *>) {
            result.error(
                "INVALID_PROFILE",
                "The Flutter profile payload must be a map.",
                null,
            )
            return
        }
        val legacyMode = arguments["mode"] as? String
        if (legacyMode == null || legacyMode !in setOf("vpn", "socks5", "httpProxy")) {
            result.error(
                "INVALID_PROFILE",
                "The Android operating mode is invalid.",
                null,
            )
            return
        }
        val requested = flutterValueToJson(arguments)
        val intent = connectionIntent.incrementAndGet()
        identityExecutor.execute {
            try {
                // The session hydrates a bound subscription for the account's
                // current tier; mirror the verified entitlement first.
                val _ = runCatching { syncConsumerEntitlements() }
                val catalog =
                    requireNotNull(
                        engineBridge.applyProfileCommand(profileConfigPath, """{"command":"list_profiles"}"""),
                    )
                val profileJson =
                    JSONObject(NetworkSettingsFields.savedProfile(requested, catalog))
                        .put("continuous", arguments["continuous"] == true)
                        .toString()
                val tunnel = VpnReconfigure.tunnelFrontendEnabled(profileJson)
                val mode = VpnReconfigure.canonicalMode(tunnel)
                mainScheduler.post {
                    if (intent != connectionIntent.get() || controlClient.isClosed) {
                        result.error("ENGINE_REQUEST_CANCELLED", "The connection request was cancelled.", null)
                    } else {
                        activityCommands.connectAfterValidation(profileJson, mode, result)
                    }
                }
            } catch (_: Exception) {
                mainScheduler.post {
                    result.error(
                        "PROFILE_STORE_FAILED",
                        "The saved account could not be loaded.",
                        null,
                    )
                }
            }
        }
    }

    /**
     * Encode Flutter method maps without org.json so JVM unit tests do not hit
     * Android framework stubs. Null-valued map keys are omitted (same as
     * `JSONObject(Map)`); list null elements encode as JSON null.
     */
    internal fun flutterValueToJson(value: Any?): String =
        when (value) {
            null -> {
                "null"
            }

            is Boolean -> {
                value.toString()
            }

            is Number -> {
                value.toString()
            }

            is String -> {
                jsonQuote(value)
            }

            is Map<*, *> -> {
                value.entries
                    .filter { (_, entryValue) -> entryValue != null }
                    .joinToString(prefix = "{", postfix = "}") { (key, entryValue) ->
                        "${jsonQuote(key.toString())}:${flutterValueToJson(entryValue)}"
                    }
            }

            is List<*> -> {
                value.joinToString(prefix = "[", postfix = "]") { entry ->
                    flutterValueToJson(entry)
                }
            }

            is Array<*> -> {
                value.joinToString(prefix = "[", postfix = "]") { entry ->
                    flutterValueToJson(entry)
                }
            }

            else -> {
                jsonQuote(value.toString())
            }
        }

    private fun jsonQuote(value: String): String {
        val escaped =
            buildString(value.length + 2) {
                for (char in value) {
                    when (char) {
                        '\\' -> {
                            append("\\\\")
                        }

                        '"' -> {
                            append("\\\"")
                        }

                        '\b' -> {
                            append("\\b")
                        }

                        '\u000C' -> {
                            append("\\f")
                        }

                        '\n' -> {
                            append("\\n")
                        }

                        '\r' -> {
                            append("\\r")
                        }

                        '\t' -> {
                            append("\\t")
                        }

                        else -> {
                            if (char.code < 0x20) {
                                append("\\u")
                                append(char.code.toString(16).padStart(4, '0'))
                            } else {
                                append(char)
                            }
                        }
                    }
                }
            }
        return "\"$escaped\""
    }

    private fun jsonObjectToFlutterMap(source: JSONObject): Map<String, Any?> =
        source.keys().asSequence().associateWith { key ->
            jsonValueToFlutter(source.get(key))
        }

    private fun jsonValueToFlutter(value: Any?): Any? =
        when (value) {
            null, JSONObject.NULL -> {
                null
            }

            is JSONObject -> {
                jsonObjectToFlutterMap(value)
            }

            is JSONArray -> {
                List(value.length()) { index ->
                    jsonValueToFlutter(value.get(index))
                }
            }

            is Boolean, is Int, is Long, is Double, is String -> {
                value
            }

            is Number -> {
                value.toDouble()
            }

            else -> {
                value.toString()
            }
        }
}
