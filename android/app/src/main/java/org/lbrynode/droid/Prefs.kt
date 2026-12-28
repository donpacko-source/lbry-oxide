package org.lbrynode.droid

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import org.json.JSONObject

/** Einstellungen dieses Geräts. Die Schlüssel heißen wie in der Webseite. */
object Prefs {
    val KEYS = listOf(
        "theme", "look", "white", "lay_ac", "fsize", "ui:ff", "lay_mw", "lay_tw", "lay_tb", "anim", "lgs", "lgg", "lgst", "gfx", "gcolor", "ringview", "ringstyle", "ringcol",
        "gskin", "ringreq", "tsmode", "askload", "askwatch", "askmax", "autoplay", "autonext", "autopip", "prefetch", "thumbs2", "hide", "subauto", "subann", "mp_size",
        "vib", "shpre", "pcweap", "tipdef", "energy", "roles", "rall", "rvisoff", "trmode", "srvmode", "blview",
    )
    private val m = mutableStateMapOf<String, String>()

    /** Dazu je Kanal der Schalter „Live von Odysee“ und die niedrige Verzögerung */
    private fun extra(k: String) = k == "lvlow" || k.startsWith("live:")
    private fun mineToo(k: String) = k in KEYS || extra(k)

    fun load(c: Context) {
        if (m.isNotEmpty()) return
        take(c.applicationContext.getSharedPreferences("app", Context.MODE_PRIVATE).getString("prefs", "{}") ?: "{}")
    }

    private fun take(s: String) {
        try {
            val j = JSONObject(s)
            for (k in j.keys()) if (mineToo(k)) m[k] = j.optString(k)
        } catch (e: Exception) {
        }
    }

    fun json(): JSONObject = JSONObject(m.toMap())
    private fun save() = Store.put("prefs", json().toString())

    fun get(k: String, def: String = ""): String = m[k] ?: def

    /** Schalter, der an ist, solange niemand ihn ausstellt */
    fun on(k: String, def: Boolean = true): Boolean = m[k]?.let { it == "1" || def && it != "0" } ?: def

    fun set(k: String, v: String) {
        if (m[k] == v) return
        m[k] = v
        save()
    }

    fun set(k: String, v: Boolean) = set(k, if (v) "1" else "0")

    /** Stufen für Akku und Daten */
    val energy: String get() = get("energy").takeIf { it in setOf("low", "mid", "high") } ?: "mid"
    val anim: String get() = get("anim").takeIf { it in setOf("voll", "dezent", "aus") } ?: "dezent"
    val thumbs: Boolean get() = on("thumbs2")
    val ask: Int get() = if (get("askwatch") == "1") 2 else if (get("askload") != "0") 1 else 0

    class Hue(val key: String, val name: String, val a: Long, val b: Long)

    /** Akzentfarben, dieselbe Liste und Reihenfolge wie auf der Webseite */
    val HUES = listOf(
        Hue("", "Türkis", 0xff19c9b8, 0xff3b82f6), Hue("blau", "Blau", 0xff3b82f6, 0xff6366f1), Hue("violett", "Violett", 0xffa855f7, 0xff6366f1),
        Hue("orange", "Orange", 0xfff59e0b, 0xffef4444), Hue("gruen", "Grün", 0xff22c55e, 0xff14b8a6), Hue("rosa", "Rosa", 0xffec4899, 0xffa855f7),
    )
    val hue: Hue get() = HUES.firstOrNull { it.key == get("lay_ac") } ?: HUES[0]
}

/** Einstellungen des Nodes: Wert und Voreinstellung je Schlüssel. */
object Cfg {
    private var m by mutableStateOf<Map<String, Pair<String, String>>>(emptyMap())
    val known: Boolean get() = m.isNotEmpty()

    fun raw(k: String): String = m[k]?.first ?: ""
    fun def(k: String): String = m[k]?.second ?: ""
    operator fun get(k: String): String = raw(k).ifEmpty { def(k) }

    suspend fun pull() {
        val a = Api.get("/api/settings", 8_000).optJSONArray("settings") ?: return
        val n = HashMap<String, Pair<String, String>>()
        for (i in 0 until a.length()) a.optJSONObject(i)?.let { n[it.optString("key")] = it.optString("value") to it.optString("default") }
        if (n != m) m = n
    }

    /** Speichert und liefert null, wenn es geklappt hat, sonst die Meldung. */
    suspend fun set(vararg p: Pair<String, String>): String? {
        val j = try {
            Api.post("/api/settings", JSONObject(p.toMap()).toString())
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            return "nicht erreichbar"
        }
        if (!j.optBoolean("ok")) return j.optString("error").ifEmpty { "Fehler" }
        m = m + p.associate { (k, v) -> k to (v to def(k)) }
        return null
    }
}

fun Color.dim(k: Float) = Color(red * k, green * k, blue * k, alpha)
