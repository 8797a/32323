package io.github.georgexie2333.wd

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.net.VpnService
import android.os.Binder
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.View
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import io.github.georgexie2333.wd.bridge.MethodCall
import io.github.georgexie2333.wd.bridge.MethodChannel
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

@InvokeArg
class CallArgs {
    lateinit var method: String
    var args: String? = null
}

/** Rust 外壳与 VPN 服务之间的入口：一个 `call` 命令转给 [AndroidEngineMethodHandler]。 */
@TauriPlugin
class EnginePlugin(
    private val activity: Activity,
) : Plugin(activity) {
    private val identityExecutor = Executors.newSingleThreadExecutor()
    private val initialIdentityStateExecutor = Executors.newSingleThreadExecutor()
    private var controlClient: VpnControlClient? = null
    private var methodHandler: AndroidEngineMethodHandler? = null

    /** 正在等系统授权框的调用。 */
    private var currentInvoke: Invoke? = null

    private val permissionCoordinator: OnboardingPermissionCoordinator =
        OnboardingPermissionCoordinator(
            object : OnboardingPermissionCoordinator.Host {
                override fun vpnGranted(): Boolean = VpnService.prepare(activity) == null

                override fun notificationState(): String =
                    when {
                        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU -> "notRequired"
                        notificationGranted() -> "granted"
                        else -> "notGranted"
                    }

                override fun launchVpn() {
                    val intent = VpnService.prepare(activity)
                    if (intent == null) {
                        permissionCoordinator.finishVpn(true)
                    } else {
                        startActivityForResult(checkNotNull(currentInvoke), intent, "vpnResult")
                    }
                }

                override fun launchNotification() {
                    requestNotificationPermission()
                    permissionCoordinator.finishNotification()
                }
            },
        )

    private val activityCommands =
        object : AndroidEngineMethodHandler.ActivityCommands {
            override fun cancelPendingVpnConnection(
                code: String,
                message: String,
            ) {
                permissionCoordinator.cancelConnection(code, message)
            }

            override fun connectAfterValidation(
                profileJson: String,
                mode: String,
                result: MethodChannel.Result,
            ) {
                permissionCoordinator.connect(result, mode == "vpn") {
                    startNetworkService(profileJson, mode, result)
                }
            }

            override fun retryAfterValidation(
                mode: String,
                result: MethodChannel.Result,
                onGranted: () -> Unit,
            ) {
                permissionCoordinator.connect(result, mode == "vpn", onGranted)
            }

            override fun selectWarpSecretDestination(
                profileId: String,
                result: MethodChannel.Result,
            ) = result.notImplemented()

            override fun copySensitiveText(
                label: String,
                value: String,
            ) = Unit
        }

    private fun startNetworkService(
        profileJson: String,
        mode: String,
        result: MethodChannel.Result,
    ) {
        var handoff: LargeIpcPayload.Handoff? = null
        try {
            val extras = Bundle()
            handoff =
                LargeIpcPayload.putString(
                    LargeIpcPayload.directory(activity),
                    extras,
                    WDVpnService.EXTRA_PROFILE_JSON,
                    profileJson,
                )
            val intent =
                Intent(activity, WDVpnService::class.java)
                    .setAction(WDVpnService.ACTION_CONNECT)
                    .putExtras(extras.apply { putBinder(WDVpnService.EXTRA_UI_TOKEN, uiProcessToken) })
            ContextCompat.startForegroundService(activity, intent)
        } catch (error: Exception) {
            handoff?.let { LargeIpcPayload.discard(listOf(it)) }
            result.error(
                "ENGINE_START_FAILED",
                "Android could not start the network service.",
                error.javaClass.simpleName,
            )
            return
        }
        result.success(mapOf("phase" to "preparing", "mode" to mode))
    }

    override fun load(webView: WebView) {
        activity.runOnUiThread {
            // 调试包默认允许电脑连上来调试网页，这里关掉
            WebView.setWebContentsDebuggingEnabled(false)
            keepClearOfSystemBars()
            ensureComponents()
            requestNotificationPermission()
            NoticeReminder.reset(activity.applicationContext)
        }
    }

    /** 页面不画到状态栏、导航栏和输入法下面。 */
    private fun keepClearOfSystemBars() {
        val content = activity.findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val bars =
                insets.getInsets(
                    WindowInsetsCompat.Type.systemBars() or
                        WindowInsetsCompat.Type.displayCutout() or
                        WindowInsetsCompat.Type.ime(),
                )
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        ViewCompat.requestApplyInsets(content)
    }

    override fun onResume(activity: AppCompatActivity) {
        controlClient?.setUiVisible(true)
        NoticeReminder.foreground(activity.applicationContext)
    }

    override fun onStop(activity: AppCompatActivity) {
        controlClient?.setUiVisible(false)
        NoticeReminder.background(activity.applicationContext)
    }

    override fun onDestroy(activity: AppCompatActivity) {
        permissionCoordinator.destroy()
        controlClient?.destroy()
        controlClient = null
        methodHandler = null
        identityExecutor.shutdown()
        initialIdentityStateExecutor.shutdown()
    }

    @Command
    fun call(invoke: Invoke) {
        val args = invoke.parseArgs(CallArgs::class.java)
        activity.runOnUiThread {
            val reply = Reply(invoke)
            try {
                ensureComponents()
                val arguments = args.args?.let { plain(JSONObject(it)) }
                if (args.method == "openUrl") {
                    openUrl((arguments as? Map<*, *>)?.get("url") as? String, reply)
                } else if (args.method == "noticePlan") {
                    NoticeReminder.save(activity.applicationContext, checkNotNull(args.args))
                    reply.success(null)
                } else {
                    // 只有连接类调用会弹系统授权框；别的调用不能顶掉正在等授权的那个。
                    if (args.method == "connect" || args.method == "retry") currentInvoke = invoke
                    checkNotNull(methodHandler).handle(MethodCall(args.method, arguments), reply)
                }
            } catch (_: Exception) {
                reply.error("ENGINE_UNAVAILABLE", "The Android engine could not handle the request.", null)
            }
        }
    }

    @ActivityCallback
    private fun vpnResult(
        invoke: Invoke,
        result: ActivityResult,
    ) {
        permissionCoordinator.finishVpn(result.resultCode == Activity.RESULT_OK)
    }

    private fun openUrl(
        url: String?,
        result: MethodChannel.Result,
    ) {
        val uri = url?.let(Uri::parse)
        if (uri == null || (uri.scheme != "https" && uri.scheme != "http")) {
            result.error("URL_INVALID", "Only web links can be opened.", null)
            return
        }
        activity.startActivity(Intent(Intent.ACTION_VIEW, uri))
        result.success(null)
    }

    private fun profileConfigPath(): String =
        File(activity.noBackupFilesDir, "wd_config/profiles-v2.json").absolutePath

    private fun notificationGranted(): Boolean =
        ContextCompat.checkSelfPermission(activity, Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED

    private fun requestNotificationPermission() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && !notificationGranted()) {
            ActivityCompat.requestPermissions(activity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 4711)
        }
    }

    private fun ensureComponents() {
        if (methodHandler != null) return
        val client = VpnControlClient.create(activity.applicationContext)
        val handler =
            AndroidEngineMethodHandler(
                profileConfigPath = profileConfigPath(),
                identityStore =
                    AndroidEngineMethodHandler.SecureIdentityStoreAdapter(
                        SecureIdentityStore(activity.applicationContext),
                    ),
                identityExecutor = identityExecutor,
                initialIdentityStateExecutor = initialIdentityStateExecutor,
                mainScheduler = VpnControlClient.HandlerMainScheduler(Handler(Looper.getMainLooper())),
                controlClient = client,
                activityCommands = activityCommands,
                recoveryPolicy = { AndroidPolicyStore.recovery(activity) },
            )
        controlClient = client
        methodHandler = handler
        client.setUiVisible(true)
    }

    /** 回执只能用一次；返回值统一包在 `value` 字段里。 */
    private class Reply(
        private val invoke: Invoke,
    ) : MethodChannel.Result {
        private val done = AtomicBoolean(false)

        override fun success(result: Any?) {
            if (!done.compareAndSet(false, true)) return
            val response = JSObject()
            response.put("value", json(result))
            invoke.resolve(response)
        }

        override fun error(
            errorCode: String,
            errorMessage: String?,
            errorDetails: Any?,
        ) {
            if (done.compareAndSet(false, true)) invoke.reject(errorMessage ?: errorCode, errorCode)
        }

        override fun notImplemented() = error("ENGINE_UNSUPPORTED", "This operation is not available.", null)
    }

    private companion object {
        /** 与界面进程同生命周期。 */
        val uiProcessToken = Binder()

        fun json(value: Any?): Any =
            when (value) {
                null -> JSONObject.NULL
                is Map<*, *> -> JSONObject().also { o -> value.forEach { (k, v) -> o.put(k.toString(), json(v)) } }
                is Iterable<*> -> JSONArray().also { a -> value.forEach { a.put(json(it)) } }
                is Array<*> -> JSONArray().also { a -> value.forEach { a.put(json(it)) } }
                else -> value
            }

        fun plain(value: Any?): Any? =
            when (value) {
                null, JSONObject.NULL -> null
                is JSONObject -> value.keys().asSequence().associateWith { plain(value.get(it)) }
                is JSONArray -> (0 until value.length()).map { plain(value.get(it)) }
                else -> value
            }
    }
}
