package io.github.georgexie2333.wd

import org.json.JSONObject
import java.io.File

internal object NativeEngine {
    private external fun nativeInitializeChainCrypto(codec: ChainProfileCipher): Boolean

    fun networkSettings(
        path: String,
        request: String,
    ): String? = if (libraryLoaded) nativeNetworkSettings(path, request) else null

    private external fun nativeNetworkSettings(
        path: String,
        request: String,
    ): String?

    private val libraryLoaded: Boolean =
        try {
            System.loadLibrary("wd_android")
            nativeInitializeChainCrypto(ChainProfileCipher)
        } catch (_: UnsatisfiedLinkError) {
            false
        }

    fun isReady(): Boolean = libraryLoaded && nativeIsReady()

    fun isLinked(): Boolean = libraryLoaded

    fun capabilities(): String? =
        try {
            if (libraryLoaded) nativeCapabilities() else null
        } catch (_: UnsatisfiedLinkError) {
            null
        }

    fun start(
        tunFileDescriptor: Int,
        profileJson: String,
        warpSecret: ByteArray,
        proxyPassword: ByteArray,
        vpnService: WDVpnService,
    ): Int {
        if (!libraryLoaded) return ERROR_NOT_LINKED
        return nativeStart(
            tunFileDescriptor,
            profileJson,
            warpSecret,
            proxyPassword,
            geoCacheDirectory(vpnService),
            vpnService,
        )
    }

    fun stop(): Boolean = !libraryLoaded || runCatching { nativeStopConfirmed() }.getOrDefault(false)

    fun cancel() {
        if (libraryLoaded) nativeCancel()
    }

    fun resetExitSelection() {
        if (libraryLoaded) nativeResetExitSelection()
    }

    fun notifyNetworkChanged(generation: Long) {
        if (libraryLoaded) nativeNotifyNetworkChanged(generation)
    }

    fun startProxy(
        profileJson: String,
        warpSecret: ByteArray,
        proxyPassword: ByteArray,
        vpnService: WDVpnService,
    ): Int {
        if (!libraryLoaded) return ERROR_NOT_LINKED
        return nativeStartProxy(
            profileJson,
            warpSecret,
            proxyPassword,
            geoCacheDirectory(vpnService),
            vpnService,
        )
    }

    private fun geoCacheDirectory(vpnService: WDVpnService): String =
        File(vpnService.noBackupFilesDir, "wd_config").absolutePath

    fun validateWarpSecret(secret: ByteArray): Int {
        if (!libraryLoaded) return ERROR_NOT_LINKED
        return nativeValidateWarpSecret(secret)
    }

    fun inspectWarpSecret(secret: ByteArray): String? {
        if (!libraryLoaded) return null
        return nativeInspectWarpSecret(secret)
    }

    fun snapshot(): String? {
        if (!libraryLoaded) return null
        return nativeSnapshot()
    }

    fun vpnGate(
        configPath: String,
        request: String,
        secret: ByteArray,
        service: WDVpnService,
    ): String? = if (libraryLoaded) nativeVpnGate(configPath, request, secret, service) else null

    private external fun nativeVpnGate(
        configPath: String,
        request: String,
        secret: ByteArray,
        service: WDVpnService,
    ): String?

    fun registerConsumerWarp(
        locale: String,
        useP384: Boolean,
    ): ByteArray? {
        if (!libraryLoaded) return null
        return nativeRegisterConsumerWarpV2(locale, useP384)
    }

    fun registerConsumerWarpWithLicense(
        locale: String,
        licenseKey: String,
        useP384: Boolean,
    ): ByteArray? {
        if (!libraryLoaded) return null
        return nativeRegisterConsumerWarpWithLicenseV2(locale, licenseKey, useP384)
    }

    fun registerZeroTrustWarp(
        locale: String,
        team: String,
        callbackUri: String,
        useP384: Boolean,
    ): ByteArray? {
        if (!libraryLoaded) return null
        return nativeRegisterZeroTrustWarpV2(locale, team, callbackUri, useP384)
    }

    fun unbindConsumerWarp(warpSecret: ByteArray): Boolean {
        if (!libraryLoaded) return false
        return nativeUnbindConsumerWarp(warpSecret) == OK
    }

    /**
     * Validates the bytes of a user-selected upstream `config.json` and returns
     * the identity envelope Kotlin commits. Throws an [java.io.IOException]
     * whose message is a stable error code (never any part of the file).
     */
    fun importUpstreamConfig(
        configuration: ByteArray,
        requestedTeam: String,
        boundProvider: String,
        boundOrganization: String,
    ): ByteArray? {
        if (!libraryLoaded) return null
        return nativeImportUpstreamConfig(configuration, requestedTeam, boundProvider, boundOrganization)
    }

    fun applyProfileCommand(
        configPath: String,
        requestJson: String,
    ): String? {
        if (!libraryLoaded) return null
        return nativeApplyProfileCommand(configPath, requestJson)
    }

    fun reconfigure(
        profileJson: String,
        proxyPassword: ByteArray,
    ): Int {
        if (!libraryLoaded) return ERROR_NOT_LINKED
        return nativeReconfigure(profileJson, proxyPassword)
    }

    fun attachTun(
        tunFileDescriptor: Int,
        profileJson: String,
        proxyPassword: ByteArray,
    ): Int {
        if (!libraryLoaded) return ERROR_NOT_LINKED
        return nativeAttachTun(tunFileDescriptor, profileJson, proxyPassword)
    }

    private external fun nativeIsReady(): Boolean

    private external fun nativeCapabilities(): String?

    private external fun nativeStart(
        tunFileDescriptor: Int,
        profileJson: String,
        warpSecret: ByteArray,
        proxyPassword: ByteArray,
        geoCacheDirectory: String,
        vpnService: WDVpnService,
    ): Int

    private external fun nativeStopConfirmed(): Boolean

    private external fun nativeCancel()

    private external fun nativeResetExitSelection()

    private external fun nativeNotifyNetworkChanged(generation: Long)

    fun wakeRecovery() {
        if (libraryLoaded) nativeWakeRecovery()
    }

    private external fun nativeWakeRecovery()

    private external fun nativeStartProxy(
        profileJson: String,
        warpSecret: ByteArray,
        proxyPassword: ByteArray,
        geoCacheDirectory: String,
        vpnService: WDVpnService,
    ): Int

    private external fun nativeValidateWarpSecret(secret: ByteArray): Int

    private external fun nativeInspectWarpSecret(secret: ByteArray): String?

    private external fun nativeSnapshot(): String?

    private external fun nativeRegisterConsumerWarpV2(
        locale: String,
        useP384: Boolean,
    ): ByteArray?

    private external fun nativeRegisterConsumerWarpWithLicenseV2(
        locale: String,
        licenseKey: String,
        useP384: Boolean,
    ): ByteArray?

    private external fun nativeRegisterZeroTrustWarpV2(
        locale: String,
        team: String,
        callbackUri: String,
        useP384: Boolean,
    ): ByteArray?

    private external fun nativeUnbindConsumerWarp(warpSecret: ByteArray): Int

    private external fun nativeImportUpstreamConfig(
        configuration: ByteArray,
        requestedTeam: String,
        boundProvider: String,
        boundOrganization: String,
    ): ByteArray?

    private external fun nativeApplyProfileCommand(
        configPath: String,
        requestJson: String,
    ): String?

    private external fun nativeReconfigure(
        profileJson: String,
        proxyPassword: ByteArray,
    ): Int

    private external fun nativeAttachTun(
        tunFileDescriptor: Int,
        profileJson: String,
        proxyPassword: ByteArray,
    ): Int

    const val OK = 0
    const val RECONFIGURE_NEED_COLD = 1
    const val RECONFIGURE_NEED_ATTACH = 2
    const val ERROR_NOT_LINKED = -2
    const val ERROR_INVALID_WARP_SECRET = -3
    const val ERROR_ALREADY_RUNNING = -4
    const val ERROR_INVALID_PROFILE = -5
    const val ERROR_PLATFORM_FAILURE = -6
    const val ERROR_TRANSPORT_FAILURE = -7
    const val ERROR_TUN_FAILURE = -8
    const val RECONFIGURE_REJECTED = -11
}
