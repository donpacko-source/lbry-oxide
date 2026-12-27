package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitHorizontalTouchSlopOrCancellation
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import org.json.JSONObject
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin
import kotlin.random.Random

/** Lage im Netz: Rolle, Brücken, Zähler. Alles, was die Seite „Netzwerk“ zeigt. */
object Net {
    var br by mutableStateOf(JSONObject())
        private set
    var cap by mutableStateOf(JSONObject())
        private set
    private var held = ""
    private var until = 0L

    /** Gerade umgeschaltet: Bis der Node die neue Rolle hat, zeigt die Seite schon das Ziel. */
    var role by mutableStateOf("off")
        private set
    var tx = 0L
        private set
    var rx = 0L
        private set
    var peers = 0
        private set
    var size by mutableStateOf(0L)
        private set

    suspend fun pull() {
        br = Api.get("/api/bridge", 6_000)
        val c = Api.get("/api/capabilities", 6_000)
        if (c.optBoolean("ok")) cap = c
        val t = Api.get("/api/traffic", 6_000)
        tx = t.sub("rate").optLong("tx")
        rx = t.sub("rate").optLong("rx")
        peers = t.optInt("peer_n")
        val s = Api.get("/api/status", 6_000)
        size = s.optLong("netsize")
        if (!Cfg.known) Cfg.pull()
        val m = br.optString("mode").takeIf { it == "seed" || it == "serve" } ?: "off"
        if (held == m || System.currentTimeMillis() > until) held = ""
        role = held.ifEmpty { m }
    }

    val way: JSONObject get() = cap.sub("way")
    val giving: String get() = way.optString("giving")

    /** Andere LBRY Oxide laden direkt bei diesem Handy, ohne Brücke. */
    val direct: Boolean get() = way.sub("mesh").optBoolean("on")

    /** Weitergeben, was man schaut: ohne Rolle und im Zuschauer-Modus, nur im WLAN. */
    val share: Boolean get() = way.sub("share").optString("set") == "1"
    val viewer: Boolean get() = way.optBoolean("viewer")

    /** Welcher Satz aus `NOW` gerade gilt. */
    val now: String get() = when {
        giving == "bridge" && direct -> "both"
        giving == "share" && viewer -> "share_viewer"
        giving == "phone" && share && way.optBoolean("mobile") -> "share_wait"
        else -> giving
    }
    fun ok(k: String) = k == role || !cap.has(k) || cap.sub(k).optBoolean("ok") || why(k) == "unverified"
    fun why(k: String): String = cap.optJSONObject(k)?.optString("why") ?: ""

    fun pick(k: String) {
        held = k
        until = System.currentTimeMillis() + 30_000
        role = k
        work {
            Nd.setRole(k)?.let { held = ""; Store.say(it) }
            for (t in longArrayOf(1_500, 2_000, 3_500)) {
                delay(t)
                pull()
            }
        }
    }
}

private val WHY = mapOf(
    "no_iroh" to "Geht hier nicht: dieses Programm wurde ohne iroh gebaut.", "checking" to "Dein Anschluss wird geprüft …", "android" to "Geht hier nicht: ein Handy hat keine feste öffentliche Adresse.",
    "unverified" to "Eine Brücke ist hier ungeprüft: Von außen konnte niemand testen, ob du erreichbar bist.",
    "shared_address" to "Eine Brücke betreiben geht hier nicht: dein Anschluss teilt sich die Adresse mit anderen, von außen kommt niemand an.",
    "router_blocks" to "Eine Brücke betreiben geht hier nicht: dein Router lässt keine Verbindungen von außen durch. Mit einer Portfreigabe geht es.",
    "unreachable" to "Eine Brücke betreiben geht hier nicht: dein Gerät ist von außen nicht erreichbar.",
)

/** Zu jeder Lage genau ein Satz. Was hier steht, tut der Node auch. */
private val NOW = mapOf(
    "phone" to "Dein Handy gibt nichts ab und trägt sich nicht ins LBRY-Netz ein. Mit „Seeder“ gibt es ab, was vollständig bei dir liegt.",
    "viewer" to "Zuschauer-Modus: Dein Node gibt nichts ab. Ändern kannst du das unter „Mitmachen“.", "off" to "Der Node ist ausgeschaltet und gibt nichts ab.",
    "hidden" to "Die Sichtbarkeit ist aus: Dein Node trägt sich nicht als Anbieter ein.",
    "bridge" to "Eine Brücke gibt deine Videos weiter. Sie sieht, was du anbietest, und deine IP-Adresse. Wer dein Video lädt, sieht nur die Adresse der Brücke.",
    "mesh" to "Andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port, und sehen dabei deine IP-Adresse. Für die übrigen LBRY-Apps sucht dein Node noch eine Brücke.",
    "both" to "Andere LBRY Oxide laden direkt bei dir und sehen dabei deine IP-Adresse. Für die übrigen LBRY-Apps gibt eine Brücke deine Videos weiter, sie sehen nur die Adresse der Brücke.",
    "search" to "Noch keine Brücke verbunden. Bis dahin kann niemand bei dir laden.",
    "share" to "Im WLAN laden andere LBRY Oxide direkt von deinem Handy, was vollständig darauf liegt. Sie sehen dabei deine IP-Adresse.",
    "share_viewer" to "Zuschauer-Modus: Gesehenes bleibt einen Tag. Bis dahin laden es andere LBRY Oxide direkt bei dir und sehen dabei deine IP-Adresse.",
    "share_wait" to "Du bist gerade im Mobilfunknetz. Dein Handy gibt erst im WLAN wieder ab.",
)

@Composable
fun NetScreen() {
    var tab by remember { mutableStateOf(Store.get("nettab").ifEmpty { "br" }) }
    Page {
        Tabs(listOf("br" to "Iroh", "sz" to "Netz & Abgabe", "cz" to "Gewicht"), tab) { tab = it; Store.put("nettab", it) }
        when (tab) {
            "sz" -> {
                Sec("Netzgröße im Verlauf")
                NetSize()
                Line(14.dp)
                Sec("Anonym-Modus (Tor)")
                Anon()
            }
            "cz" -> Census()
            else -> Iroh()
        }
    }
}

@Composable
private fun ColumnScope.Iroh() {
    Poll(3_000) { Net.pull() }
    var tab by remember { mutableStateOf("nz") }
    val role = Net.role
    Hint("Hier stellst du ein, wie dein Node Videos abgibt: direkt oder über eine Brücke.", Modifier.padding(top = 24.dp))
    if (Net.br.has("available") && !Net.br.optBoolean("available")) return Hint("Diese Version ist ohne Brücken-Unterstützung gebaut.", Modifier.padding(top = 8.dp))
    if (tab == "ei" && role != "seed") tab = "nz"
    Seg(listOfNotNull("nz" to "Netz", "wg" to "Wege", if (role == "seed") "ei" to "Einstellungen" else null, "hi" to "Hilfe"), tab, Modifier.padding(top = 14.dp)) { tab = it }
    when (tab) {
        "wg" -> Ways()
        "ei" -> SeedSet()
        "hi" -> Help()
        else -> Now()
    }
}

private fun rate(b: Long): String = if (b >= 1_000_000) num(b / 1e6, 1) + " MB/s" else if (b >= 1000) "${b / 1000} KB/s" else "$b B/s"
private fun gb(b: Long): String = if (b >= 1_000_000_000) num(b / 1e9, 1) + " GB" else "${b / 1_000_000} MB"

@Composable
private fun ColumnScope.Now() {
    val p = pal
    val ctx = LocalContext.current
    val role = Net.role
    val b = Net.br
    val links = b.list("links")
    val up = links.count { it.optBoolean("connected") }
    val st = b.sub("stats")
    if (role == "seed") Row(
        Modifier.padding(top = 12.dp).fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(p.card).border(1.dp, p.bd, RoundedCornerShape(12.dp)).padding(13.dp, 11.dp), horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        val vid = st.optLong("videos")
        T("$up " + tr("von") + " ${links.size} " + tr("Brücken verbunden"), 13f, 400, raw = true)
        T((if (vid > 0) nf(vid) else nf(st.optLong("offered"))) + " " + tr(if (vid > 0) "Videos angeboten" else "Teile angeboten"), 13f, 400, raw = true)
    }
    Row(Modifier.padding(top = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        T("● " + if (Net.viewer) tr("Zuschauen") else if (role == "seed") tr("Seeder") + (if (Net.giving == "mesh") " · " + tr("direkt") else if (Net.giving == "bridge") " · " + tr(if (Net.direct) "direkt und über eine Brücke" else "über eine Brücke") else "") else tr(if (Net.share) "Beim Schauen" else "Nichts abgeben"), 14f, 600, p.ac, raw = true)
    }
    Scene(role, links)
    DirectAsk(Net.way, Modifier.padding(top = 8.dp))
    val quiet = if (Net.tx > 1000) rate(Net.tx) else tr("gerade ruhig")
    val lim = st.optLong("limit")
    T(
        if (role == "seed" || Net.giving == "share") (if (up > 0 || Net.direct) tr(if (up > 0) "Du gibst ab" else "Du gibst direkt ab") + ": " + quiet + (if (st.optLong("today") > 0) " · " + tr("heute") + " " + gb(st.optLong("today")) + (if (lim > 0) " / " + gb(lim) else "") else "") else tr("Noch keine Verbindung zu einer Brücke"))
        else tr(if (Net.viewer) "Du schaust zu" else "Dein Handy gibt nichts ab") + (if (Net.size > 0) " · ≈ ${nf(Net.size)} " + tr("Nodes im Netz") else "") + if (Net.rx > 1000) " · " + tr("Empfang") + " " + rate(Net.rx) else "",
        14f, 400, modifier = Modifier.padding(top = 6.dp), lh = 21f, raw = true,
    )
    var note by remember { mutableStateOf("") }
    Row(Modifier.padding(top = 18.dp).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        listOf(Triple("seed", "Seeder", "gibt Videos ab"), if (Net.share) Triple("off", "Beim Schauen", "nur im WLAN") else Triple("off", "Nichts abgeben", "nur nutzen"), Triple("serve", "Brücke", "freiwillig")).forEach { (k, n, s) ->
            val on = k == role
            val ok = Net.ok(k)
            val r = RoundedCornerShape(12.dp)
            Column(
                Modifier.weight(1f).clip(r).border(1.dp, if (on) p.ac else Color.Transparent, r).tap {
                    note = if (!ok) WHY[Net.why(k)] ?: "" else if (Net.viewer) "Du bist im Zuschauer-Modus. Schalte ihn zuerst unter „Mitmachen“ aus." else ""
                    if (note.isEmpty() && !on) Net.pick(k)
                }.padding(4.dp, 11.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                T((if (ok) "" else "🔒 ") + tr(n), 14f, 500, p.fg.copy(alpha = if (ok) 1f else .5f), max = 1, raw = true)
                T(if (!ok) "gesperrt" else s, 11.5f, 400, p.mut.copy(alpha = if (ok) 1f else .6f), Modifier.padding(top = 3.dp), max = 1)
            }
        }
    }
    val why = listOf("seed", "off", "serve").filter { it != role && (!Net.ok(it) || Net.why(it) == "unverified") }.mapNotNull { WHY[Net.why(it)] }.distinct()
    (note.ifEmpty { why.joinToString(" ") { tr(it) } }).let { if (it.isNotEmpty()) T(tr(it), 13.5f, 400, WARN, Modifier.padding(top = 10.dp), lh = 19f, raw = true) }
    Checked()
    Hint(
        listOfNotNull(NOW[Net.now], if (role == "seed" && Net.way.optBoolean("always") && Net.way.optBoolean("pinned")) "Du nutzt immer eine Brücke, zuerst die fest eingetragene." else null).joinToString("\n\n") { tr(it) }, Modifier.padding(top = 10.dp), raw = true,
    )
    val id = b.optString("id")
    if (role == "seed" && id.length == 64) Card(Modifier.padding(top = 12.dp), 13.dp) {
        T("Deine Seeder-ID", 13.5f, 600)
        T(id, 12.5f, 400, modifier = Modifier.padding(top = 7.dp), lh = 18f, raw = true)
        Hint("Gib sie dem Betreiber deiner Brücke, damit er dich unter „Nur Eingeladene“ einträgt. Die ID bleibt nach Neustart und Rollenwechsel gleich, solange die Datei bridge_key.bin des Nodes erhalten bleibt.", Modifier.padding(top = 7.dp))
        Btn("ID kopieren") { copy(ctx, id, "Kopiert") }
    }
    Board()
    if (role == "seed") Find(links)
    Info("Für Neugierige: technische Angaben", true) {
        Hint("Dateien werden in kleine Teile (Blobs) zerlegt, jedes Teil hat eine Prüfsumme. So merkt jeder Empfänger, ob etwas verändert wurde. Ein Blob ist höchstens 2 MB groß.")
        Sum("Status", tr(if (role != "seed") "aus" else if (b.optBoolean("connected")) "mit der Brücke verbunden" else "verbinde …"))
        if (id.isNotEmpty() && role == "seed") Sum("Eigene ID", id)
        if (links.isNotEmpty()) Sum("Verbindungen", "$up / ${links.size}")
    }
}

@Composable
private fun Checked() {
    val p = pal
    val k = Net.cap.optJSONObject("check") ?: return
    val age = k.optLong("age", -1)
    val run = k.optBoolean("running")
    val free = k.optLong("disk_free_gb").let { if (it > 0) " · " + tr("frei") + " $it GB" else "" }
    val none = k.has("dht") && !k.optBoolean("dht")
    val t = if (run) tr("Prüfung läuft …") else if (age < 0) tr("Die Prüfung startet gleich …") else if (none) tr("Netz noch nicht bereit, die Prüfung wird später wiederholt.") + free
    else tr("Geprüft") + " " + (if (age < 60) tr("gerade eben") else tr("vor {m} Min.").replace("{m}", "${age / 60}")) + " · " + tr("Brücken gefunden") + ": ${k.optInt("bridges")} · " + tr("Von außen erreichbar") + ": " +
        tr(when (k.optString("reach")) { "ok" -> "ja"; "no" -> "nein"; else -> "ungeprüft" }) + free
    Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        T(t, 12.5f, 400, p.mut, Modifier.weight(1f, false), lh = 17f, raw = true)
        if (!run && age >= 0 && !none) Btn("Erneut prüfen") { work { Api.post("/api/capabilities/check"); delay(1_500); Net.pull() } }
    }
}

@Composable
private fun Board() {
    val p = pal
    var open by remember { mutableStateOf(Store.get("nz_info") != "1") }
    LaunchedEffect(Unit) { Store.put("nz_info", "1") }
    Card(Modifier.padding(top = 14.dp)) {
        Row(Modifier.tap { open = !open }, verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                T(tr("Infotafel").uppercase(), 11f, 600, p.ac, ls = .12f, raw = true)
                T("Warum machen wir das?", 15.5f, 500, modifier = Modifier.padding(top = 4.dp))
            }
            Ic(if (open) Icons.top else Icons.down, 14.dp, p.mut, stroke = 2f)
        }
        if (open) {
            T("Damit jeder mitmachen kann, vom Handy bis zum Server, und das LBRY-Netz dabei weiterlebt.", 14f, 400, modifier = Modifier.padding(top = 14.dp, bottom = 10.dp), lh = 20f)
            listOf(
                "Das LBRY-Netz läuft weiter" to "Wir ändern nichts am bewährten Verfahren und setzen neue Technik daneben.",
                "Jedes Gerät zählt gleich" to "Ein Handy im Mobilfunk ist so wertvoll wie ein Server, weil es die Verbindung selbst aufbaut.",
                "Deine Dateien bleiben bei dir" to "Die Brücke ist nur eine Tür, die durchreicht. Sie sieht aber, welche Blobs du anbietest.",
            ).forEach { (a, b) ->
                Line()
                T(a, 14f, 600, modifier = Modifier.padding(top = 12.dp))
                Hint(b, Modifier.padding(top = 5.dp, bottom = 12.dp))
            }
        }
    }
}

/** Brücken suchen oder von Hand eintragen */
@Composable
private fun ColumnScope.Find(links: List<JSONObject>) {
    val p = pal
    var id by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val put = { v: String -> work { msg = Cfg.set("bridge_id" to v, "seed_way" to if (v.isEmpty()) "auto" else "bridge") ?: "Gespeichert. Gilt in wenigen Sekunden." } }
    Row(Modifier.padding(top = 16.dp), verticalAlignment = Alignment.CenterVertically) {
        T("Brücke finden", 13.5f, 600, modifier = Modifier.weight(1f))
        Btn(if (busy) "Suche …" else "Jetzt suchen", live = !busy) {
            busy = true
            work {
                try {
                    Api.post("/api/bridge/rescan")
                    delay(4_000)
                    Net.pull()
                    delay(4_000)
                } finally {
                    busy = false
                }
            }
        }
    }
    Hint("${links.count { it.optBoolean("connected") }} " + tr("von") + " 3 " + tr("Brücken verbunden") + " · " + tr("Der Node sucht von selbst, etwa jede Minute."), raw = true)
    val found = Net.br.list("found")
    if (found.isEmpty()) Empty("Noch keine Brücke gefunden.", Modifier.padding(top = 12.dp))
    found.take(10).forEach { x ->
        val i = x.optString("id")
        val on = links.any { it.optString("id") == i && it.optBoolean("connected") }
        Entry2((if (on) "● " else "○ ") + i.take(12) + "…", tr(if (x.optString("addr").let { it.isEmpty() || it == "null" }) "manuell" else "gefunden") + x.optLong("ms").let { if (it > 0) " · $it ms" else "" }) {
            if (!on) Btn("Fest wählen") { id = i; put(i) }
        }
    }
    Hint(tr("Du kennst eine Brücke? Trage ihre ID ein (64 Zeichen).") + "\n" + tr("Mit @IP:Port dahinter klappt es auch ohne die n0-Server, zum Beispiel ID@203.0.113.5:7843."), Modifier.padding(top = 14.dp, bottom = 8.dp), raw = true)
    Field(id, "Brücken-ID oder ID@IP:Port", Modifier.fillMaxWidth(), done = { put(id.trim().lowercase()) }) { id = it.take(120) }
    Btn("Fest eintragen") { put(id.trim().lowercase()) }
    if (msg.isNotEmpty()) Hint(msg)
}

/* ---- Szene: du, die Brücke und das Netz. Lichtpunkte laufen nur, wenn wirklich Daten fließen. ---- */

private class Star(var x: Float, var y: Float, val vx: Float, val vy: Float, val ph: Float)
private class Fly(val a: Offset, val b: Offset, var t: Float, val next: Offset?)

@Composable
private fun Scene(role: String, links: List<JSONObject>) {
    val p = pal
    val stars = remember { List(24) { Star(.05f + Random.nextFloat() * .9f, .08f + Random.nextFloat() * .84f, (Random.nextFloat() - .5f) * .018f, (Random.nextFloat() - .5f) * .018f, Random.nextFloat() * 6.28f) } }
    val fly = remember { ArrayList<Fly>() }
    var tick by remember { mutableIntStateOf(0) }
    var clock by remember { mutableFloatStateOf(0f) }
    val anim = Prefs.anim
    LaunchedEffect(anim) {
        var last = 0L
        var acc = 0f
        while (true) {
            if (anim == "voll") withFrameNanos { } else delay(if (anim == "dezent") 250 else 1_000)
            if (!Store.visible) continue
            val now = System.nanoTime()
            val dt = if (last == 0L) 0f else min(.3f, (now - last) / 1e9f)
            last = now
            if (anim == "aus") continue
            clock += dt
            stars.forEach {
                it.x = .5f + (it.x - .5f + it.vx * dt).coerceIn(-.46f, .46f)
                it.y = .5f + (it.y - .5f + it.vy * dt).coerceIn(-.44f, .44f)
            }
            fly.forEach { it.t += dt * .5f }
            val out = fly.filter { it.t >= 1f }
            fly.removeAll(out.toSet())
            out.forEach { f -> f.next?.let { fly.add(Fly(f.b, it, 0f, null)) } }
            acc += min(3f, (if (role == "seed") Net.tx else Net.rx) / 150_000f) * dt
            while (acc >= 1f) {
                acc -= 1f
                if (fly.size < 40) fly.add(Fly(Offset.Unspecified, Offset.Unspecified, 0f, Offset.Zero))
            }
            tick++
        }
    }
    val pen = rememberTextMeasurer()
    val you = tr("Du")
    val hub = tr("Brücke")
    Canvas(Modifier.padding(top = 4.dp).fillMaxWidth().height(230.dp)) {
        tick
        val w = size.width
        val h = size.height
        val me = Offset(w / 2, h * .7f)
        val n = if (role == "seed") links.size.coerceIn(1, 3) else 0
        val direct = role == "seed" && Net.direct
        val hubs = (0 until n).map { Offset(w * (if (direct) listOf(.24f, .76f, .5f)[it] else if (n == 1) .5f else .3f + it * .2f), h * .36f) }
        val live = hubs.indices.map { links.getOrNull(it)?.optBoolean("connected") == true }
        val nc = if (role == "seed") Net.peers.coerceIn(1, 5) else 0
        val cl = (0 until nc).map { Offset(w * (if (nc == 1) .5f else .18f + it * .64f / (nc - 1)), h * (.1f + (it % 2) * .05f)) }
        stars.forEach { drawCircle(Color(0xff8fa2ad).copy(alpha = .3f + .2f * sin(clock * .7f + it.ph)), 1.5.dp.toPx(), Offset(it.x * w, it.y * h)) }
        drawCircle(p.ac.copy(alpha = .22f), min(w, h) * .28f, me, style = Stroke(1.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(2.dp.toPx(), 7.dp.toPx()))))
        hubs.forEachIndexed { i, a ->
            drawLine(p.ac.copy(alpha = if (live[i]) .45f else .2f), me, a, 1.5.dp.toPx(), pathEffect = if (live[i]) null else PathEffect.dashPathEffect(floatArrayOf(3.dp.toPx(), 4.dp.toPx())))
            cl.forEach { drawLine(p.ac.copy(alpha = if (live[i]) .2f else .08f), a, it, 1.dp.toPx()) }
        }
        if (direct) cl.forEach { drawLine(p.ac.copy(alpha = .5f), me, it, 1.2.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 5.dp.toPx()))) }
        cl.forEach { glow(it, 3.5.dp.toPx(), p.ac, .8f) }
        hubs.forEachIndexed { i, a ->
            if (live[i]) glow(a, 8.dp.toPx(), p.ac, 1f) else drawCircle(p.ac.copy(alpha = .6f), 8.dp.toPx(), a, style = Stroke(1.2.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(3.dp.toPx(), 3.dp.toPx()))))
        }
        if (hubs.isNotEmpty()) label(pen, hub, hubs[0] - Offset(0f, 26.dp.toPx()), p.mut)
        val rad = if (role == "seed") 10.dp.toPx() else 8.dp.toPx()
        glow(me, rad, p.ac, 1f)
        label(pen, you, me + Offset(0f, rad + 9.dp.toPx()), p.mut)
        fly.forEachIndexed { i, f ->
            // Neue Punkte bekommen ihren Weg beim ersten Zeichnen, erst hier ist die Größe bekannt
            if (f.a != Offset.Unspecified) return@forEachIndexed
            val hi = live.indexOf(true)
            fly[i] = if (direct && cl.isNotEmpty() && (hi < 0 || Random.nextBoolean())) Fly(me, cl.random(), f.t, null) else if (hi >= 0) Fly(me, hubs[hi], f.t, cl.randomOrNull()) else stars.random().let { s -> Fly(Offset(s.x * w, s.y * h), me, f.t, null) }
        }
        fly.forEach { f -> val t = f.t.coerceIn(0f, 1f); glow(Offset(f.a.x + (f.b.x - f.a.x) * t, f.a.y + (f.b.y - f.a.y) * t), 2.4.dp.toPx(), p.ac, .9f) }
    }
}

private fun DrawScope.glow(c: Offset, r: Float, col: Color, a: Float) {
    drawCircle(Brush.radialGradient(listOf(col.copy(alpha = .35f * a), col.copy(alpha = 0f)), c, r * 2.6f), r * 2.6f, c)
    drawCircle(col.copy(alpha = a), r, c)
}

private fun DrawScope.label(pen: TextMeasurer, s: String, at: Offset, c: Color) {
    val t = pen.measure(s, look(11f, 400, c))
    drawText(t, topLeft = Offset(at.x - t.size.width / 2, at.y))
}

/* ---- Wege ---- */

private class Way(val key: String, val name: String, val text: String, val warn: String, val seeder: Boolean)

private val WAYS = listOf(
    Way("load_direct", "Direkt holen", "Gibt ein anderes LBRY Oxide ein Video von zu Hause ab, lädt dein Node direkt bei ihm, auch wenn beide Router zu sind.", "Der Seeder sieht deine IP-Adresse", false),
    Way("seed_direct", "Direkt abgeben", "Andere LBRY Oxide laden direkt bei dir, auch wenn dein Port zu ist. Dein Node trägt dafür deine vollständigen Videos ins LBRY-Netz ein.", "Deine IP-Adresse steht dort dabei", true),
    Way("share_watched", "Weitergeben, was ich schaue", "Gesehenes bleibt auf deinem Node, bis er den Platz braucht, und andere LBRY Oxide laden es direkt bei dir, auch ohne offenen Port.", "Deine IP-Adresse steht öffentlich bei diesen Videos", false),
)

/** Einmal auf der Startseite: Was du schaust, auch weitergeben? */
@Composable
fun ShareAsk(modifier: Modifier = Modifier) {
    LaunchedEffect(Unit) {
        while (!Cfg.known) {
            try {
                Cfg.pull()
            } catch (e: Exception) {
            }
            delay(1_500)
        }
    }
    if (!Cfg.known || Cfg["share_watched"].isNotEmpty()) return
    val set = { v: String -> work { Cfg.set("share_watched" to v)?.let { Store.say(it) } } }
    Card(modifier, on = true) {
        T("Was du schaust, auch weitergeben?", 15f, 600)
        listOf(
            "Beim Schauen lädt dein Node das Video ohnehin ganz. Mit Ja bleibt es liegen, bis er den Platz braucht, und andere laden es direkt bei dir. So kommt das Netz ohne große Server aus.",
            "Angeboten wird dann alles, was vollständig bei dir liegt, und deine IP-Adresse steht öffentlich dabei. Rechtlich bist du damit Anbieter, bei geschützten Filmen oder Musik kann das teuer werden.",
            "Dein Handy gibt nur im WLAN ab, höchstens 2 GB am Tag. Ändern kannst du das jederzeit unter „Mitmachen“.",
        ).forEach { Hint(it, Modifier.padding(top = 6.dp)) }
        Btn("Ja, weitergeben", Modifier.padding(top = 4.dp), c = pal.ac) { set("1") }
        Btn("Nein, nur schauen") { set("0") }
    }
}

/** Wer schon Seeder war, bevor es den Weg ohne Brücke gab, wird einmal gefragt. */
@Composable
fun DirectAsk(way: JSONObject, modifier: Modifier = Modifier) {
    val m = way.sub("mesh")
    var done by remember { mutableStateOf(false) }
    if (done || m.length() == 0 || m.optBoolean("asked") || way.optString("role") != "seed" || way.optBoolean("always") || way.optBoolean("viewer")) return
    val set = { v: String ->
        done = true
        work {
            Cfg.set("seed_direct" to v)?.let {
                done = false
                Store.say(it)
            }
        }
    }
    Card(modifier, on = true) {
        T("Auch ohne Brücke abgeben?", 15f, 600)
        Hint("Andere LBRY Oxide können jetzt direkt bei dir laden, auch wenn dein Router zu ist. Dein Node trägt dafür deine vollständigen Videos mit deiner IP-Adresse ins LBRY-Netz ein, wie jeder LBRY-Seeder.", Modifier.padding(top = 6.dp, bottom = 4.dp))
        Btn("Ja, direkt abgeben", c = pal.ac) { set("1") }
        Btn("Nein, nur über eine Brücke") { set("0") }
    }
}

@Composable
private fun ColumnScope.Ways() {
    val p = pal
    val seed = Net.role == "seed"
    Card(Modifier.padding(top = 14.dp)) {
        T("Nur mit iroh", 14f, 600)
        listOf(
            "Auch hinter Mobilfunk oder CGNAT kannst du Blobs abgeben. Dein Node baut die Verbindung selbst nach außen auf, du brauchst keine Portfreigabe.",
            "Man findet dich über deine ID, nicht über deine IP-Adresse. Die ID bleibt gleich, auch wenn sich deine Adresse ändert.",
            "Iroh sucht einen direkten Weg zwischen beiden Seiten. Zu einer Brücke geht es notfalls über einen Relay-Server, Videos von Node zu Node gehen nur direkt.",
            "Jede Verbindung ist verschlüsselt, und beide Seiten prüfen sich gegenseitig an ihrer ID.", "Dein Node sucht Brücken selbst und hält bis zu drei, damit nicht alles an einer hängt.",
        ).forEach { Bullet(tr(it)) }
        Hint("Was iroh nicht ändert: Die Brücke sieht weiter, welche Blobs du anbietest, und bei „Direkt“ sieht das Gegenüber deine IP-Adresse. Zum Finden und als Relay nutzt iroh Server von n0, die den Inhalt aber nicht lesen können.", Modifier.padding(top = 8.dp))
    }
    Sec("Direkte Wege", 20.dp)
    WAYS.filter { !it.seeder || seed }.forEach { w ->
        val always = w.seeder && seed && Net.way.optBoolean("always")
        val live = !w.seeder || seed && !always
        WayRow(w.name, w.text, if (live) w.warn else if (always) "Du nutzt immer eine Brücke." else "Nur in der Rolle Seeder", live) {
            Toggle(live && Cfg[w.key] == "1", w.name, live = live) { v -> work { Cfg.set(w.key to if (v) "1" else "0")?.let { Store.say(it) } } }
        }
    }
    Sec("Verzeichnis", 12.dp)
    WayRow("Verzeichnis", "Du merkst dir, welcher Seeder welche Blobs hat, und sagst anderen, wo sie fragen sollen. Bei einer Brücke ist das immer an.", "Nur in der Rolle Brücke", false) {}
}

@Composable
private fun WayRow(name: String, text: String, tag: String, live: Boolean, end: @Composable () -> Unit) {
    val p = pal
    val a = if (live) 1f else .55f
    Card(Modifier.padding(bottom = 9.dp)) {
        Row {
            Column(Modifier.weight(1f).padding(end = 12.dp)) {
                T(name, 14.5f, 600, p.fg.copy(alpha = a))
                T(text, 13f, 400, p.mut.copy(alpha = a), Modifier.padding(top = 5.dp), lh = 18.5f)
                T(tag, 12f, 400, p.fg.copy(alpha = a), Modifier.padding(top = 8.dp).border(1.dp, p.bd, CircleShape).padding(10.dp, 5.dp))
            }
            end()
        }
    }
}

@Composable
private fun Bullet(s: String, n: String = "•", rich: AnnotatedString? = null) {
    val p = pal
    Row(Modifier.padding(top = 8.dp)) {
        T(n, 13.5f, 400, p.mut, Modifier.width(18.dp), raw = true)
        if (rich != null) Rich(rich) else T(s, 13.5f, 400, lh = 19.5f, raw = true)
    }
}

@Composable
private fun Rich(s: AnnotatedString, modifier: Modifier = Modifier) = androidx.compose.foundation.text.BasicText(s, modifier, style = look(13.5f, 400, pal.fg, lh = 19.5f))

@Composable
private fun rich(l: List<String>): AnnotatedString = buildAnnotatedString {
    l.forEachIndexed { i, s ->
        if (i > 0) append(" ")
        if (s.startsWith("*")) withStyle(SpanStyle(fontWeight = FontWeight.W600)) { append(tr(s.drop(1))) } else append(tr(s))
    }
}

/* ---- Einstellungen als Seeder ---- */

@Composable
private fun ColumnScope.SeedSet() {
    var id by remember { mutableStateOf(Cfg.raw("bridge_id")) }
    var mb by remember { mutableStateOf(Cfg["seed_mb_day"].ifEmpty { "2048" }) }
    var scope by remember { mutableStateOf(Cfg["seed_scope"].ifEmpty { "angeboten" }) }
    var msg by remember { mutableStateOf("") }
    LaunchedEffect(Unit) { try { Cfg.pull() } catch (e: Exception) { } }
    T("ID einer festen Brücke (optional)", 13.5f, 400, modifier = Modifier.padding(top = 16.dp, bottom = 7.dp))
    Field(id, "leer lassen = Brücken selbst suchen", Modifier.fillMaxWidth()) { id = it.take(120) }
    T("Was meldest du der Brücke?", 13.5f, 400, modifier = Modifier.padding(top = 16.dp, bottom = 7.dp))
    Choice(listOf("angeboten" to "Alles, was ich anbiete (Standard)", "uploads" to "Nur meine eigenen Uploads", "alles" to "Jeden Blob im Ordner"), scope) { scope = it }
    Hint("Die Brücke sieht nur diese Liste. „Was ich anbiete“ ist alles außer den Streams, die du vom Anbieten ausgenommen hast.", Modifier.padding(top = 7.dp))
    T("Höchstens so viele MB pro Tag abgeben (0 = unbegrenzt)", 13.5f, 400, modifier = Modifier.padding(top = 16.dp, bottom = 7.dp), lh = 18f)
    Field(mb, "", Modifier.width(140.dp), number = true) { mb = it }
    Btn("Speichern", Modifier.padding(top = 10.dp), main = true) {
        val i = id.trim().lowercase()
        if (i.isNotEmpty() && !Regex("[0-9a-f]{64}(@.+)?").matches(i)) msg = "Die ID hat 64 Zeichen (0-9, a-f)" else work {
            msg = "speichere …"
            msg = Cfg.set("bridge_id" to i, "seed_mb_day" to "${max(0L, mb.toLongOrNull() ?: 0)}", "seed_scope" to scope) ?: "gespeichert, wird umgeschaltet"
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
}

/* ---- Hilfe ---- */

@Composable
private fun ColumnScope.Help() {
    val p = pal
    T("Was willst du tun?", 13.5f, 600, modifier = Modifier.padding(top = 16.dp))
    listOf(
        "Ich will meine Videos von zuhause anbieten." to "Wähle „Seeder“. Den Weg sucht dein Node selbst: Ist dein Port offen, laden alle direkt bei dir. Ist er zu, laden andere LBRY Oxide trotzdem direkt bei dir, und für die übrigen LBRY-Apps sucht dein Node eine Brücke. Ändert sich das später, wechselt er von allein.",
        "Meine IP-Adresse soll nicht bei meinen Videos stehen." to "Schalte bei „Seeder“ die Option „Immer über eine Brücke“ ein. Dann sieht sie der Betreiber der Brücke, aber nicht jeder, der dein Video lädt. Dein Node nimmt weiter am LBRY-Netz teil und ist dort als Teilnehmer sichtbar, nur nicht als Anbieter deiner Videos.",
        "Ich will auf keinen Fall eine Brücke." to "Wähle „Nur direkt“. Das klappt nur, wenn dein Port von außen offen ist.", "Ich will nur schauen und nichts abgeben." to "Wähle unter „Mitmachen“ den Punkt „Nur zuschauen“.",
        "Soll ich selbst eine Brücke betreiben?" to "Nur wenn du das willst. Für deine eigenen Videos brauchst du keine. Eine Brücke reicht Daten anderer weiter, und nach außen steht dabei deine IP-Adresse. Mit „Nur Eingeladene“ nutzen sie nur Geräte, die du einträgst, zum Beispiel dein Node zuhause.",
    ).forEach { (a, b) -> Rich(rich(listOf("*$a", b)), Modifier.padding(top = 10.dp)) }
    T("So läuft eine Brücke", 13.5f, 600, modifier = Modifier.padding(top = 18.dp, bottom = 9.dp))
    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        listOf(
            "Erreichbar sein" to "Dein Node braucht eine öffentliche Adresse oder einen offenen Port.", "Seeder melden sich" to "Nodes hinter Router oder Mobilfunk verbinden sich mit deiner Brücke.",
            "Brücke liefert aus" to "Sie gibt deren Blobs an LBRY-Apps weiter.",
        ).forEachIndexed { i, (a, b) ->
            Column(Modifier.weight(1f).fillMaxHeight().clip(RoundedCornerShape(12.dp)).background(p.card).border(1.dp, p.bd, RoundedCornerShape(12.dp)).padding(9.dp)) {
                Box(Modifier.size(22.dp).background(p.ac, CircleShape), Alignment.Center) { T("${i + 1}", 12f, 600, if (p.dark) Color(0xff06110e) else Color.White, raw = true) }
                T(a, 13f, 500, modifier = Modifier.padding(top = 7.dp), lh = 17f)
                T(b, 11.5f, 400, p.mut, Modifier.padding(top = 5.dp), lh = 15.5f)
            }
        }
    }
    Hint(
        "Diese Brücke leitet Daten für dich weiter. Der Betreiber sieht deine IP-Adresse, welche Blobs du hast und wie viel Daten du überträgst, und speichert IP-Adresse und Datenmenge für eine begrenzte Zeit. Er kann dich sperren, auch wenn du mehrfach falsche Daten lieferst. Gib nur Inhalte frei, die du verbreiten darfst.",
        Modifier.padding(top = 14.dp),
    )
    Info("Ausführlich: Was passiert hier genau?", true) {
        NET_HELP.forEach { (k, l) ->
            when (k) {
                "h" -> T(l[0], 15f, 600, modifier = Modifier.padding(top = 18.dp))
                "p" -> Rich(rich(l), Modifier.padding(top = 8.dp))
                else -> Bullet("", if (k == "l") "•" else "$k.", rich(l))
            }
        }
    }
}

/* ---- Netzgröße ---- */

@Composable
private fun ColumnScope.NetSize() {
    val p = pal
    var days by remember { mutableIntStateOf(7) }
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var at by remember { mutableIntStateOf(-1) }
    var now by remember { mutableStateOf(0L) }
    Poll(300_000, days) { j = Api.get("/api/netsize/history?days=$days", 15_000) }
    Poll(10_000) { now = Api.get("/api/status", 6_000).optLong("netsize") }
    val x = j
    val pts = x?.rows("points")?.map { it.optLong(0) to it.optDouble(1) } ?: emptyList()
    val have = x != null && x.optLong("count") > 0
    val live = if (now > 0) now else x?.optLong("now") ?: 0
    Card {
        Row(Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(p.soft).padding(4.dp)) {
            listOf(1 to "24 Std", 7 to "7 Tage", 30 to "30 Tage", 0 to "Alles").forEach { (d, n) ->
                T(n, 13f, 500, if (d == days) p.fg else p.mut, Modifier.weight(1f).tap { days = d; at = -1 }.padding(2.dp, 9.dp), align = TextAlign.Center, max = 1)
            }
        }
        val v = pts.getOrNull(at)
        Row(Modifier.fillMaxWidth().padding(top = 16.dp), verticalAlignment = Alignment.Bottom) {
            T(if (!have && live <= 0) "–" else "≈ " + nf(v?.second?.toLong() ?: live), 25f, 600, ls = -.02f, raw = true, modifier = Modifier.weight(1f))
            T(v?.let { stamp(it.first) } ?: tr("jetzt"), 12.5f, 400, p.mut, raw = true)
        }
        Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            T("Nodes im Netz (Schätzung)", 12.5f, 400, p.mut, Modifier.weight(1f))
            pts.lastOrNull()?.let { l ->
                val q = pts.lastOrNull { it.first <= l.first - 86400 + 1800 }?.second ?: 0.0
                if (q > 0) {
                    val c = (live - q) / q * 100
                    T(if (abs(c) < .5) "≈ " + tr("wie gestern") else (if (c > 0) "▲ " else "▼ ") + num(abs(c), if (abs(c) < 10) 1 else 0) + " % " + tr("zu gestern"), 12f, 600, if (abs(c) < .5) p.mut else if (c < 0) BAD else p.ac, raw = true)
                }
            }
        }
        val avg = if (pts.isEmpty()) 0.0 else pts.sumOf { it.second } / pts.size
        if (pts.size >= 2) Curve(pts, avg, at) { at = it }
        Row(Modifier.fillMaxWidth().padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
            val val0 = { d: Double -> if (d > 0) nf(Math.round(d)) else "–" }
            listOf(val0(avg) to "Schnitt", val0(x?.optDouble("max7", 0.0) ?: 0.0) to "Spitze 7 Tage", val0(x?.optDouble("peak", 0.0) ?: 0.0) to "Rekord").forEach { (a, b) ->
                Column(Modifier.weight(1f).clip(RoundedCornerShape(10.dp)).background(p.soft).padding(11.dp, 10.dp)) {
                    T(a, 14f, 600, raw = true)
                    T(b, 11.5f, 400, p.mut, Modifier.padding(top = 7.dp), max = 1)
                }
            }
        }
    }
    Hint(if (have) tr("Seit") + " " + day(x!!.optLong("first")) + " · " + nf(x.optLong("count")) + " " + tr("Messwerte, eine pro Stunde. Es ist eine Schätzung und schwankt.") else tr("Noch keine Messwerte. Die erste Stundenzeile kommt kurz nach dem Start."), Modifier.padding(top = 8.dp), raw = true)
}

/** Kurve mit Durchschnitt und Höchstwert. Mit dem Finger lässt sich jeder Messwert ablesen. */
@Composable
private fun Curve(pts: List<Pair<Long, Double>>, avg: Double, at: Int, pick: (Int) -> Unit) {
    val p = pal
    val pen = rememberTextMeasurer()
    val t0 = pts.first().first
    val t1 = pts.last().first
    val mn = pts.minOf { it.second }
    val mx = pts.maxOf { it.second }
    val lo = max(0.0, min(mn, avg) * .97)
    val hi = max(lo + 1, max(mx, avg) * 1.03)
    val say = tr("Schnitt") + " " + nf(Math.round(avg))
    val a = stamp(t0)
    val z = tr("jetzt")
    Canvas(
        Modifier.padding(top = 12.dp).fillMaxWidth().height(150.dp).pointerInput(pts) {
            val near = { x: Float -> val t = t0 + (t1 - t0) * (x / size.width).toDouble(); pts.indices.minBy { abs(pts[it].first - t) } }
            awaitEachGesture {
                val d = awaitFirstDown()
                pick(near(d.position.x))
                val s = awaitHorizontalTouchSlopOrCancellation(d.id) { c, _ -> c.consume() }
                if (s != null) horizontalDrag(s.id) { pick(near(it.position.x)); it.consume() }
                pick(-1)
            }
        },
    ) {
        val e = 6.dp.toPx()
        val low = size.height - 20.dp.toPx()
        val px = { t: Long -> e + (size.width - 2 * e) * (t - t0) / max(1L, t1 - t0) }
        val py = { v: Double -> (low - (low - e) * (v - lo) / (hi - lo)).toFloat() }
        val line = Path()
        pts.forEachIndexed { i, (t, v) ->
            if (i == 0) line.moveTo(px(t), py(v)) else {
                val x0 = px(pts[i - 1].first)
                val c = (x0 + px(t)) / 2
                line.cubicTo(c, py(pts[i - 1].second), c, py(v), px(t), py(v))
            }
        }
        val area = Path().apply { addPath(line); lineTo(px(t1), low); lineTo(px(t0), low); close() }
        drawPath(area, Brush.verticalGradient(listOf(p.ac.copy(alpha = .38f), p.ac.copy(alpha = 0f)), 0f, low))
        val ay = py(avg)
        drawLine(p.mut.copy(alpha = .7f), Offset(e, ay), Offset(size.width - e, ay), 1.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 4.dp.toPx())))
        val m = pen.measure(say, look(10f, 400, p.mut))
        drawText(m, topLeft = Offset(size.width - e - m.size.width, max(0f, ay - m.size.height - 2.dp.toPx())))
        drawPath(line, p.ac, style = Stroke(2.2.dp.toPx()))
        pts.maxBy { it.second }.let { drawCircle(Color(0xfff4b740), 3.3.dp.toPx(), Offset(px(it.first), py(it.second))) }
        val s = pts.getOrNull(at) ?: pts.last()
        val o = Offset(px(s.first), py(s.second))
        if (at >= 0) drawLine(p.fg.copy(alpha = .35f), Offset(o.x, 4.dp.toPx()), Offset(o.x, low), 1.dp.toPx())
        drawCircle(p.card, 4.5.dp.toPx(), o)
        drawCircle(p.ac, 4.5.dp.toPx(), o, style = Stroke(2.5.dp.toPx()))
        drawText(pen.measure(a, look(10f, 400, p.mut)), topLeft = Offset(e, low + 5.dp.toPx()))
        val zz = pen.measure(z, look(10f, 400, p.mut))
        drawText(zz, topLeft = Offset(size.width - e - zz.size.width, low + 5.dp.toPx()))
    }
}

/* ---- Anonym-Modus ---- */

@Composable
private fun ColumnScope.Anon() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var want by remember { mutableStateOf(false) }
    var socks by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    val load: suspend () -> Unit = {
        val x = Api.get("/api/anon", 8_000)
        if (j == null) {
            want = x.optBoolean("want")
            socks = x.optString("socks")
        }
        j = x
    }
    Poll(15_000) { load() }
    Hint("Alle ausgehenden Verbindungen laufen über Tor (SOCKS5). Geht der Proxy nicht, geht gar nichts raus. Es gibt keinen Rückfall auf eine direkte Verbindung.")
    val x = j ?: return
    val s = x.optString("socks")
    T(if (x.optBoolean("on")) (if (x.optBoolean("proxy_ok")) "🧅 " + tr("An. Proxy erreichbar") + " ($s)" else "⚠ " + tr("An. Proxy nicht erreichbar") + " ($s): " + x.optString("proxy_err")) else tr("Aus"), 14f, 600, p.mut, Modifier.padding(top = 10.dp), raw = true, lh = 19f)
    if (x.optBoolean("restart")) T("⟳ " + tr("Änderung wirkt nach einem Neustart des Nodes."), 13.5f, 400, BAD, Modifier.padding(top = 8.dp), raw = true, lh = 19f)
    Tick(want, "Anonym-Modus", Modifier.padding(top = 4.dp)) { want = it }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Field(socks, "SOCKS5", Modifier.weight(1f)) { socks = it }
        Btn("Speichern", c = p.fg) { work { msg = Cfg.set("anon_socks" to socks.trim(), "anon_mode" to if (want) "1" else "0") ?: "gespeichert"; load() } }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 6.dp))
    Info("Was geschützt ist, und was nicht") {
        listOf(
            "✔" to "Verbindungen zu Hubs, Peers, Reflektoren und Webseiten gehen über Tor. Namen löst Tor auf (kein DNS-Leck).",
            "✔" to "Aus: DHT, Portfreigabe (UPnP), Feed, Brücke, Marktankündigungen, Handel (KDF), Seeding und eingehende Verbindungen.",
            "✘" to "Tor selbst ist nicht dabei: Du musst Tor starten (zum Beispiel das Tor Expert Bundle oder den Tor Browser, dann ist der Port 9050 oder 9150).",
            "✘" to "Alles auf der Blockchain ist öffentlich (Veröffentlichungen, Zahlungen, Likes mit LBC).",
            "✘" to "Der Betreiber des Tor-Ausgangs sieht unverschlüsselten Verkehr (zum Beispiel Hub-Abfragen). Wer beide Enden beobachtet, kann Zeiten abgleichen.",
            "✘" to "Spuren auf diesem Gerät bleiben (Browser-Speicher, Verlauf, Weiterschauen).", "⚠" to "Ohne DHT gibt es weniger Quellen: geladen wird nur von Hubs und Reflektoren. Es kann sein, dass nicht jedes Video lädt.",
            "⚠" to "Am besten schützt ein System, das nur über Tor ins Netz kommt. Getestet nur mit einem lokalen Test-Proxy, nicht mit echtem Tor.",
        ).forEach { (a, b) -> Bullet(tr(b), a) }
    }
}

/* ---- Netz-Gewicht ---- */

@Composable
private fun ColumnScope.Census() {
    val p = pal
    var info by remember { mutableStateOf(false) }
    var me by remember { mutableStateOf<JSONObject?>(null) }
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var msg by remember { mutableStateOf("") }
    Poll(60_000) { Api.get("/api/census/me", 15_000).let { if (it.optBoolean("ok")) me = it } }
    Poll(if (j?.optBoolean("running") == true) 2_000 else 15_000, j?.optBoolean("running")) { j = Api.get("/api/census", 10_000) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) { Sec("Netz-Gewicht der Nodes") }
        T("i", 15f, 600, p.fg, Modifier.tap { info = !info }.padding(16.dp, 12.dp), raw = true)
    }
    if (info) Card(Modifier.padding(bottom = 10.dp)) {
        T("Was ist das?", 13.5f, 600)
        listOf(
            "Das Netz hält LBRY-Inhalte verteilt auf vielen Nodes. Damit man sieht, wie viel wo liegt und was fehlt, werden alle Streams nach ihrem Hash in 4096 Fächer (000 bis fff) einsortiert. Jedes Fach enthält etwa gleich viele Streams, rund 10.580.",
            "Anteil am Gesamtbestand: deine belegten Bytes gegen etwa 9,4 PB (geschätzt, nicht gemessen). 100 % wäre eine Kopie von allem.", "Belegt: der Platz, den dein Node jetzt nutzt.",
            "Vollständige Streams: Streams, bei denen alle Teile da sind. Nur diese zählen für die Karte.",
            "Fächer mit mindestens einem Stream: in wie vielen der 4096 Fächer du etwas hältst. Das zeigt die Streuung, nicht, wie viel vom Inhalt du abdeckst.",
            "Karte und Fach-Abfrage: ein Kästchen je Fach, dunkler heißt mehr Streams von dir. Die Prozentzahl je Fach zählt Streams, nicht Bytes.",
            "Netz jetzt auswerten: fragt die anderen Nodes, die mitmachen, nach ihren Kennzahlen und zählt zusammen. So sieht man, welche Fächer niemand oder nur ein Node hält.",
            "Alle Angaben sind selbst gemeldet und nicht geprüft.",
        ).forEach { Hint(it, Modifier.padding(top = 7.dp)) }
    }
    Hint("Hier siehst du, wie viel LBRY-Inhalt dein Handy hält, und kannst das Netz auswerten. Dein Handy meldet sich dabei nicht selbst.")
    T("Dein Node", 18f, 600, modifier = Modifier.padding(top = 18.dp, bottom = 4.dp))
    me?.let { m ->
        val pc = m.optLong("bytes") / 9.4e15 * 100
        val held = m.optInt("held")
        val all = max(1, m.optInt("total", 4096))
        Kv("Anteil am Gesamtbestand (geschätzt)", "≈ " + num(pc, if (pc < .01) 4 else 2) + " %")
        Kv("belegt", sz(m.optLong("bytes")))
        Kv("vollständige Streams", nf(m.optLong("complete")))
        Kv("Bereiche mit mindestens einem Stream", "$held / $all (" + num(held * 100.0 / all, 1) + " %)")
        Hint("Gerechnet gegen etwa 9,4 PB, die Hochrechnung aus unserer Messung vom 28. November (43,3 Millionen Streams). Eine volle Kopie von allem wären 100 %.", Modifier.padding(top = 4.dp))
        Info("Einzelne Fächer anzeigen") { Shelves(m) }
    }
    val x = j
    val run = x?.optBoolean("running") == true
    Btn("Netz jetzt auswerten", c = p.fg, live = !run) {
        work {
            msg = "Auswertung läuft … (das kann ein paar Minuten dauern)"
            Api.post("/api/census/run").let { if (!it.optBoolean("ok")) msg = it.optString("error").ifEmpty { "Fehler" } }
            delay(2_000)
            j = Api.get("/api/census", 10_000)
        }
    }
    val say = if (!run) msg.takeIf { it.isNotEmpty() && x?.has("at") != true } ?: "" else when (x?.optInt("phase")) {
        1 -> if (german) "Suche Nodes im Netz …" else "Searching the network for nodes …"
        2 -> if (german) "Abgefragt: ${x.optInt("done")} von ${x.optInt("total")} Adressen, ${x.optInt("got")} Berichte erhalten (höchstens etwa 2,5 Min.)" else "Asked ${x.optInt("done")} of ${x.optInt("total")} addresses, ${x.optInt("got")} reports received (max. about 2.5 min)"
        else -> tr("Auswertung läuft … (das kann ein paar Minuten dauern)")
    }
    if (say.isNotEmpty()) Hint(tr(say), raw = true)
    if (x == null) return
    if (x.optBoolean("none") || !x.has("nodes")) {
        if (!run) Empty("Noch keine Auswertung.", Modifier.padding(top = 8.dp))
        return
    }
    Hint(tr("Stand") + ": " + stamp(x.optLong("at")), Modifier.padding(top = 8.dp), raw = true)
    Kv("Nodes", nf(x.optLong("nodes")))
    Kv("Streams", nf(x.optLong("streams")))
    Kv("belegt", sz(x.optLong("bytes")))
    Kv("Median je Node", sz(x.optLong("median_bytes")))
    val sh = x.sub("shards")
    Hint("Abdeckung der 4096 Bereiche:", Modifier.padding(top = 10.dp))
    Kv("ohne Node", nf(sh.optLong("zero")))
    Kv("1 Node", nf(sh.optLong("one")))
    Kv("2 Nodes", nf(sh.optLong("two")))
    Kv("3 oder mehr", nf(sh.optLong("three_plus")))
    val l = x.list("list").take(10)
    if (l.isNotEmpty()) Hint("Die schwersten Nodes", Modifier.padding(top = 10.dp))
    l.forEach { Kv(it.optString("addr") + "  " + it.optString("ver"), sz(it.optLong("bytes")) + " · " + nf(it.optLong("streams"))) }
}

@Composable
private fun ColumnScope.Shelves(m: JSONObject) {
    val p = pal
    val hx = m.optString("cover")
    val v = remember(hx) { IntArray(4096) { i -> hx.substring(min(hx.length, i * 2), min(hx.length, i * 2 + 2)).toIntOrNull(16) ?: 0 } }
    val mx = min(6, max(1, m.optInt("max")))
    var q by remember { mutableStateOf("") }
    Canvas(Modifier.padding(top = 6.dp).size(300.dp).clip(RoundedCornerShape(6.dp))) {
        val c = size.width / 64
        for (i in 0 until 4096) drawRect(if (v[i] > 0) Color(0xff108c5a).copy(alpha = .25f + .75f * min(1f, v[i].toFloat() / mx)) else p.mut.copy(alpha = .15f), Offset(i % 64 * c, i / 64 * c), Size(c, c))
    }
    Hint("Jedes Kästchen ist ein Bereich (000 bis fff), von links oben nach rechts unten. Je dunkler, desto mehr Streams.", Modifier.padding(top = 6.dp))
    val per = 43342368 / 4096.0
    val say = { i: Int -> val pc = v[i] * 100 / per; i.toString(16).padStart(3, '0') + ": ${v[i]} " + tr("von ca.") + " ${Math.round(per)} (" + num(pc, if (pc < .1) 3 else 2) + " %)" }
    val top = remember(hx) { v.indices.filter { v[it] > 0 }.sortedByDescending { v[it] }.take(15) }
    if (top.isNotEmpty()) T("Deine vollsten Fächer", 13.5f, 600, modifier = Modifier.padding(top = 10.dp))
    top.forEach { Hint(say(it), Modifier.padding(top = 3.dp), raw = true) }
    Field(q, "Fach nachsehen (000 bis fff)", Modifier.padding(top = 10.dp).fillMaxWidth()) { q = it.trim().lowercase().take(3) }
    if (q.isNotEmpty()) Hint(q.takeIf { it.length == 3 }?.toIntOrNull(16)?.let(say) ?: tr("Bitte drei Zeichen von 0 bis f"), Modifier.padding(top = 5.dp), raw = true)
}
