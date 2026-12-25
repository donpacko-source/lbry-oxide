package org.lbrynode.droid

import android.content.Context
import android.system.Os
import java.io.File

/** Startet den Node (Rust) im selben Prozess, ohne Webfenster. */
object NodeLib {
    /** Eigene Ports, damit die Probe neben der bisherigen App laufen kann (dort 5555 und 5580). */
    const val BLOB_PORT = 5655
    const val UI_PORT = 5680

    @JvmStatic
    external fun start(ctx: Context, dir: String, blobPort: Int, uiPort: Int)

    fun launch(c: Context) {
        val app = c.applicationContext
        val dir = File(app.filesDir, "node")
        dir.mkdirs()
        try {
            Os.setenv("LBRY_DHT_PORT", "4544", true)
            Os.setenv("LBRY_REFLECTOR_PORT", "5666", true)
            // Handel: KDF liegt in der APK, der Node startet es als eigenen Prozess
            Os.setenv("LBRY_KDF_BIN", File(app.applicationInfo.nativeLibraryDir, "libkdfrun.so").absolutePath, true)
            // Probe: keine Header-Kette laden (rund 480 MB beim ersten Start). Die Wallet gehört nicht zur Probe.
            Os.setenv("LBRY_SPV", "0", true)
        } catch (e: Exception) {
        }
        // Das Laden der großen Bibliothek soll das erste Bild nicht aufhalten
        Thread {
            System.loadLibrary("lbrydroid")
            start(app, dir.absolutePath, BLOB_PORT, UI_PORT)
        }.start()
    }
}
