package org.lbrynode.droid

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/** Rollen aus „Mitmachen“: view zuschauen, cr veröffentlichen, se abgeben. Was der Node wirklich tut, geht vor. */
object Roles {
    private fun all(): Map<String, Boolean> = try {
        JSONObject(Prefs.get("roles", "{}")).let { j -> j.keys().asSequence().associateWith { j.optBoolean(it) } }
    } catch (e: Exception) {
        emptyMap()
    }

    fun on(k: String) = all()[k] == true
    private var touched = 0L

    private fun save(m: Map<String, Boolean>) = Prefs.set("roles", JSONObject(m).toString())

    /** Die Haken zeigen, was eingestellt ist, auch wenn die Rolle an anderer Stelle gewechselt wurde. */
    fun sync() {
        if (System.currentTimeMillis() - touched < 15_000 || !Cfg.known) return
        val v = Cfg["viewer_mode"] == "1"
        val se = !v && Nd.role != "off"
        val m = all()
        if ((m["view"] == true) == v && (m["se"] == true) == se) return
        save(m + mapOf("view" to v, "se" to se, "br" to false) + if (v) mapOf("cr" to false) else emptyMap())
    }

    suspend fun set(k: String, on: Boolean): String {
        touched = System.currentTimeMillis()
        val was = on("view")
        val m = if (k == "view") mapOf("view" to on) else all() + mapOf("view" to false, k to on)
        save(m)
        val now = m["view"] == true
        if (now != was) {
            Cfg.set("viewer_mode" to if (now) "1" else "0")?.let { return it }
            Api.post("/api/visible/" + if (now) 0 else 1)
        }
        if (k == "se") Nd.setRole(if (on) "seed" else "off")?.let { return it }
        return "Gespeichert, gilt sofort."
    }
}

@Composable
fun JoinScreen() {
    val p = pal
    var msg by remember { mutableStateOf("") }
    LaunchedEffect(Unit) { try { Cfg.pull(); Net.pull(); Roles.sync() } catch (e: Exception) { } }
    Page {
        Sec("Mitmachen", 6.dp)
        Hint("Sag, wie du das Netz nutzen willst.")
        listOf(
            Triple("view", "Nur zuschauen", "Videos nur abspielen. Gesehenes wird nach 6 Stunden ohne Nutzung gelöscht. Dein Node bietet nichts an."),
            Triple("cr", "Ich veröffentliche selbst", "Kanal, Hochladen und Wallet."),
            Triple("se", "Ich gebe Videos ab, über eine Brücke", "Eine Brücke gibt weiter, was auf deinem Handy liegt. Das braucht Datenvolumen. Ohne diesen Haken gibt dein Handy nichts ab."),
            Triple("br", "Ich betreibe eine Brücke (freiwillig)", "Geht hier nicht: ein Handy hat keine feste öffentliche Adresse."),
        ).forEach { (k, n, s) ->
            val live = k != "br"
            val on = live && Roles.on(k)
            val r = RoundedCornerShape(14.dp)
            val a = if (live) 1f else .55f
            Row(
                Modifier.padding(top = 10.dp).fillMaxWidth().clip(r).background(p.card).border(if (on) 1.5.dp else 1.dp, if (on) p.ac else p.bd, r)
                    .tap { if (live) work { msg = "…"; msg = Roles.set(k, !on) } }.padding(17.dp, 15.dp),
            ) {
                TickBox(on, live)
                Column(Modifier.padding(start = 15.dp)) {
                    T(n, 14.5f, 600, p.fg.copy(alpha = a))
                    T(s, 13f, 400, p.mut.copy(alpha = a), Modifier.padding(top = 5.dp), lh = 18.5f)
                }
            }
        }
        Hint("Dein Handy trägt sich nicht ins LBRY-Netz ein und nimmt keine Verbindungen von außen an.", Modifier.padding(top = 14.dp))
        if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 10.dp))
        Btn("Los geht's", Modifier.padding(top = 10.dp), main = true) { openArea("abos") }
        Line(8.dp)
    }
}

/** Hinweis über jeder Seite, solange das Handy nur zuschaut: Gesehenes wird dann wieder gelöscht. */
@Composable
fun ViewerBand() {
    if (!Roles.on("view")) return
    val p = pal
    Row(
        Modifier.padding(12.dp, 6.dp).fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(p.soft).padding(start = 12.dp), verticalAlignment = Alignment.CenterVertically,
    ) {
        T("Zuschauer-Modus: Gesehenes wird nach 6 Stunden ohne Nutzung gelöscht. Was vorher schon da war, bleibt.", 12.5f, 400, p.mut, Modifier.weight(1f).padding(vertical = 8.dp), lh = 17f)
        Btn("Ändern") { openArea("mitmachen") }
    }
}
