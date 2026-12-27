package org.lbrynode.droid

import android.content.Context
import android.system.Os
import java.io.File
import java.io.IOException
import java.net.InetAddress
import java.net.ServerSocket

/** Startet den Node (Rust) im selben Prozess, ohne Webfenster. */
object NodeLib {
    /** Eigene Ports, damit sich die App nicht mit einem Node in Termux (5555, 5580) oder einer Testversion (5655, 5680) in die Quere kommt. */
    private const val BLOB_PORT = 5755

    /** Die Adresse bleibt möglichst gleich, KI-Agenten und git in Termux benutzen sie. Ist der Port belegt, nimmt die App einen freien. */
    val UI_PORT: Int = free(5780)

    private fun free(want: Int): Int {
        for (p in intArrayOf(want, 0)) try {
            return ServerSocket(p, 1, InetAddress.getByAddress(byteArrayOf(127, 0, 0, 1))).use { it.localPort }
        } catch (e: IOException) {
        }
        return want
    }

    @JvmStatic
    external fun start(ctx: Context, dir: String, blobPort: Int, uiPort: Int)

    fun launch(c: Context) {
        val app = c.applicationContext
        val dir = File(app.filesDir, "node")
        dir.mkdirs()
        try {
            Os.setenv("LBRY_API_TOKEN", Api.key, true)
            File(app.filesDir, "app.key").writeText("$UI_PORT ${Api.key}") // privater Ordner, für den Prüflauf auf dem Emulator
            Os.setenv("LBRY_DHT_PORT", "4644", true)
            Os.setenv("LBRY_REFLECTOR_PORT", "5766", true)
            // Handel: KDF liegt in der APK, der Node startet es als eigenen Prozess
            Os.setenv("LBRY_KDF_BIN", File(app.applicationInfo.nativeLibraryDir, "libkdfrun.so").absolutePath, true)
            // Auf dem Handy keine Header-Kette laden (rund 480 MB beim ersten Start). Die Wallet verlässt sich auf die Wallet-Server.
            Os.setenv("LBRY_SPV", "0", true)
            // Im Emulator läuft der Prüflauf. Er sucht Feed, Zensus und Brücken an eigenen Treffpunkten und klopft nicht bei fremden Nodes an
            if (android.os.Build.HARDWARE == "ranchu" || android.os.Build.HARDWARE == "goldfish") Os.setenv("LBRY_TEST_NET", "1", true)
        } catch (e: Exception) {
        }
        // Das Laden der großen Bibliothek soll das erste Bild nicht aufhalten
        Thread {
            System.loadLibrary("lbrydroid")
            start(app, dir.absolutePath, BLOB_PORT, UI_PORT)
        }.start()
    }
}
