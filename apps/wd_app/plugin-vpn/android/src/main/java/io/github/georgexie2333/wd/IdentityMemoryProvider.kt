package io.github.georgexie2333.wd

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.net.Uri
import android.os.Bundle
import java.util.concurrent.ConcurrentHashMap

/**
 * Holds the WARP account in the memory of the VPN process. The interface process
 * and the service both reach it here, and nothing is written to the device. The
 * provider is not exported, so only this app can call it.
 */
class IdentityMemoryProvider : ContentProvider() {
    private val records = ConcurrentHashMap<String, ByteArray>()

    override fun onCreate(): Boolean = true

    override fun call(
        method: String,
        arg: String?,
        extras: Bundle?,
    ): Bundle {
        val key = requireNotNull(arg)
        val reply = Bundle()
        when (method) {
            "put" -> records.put(key, requireNotNull(extras?.getByteArray(VALUE)))?.fill(0)
            "get" -> records[key]?.let { reply.putByteArray(VALUE, it.copyOf()) }
            "delete" -> records.remove(key)?.fill(0)
            else -> throw IllegalArgumentException("Unknown identity request")
        }
        return reply
    }

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? = null

    override fun getType(uri: Uri): String? = null

    override fun insert(
        uri: Uri,
        values: ContentValues?,
    ): Uri? = null

    override fun delete(
        uri: Uri,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0

    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0

    internal companion object {
        private const val VALUE = "value"

        fun call(
            context: Context,
            method: String,
            key: String,
            value: ByteArray?,
        ): ByteArray? {
            val extras = value?.let { Bundle().apply { putByteArray(VALUE, it) } }
            val authority = Uri.parse("content://${context.packageName}.identity")
            val reply =
                checkNotNull(context.contentResolver.call(authority, method, key, extras)) {
                    "The identity holder is unavailable"
                }
            return reply.getByteArray(VALUE)
        }
    }
}
