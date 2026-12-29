package io.github.georgexie2333.wd

import android.app.ActivityManager
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.Message
import android.os.Messenger
import io.github.georgexie2333.wd.bridge.MethodChannel
import org.json.JSONObject
import java.io.File
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException

/**
 * Binder control plane for [WDVpnService]: connection lifecycle, request IDs,
 * timeouts, pending Flutter results, and snapshot/event delivery.
 */
internal class VpnControlClient(
    private val scheduler: MainScheduler,
    private val serviceBinder: (ServiceConnection, Boolean) -> Boolean,
    private val serviceUnbinder: (ServiceConnection) -> Unit,
    private val endpointFromBinder: (
        IBinder,
        replyHandler: (what: Int, arg1: Int, data: Bundle) -> Boolean,
    ) -> ControlEndpoint?,
    private val snapshotTimeoutMillis: Long = SNAPSHOT_TIMEOUT_MILLIS,
    private val reconfigureTimeoutMillis: Long = RECONFIGURE_TIMEOUT_MILLIS,
    private val nowNanos: () -> Long = System::nanoTime,
    private val controlServiceProcessAbsent: () -> Boolean = { false },
) {
    companion object {
        const val SNAPSHOT_TIMEOUT_MILLIS = 2_000L
        const val EVENT_REFRESH_INTERVAL_MILLIS = 5_000L

        // Covers the maximum automatic underlay plus chain startup and native
        // reporting margin. Quick acceptance and snapshot deadlines stay short.
        const val RECONFIGURE_TIMEOUT_MILLIS = 715_000L

        fun create(
            context: Context,
            looper: Looper = Looper.getMainLooper(),
        ): VpnControlClient {
            val handler = Handler(looper)
            var replies: Messenger? = null
            var repliesFor: ((Int, Int, Bundle) -> Boolean)? = null
            return VpnControlClient(
                scheduler = HandlerMainScheduler(handler),
                serviceBinder = { connection, creating ->
                    context.bindService(
                        Intent(context, WDVpnService::class.java)
                            .setAction(WDVpnService.ACTION_CONTROL),
                        connection,
                        if (creating) Context.BIND_AUTO_CREATE else 0,
                    )
                },
                serviceUnbinder = { connection ->
                    context.unbindService(connection)
                },
                endpointFromBinder = { binder, replyHandler ->
                    // A retry may bind the same live service. Reuse the callback
                    // Binder so its subscriber list cannot accumulate old listeners.
                    val handoffDirectory = LargeIpcPayload.directory(context)
                    val replyMessenger =
                        replies.takeIf { repliesFor === replyHandler } ?: Messenger(
                            Handler(looper) { message ->
                                // Large settings results arrive as file handoffs.
                                LargeIpcPayload.inline(handoffDirectory, message.peekData())
                                replyHandler(message.what, message.arg1, message.data)
                            },
                        ).also {
                            replies = it
                            repliesFor = replyHandler
                        }
                    MessengerControlEndpoint(Messenger(binder), replyMessenger, handoffDirectory)
                },
                controlServiceProcessAbsent = {
                    val activityManager = context.getSystemService(ActivityManager::class.java)
                    ControlServiceProcess.knownAbsent(
                        context.packageName,
                        activityManager?.runningAppProcesses?.map { it.processName },
                    ) ||
                        ControlServiceProcess.serviceStopped(
                            context.packageName,
                            activityManager?.let(::runningOwnServices),
                        )
                },
            )
        }
    }

    interface ControlEndpoint {
        fun send(
            what: Int,
            requestId: Int = 0,
            extras: Map<String, Any?>? = null,
        ): Boolean
    }

    interface MainScheduler {
        fun post(action: () -> Unit)

        fun postDelayed(
            delayMillis: Long,
            token: Any,
            action: () -> Unit,
        )

        fun cancel(token: Any)
    }

    fun interface EventListener {
        fun onEvent(snapshot: Map<String, Any?>)
    }

    var eventListener: EventListener? = null

    private val pendingSnapshots = mutableMapOf<Int, MethodChannel.Result>()

    private data class SettingsRequest(
        val json: String?,
        val result: MethodChannel.Result,
        var sent: Boolean = false,
        var jobDomain: String? = null,
        var jobVersion: Long = 0,
        val passive: Boolean = false,
    )

    private val pendingSettings = mutableMapOf<Int, SettingsRequest>()
    private val pendingVpnGate = mutableMapOf<Int, SettingsRequest>()

    fun requestVpnGate(
        json: String,
        result: MethodChannel.Result,
    ) {
        if (runCatching { JSONObject(json) }.isFailure) {
            result.error("VPN_GATE_UNAVAILABLE", "The catalogue request is invalid.", null)
            return
        }
        requestVpnGateOwned(json, creatingResult(result))
    }

    fun requestRetry(
        result: MethodChannel.Result,
        continuous: Boolean = false,
    ) = requestRetryOwned(creatingResult(result), continuous)

    fun requestReconfigure(
        profileJson: String,
        result: MethodChannel.Result,
        authOnly: Boolean = false,
        accountSelection: Boolean = false,
    ): Boolean = requestReconfigureOwned(profileJson, creatingResult(result), authOnly, accountSelection)

    fun requestDisconnect(result: MethodChannel.Result) = requestDisconnectOwned(creatingResult(result))

    var vpnGateRefreshPending = false
        private set
    var warpGenerationPending = false
        private set

    private fun requestVpnGateOwned(
        json: String,
        result: MethodChannel.Result,
    ) {
        if (destroyed) {
            result.error("VPN_GATE_UNAVAILABLE", "The catalogue service is unavailable.", null)
            return
        }
        val id = allocateRequestId()
        val request = org.json.JSONObject(json)
        if (request.optString("command") == "warp_wireguard" &&
            request.optJSONObject("warp_wireguard")?.optString("action") == "generate"
        ) {
            warpGenerationPending = true
        }
        if ((request.optString("command") == "refresh" && !request.optBoolean("cancel")) ||
            (
                request.optString("command") == "node" &&
                    request.optString("action") in setOf("prepare", "favorite", "update_favorite")
            )
        ) {
            vpnGateRefreshPending =
                true
        }
        pendingVpnGate[id] = SettingsRequest(json, result)
        postDelayed(50_000L, "vpn-gate-$id") {
            pendingVpnGate.remove(id)?.let {
                if (it.sent && currentJobReply(it.result, it.jobDomain, it.jobVersion)) rememberVpnGateJob(it.json)
                it.result.error("VPN_GATE_UNAVAILABLE", "The catalogue service did not respond.", null)
            }
        }
        bind()
        flushVpnGate()
    }

    private fun flushVpnGate() {
        val service = endpoint ?: return
        pendingVpnGate.toMap().forEach { (id, request) ->
            if (!request.sent) {
                request.sent = true
                markSent(request.result)
                request.jobDomain = vpnGateJobDomain(request.json)
                request.jobVersion = observeJobDispatch(request.jobDomain, startsVpnGateJob(request.json))
                if (!service.send(WDVpnService.MSG_VPN_GATE, id, mapOf("vpn_gate_request" to request.json))) {
                    scheduler.cancel("vpn-gate-$id")
                    pendingVpnGate
                        .remove(
                            id,
                        )?.result
                        ?.error("VPN_GATE_UNAVAILABLE", "The catalogue service is unavailable.", null)
                } else if (pendingVpnGate.containsKey(id) &&
                    currentJobReply(request.result, request.jobDomain, request.jobVersion)
                ) {
                    rememberVpnGateJob(request.json)
                }
            }
        }
    }

    internal fun deliverVpnGateReply(
        id: Int,
        json: String?,
        error: String?,
    ) {
        scheduler.cancel("vpn-gate-$id")
        val request = pendingVpnGate.remove(id) ?: return
        if (request.json?.let { org.json.JSONObject(it).optString("command") } == "chain_profile") {
            val value = json?.let { runCatching { ChainProfileFields.response(it) }.getOrNull() }
            if (value == null) {
                request.result.error("CHAIN_PROFILE_UNAVAILABLE", "Chain profile request failed.", null)
            } else {
                request.result.success(value)
            }
            return
        }
        if (request.json?.let { org.json.JSONObject(it).optString("command") } == "warp_wireguard") {
            val value = json?.let { runCatching { WarpWireguardFields.response(it) }.getOrNull() }
            if (value == null) {
                request.result.error(
                    WarpWireguardFields.failureCode(error),
                    "WARP configuration generation request failed.",
                    null,
                )
            } else {
                if (currentJobReply(request.result, request.jobDomain, request.jobVersion)) {
                    if (value["error"] == null) {
                        warpGenerationPending = (value["job"] as? Map<*, *>)?.get("state") == "running"
                    }
                    updateServiceJob(
                        "warp",
                        value["job"] as? Map<*, *>,
                        value["error"],
                        JSONObject(
                            request.json.orEmpty(),
                        ).optJSONObject("warp_wireguard")?.optString("action") == "get",
                        JSONObject(
                            request.json.orEmpty(),
                        ).optJSONObject("warp_wireguard")?.optString("job_id")?.takeIf { it.isNotEmpty() },
                    )
                }
                request.result.success(value)
            }
            return
        }
        val parsed = json?.let { runCatching { VpnGateFields.directory(it) }.getOrNull() }
        if (parsed == null) {
            request.result.error(error ?: "VPN_GATE_UNAVAILABLE", "The catalogue request failed.", null)
        } else {
            val nodeRunning = (parsed["node_progress"] as? Map<*, *>)?.get("stage") == "preparing"
            if (currentJobReply(request.result, request.jobDomain, request.jobVersion)) {
                if ((!nodeRunning && parsed["refresh_stage"] in setOf("complete", "failed", "cancelled")) ||
                    org.json.JSONObject(request.json.orEmpty()).optBoolean("cancel")
                ) {
                    vpnGateRefreshPending = false
                    if (org.json.JSONObject(request.json.orEmpty()).optBoolean("cancel")) warpGenerationPending = false
                }
                val stage = parsed["refresh_stage"] as? String
                if (nodeRunning || (stage != null && stage !in setOf("idle", "complete", "failed", "cancelled"))) {
                    jobs["catalogue"] = ServiceJob("catalogue", null, serviceEpoch)
                } else if (stage in setOf("idle", "complete", "failed", "cancelled")) {
                    jobs.remove("catalogue")
                }
                scheduleJobRefresh()
            }
            request.result.success(parsed)
        }
    }

    fun requestNetworkSettings(
        json: String?,
        result: MethodChannel.Result,
    ) {
        if (destroyed) {
            result.error("ENGINE_IPC_CLOSED", "The settings service is unavailable.", null)
            return
        }
        val id = allocateRequestId()
        val creating =
            json != null
        pendingSettings[id] =
            SettingsRequest(
                json,
                if (creating) creatingResult(result) else result,
                passive = !creating,
            )
        postDelayed(10_000L, "settings-$id") {
            pendingSettings.remove(id)?.let { request ->
                // A non-creating bind can be accepted without ever delivering
                // an endpoint. Only an unsent passive read may use the saved
                // configuration fallback; sent reads and writes stay uncertain.
                val inactive = !creating && !request.sent
                if (inactive && uiVisible && endpoint == null && !bindings.createsService) {
                    controlServiceInactive = true
                }
                request.result.error(
                    if (inactive) "CONTROL_SERVICE_INACTIVE" else "NETWORK_SETTINGS_UNCONFIRMED",
                    if (inactive) {
                        "No live VPN control service is available."
                    } else {
                        "The settings result is not confirmed."
                    },
                    null,
                )
            }
            completeInactivePassiveReads()
        }
        bind()
        flushSettings()
        if (!creating && endpoint == null && (!bindings.isBound || controlServiceKnownInactive())) {
            scheduler.cancel("settings-$id")
            pendingSettings
                .remove(
                    id,
                )?.result
                ?.error("CONTROL_SERVICE_INACTIVE", "No live VPN control service is available.", null)
        }
        reconcileBindings()
    }

    /**
     * An absent control-service process, or a full passive bind deadline
     * without an endpoint while the UI observes, shows that no control service
     * is running. Until an endpoint arrives, a creating bind starts, or UI
     * visibility changes, passive reads use the saved configuration
     * immediately instead of waiting for a binding that cannot connect.
     */
    private fun controlServiceKnownInactive(): Boolean =
        endpoint == null &&
            !bindings.createsService &&
            (controlServiceInactive || runCatching(controlServiceProcessAbsent).getOrDefault(false))

    private fun completeInactivePassiveReads() {
        if (!controlServiceKnownInactive()) return
        pendingSettings.filterValues { it.passive && !it.sent }.keys.forEach { id ->
            scheduler.cancel("settings-$id")
            pendingSettings
                .remove(
                    id,
                )?.result
                ?.error("CONTROL_SERVICE_INACTIVE", "No live VPN control service is available.", null)
        }
    }

    private fun flushSettings() {
        val service = endpoint ?: return
        pendingSettings.toMap().forEach { (id, request) ->
            if (!request.sent) {
                request.sent = true
                markSent(request.result)
                val what =
                    if (request.json == null) {
                        WDVpnService.MSG_GET_SETTINGS
                    } else {
                        WDVpnService.MSG_SAVE_SETTINGS
                    }
                if (!service.send(what, id, mapOf("settings_request" to request.json))) {
                    scheduler.cancel("settings-$id")
                    pendingSettings.remove(id)?.result?.error(
                        "NETWORK_SETTINGS_UNCONFIRMED",
                        "The settings result is not confirmed.",
                        null,
                    )
                }
            }
        }
    }

    /**
     * A stopping service answers instead of accepting work. Nothing ran, so
     * a write is resent through a fresh binding; a passive read completes as
     * inactive and uses the saved configuration. Returns whether the reply
     * was consumed here.
     */
    private fun retryAfterInactiveService(
        id: Int,
        request: SettingsRequest,
        pending: MutableMap<Int, SettingsRequest>,
    ): Boolean {
        endpoint = null
        eventSubscriptionReachable = false
        if (request.passive) {
            if (!bindings.createsService) controlServiceInactive = true
            return false
        }
        request.sent = false
        pending[id] = request
        bind()
        reconcileBindings()
        return true
    }

    internal fun deliverSettingsReply(
        id: Int,
        json: String?,
        error: String? = null,
    ) {
        if (error == WDVpnService.CONTROL_SERVICE_INACTIVE) {
            val request = pendingSettings.remove(id) ?: return
            if (retryAfterInactiveService(id, request, pendingSettings)) return
            pendingSettings[id] = request
        }
        scheduler.cancel("settings-$id")
        pendingSettings.remove(id)?.let { request ->
            val result = request.result
            val parsed =
                json?.let {
                    runCatching {
                        NetworkSettingsFields.decode(it)
                    }.getOrNull()
                }
            if (parsed == null) {
                val routing = RoutingSettingsError.fromWire(error)
                result.error(
                    routing?.substringBefore(':') ?: error ?: "NETWORK_SETTINGS_UNCONFIRMED",
                    routing ?: "Network settings could not be confirmed.",
                    null,
                )
            } else {
                result.success(parsed)
            }
        }
    }

    private var nextSnapshotId = 1
    private var liveEndpoint: ControlEndpoint? = null
    private var testEndpoint: ControlEndpoint? = null
    private var endpoint: ControlEndpoint?
        get() = liveEndpoint ?: testEndpoint
        set(value) {
            liveEndpoint = value
            if (value == null) testEndpoint = null
        }

    private var serviceEpoch = 0L
    private var serviceBinderIdentity: IBinder? = null
    private var replyReceiverEpoch = -1L
    private var replyReceiver: ((Int, Int, Bundle) -> Boolean)? = null
    private val serviceResults = mutableSetOf<ServiceResult>()
    private var reconcilingBindings = false
    private var reconcileAgain = false
    private val controlOwners = mutableMapOf<String, ControlOwner>()
    private val jobs = mutableMapOf<String, ServiceJob>()
    private val jobVersions = mutableMapOf<String, Long>()
    private val jobRefreshToken = Any()
    private var jobRefreshInFlight = false
    private var eventsWanted = false
    private var uiVisible = false
    private var eventSubscriptionReachable = false
    private val eventRefreshToken = Any()
    private var eventRefreshGeneration = 0L
    private var pendingDisconnectResult: MethodChannel.Result? = null
    private var pendingRetryResult: MethodChannel.Result? = null
    private var pendingRetryContinuous = false
    private var pendingReconfigure: PendingReconfigure? = null
    private var controlServiceInactive = false

    private var destroyed = false

    var lastSnapshot: Map<String, Any?> = disconnectedSnapshot()
        private set

    val isBound: Boolean
        get() = bindings.isBound

    val isClosed: Boolean
        get() = destroyed

    val hasEndpoint: Boolean
        get() = endpoint != null

    private val eventDeliveryWanted: Boolean
        get() = !destroyed && eventsWanted && uiVisible

    private val bindings: VpnControlBindings =
        VpnControlBindings(
            serviceBinder,
            serviceUnbinder,
            connected = { binder ->
                if (!destroyed) {
                    if (serviceBinderIdentity != null && serviceBinderIdentity !== binder) retireServiceEndpoint()
                    serviceBinderIdentity = binder
                    liveEndpoint = endpointFromBinder(binder, receiverForCurrentService())
                    flushConnectedRequests()
                }
            },
            unavailable = { unexpected, mayRebind ->
                if (!bindings.hasEndpoint) {
                    liveEndpoint = null
                    eventSubscriptionReachable = false
                }
                if (unexpected) {
                    retireServiceEndpoint()
                }
                if (unexpected || mayRebind) reconcileBindings()
            },
        )

    private fun retireServiceEndpoint() {
        serviceEpoch++
        serviceBinderIdentity = null
        jobs.clear()
        scheduler.cancel(jobRefreshToken)
        jobRefreshInFlight = false
    }

    private fun receiverForCurrentService(): (Int, Int, Bundle) -> Boolean {
        if (replyReceiverEpoch != serviceEpoch || replyReceiver == null) {
            val epoch = serviceEpoch
            replyReceiverEpoch = epoch
            replyReceiver = { what, id, data ->
                // Reject the old actor before decoding any payload or updating caches.
                if (destroyed || epoch != serviceEpoch) true else onReply(what, id, data)
            }
        }
        return requireNotNull(replyReceiver)
    }

    private inner class ServiceResult(
        val original: MethodChannel.Result,
    ) : MethodChannel.Result {
        val client: VpnControlClient = this@VpnControlClient
        var sentEpoch: Long? = null
        private var released = false
        private var completed = false

        val retainsCurrentService: Boolean
            get() = !released && (sentEpoch == null || sentEpoch == serviceEpoch)

        fun releaseService() {
            if (released) return
            released = true
            serviceResults.remove(this)
            reconcileBindings()
        }

        private fun complete(action: () -> Unit) {
            if (completed) return
            completed = true
            try {
                action()
            } finally {
                releaseService()
            }
        }

        override fun success(result: Any?) = complete { original.success(result) }

        override fun error(
            code: String,
            message: String?,
            details: Any?,
        ) = complete { original.error(code, message, details) }

        override fun notImplemented() = complete { original.notImplemented() }
    }

    private data class ControlOwner(
        var reply: MethodChannel.Result?,
        var epoch: Long? = null,
    )

    private data class ServiceJob(
        val domain: String,
        val id: String?,
        val epoch: Long,
    )

    private fun creatingResult(result: MethodChannel.Result): MethodChannel.Result {
        if (result is ServiceResult && result.client === this) return result
        if (destroyed) return result
        return ServiceResult(result).also {
            serviceResults += it
            reconcileBindings()
        }
    }

    private fun markSent(result: MethodChannel.Result) {
        (result as? ServiceResult)?.sentEpoch = serviceEpoch
    }

    private fun currentReply(result: MethodChannel.Result): Boolean =
        (result as? ServiceResult)?.sentEpoch?.let { it == serviceEpoch } ?: true

    private fun observeJobDispatch(
        domain: String?,
        startsWork: Boolean,
    ): Long {
        if (domain == null) return 0
        if (startsWork) jobVersions[domain] = (jobVersions[domain] ?: 0) + 1
        return jobVersions[domain] ?: 0
    }

    private fun currentJobReply(
        result: MethodChannel.Result,
        domain: String?,
        version: Long,
    ): Boolean = currentReply(result) && (domain == null || version == (jobVersions[domain] ?: 0))

    private fun pendingLiveReads(): Boolean =
        pendingSnapshots.values.any { it !is ServiceResult } ||
            pendingSettings.values.any { it.result !is ServiceResult }

    private fun reconcileBindings() {
        if (reconcilingBindings) {
            reconcileAgain = true
            return
        }
        reconcilingBindings = true
        try {
            do {
                reconcileAgain = false
                if (destroyed) {
                    bindings.close()
                } else {
                    val work =
                        serviceResults.any { it.retainsCurrentService } ||
                            controlOwners.values.any { it.epoch == null || it.epoch == serviceEpoch } ||
                            jobs.values.any { it.epoch == serviceEpoch }
                    val retainRead = bindings.createsService && pendingLiveReads() && endpoint != null
                    if (work || retainRead) bindings.retainService()
                    if (uiVisible || pendingLiveReads()) bindings.observe() else bindings.releaseObservation()
                    if (!work && !retainRead) bindings.releaseService()
                }
            } while (reconcileAgain)
        } finally {
            reconcilingBindings = false
        }
    }

    private fun flushConnectedRequests() {
        controlServiceInactive = false
        if (eventDeliveryWanted) registerForEvents()
        completeControlOwners()
        pendingDisconnectResult?.let { result ->
            pendingDisconnectResult = null
            scheduler.cancel(disconnectPendingToken(result))
            requestDisconnect(result)
        }
        flushPendingRetry()
        flushPendingReconfigure()
        flushSettings()
        flushVpnGate()
        scheduleJobRefresh()
    }

    fun bind() {
        if (!destroyed && (!bindings.createsService || uiVisible || pendingLiveReads())) bindings.observe()
    }

    fun unbind() {
        bindings.releaseObservation()
        if (!bindings.createsService) liveEndpoint = null
        eventSubscriptionReachable = false
    }

    private fun postDelayed(
        delayMillis: Long,
        token: Any,
        action: () -> Unit,
    ) {
        scheduler.postDelayed(delayMillis, token) {
            try {
                action()
            } finally {
                reconcileBindings()
            }
        }
    }

    private fun completeControlOwners() {
        if (endpoint == null) return
        controlOwners.toMap().forEach { (token, owner) ->
            owner.reply?.let { reply ->
                owner.reply = null
                owner.epoch = serviceEpoch
                scheduler.cancel("control-owner-$token")
                reply.success(mapOf("owner_token" to token))
            }
        }
    }

    private fun retireControlOwners() {
        serviceEpoch++
        val retired = controlOwners.toMap()
        controlOwners.clear()
        retired.forEach { (token, owner) ->
            scheduler.cancel("control-owner-$token")
            owner.reply?.error("ENGINE_REQUEST_CANCELLED", "The control owner was retired.", null)
        }
        jobs.clear()
        vpnGateRefreshPending = false
        warpGenerationPending = false
        jobRefreshInFlight = false
        scheduler.cancel(jobRefreshToken)
        reconcileBindings()
    }

    private fun vpnGateJobDomain(command: String?): String? =
        when (JSONObject(command.orEmpty()).optString("command")) {
            "warp_wireguard" -> "warp"
            "chain_profile" -> null
            else -> "catalogue"
        }

    private fun startsVpnGateJob(command: String?): Boolean {
        val request = JSONObject(command.orEmpty())
        return when (request.optString("command")) {
            "warp_wireguard" -> request.optJSONObject("warp_wireguard")?.optString("action") == "generate"
            "refresh" -> !request.optBoolean("cancel")
            "node" -> request.optString("action") in setOf("prepare", "favorite", "update_favorite")
            else -> false
        }
    }

    private fun rememberVpnGateJob(command: String?) {
        if (!startsVpnGateJob(command)) return
        val domain = vpnGateJobDomain(command) ?: return
        jobs.putIfAbsent(domain, ServiceJob(domain, null, serviceEpoch))
        scheduleJobRefresh()
    }

    private fun updateServiceJob(
        domain: String,
        job: Map<*, *>?,
        error: Any?,
        query: Boolean,
        requestedJobId: String?,
    ) {
        if (query && requestedJobId != null && jobs[domain]?.id != requestedJobId) return
        val currentQuery = query && requestedJobId == null
        val id = job?.get("id") as? String
        val state = job?.get("state")
        if (id == null) {
            if (currentQuery && error == null) jobs.remove(domain)
            scheduleJobRefresh()
            return
        }
        when (state) {
            "running", "waiting_totp", "waiting_verification", "waiting_node" -> {
                jobs[domain] =
                    ServiceJob(domain, id, serviceEpoch)
            }

            "completed", "cancelled", "failed" -> {
                if (currentQuery || jobs[domain]?.id == null ||
                    jobs[domain]?.id == id
                ) {
                    jobs.remove(domain)
                }
            }
        }
        scheduleJobRefresh()
    }

    private var jobPollCursor = 0

    private fun scheduleJobRefresh() {
        scheduler.cancel(jobRefreshToken)
        if (destroyed || jobRefreshInFlight || jobs.isEmpty()) return
        postDelayed(1_000L, jobRefreshToken) {
            if (destroyed || jobRefreshInFlight) return@postDelayed
            val active = jobs.values.filter { it.epoch == serviceEpoch }
            if (active.isEmpty() || endpoint == null) return@postDelayed
            val job = active[Math.floorMod(jobPollCursor++, active.size)]
            val epoch = serviceEpoch
            jobRefreshInFlight = true
            val reply =
                object : MethodChannel.Result {
                    private fun finished() {
                        if (epoch != serviceEpoch) return
                        jobRefreshInFlight = false
                        scheduleJobRefresh()
                    }

                    override fun success(result: Any?) = finished()

                    override fun error(
                        code: String,
                        message: String?,
                        details: Any?,
                    ) = finished()

                    override fun notImplemented() = finished()
                }
            when (job.domain) {
                "warp" -> {
                    requestVpnGate("""{"command":"warp_wireguard","warp_wireguard":{"action":"get"}}""", reply)
                }

                else -> {
                    requestVpnGate("""{"command":"list","limit":1,"status_only":true}""", reply)
                }
            }
        }
    }

    /** Keep the Dart subscription intent across Activity stops, without queuing background status IPC. */
    fun setUiVisible(visible: Boolean) {
        if (destroyed || uiVisible == visible) return
        uiVisible = visible
        // Inactivity is known only while a visible observation stays retained.
        // A service can start while the UI is stopped without notifying it.
        controlServiceInactive = false
        if (eventDeliveryWanted) {
            bind()
            // The service may have dropped this subscriber while the UI was frozen,
            // even though its Binder connection is still alive. Registration is
            // idempotent and immediately returns the authoritative snapshot.
            registerForEvents()
        } else if (!visible) {
            unregisterForEvents()
        }
        reconcileBindings()
    }

    fun requestSnapshot(result: MethodChannel.Result) {
        if (destroyed) {
            result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the VPN process replied.",
                null,
            )
            return
        }
        val service = endpoint
        if (service == null) {
            bind()
            result.success(disconnectedSnapshot())
            reconcileBindings()
            return
        }

        val requestId = allocateRequestId()
        pendingSnapshots[requestId] = result
        if (!service.send(WDVpnService.MSG_SNAPSHOT, requestId)) {
            pendingSnapshots.remove(requestId)
            endpoint = null
            result.error(
                "ENGINE_IPC_UNAVAILABLE",
                "The Android VPN process could not receive the status request.",
                null,
            )
            return
        }

        postDelayed(snapshotTimeoutMillis, snapshotTimeoutToken(requestId)) {
            pendingSnapshots.remove(requestId)?.error(
                "ENGINE_IPC_TIMEOUT",
                "The Android VPN process did not reply in time.",
                null,
            )
        }
    }

    private fun requestRetryOwned(
        result: MethodChannel.Result,
        continuous: Boolean = false,
    ) {
        if (destroyed) {
            result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the connection could be retried.",
                null,
            )
            return
        }
        val service = endpoint
        if (service == null) {
            pendingRetryResult?.let { previous ->
                scheduler.cancel(previous)
                previous.error("ENGINE_REQUEST_CANCELLED", "A newer retry superseded this request.", null)
            }
            pendingRetryResult = result
            pendingRetryContinuous = continuous
            bind()
            postDelayed(snapshotTimeoutMillis, result) {
                if (pendingRetryResult === result) {
                    pendingRetryResult = null
                    result.error("ENGINE_IPC_TIMEOUT", "The VPN process did not accept retry in time.", null)
                }
            }
            return
        }
        val requestId = allocateRequestId()
        pendingSnapshots[requestId] = result
        markSent(result)
        if (!service.send(WDVpnService.MSG_RETRY, requestId, mapOf("continuous" to continuous))) {
            pendingSnapshots.remove(requestId)
            endpoint = null
            result.error(
                "ENGINE_IPC_UNAVAILABLE",
                "The Android VPN process could not receive the retry request.",
                null,
            )
            return
        }
        postDelayed(snapshotTimeoutMillis, snapshotTimeoutToken(requestId)) {
            pendingSnapshots.remove(requestId)?.error(
                "ENGINE_IPC_TIMEOUT",
                "The Android VPN process did not retry in time.",
                null,
            )
        }
    }

    private fun flushPendingRetry() {
        val result = pendingRetryResult ?: return
        if (endpoint == null) return
        pendingRetryResult = null
        scheduler.cancel(result)
        requestRetry(result, pendingRetryContinuous)
    }

    private fun cancelPendingConnections(code: String = "ENGINE_REQUEST_CANCELLED") {
        pendingRetryResult?.let {
            pendingRetryResult = null
            scheduler.cancel(it)
            it.error(code, "The connection request was cancelled.", null)
        }
        pendingReconfigure?.let {
            pendingReconfigure = null
            scheduler.cancel(reconfigurePendingToken(it.result))
            it.result.error(code, "The reconfigure request was cancelled.", null)
        }
    }

    private fun requestReconfigureOwned(
        profileJson: String,
        result: MethodChannel.Result,
        authOnly: Boolean = false,
        accountSelection: Boolean = false,
    ): Boolean {
        if (destroyed) {
            result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the session could be reconfigured.",
                null,
            )
            return true
        }
        val service = endpoint
        if (service == null) {
            val previous = pendingReconfigure
            if (accountSelection && previous?.accountSelection == true) {
                pendingReconfigure = null
                scheduler.cancel(reconfigurePendingToken(previous.result))
                // Both selections are durable; only the newest needs delivery.
                previous.result.success(null)
            }
            if (pendingReconfigure != null) {
                result.error(
                    "RECONFIGURE_IN_PROGRESS",
                    "A reconfigure request is already in progress.",
                    null,
                )
                return true
            }
            pendingReconfigure = PendingReconfigure(profileJson, result, authOnly, accountSelection)
            bind()
            val token = reconfigurePendingToken(result)
            postDelayed(reconfigureTimeoutMillis, token) {
                if (pendingReconfigure?.result === result) {
                    pendingReconfigure = null
                    result.error(
                        "ENGINE_IPC_TIMEOUT",
                        "The Android VPN process did not accept the reconfigure request in time.",
                        null,
                    )
                }
            }
            return true
        }
        val requestId = allocateRequestId()
        pendingSnapshots[requestId] = result
        markSent(result)
        if (!service.send(
                WDVpnService.MSG_RECONFIGURE,
                requestId,
                mapOf(
                    WDVpnService.EXTRA_PROFILE_JSON to profileJson,
                    "auth_only" to authOnly,
                    "account_selection" to accountSelection,
                ),
            )
        ) {
            pendingSnapshots.remove(requestId)
            endpoint = null
            result.error(
                "ENGINE_IPC_UNAVAILABLE",
                "The Android VPN process could not receive the reconfigure request.",
                null,
            )
            return true
        }
        postDelayed(reconfigureTimeoutMillis, snapshotTimeoutToken(requestId)) {
            pendingSnapshots.remove(requestId)?.error(
                "ENGINE_IPC_TIMEOUT",
                "The Android VPN process did not reconfigure in time.",
                null,
            )
        }
        return true
    }

    private fun requestDisconnectOwned(result: MethodChannel.Result) {
        cancelPendingConnections()
        if (destroyed) {
            result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the connection could be stopped.",
                null,
            )
            return
        }
        val service = endpoint
        if (service == null) {
            if (pendingDisconnectResult != null) {
                result.error(
                    "DISCONNECT_IN_PROGRESS",
                    "A disconnect request is already in progress.",
                    null,
                )
                return
            }
            pendingDisconnectResult = result
            bind()
            val token = disconnectPendingToken(result)
            postDelayed(snapshotTimeoutMillis, token) {
                if (pendingDisconnectResult === result) {
                    pendingDisconnectResult = null
                    result.error(
                        "ENGINE_IPC_TIMEOUT",
                        "The Android VPN process did not accept the disconnect request in time.",
                        null,
                    )
                }
            }
            return
        }

        val requestId = allocateRequestId()
        pendingSnapshots[requestId] = result
        markSent(result)
        if (!service.send(WDVpnService.MSG_DISCONNECT, requestId)) {
            pendingSnapshots.remove(requestId)
            endpoint = null
            result.error(
                "ENGINE_IPC_UNAVAILABLE",
                "The Android VPN process could not receive the disconnect request.",
                null,
            )
            return
        }

        postDelayed(snapshotTimeoutMillis, snapshotTimeoutToken(requestId)) {
            pendingSnapshots.remove(requestId)?.error(
                "ENGINE_IPC_TIMEOUT",
                "The Android VPN process did not disconnect in time.",
                null,
            )
        }
    }

    fun destroy() {
        if (destroyed) return
        destroyed = true
        cancelPendingConnections("ENGINE_IPC_CLOSED")
        pendingVpnGate.forEach { (id, request) ->
            scheduler.cancel("vpn-gate-$id")
            request.result.error("VPN_GATE_UNAVAILABLE", "The catalogue service was closed.", null)
        }
        pendingVpnGate.clear()
        pendingSettings.forEach { (id, request) ->
            scheduler.cancel("settings-$id")
            request.result.error("NETWORK_SETTINGS_UNCONFIRMED", "The settings result is not confirmed.", null)
        }
        pendingSettings.clear()
        retireControlOwners()

        pendingSnapshots.keys.toList().forEach { requestId ->
            scheduler.cancel(snapshotTimeoutToken(requestId))
        }
        pendingSnapshots.values.forEach { result ->
            result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the VPN process replied.",
                null,
            )
        }
        pendingSnapshots.clear()

        pendingDisconnectResult?.let { result ->
            scheduler.cancel(disconnectPendingToken(result))
            result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the connection could be stopped.",
                null,
            )
        }
        pendingDisconnectResult = null

        pendingReconfigure?.let { pending ->
            scheduler.cancel(reconfigurePendingToken(pending.result))
            pending.result.error(
                "ENGINE_IPC_CLOSED",
                "The Android UI closed before the session could be reconfigured.",
                null,
            )
        }
        pendingReconfigure = null

        eventsWanted = false
        unregisterForEvents()
        bindings.close()
        endpoint = null
        eventListener = null
    }

    /** Test and reply-path entry: complete a pending snapshot/disconnect/pause request. */
    fun deliverSnapshotReply(
        requestId: Int,
        errorCode: String?,
        errorMessage: String?,
        snapshot: Map<String, Any?>?,
    ) {
        if (destroyed) return

        val result = pendingSnapshots.remove(requestId) ?: return
        scheduler.cancel(snapshotTimeoutToken(requestId))
        if (errorCode != null) {
            result.error(
                errorCode,
                errorMessage ?: "The Android VPN process rejected the operation.",
                null,
            )
        } else {
            val payload = snapshot ?: disconnectedSnapshot()
            lastSnapshot = payload
            result.success(payload)
        }
    }

    fun deliverEvent(snapshot: Map<String, Any?>) {
        if (!eventDeliveryWanted) return
        eventSubscriptionReachable = true
        // Queued replies can still arrive after a send lost the control endpoint.
        // They must not postpone the deadline that repairs that binding.
        if (endpoint != null) scheduleEventRefresh()
        lastSnapshot = snapshot
        eventListener?.onEvent(snapshot)
    }

    private fun onReply(
        what: Int,
        arg1: Int,
        data: Bundle,
    ): Boolean =
        try {
            dispatchReply(what, arg1, data)
        } finally {
            reconcileBindings()
        }

    private fun dispatchReply(
        what: Int,
        arg1: Int,
        data: Bundle,
    ): Boolean =
        when (what) {
            WDVpnService.MSG_VPN_GATE -> {
                deliverVpnGateReply(arg1, data.getString("vpn_gate_directory"), data.getString("vpn_gate_error"))
                true
            }

            WDVpnService.MSG_SAVE_SETTINGS, WDVpnService.MSG_GET_SETTINGS -> {
                deliverSettingsReply(arg1, data.getString("network_settings"), data.getString("settings_error"))
                true
            }

            WDVpnService.MSG_SETTINGS_EVENT -> {
                if (eventDeliveryWanted) {
                    data.getString("network_settings")?.let { json ->
                        runCatching { NetworkSettingsFields.decode(json) }.getOrNull()?.let {
                            eventListener?.onEvent(mapOf("network_settings" to it))
                        }
                    }
                }
                true
            }

            WDVpnService.MSG_SNAPSHOT -> {
                val errorCode = data.getString("control_error_code")
                if (errorCode != null) {
                    deliverSnapshotReply(
                        arg1,
                        errorCode,
                        data.getString("control_error_message"),
                        null,
                    )
                } else {
                    deliverSnapshotReply(arg1, null, null, snapshotFromBundle(data))
                }
                true
            }

            WDVpnService.MSG_EVENT -> {
                if (eventDeliveryWanted) {
                    deliverEvent(snapshotFromBundle(data))
                }
                true
            }

            else -> {
                false
            }
        }

    private fun registerForEvents() {
        if (!eventDeliveryWanted) return
        eventSubscriptionReachable = false
        scheduleEventRefresh()
        sendEventControlMessage(WDVpnService.MSG_REGISTER_EVENTS)
    }

    private fun unregisterForEvents() {
        cancelEventRefresh()
        sendEventControlMessage(WDVpnService.MSG_UNREGISTER_EVENTS)
        eventSubscriptionReachable = false
    }

    private fun cancelEventRefresh() {
        eventRefreshGeneration++
        scheduler.cancel(eventRefreshToken)
    }

    private fun scheduleEventRefresh() {
        cancelEventRefresh()
        if (!eventDeliveryWanted) return
        val generation = eventRefreshGeneration
        postDelayed(EVENT_REFRESH_INTERVAL_MILLIS, eventRefreshToken) {
            if (!eventDeliveryWanted || generation != eventRefreshGeneration) return@postDelayed
            if (endpoint == null) {
                // A failed send or a missing service callback can leave controlBound
                // true without a usable endpoint. Only retry the read-only binding;
                // never retry a command that was already sent.
                unbind()
                bind()
            }
            // Quiet snapshots are normally deduplicated. Silence is not proof of
            // a failed tunnel: ask for a fresh snapshot and renew the subscription.
            registerForEvents()
        }
    }

    private fun sendEventControlMessage(what: Int): Boolean {
        val service = endpoint ?: return false
        if (!service.send(what)) {
            endpoint = null
            eventSubscriptionReachable = false
            return false
        }
        return true
    }

    private fun allocateRequestId(): Int {
        val requestId = nextSnapshotId
        nextSnapshotId = if (nextSnapshotId == Int.MAX_VALUE) 1 else nextSnapshotId + 1
        return requestId
    }

    private fun snapshotTimeoutToken(requestId: Int): Any = "snapshot-timeout-$requestId"

    private fun disconnectPendingToken(result: MethodChannel.Result): Any =
        "disconnect-pending-${System.identityHashCode(result)}"

    private fun reconfigurePendingToken(result: MethodChannel.Result): Any =
        "reconfigure-pending-${System.identityHashCode(result)}"

    private fun flushPendingReconfigure() {
        pendingReconfigure?.let { pending ->
            pendingReconfigure = null
            scheduler.cancel(reconfigurePendingToken(pending.result))
            requestReconfigure(pending.profileJson, pending.result, pending.authOnly, pending.accountSelection)
        }
    }

    private data class PendingReconfigure(
        val profileJson: String,
        val result: MethodChannel.Result,
        val authOnly: Boolean = false,
        val accountSelection: Boolean = false,
    )

    private fun snapshotFromBundle(bundle: Bundle): Map<String, Any?> {
        val failure =
            bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_CODE)?.let { code ->
                mapOf(
                    "code" to code,
                    "stage" to bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_STAGE),
                    "transport" to
                        bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_TRANSPORT),
                    "address_family" to
                        bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_ADDRESS_FAMILY),
                    "retryable" to
                        bundle.getBoolean(ServiceSnapshotState.WireKeys.FAILURE_RETRYABLE),
                    "fallback_allowed" to
                        bundle.getBoolean(
                            ServiceSnapshotState.WireKeys.FAILURE_FALLBACK_ALLOWED,
                        ),
                    "severity" to
                        bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_SEVERITY),
                    "remediation_key" to
                        bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_REMEDIATION_KEY),
                    "sanitized_detail" to
                        bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_SANITIZED_DETAIL),
                    "cause_code" to bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_CAUSE_CODE),
                    "cause_stage" to bundle.getString(ServiceSnapshotState.WireKeys.FAILURE_CAUSE_STAGE),
                ).filterValues { value -> value != null }
            }
        val snapshot =
            mapOf(
                "phase" to (bundle.getString("phase") ?: "error"),
                "warning" to bundle.getString("warning"),
                "error_code" to bundle.getString("error_code"),
                "failure" to failure,
                "transport" to bundle.getString("transport"),
                "data_plane" to L4StatusFields.mode(bundle.getString(ServiceSnapshotState.WireKeys.DATA_PLANE)),
                "l4" to L4StatusFields.decode(bundle.getString(ServiceSnapshotState.WireKeys.L4)),
                "vpn_gate" to VpnGateFields.decodeStatus(bundle.getString(ServiceSnapshotState.WireKeys.VPN_GATE)),
                "address_family" to bundle.getString("address_family"),
                "endpoint_source" to bundle.getString(ServiceSnapshotState.WireKeys.ENDPOINT_SOURCE),
                "region_helper_country" to bundle.getString(ServiceSnapshotState.WireKeys.REGION_HELPER_COUNTRY),
                "region" to RegionStatusFields.decode(bundle.getString(ServiceSnapshotState.WireKeys.REGION)),
                "connected_at" to bundle.getString("connected_at"),
                "download_bytes_per_second" to bundle.getLong("download_bytes_per_second"),
                "upload_bytes_per_second" to bundle.getLong("upload_bytes_per_second"),
                "downloaded_bytes" to bundle.getLong("downloaded_bytes"),
                "uploaded_bytes" to bundle.getLong("uploaded_bytes"),
                "reconnect_count" to bundle.getInt("reconnect_count"),
                "network_quality" to
                    NetworkQualityFields.decode(bundle.getString(ServiceSnapshotState.WireKeys.NETWORK_QUALITY)),
                "direct_dns_mode" to
                    bundle.getString("direct_dns_mode")?.takeIf { it in setOf("physicalSystem", "doh", "dot") },
                "direct_dns_configuration" to
                    bundle.getString("direct_dns_configuration")?.takeIf {
                        it in
                            setOf("valid", "invalid", "unavailable", "unsupported")
                    },
                "active_listeners" to
                    (bundle.getStringArrayList("active_listeners") ?: arrayListOf<String>()),
                "active_frontends" to
                    (
                        bundle.getStringArrayList(ServiceSnapshotState.WireKeys.ACTIVE_FRONTENDS)
                            ?: arrayListOf<String>()
                    ),
                "ads_rule_revision" to bundle.getString(ServiceSnapshotState.WireKeys.ADS_RULE_REVISION),
                "session_congestion_control" to
                    CongestionControlSettings.token(
                        bundle.getString(ServiceSnapshotState.WireKeys.SESSION_CONGESTION_CONTROL),
                    ),
                "tunnel_ipv4_available" to
                    bundle.getBoolean(ServiceSnapshotState.WireKeys.TUNNEL_IPV4_AVAILABLE),
                "tunnel_ipv6_available" to
                    bundle.getBoolean(ServiceSnapshotState.WireKeys.TUNNEL_IPV6_AVAILABLE),
                "kill_switch_state" to bundle.getString("kill_switch_state"),
                "platform_lockdown" to bundle.getBoolean("platform_lockdown"),
                "always_on" to bundle.getBoolean("always_on"),
                "vpn_service_state" to bundle.getString("vpn_service_state"),
                "vpn_process_state" to bundle.getString("vpn_process_state"),
                "tun_fd_valid" to bundle.getBoolean("tun_fd_valid"),
                "tun_interface_present" to bundle.getBoolean("tun_interface_present"),
                "underlying_network_present" to
                    bundle.getBoolean("underlying_network_present"),
                "underlying_family_mask" to bundle.getInt("underlying_family_mask"),
                "network_generation" to bundle.getLong("network_generation"),
                "connection_generation" to
                    if (bundle.containsKey("connection_generation")) bundle.getLong("connection_generation") else null,
                "connection_instance_id" to
                    bundle.getString("connection_instance_id")?.takeIf {
                        it.matches(Regex("^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$"))
                    },
                "dns_server_count" to bundle.getInt("dns_server_count"),
                "native_runtime_state" to bundle.getString("native_runtime_state"),
                "foreground_notification_state" to
                    bundle.getString("foreground_notification_state"),
                "pending_cleanup" to bundle.getBoolean("pending_cleanup"),
                "platform_state_observed" to true,
                "observed_at_unix_milliseconds" to System.currentTimeMillis(),
                "exit_ipv4" to bundle.getString("exit_ipv4"),
                "exit_ipv6" to bundle.getString("exit_ipv6"),
                "exit_city" to bundle.getString("exit_city"),
                "exit_country" to bundle.getString("exit_country"),
                "exit_country_code" to bundle.getString("exit_country_code"),
                "exit_flag_svg" to bundle.getString("exit_flag_svg"),
            )
        lastSnapshot = snapshot
        return snapshot
    }

    fun disconnectedSnapshot(): Map<String, Any> =
        mapOf(
            "phase" to "disconnected",
            "download_bytes_per_second" to 0,
            "upload_bytes_per_second" to 0,
            "downloaded_bytes" to 0,
            "uploaded_bytes" to 0,
            "platform_state_observed" to false,
        )

    private class MessengerControlEndpoint(
        private val service: Messenger,
        private val replyTo: Messenger,
        private val handoffDirectory: File,
    ) : ControlEndpoint {
        override fun send(
            what: Int,
            requestId: Int,
            extras: Map<String, Any?>?,
        ): Boolean {
            val handoffs = mutableListOf<LargeIpcPayload.Handoff>()
            return try {
                service.send(
                    Message.obtain(null, what).apply {
                        arg1 = requestId
                        replyTo = this@MessengerControlEndpoint.replyTo
                        if (extras != null) {
                            data = extrasToBundle(extras, handoffs)
                        }
                    },
                )
                true
            } catch (_: Exception) {
                // RemoteException, or a handoff that could not be written.
                LargeIpcPayload.discard(handoffs)
                false
            }
        }

        private fun extrasToBundle(
            extras: Map<String, Any?>,
            handoffs: MutableList<LargeIpcPayload.Handoff>,
        ): Bundle {
            val bundle = Bundle()
            for ((key, value) in extras) {
                when (value) {
                    null -> bundle.putString(key, null)
                    is Boolean -> bundle.putBoolean(key, value)
                    is Int -> bundle.putInt(key, value)
                    is Long -> bundle.putLong(key, value)
                    is String -> LargeIpcPayload.putString(handoffDirectory, bundle, key, value)?.let(handoffs::add)
                    is ByteArray -> bundle.putByteArray(key, value)
                    else -> bundle.putString(key, value.toString())
                }
            }
            return bundle
        }
    }

    internal class HandlerMainScheduler(
        private val handler: Handler,
    ) : MainScheduler {
        private val runnables = mutableMapOf<Any, Runnable>()

        override fun post(action: () -> Unit) {
            handler.post(action)
        }

        override fun postDelayed(
            delayMillis: Long,
            token: Any,
            action: () -> Unit,
        ) {
            cancel(token)
            val runnable =
                Runnable {
                    runnables.remove(token)
                    action()
                }
            runnables[token] = runnable
            handler.postDelayed(runnable, delayMillis)
        }

        override fun cancel(token: Any) {
            runnables.remove(token)?.let { handler.removeCallbacks(it) }
        }
    }
}

/**
 * The app's own running services. Android keeps the `:vpn` process cached
 * after the control service stops, so process liveness alone cannot tell a
 * passive read that no service will ever answer it.
 */
@Suppress("DEPRECATION")
private fun runningOwnServices(activityManager: ActivityManager): List<Pair<String, String>>? =
    runCatching {
        activityManager.getRunningServices(Int.MAX_VALUE).map { info ->
            info.service.packageName to info.service.className
        }
    }.getOrNull()
