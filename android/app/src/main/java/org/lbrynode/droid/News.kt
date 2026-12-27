package org.lbrynode.droid

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import android.os.PowerManager
import android.os.SystemClock
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

/**
 * Was in der Glocke neu ist, meldet auch Android, solange die App nicht auf dem Bildschirm ist. Dieselben Arten wie in der Glocke, dort
 * abgewählte kommen nicht. Damit das auch bei ausgeschaltetem Bildschirm geht, weckt Android die App alle 15 Minuten für ein paar Sekunden.
 */
object News {
    private const val TICK = "org.lbrynode.TICK"
    private const val EVERY = 15 * 60_000L
    private var app: Context? = null
    private val nm: NotificationManager? get() = app?.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager

    @SuppressLint("UnspecifiedRegisterReceiverFlag")
    fun start(c0: Context) {
        if (app != null) return
        val c = c0.applicationContext
        app = c
        if (Build.VERSION.SDK_INT >= 26) nm?.createNotificationChannel(NotificationChannel("news", tr("Neuigkeiten"), NotificationManager.IMPORTANCE_DEFAULT))
        val r = object : BroadcastReceiver() {
            override fun onReceive(x: Context, i: Intent) {
                next()
                if (Store.visible) return
                val lock = (c.getSystemService(Context.POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "lbrynode:news")
                lock.acquire(40_000)
                Store.scope.launch {
                    try {
                        withTimeoutOrNull(35_000) { Bell.away(true) }
                    } finally {
                        if (lock.isHeld) lock.release()
                    }
                }
            }
        }
        if (Build.VERSION.SDK_INT >= 33) c.registerReceiver(r, IntentFilter(TICK), Context.RECEIVER_NOT_EXPORTED) else c.registerReceiver(r, IntentFilter(TICK))
        next()
    }

    private fun next() {
        val c = app ?: return
        val p = PendingIntent.getBroadcast(c, 5, Intent(TICK).setPackage(c.packageName), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        try {
            (c.getSystemService(Context.ALARM_SERVICE) as AlarmManager).setAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, SystemClock.elapsedRealtime() + EVERY, p)
        } catch (e: Exception) {
        }
    }

    /** Neue Einträge der Glocke. Reaktionen kommen zusammen in einer Mitteilung. */
    fun tell(l: List<Bell.N>) {
        if (Store.visible) return
        val c = app ?: return
        val (likes, rest) = l.partition { Bell.like(it) }
        for (x in rest.sortedBy { it.t }.takeLast(8)) {
            val who = x.name.ifEmpty { tr("anonym") }
            val head = when (x.k) {
                "swap" -> tr("Handel")
                "live" -> who + " " + tr("ist live")
                else -> who + " · " + tr(Bell.KINDS.firstOrNull { it.first == x.k }?.second ?: if (x.reply) "Antwort" else "Kommentar")
            }
            post(c, x.id, head, x.text.ifEmpty { x.about }, Intent().putExtra("bell", x.k.ifEmpty { "comment" }).apply { if (x.id.startsWith("vc:")) putExtra("chan", x.cid).putExtra("title", x.name) })
        }
        if (likes.isNotEmpty()) {
            val n = Bell.items.count { Bell.like(it) && it.t > Bell.seen }.coerceAtLeast(1)
            post(c, "like", "$n " + tr(if (n == 1) "neue Reaktion auf deine Beiträge" else "neue Reaktionen auf deine Beiträge"), likes.joinToString(", ") { it.name }.take(120), Intent().putExtra("bell", "like"))
        }
        // Android braucht einen Moment, bis die neuen Mitteilungen gezählt werden
        Store.scope.launch {
            kotlinx.coroutines.delay(600)
            bundle(c)
        }
    }

    private fun post(c: Context, id: String, head: String, text: String, i: Intent) {
        val n = 100 + (id.hashCode() and 0xffffff)
        val go = PendingIntent.getActivity(c, n, i.setClass(c, MainActivity::class.java).setFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        @Suppress("DEPRECATION")
        val b = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(c, "news") else Notification.Builder(c)
        b.setContentTitle(head).setContentText(text).setStyle(Notification.BigTextStyle().bigText(text)).setSmallIcon(R.drawable.ic_stat).setColor(0xff2aa894.toInt())
            .setContentIntent(go).setAutoCancel(true).setShowWhen(true).setCategory(Notification.CATEGORY_SOCIAL).setGroup("news")
        try {
            nm?.notify("news", n, b.build())
        } catch (e: Exception) {
        }
    }

    /** Mehrere Mitteilungen fasst Android zusammen. Ein Tipp auf die Gruppe öffnet die Glocke. */
    private fun bundle(c: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        try {
            if ((nm?.activeNotifications?.count { it.tag == "news" && it.id != 99 } ?: 0) < 2) return
            val go = PendingIntent.getActivity(
                c, 99, Intent(c, MainActivity::class.java).putExtra("bell", "bell").setFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            nm?.notify(
                "news", 99,
                Notification.Builder(c, "news").setContentTitle(tr("Benachrichtigungen")).setSmallIcon(R.drawable.ic_stat).setColor(0xff2aa894.toInt()).setContentIntent(go).setAutoCancel(true)
                    .setGroup("news").setGroupSummary(true).setGroupAlertBehavior(Notification.GROUP_ALERT_CHILDREN).build(),
            )
        } catch (e: Exception) {
        }
    }

    /** Die Glocke wurde gelesen: Mitteilungen dazu verschwinden */
    fun clear() {
        try {
            nm?.activeNotifications?.filter { it.tag == "news" }?.forEach { nm?.cancel("news", it.id) }
        } catch (e: Exception) {
        }
    }

    /** Auf eine Mitteilung getippt: dorthin, wo auch ein Tipp in der Glocke führt */
    fun go(k: String, chan: String, name: String) {
        if (k != "bell") Bell.show = false
        when {
            k == "bell" -> Bell.open()
            k == "comment" -> Make.go("km")
            k == "update" -> app?.let { Fresh.go(it) }
            k == "swap" -> {
                openArea("wallet")
                Wal.tab = "trade"
            }
            chan.isNotEmpty() -> Chan.open(chan, name)
            else -> openArea("feed")
        }
    }
}
