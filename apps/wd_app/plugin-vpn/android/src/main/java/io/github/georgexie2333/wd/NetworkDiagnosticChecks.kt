package io.github.georgexie2333.wd

import org.json.JSONObject

/** Fixed codes and numeric evidence only; never resolver names or addresses. */
internal object NetworkDiagnosticChecks {
    val deepIds = listOf("transport.h3_path_validation_probe", "dns.direct_encrypted_reachability")

    fun result(
        id: String,
        status: String,
        summary: String,
        remediation: String = "none",
        evidence: List<String> = emptyList(),
    ): Map<String, Any?> =
        mapOf(
            "check_id" to id,
            "category" to if (id.startsWith("dns.")) "protection" else "transport",
            "status" to status,
            "severity" to
                if (status == "failed") {
                    "error"
                } else if (status == "warning") {
                    "warning"
                } else {
                    "info"
                },
            "summary_key" to summary.takeIf(DiagnosticsContract.summaryKeys::contains).orEmpty(),
            "remediation_key" to remediation.takeIf(DiagnosticsContract.remediationKeys::contains).orEmpty(),
            "sanitized_evidence" to evidence.filter { DiagnosticMetadata.fromLegacy(it) != null }.take(16),
            "evidence" to evidence.mapNotNull(DiagnosticMetadata::fromLegacy).take(16),
        )

    private fun number(
        source: Map<*, *>,
        key: String,
    ): Long? = DiagnosticMetadata.unsigned(source[key])
}
