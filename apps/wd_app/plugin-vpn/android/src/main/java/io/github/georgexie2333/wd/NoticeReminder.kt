package io.github.georgexie2333.wd

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.Locale
import kotlin.concurrent.thread

/**
 * 应用在后台时，到了重复间隔的公告改用系统通知提醒。
 *
 * 网页在后台会被系统暂停或回收，所以由闹钟唤醒 [NoticeReceiver]。每次先经中转重新取公告，
 * 已停用或过期的不再提醒。系统省电时闹钟可能推迟几分钟。
 */
internal object NoticeReminder {
    private const val PREFS = "wd_notice"
    private const val CHANNEL_ID = "wd_notice"
    private const val NOTIFICATION_ID = 1050
    private const val MINIMUM_DELAY = 60_000L
    private const val RETRY_DELAY = 5 * 60_000L

    /** 闹钟可能略早于整点到达。 */
    private const val SLACK = 30_000L

    private fun prefs(context: Context): SharedPreferences = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun items(context: Context): List<JSONObject> {
        val array = JSONArray(prefs(context).getString("items", "[]"))
        return (0 until array.length()).map(array::getJSONObject)
    }

    private fun store(
        context: Context,
        items: List<JSONObject>,
    ) {
        prefs(context).edit().putString("items", JSONArray(items).toString()).apply()
    }

    private fun inBackground(context: Context) = prefs(context).getBoolean("background", false)

    /** 应用重新打开：上一次运行留下的清单作废。 */
    @Synchronized
    fun reset(context: Context) {
        prefs(context).edit().clear().apply()
        cancelAlarm(context)
    }

    /** `plan` 是 `{"url": 中转的公告地址, "items": [{"id", "every", "last"}]}`，时间单位毫秒。 */
    @Synchronized
    fun save(
        context: Context,
        plan: String,
    ) {
        val json = JSONObject(plan)
        val known = items(context).associate { it.getString("id") to it.getLong("last") }
        val array = json.getJSONArray("items")
        val next =
            (0 until array.length()).map(array::getJSONObject).onEach {
                it.put("last", maxOf(it.getLong("last"), known[it.getString("id")] ?: 0L))
            }
        prefs(context).edit().putString("url", json.getString("url")).apply()
        store(context, next)
        if (inBackground(context)) schedule(context)
    }

    @Synchronized
    fun background(context: Context) {
        prefs(context).edit().putBoolean("background", true).apply()
        schedule(context)
    }

    @Synchronized
    fun foreground(context: Context) {
        prefs(context).edit().putBoolean("background", false).apply()
        cancelAlarm(context)
        val manager = context.getSystemService(NotificationManager::class.java)
        items(context).forEach { manager.cancel(it.getString("id"), NOTIFICATION_ID) }
    }

    private fun alarmIntent(context: Context): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            NOTIFICATION_ID,
            Intent(context, NoticeReceiver::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

    private fun cancelAlarm(context: Context) {
        context.getSystemService(AlarmManager::class.java).cancel(alarmIntent(context))
    }

    private fun setAlarm(
        context: Context,
        at: Long,
    ) {
        // 非精确闹钟，不需要额外权限
        context
            .getSystemService(AlarmManager::class.java)
            .setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarmIntent(context))
    }

    private fun schedule(context: Context) {
        val due = items(context).minOfOrNull { it.getLong("last") + it.getLong("every") }
        if (due == null) {
            cancelAlarm(context)
        } else {
            setAlarm(context, maxOf(due, System.currentTimeMillis() + MINIMUM_DELAY))
        }
    }

    /** 闹钟到点。联网在调用者的后台线程里做。 */
    fun fire(context: Context) {
        val url =
            synchronized(this) {
                if (!inBackground(context)) return
                prefs(context).getString("url", null) ?: return
            }
        val current = runCatching { fetch(url) }.getOrNull()
        synchronized(this) {
            // 取公告期间用户可能已经回到应用
            if (!inBackground(context)) return
            if (current == null) {
                setAlarm(context, System.currentTimeMillis() + RETRY_DELAY)
                return
            }
            val now = System.currentTimeMillis()
            val kept = items(context).filter { current.containsKey(it.getString("id")) }
            kept.forEach {
                if (now + SLACK >= it.getLong("last") + it.getLong("every")) {
                    val id = it.getString("id")
                    show(context, id, checkNotNull(current[id]))
                    it.put("last", now)
                }
            }
            store(context, kept)
            schedule(context)
        }
    }

    private fun fetch(url: String): Map<String, JSONObject> {
        val connection = URL(url).openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 4_000
            connection.readTimeout = 5_000
            connection.instanceFollowRedirects = false
            check(connection.responseCode == HttpURLConnection.HTTP_OK)
            val body = connection.inputStream.bufferedReader().use { it.readText() }
            val array = JSONObject(body).getJSONObject("data").getJSONArray("announcements")
            return (0 until array.length()).map(array::getJSONObject).associateBy { it.getString("id") }
        } finally {
            connection.disconnect()
        }
    }

    private fun show(
        context: Context,
        id: String,
        item: JSONObject,
    ) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val name = if (Locale.getDefault().language == "zh") "公告" else "Announcements"
        // 高优先级的通知会从屏幕顶部弹出
        manager.createNotificationChannel(NotificationChannel(CHANNEL_ID, name, NotificationManager.IMPORTANCE_HIGH))
        val open =
            PendingIntent.getActivity(
                context,
                0,
                context.packageManager.getLaunchIntentForPackage(context.packageName),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val text = item.getString("content")
        manager.notify(
            id,
            NOTIFICATION_ID,
            Notification
                .Builder(context, CHANNEL_ID)
                .setSmallIcon(R.drawable.ic_stat_wd)
                .setContentTitle(item.getString("title"))
                .setContentText(text)
                .setStyle(Notification.BigTextStyle().bigText(text))
                .setContentIntent(open)
                .setAutoCancel(true)
                .build(),
        )
    }
}

class NoticeReceiver : BroadcastReceiver() {
    override fun onReceive(
        context: Context,
        intent: Intent,
    ) {
        val pending = goAsync()
        thread {
            try {
                NoticeReminder.fire(context.applicationContext)
            } finally {
                pending.finish()
            }
        }
    }
}
