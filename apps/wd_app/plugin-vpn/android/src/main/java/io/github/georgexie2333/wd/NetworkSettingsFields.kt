package io.github.georgexie2333.wd

import org.json.JSONArray
import org.json.JSONObject

internal object NetworkSettingsFields {
    fun decode(value: String): Map<String, Any?> {
        require(value.length <= LargeIpcPayload.MAX_SETTINGS_CHARS)
        val source = JSONObject(value)
        require(source.getString("source_epoch").isNotBlank())
        require(source.getLong("sequence") >= 0)
        source.remove("target")
        return objectMap(source)
    }

    fun savedProfile(
        requested: String,
        catalog: String,
    ): String {
        val id = JSONObject(requested).getString("id")
        return CurrentAccountProfile.find(JSONObject(catalog), id)?.toString()
            ?: error("The saved account is unavailable")
    }

    private fun objectMap(source: JSONObject): Map<String, Any?> =
        source.keys().asSequence().associateWith { convert(source.get(it)) }

    private fun convert(value: Any?): Any? =
        when (value) {
            null, JSONObject.NULL -> null
            is JSONObject -> objectMap(value)
            is JSONArray -> (0 until value.length()).map { convert(value.get(it)) }
            else -> value
        }
}
