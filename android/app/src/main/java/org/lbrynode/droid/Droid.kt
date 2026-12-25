package org.lbrynode.droid

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.system.Os
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.app.NotificationManagerCompat
import java.io.File

/**
 * Austausch mit dem Node über zwei kleine Dateien im privaten Ordner der App (Gegenstück: src/net/droid.rs).
 * Nur harmlose Abfragen und das Öffnen von Android-Fenstern. Nichts davon ändert Einstellungen ohne Zutun des Nutzers.
 */
object Droid {
    private val ui = Handler(Looper.getMainLooper())
    private var started = false
    private var last = ""
    private var tick: Runnable? = null

    @Volatile
    var metered = false
        private set

    /** Akku-Ausnahme und Mitteilungen, wie Android sie gerade erlaubt */
    var battery by mutableStateOf(false)
        private set
    var notif by mutableStateOf(true)
        private set

    fun start(c0: Context) {
        if (started) return
        started = true
        val c = c0.applicationContext
        try {
            File(c.filesDir, "android_cmd.txt").delete()
            Os.setenv("LBRY_BRIDGE_DIR", c.filesDir.absolutePath, true)
        } catch (e: Exception) {
        }
        try {
            val cm = c.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
            metered = cm.isActiveNetworkMetered
            write(c)
            cm.registerDefaultNetworkCallback(object : ConnectivityManager.NetworkCallback() {
                override fun onCapabilitiesChanged(network: Network, caps: NetworkCapabilities) {
                    metered = !caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED)
                    write(c)
                }
            })
        } catch (e: Exception) {
            write(c)
        }
    }

    /** Solange die App offen ist: Wünsche der Oberfläche ausführen und den Stand der Erlaubnisse melden. */
    fun watch(a: Activity) {
        unwatch()
        var n = 0
        val r = object : Runnable {
            override fun run() {
                command(a)
                if (n % 4 == 0) write(a.applicationContext)
                n += 1
                ui.postDelayed(this, 700)
            }
        }
        tick = r
        ui.post(r)
    }

    fun unwatch() {
        tick?.let { ui.removeCallbacks(it) }
        tick = null
    }

    private fun batteryOk(c: Context): Boolean = try {
        (c.getSystemService(Context.POWER_SERVICE) as PowerManager).isIgnoringBatteryOptimizations(c.packageName)
    } catch (e: Exception) {
        false
    }

    private fun notifOk(c: Context): Boolean = try {
        NotificationManagerCompat.from(c).areNotificationsEnabled()
    } catch (e: Exception) {
        true
    }

    @Synchronized
    private fun write(c: Context) {
        val b = batteryOk(c)
        val n = notifOk(c)
        if (b != battery) battery = b
        if (n != notif) notif = n
        val s = listOf(b, n, metered).joinToString("") { if (it) "1" else "0" }
        if (s == last) return
        try {
            val t = File(c.filesDir, "android_status.tmp")
            t.writeText(s)
            if (t.renameTo(File(c.filesDir, "android_status.txt"))) last = s
        } catch (e: Exception) {
        }
    }

    private fun command(a: Activity) {
        try {
            val f = File(a.filesDir, "android_cmd.txt")
            if (!f.exists()) return
            val w = f.readText().trim()
            f.delete()
            ask(a, w)
        } catch (e: Exception) {
        }
    }

    fun ask(a: Activity, what: String) {
        val pkg = Uri.fromParts("package", a.packageName, null)
        val wishes = when (what) {
            "battery" -> listOf(
                Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, pkg),
                Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS),
            )
            "notif" -> listOf(
                Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, a.packageName),
                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, pkg),
            )
            "app" -> listOf(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, pkg))
            else -> return
        }
        Play.left = System.currentTimeMillis()
        for (i in wishes) {
            try {
                a.startActivity(i)
                return
            } catch (e: Exception) {
            }
        }
    }
}
