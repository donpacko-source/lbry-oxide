package org.lbrynode.droid

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONObject

/** Gibt es eine neuere Version dieser App? Nachsehen tut der Node, einmal am Tag (`newver.rs`). Hier wird es nur gezeigt. */
object Fresh {
    private var j by mutableStateOf<JSONObject?>(null)

    /** Leer: keine neuere bekannt */
    val version: String get() = j?.takeIf { it.optBoolean("newer") }?.optString("version") ?: ""

    suspend fun look() {
        val x = Api.get("/api/update", 8_000)
        if (!x.optBoolean("ok")) return
        j = x
        if (version.isEmpty()) return
        val text = tr("Version") + " $version " + tr("ist da") + ". " + tr("Du hast") + " " + x.optString("own") + "."
        Bell.push(Bell.N("up:$version", System.currentTimeMillis() / 1000, "", x.optString("project"), text, "", "update"))
    }

    /** Dorthin, wo es die Version gibt: Projektseite in der App oder GitHub */
    fun go(c: Context) {
        val x = j ?: return
        if (x.optString("via") == "lbry") Proj.open(x.optString("channel"), x.optString("project"), "") else link(c, x.optString("url"))
    }
}
