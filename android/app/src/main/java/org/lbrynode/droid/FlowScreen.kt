package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.TimeZone
import kotlin.math.max

/** Seite „Datenverkehr“ */
@Composable
fun FlowScreen() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    Poll(2_000) { Api.get("/api/traffic", 8_000).let { if (it.optBoolean("ok")) j = it } }
    Page {
        NodeTabs()
        Sec("Datenverkehr")
        val d = j ?: return@Page Hint("lade …")
        val rate = d.sub("rate")
        Hint(tr("Jetzt") + " (" + tr("Durchschnitt der letzten 10 Sekunden") + ")", raw = true)
        Row(Modifier.fillMaxWidth().padding(top = 6.dp, bottom = 8.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
            listOf(Triple("↑", "tx", "gesendet"), Triple("↓", "rx", "geladen"), Triple("Web", "web", "Oberfläche")).forEach { (a, k, n) ->
                val v = rate.optLong(k)
                Column(Modifier.weight(1f).clip(RoundedCornerShape(12.dp)).background(p.card).border(1.dp, p.bd, RoundedCornerShape(12.dp)).padding(11.dp, 9.dp)) {
                    T(a + " " + tr(n), 12.5f, 400, p.mut, max = 1, raw = true)
                    T(sz(v) + "/s", 14.5f, 700, modifier = Modifier.padding(top = 4.dp), max = 1, raw = true)
                    T(num(v * 8 / 1e6, if (v * 8 >= 1e7) 0 else 1) + " Mbit/s", 12.5f, 400, p.mut, Modifier.padding(top = 3.dp), max = 1, raw = true)
                }
            }
        }
        val year = Calendar.getInstance(TimeZone.getTimeZone("UTC")).get(Calendar.YEAR).toString()
        val sum = { a: Long, b: Long, c: Long -> listOf(sz(a), sz(b), sz(c), sz(a + b + c)) }
        val part = { o: JSONObject -> sum(o.optLong("tx"), o.optLong("rx"), o.optLong("web")) }
        val yr = d.rows("years").firstOrNull { it.optString(0) == year }
        Table(
            listOf("Zeitraum", "↑", "↓", "Web", "Summe"),
            listOf(
                listOf(tr("Heute")) + part(d.sub("today")), listOf(tr("Dieser Monat")) + part(d.sub("month")),
                listOf(tr("Dieses Jahr")) + sum(yr?.optLong(1) ?: 0, yr?.optLong(2) ?: 0, yr?.optLong(3) ?: 0), listOf(tr("Gesamt")) + part(d.sub("total")),
            ),
            listOf(1.55f, 1f, 1f, 1f, 1.1f), 4,
        )
        Line()
        Hint("↑ " + tr("gesendet an andere Nodes") + " · ↓ " + tr("von anderen Nodes geladen") + " · Web = " + tr("an die Oberfläche und Gäste ausgeliefert") + " · " + tr("seit") + " " + day(d.optLong("since")), Modifier.padding(top = 8.dp), raw = true)
        val mode = Prefs.get("trmode", "days")
        Pick(listOf("days" to "Pro Tag", "months" to "Pro Monat", "years" to "Pro Jahr"), mode) { Prefs.set("trmode", it) }
        val l = d.rows(mode).reversed()
        val mx = max(1L, l.maxOfOrNull { it.optLong(1) + it.optLong(2) + it.optLong(3) } ?: 1)
        Table(listOf(if (mode == "days") "Tag (UTC)" else if (mode == "months") "Monat (UTC)" else "Jahr (UTC)", "↑", "↓", "Web"), l.take(31).map { listOf(it.optString(0), sz(it.optLong(1)), sz(it.optLong(2)), sz(it.optLong(3))) }, listOf(1.4f, 1f, 1f, 1f))
        if (l.size > 1) Bars(l.take(31).reversed().map { (it.optLong(1) + it.optLong(2) + it.optLong(3)).toFloat() / mx })
        Hint(tr("Letzte 48 Stunden") + " (↑ " + tr("oben") + ", ↓ " + tr("unten") + ")", Modifier.padding(top = 14.dp), raw = true)
        Hours(d)
        Served()
        val cn = d.list("conns")
        val cnt = { k: String -> cn.count { it.optString("k") == k } }
        val kind = mapOf("in" to "Eingehend", "out" to "Wir laden", "web" to "Oberfläche")
        Fold(tr("Offene Verbindungen") + ": ${cn.size} (" + tr("Eingehend") + " ${cnt("in")} · " + tr("Wir laden") + " ${cnt("out")} · " + tr("Oberfläche") + " ${cnt("web")})") {
            if (cn.isEmpty()) Hint("keine offen") else Table(
                listOf("Art", "Adresse", "Dauer", "↑", "↓"),
                cn.take(40).map { listOf(tr(kind[it.optString("k")] ?: it.optString("k")), it.optString("a"), span(it.optLong("age")), sz(it.optLong("tx")), sz(it.optLong("rx"))) }, listOf(1.1f, 1.7f, .8f, 1f, 1f),
            )
        }
        Fold(tr("Peers") + " (${d.optInt("peer_n")}, " + tr("die größten 50") + ")") {
            Table(
                listOf("Adresse", "↑", "↓", "Blobs ↑/↓", "zuletzt"),
                d.list("peers").map { listOf(it.optString("ip"), sz(it.optLong("tx")), sz(it.optLong("rx")), "${it.optLong("tb")} / ${it.optLong("rb")}", span(max(0L, d.optLong("now") - it.optLong("last")))) }, listOf(1.7f, 1f, 1f, 1.1f, .9f),
            )
        }
        Hint("Gezählt werden Blob-Nutzdaten. Tage und Monate nach UTC. DHT, Wallet-Server und Protokollköpfe sind nicht eingerechnet. Die Werte bleiben über Neustarts erhalten (Datei traffic.dat).", Modifier.padding(top = 8.dp))
    }
}

private fun span(s: Long) = if (s < 60) "$s s" else if (s < 3600) "${s / 60} min" else if (s < 86400) "${s / 3600} h ${s % 3600 / 60} min" else "${s / 86400} d"

/** Auswahl mit gefülltem Feld */
@Composable
private fun Pick(l: List<Pair<String, String>>, on: String, set: (String) -> Unit) {
    val p = pal
    Row(Modifier.padding(top = 12.dp, bottom = 4.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        l.forEach { (k, n) ->
            val s = k == on
            T(n, 14f, if (s) 600 else 400, if (s) (if (p.dark) Color(0xff06110e) else Color.White) else p.mut, Modifier.clip(RoundedCornerShape(9.dp)).background(if (s) p.ac else Color.Transparent).tap { set(k) }.padding(14.dp, 10.dp))
        }
    }
}

@Composable
private fun Bars(v: List<Float>, h: Int = 64) {
    val p = pal
    Canvas(Modifier.padding(vertical = 8.dp).fillMaxWidth().height(h.dp)) {
        if (v.isEmpty()) return@Canvas
        val w = size.width / v.size
        v.forEachIndexed { i, y ->
            val b = if (y > 0) max(2.dp.toPx(), y * (size.height - 3.dp.toPx())) else 1.dp.toPx()
            drawRect(if (y > 0) p.ac else p.mut.copy(alpha = .35f), Offset(i * w + 1.dp.toPx(), size.height - b), Size(max(1f, w - 2.dp.toPx()), b))
        }
    }
}

@Composable
private fun Hours(d: JSONObject) {
    val p = pal
    val hi = d.optLong("now") / 3600
    val m = d.rows("hours").associateBy { it.optLong(0) }
    val l = (0 until 48).map { m[hi - 47 + it] }
    val mx = max(1L, l.maxOfOrNull { max(it?.optLong(1) ?: 0, it?.optLong(2) ?: 0) } ?: 1).toFloat()
    Canvas(Modifier.padding(vertical = 8.dp).fillMaxWidth().height(70.dp)) {
        val mid = size.height / 2
        val w = size.width / 48
        drawLine(p.fg.copy(alpha = .3f), Offset(0f, mid), Offset(size.width, mid), 1.dp.toPx())
        l.forEachIndexed { i, x ->
            if (x == null) return@forEachIndexed
            val bar = { v: Long, dn: Boolean, c: Color ->
                if (v > 0) {
                    val h = max(1.dp.toPx(), (mid - 3.dp.toPx()) * v / mx)
                    drawRect(c, Offset(i * w + 1.dp.toPx(), if (dn) mid else mid - h), Size(max(1f, w - 2.dp.toPx()), h))
                }
            }
            bar(x.optLong(1), false, p.ac)
            bar(x.optLong(2), true, p.g2)
        }
    }
}

private class Slot(val name: String, val v: LongArray)

/** Ausgeliefert an andere Nodes: dauerhafter Verlauf nach Stunden, Tagen, Monaten. */
@Composable
private fun ColumnScope.Served() {
    val mode = Prefs.get("srvmode", "d")
    var j by remember { mutableStateOf<JSONObject?>(null) }
    LaunchedEffect(mode == "h") { j = null }
    Poll(20_000, mode == "h") { j = Api.get("/api/served?res=" + if (mode == "h") "h&n=72" else "d&n=800", 10_000) }
    val t = j?.optJSONArray("total")
    Fold(tr("Ausgeliefert an andere Nodes") + if (t == null) "" else ": ${nf(t.optLong(0))} Blobs · ${sz(t.optLong(1))}" + (j?.optLong("since")?.takeIf { it > 0 }?.let { " " + tr("seit") + " " + day(it) } ?: ""), true) {
        Pick(listOf("h" to "Stunden", "d" to "Tage", "m" to "Monate"), mode) { Prefs.set("srvmode", it) }
        val x = j ?: return@Fold Hint("lade …")
        val utc = { f: String, s: Long -> SimpleDateFormat(f, Fmt.loc).apply { timeZone = TimeZone.getTimeZone("UTC") }.format(Date(s * 1000)) }
        val raw = x.rows("rows").associate { r -> r.optLong(0) to LongArray(5) { r.optLong(it + 1) } }
        val now = x.optLong("now")
        val rows = when (mode) {
            "h" -> (0 until 72).map { k -> (now / 3600 - k) * 3600 }.map { Slot(SimpleDateFormat("dd.MM. HH:mm", Fmt.loc).format(Date(it * 1000)), raw[it] ?: LongArray(5)) }
            "d" -> (0 until 60).map { k -> (now / 86400 - k) * 86400 }.map { Slot(utc("dd.MM.yy", it), raw[it] ?: LongArray(5)) }
            else -> raw.entries.groupBy { utc("yyyy-MM", it.key) }.toSortedMap().entries.reversed().map { (k, v) -> Slot(k, LongArray(5) { i -> v.sumOf { it.value[i] } }) }
        }
        val n = if (mode == "m") 24 else if (mode == "d") 30 else 48
        val use = rows.take(n).reversed()
        val mx = max(1L, use.maxOfOrNull { it.v[0] } ?: 1).toFloat()
        Bars(use.map { it.v[0] / mx })
        Hint(if (mode == "h") "Blobs je Stunde, rechts = jetzt" else if (mode == "d") "Blobs je Tag, rechts = heute" else "Blobs je Monat, rechts = dieser Monat")
        Table(
            listOf(if (mode == "h") "Stunde" else if (mode == "d") "Tag (UTC)" else "Monat (UTC)", "Blobs", "Menge", "Peers", "Scanner", "fehlt"),
            rows.take(if (mode == "h") 24 else 14).map { listOf(it.name, nf(it.v[0]), sz(it.v[1]), nf(it.v[2]), nf(it.v[3]), nf(it.v[4])) }, listOf(1.5f, .9f, 1.1f, .8f, .95f, .8f),
        )
        Hint("Peers = echte Verbindungen mit Anfrage, Scanner = Verbindungen ohne Anfrage, fehlt = als nicht vorhanden gemeldet. Der Verlauf wird dauerhaft gespeichert (Datei served.tsv, bis zu 800 Tage).", Modifier.padding(vertical = 8.dp))
    }
}

/* ---- Blobs ---- */

private val KIND = mapOf("timeout" to "Zeitüberschreitung", "hash" to "Hash passt nicht", "missing" to "Peer hat ihn nicht", "busy" to "Peer abgewiesen oder voll", "other" to "Fehler")

@Composable
fun BlobScreen() {
    val p = pal
    var tab by remember { mutableStateOf("live") }
    var j by remember { mutableStateOf<JSONObject?>(null) }
    Poll(3_000) { Api.get("/api/blobs", 8_000).let { if (it.optBoolean("ok")) j = it } }
    LaunchedEffect(Unit) { Lib.pull() }
    val fails = j?.list("failed")?.size ?: 0
    Page {
        NodeTabs()
        Tabs(listOf("live" to "Live", "streams" to "Streams", "index" to "Index", "fail" to tr("Probleme") + if (fails > 0) " $fails" else ""), tab, Modifier.padding(top = 18.dp)) { tab = it }
        j?.let { x ->
            Row(Modifier.padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                listOf(x.list("running").size to "laufen", x.optInt("ok10") to "ok (10 min)", x.optInt("fail10") to "fehlgeschlagen", x.optInt("peers10") to "Peers").forEachIndexed { i, (n, s) ->
                    Row { T("$n ", 13.5f, 700, if (i == 2 && n > 0) BAD else p.fg, raw = true); T(s, 13.5f, 400, p.mut) }
                }
            }
        }
        when (tab) {
            "live" -> Live(j)
            "streams" -> Streams()
            "index" -> Index()
            else -> Fails(j)
        }
    }
}

private fun ago(t: Long, now: Long): String {
    val d = max(0L, now - t)
    if (d < 5) return tr("jetzt")
    val s = if (d < 60) "$d s" else if (d < 3600) "${Math.round(d / 60.0)} min" else "${Math.round(d / 3600.0)} h"
    return if (german) "vor $s" else "$s ago"
}

private fun short(h: String) = if (h.length > 12) h.take(4) + "…" + h.takeLast(4) else h
private fun name(j: JSONObject): String {
    val sd = j.optString("sd")
    return (Lib.all.firstOrNull { it.sd == sd }?.let { Lib.title(it) } ?: short(sd).ifEmpty { "Blob" }) + j.optInt("num", -1).let { if (it >= 0) " · Blob ${it + 1}" else "" }
}

@Composable
private fun BlobRow(c: Color, main: String, sub: String, right: String) {
    val p = pal
    Line()
    Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Dot(c, 8.dp)
        Column(Modifier.weight(1f).padding(horizontal = 10.dp)) {
            T(main, 13.5f, 600, max = 1, raw = true)
            T(sub, 12f, 400, p.mut, Modifier.padding(top = 2.dp), max = 1, raw = true)
        }
        T(right, 12f, 400, p.mut, lh = 16f, raw = true, align = androidx.compose.ui.text.style.TextAlign.End)
    }
}

private val OK = Color(0xff4f9e86)
private val RUN = Color(0xffb99a5b)
private val NO = Color(0xffc9786f)

@Composable
private fun ColumnScope.Live(j: JSONObject?) {
    Sec("Letzte Abrufe", 20.dp)
    val x = j ?: return Hint("…")
    val run = x.list("running")
    val ev = x.list("events")
    if (run.isEmpty() && ev.isEmpty()) return Hint("Noch keine Abrufe seit dem Start.")
    val now = x.optLong("now")
    run.forEach { BlobRow(RUN, name(it), it.optString("peer") + " · " + tr("lädt …"), tr("läuft")) }
    ev.take(40).forEach { e ->
        val ok = e.optBoolean("ok")
        val ms = e.optLong("ms")
        BlobRow(if (ok) OK else NO, name(e), e.optString("peer") + if (ok) "" else " · " + tr(KIND[e.optString("kind")] ?: "Fehler"), (if (ok) sz(e.optLong("bytes")) + " · " else "") + (if (ms >= 1000) num(ms / 1000.0, 1) + " s" else "$ms ms") + "\n" + ago(e.optLong("at"), now))
    }
}

@Composable
private fun ColumnScope.Fails(j: JSONObject?) {
    val p = pal
    Sec("Fehlgeschlagen", 20.dp)
    val l = j?.list("failed") ?: emptyList()
    if (l.isEmpty()) Hint("Nichts fehlgeschlagen.")
    l.forEach { f ->
        val n = f.optInt("tries")
        BlobRow(NO, name(f), f.optString("peer") + " · $n " + tr(if (n == 1) "Versuch" else "Versuche"), tr(KIND[f.optString("kind")] ?: "Fehler") + "\n" + ago(f.optLong("at"), j?.optLong("now") ?: 0))
    }
    Row {
        Btn("Alle erneut versuchen", c = p.ac) { work { Api.post("/api/blobs/retry").optInt("started").let { Store.say(if (it > 0) "$it Download" + (if (it > 1) "s " else " ") + tr("gestartet") else "nichts zu starten") } } }
        Btn("Liste leeren") { work { Api.post("/api/blobs/clear") } }
    }
    Sec("Hilfe")
    listOf(
        "Peer hat ihn nicht:" to "der Blob wird dort nicht angeboten, es wird ein anderer Peer versucht.", "Hash passt nicht:" to "der Blob war defekt und wird verworfen.",
        "Zeitüberschreitung / abgewiesen:" to "der Peer war zu langsam oder voll. Ein erneuter Versuch hilft oft.",
    ).forEach { (a, b) ->
        T(a, 13.5f, 600, modifier = Modifier.padding(top = 6.dp))
        Hint(b, Modifier.padding(top = 2.dp))
    }
}

/** Fertiges öffnen, bei Videos und Ton auch schon während des Ladens. */
private fun see(x: Lib.S) {
    if (x.complete) Lib.open(x) else if (x.have > 0 && Lib.kind(x) in setOf("video", "audio")) Play.open(Lib.item(x)) else Store.say("Noch nicht vollständig")
}

/** Je Stream: welche Blobs da sind, gerade laden, fehlen oder fehlgeschlagen sind. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Streams() {
    val p = pal
    val view = Prefs.get("blview", "bar")
    var maps by remember { mutableStateOf<Map<String, String>>(emptyMap()) }
    var n by remember { mutableStateOf(40) }
    Poll(6_000) {
        Lib.pull()
        val m = HashMap(maps)
        Lib.all.filter { !it.complete }.take(6).forEach { s -> Api.get("/api/blobmap?sd=" + s.sd, 8_000).let { if (it.optBoolean("ok")) m[s.sd] = it.optString("map") } }
        maps = m
    }
    Pick(listOf("bar" to "Balken", "heat" to "Streifen", "ranges" to "Bereiche"), view) { Prefs.set("blview", it) }
    FlowRow(Modifier.padding(vertical = 6.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        listOf(OK to "vorhanden", RUN to "lädt", NO to "fehlgeschlagen", p.mut.copy(alpha = .3f) to "fehlt").forEach { (c, s) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(10.dp).clip(RoundedCornerShape(3.dp)).background(c))
                T(s, 12.5f, 400, p.mut, Modifier.padding(start = 6.dp))
            }
        }
    }
    val l = Lib.all.sortedWith(compareBy<Lib.S> { it.complete }.thenBy { Lib.title(it) })
    if (l.isEmpty()) return Hint(if (Lib.loaded) "Noch keine Streams auf dem Node." else "lade …")
    l.take(n).forEach { x ->
        val map = if (x.complete) "1".repeat(max(1, x.total)) else maps[x.sd] ?: "0".repeat(max(1, x.total))
        val have = map.count { it == '1' }
        val run = map.count { it == 'p' }
        val bad = map.count { it == 'f' }
        Column(Modifier.fillMaxWidth().tap { see(x) }.padding(vertical = 10.dp)) {
            Row {
                T(Lib.title(x) + " · " + sz(x.size), 14f, 500, modifier = Modifier.weight(1f), max = 1, raw = true)
                T(if (x.complete) "✓" else "${100 * have / map.length} %", 13.5f, 600, if (x.complete) OK else p.mut, Modifier.padding(start = 10.dp), raw = true)
            }
            if (view == "heat") Heat(map) else Map1(map, if (view == "ranges") 5 else 10)
            if (view == "ranges" && !x.complete) listOf('1' to "Da", 'p' to "Lädt", 'f' to "Fehlgeschlagen", '0' to "Fehlt").forEach { (c, s) ->
                ranges(map, c).takeIf { it.isNotEmpty() }?.let { T(tr(s) + ": Blob " + it, 12f, 400, if (c == 'f') NO else if (c == 'p') RUN else p.mut, Modifier.padding(top = 4.dp), lh = 16f, raw = true) }
            }
            T(
                if (x.complete) tr("vollständig") + " · ${x.total} Blobs" else "$have " + tr("von") + " ${map.length}" + (if (run > 0) " · $run " + tr("lädt") else "") + if (bad > 0) " · $bad " + tr("fehlgeschlagen") else "",
                12.5f, 400, if (x.complete) OK else p.mut, Modifier.padding(top = 5.dp), raw = true,
            )
            Row {
                if (!x.complete) T("Fehlende nachladen", 13f, 500, p.ac, Modifier.tap { work { Api.post("/api/get/" + x.sd + "?watch=1"); Store.say("gestartet …") } }.padding(0.dp, 8.dp, 16.dp, 4.dp))
                if (x.have > 0) T(if (x.complete) "Abspielen" else "Ansehen", 13f, 500, p.mut, Modifier.tap { see(x) }.padding(0.dp, 8.dp, 16.dp, 4.dp))
            }
        }
        Line()
    }
    if (l.size > n) Btn(tr("Mehr zeigen") + " (${nf(l.size)})") { n += 40 }
}

private fun ranges(m: String, c: Char): String {
    val o = ArrayList<String>()
    var i = 0
    while (i < m.length) {
        var k = i
        while (k < m.length && m[k] == m[i]) k++
        if (m[i] == c) o.add(if (k - i == 1) "$k" else "${i + 1}–$k")
        i = k
    }
    return if (o.size > 8) o.take(8).joinToString(", ") + " … (+${o.size - 8})" else o.joinToString(", ")
}

private fun hue(c: Char, none: Color) = when (c) { '1' -> OK; 'p' -> RUN; 'f' -> NO; else -> none }

@Composable
private fun Map1(m: String, h: Int) {
    val none = pal.mut.copy(alpha = .22f)
    Canvas(Modifier.padding(top = 7.dp).fillMaxWidth().height(h.dp).clip(RoundedCornerShape(5.dp))) {
        var i = 0
        while (i < m.length) {
            var k = i
            while (k < m.length && m[k] == m[i]) k++
            val a = i * size.width / m.length
            val w = (k - i) * size.width / m.length
            drawRect(hue(m[i], none), Offset(a, 0f), Size(if (m[i] == 'p' || m[i] == 'f') max(w, 3.dp.toPx()) else w, size.height))
            i = k
        }
    }
}

@Composable
private fun Heat(m: String) {
    val none = pal.mut.copy(alpha = .22f)
    val n = minOf(60, m.length)
    Canvas(Modifier.padding(top = 7.dp).fillMaxWidth().height(14.dp)) {
        val w = size.width / n
        for (c in 0 until n) {
            val s = m.substring(c * m.length / n, max(c * m.length / n + 1, (c + 1) * m.length / n))
            val ok = s.count { it == '1' }.toFloat() / s.length
            drawRect(if ('f' in s) NO else if ('p' in s) RUN else if (ok > 0) OK.copy(alpha = .25f + .75f * ok) else none, Offset(c * w + .5.dp.toPx(), 0f), Size(max(1f, w - 1.dp.toPx()), size.height))
        }
    }
}

@Composable
private fun ColumnScope.Index() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var v by remember { mutableStateOf<String?>(null) }
    var msg by remember { mutableStateOf("") }
    val load: suspend () -> Unit = { Api.get("/api/blobindex", 8_000).let { if (it.optBoolean("ok")) j = it } }
    Poll(5_000) { load() }
    Sec("Blob-Index", 20.dp)
    Hint("Bei sehr vielen Blobs merkt sich der Node die Liste im Arbeitsspeicher, statt ständig den ganzen Ordner zu lesen. Er schaltet sich selbst ein, sobald die Schwelle erreicht ist.")
    val x = j ?: return
    val s = x.optJSONArray("stat") ?: return
    val min = x.optLong("min")
    val on = s.optInt(0) != 0
    T(
        if (s.optInt(1) != 0) "● " + tr("wird gerade aufgebaut")
        else if (on) "● " + tr("aktiv") + " · ${nf(s.optLong(2))} Blobs · ${sz(s.optLong(3))} · ${nf(s.optLong(4))} " + tr("Stream-Beschreibungen") + s.optLong(6).let { if (it > 0) " · ${nf(it)} " + tr("offene Änderungen") else "" }
        else tr("inaktiv") + " · ${nf(x.optLong("files"))} Blobs · " + tr("schaltet sich ein ab") + " " + nf(min),
        13.5f, 400, modifier = Modifier.padding(top = 10.dp), lh = 19f, raw = true,
    )
    if (on) Hint(tr("Arbeitsspeicher für den Index") + ": ~" + sz(s.optLong(2) * 20), Modifier.padding(top = 4.dp), raw = true)
    val save: () -> Unit = { work { msg = Cfg.set("blob_index_min" to (v ?: "$min")) ?: "gespeichert"; load() } }
    Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        T("Schwelle (Blobs)", 13.5f, 400, modifier = Modifier.padding(end = 10.dp))
        Field(v ?: "$min", "", Modifier.width(120.dp), number = true, done = save) { v = it }
    }
    Row {
        Btn("Speichern", on = save)
        Btn("Jetzt neu abgleichen") { work { Api.post("/api/blobindex/rescan").let { msg = if (it.optBoolean("ok")) it.optString("msg").ifEmpty { "ok" } else it.optString("error").ifEmpty { "Fehler" } }; load() } }
    }
    if (msg.isNotEmpty()) Hint(msg)
    Info("Was bringt das?") {
        Hint("Etwa 20 Byte Arbeitsspeicher pro Blob. Ankündigungen im DHT, die Streams-Liste und die Belegung kommen dann aus dem Index und brauchen keinen Ordner-Scan mehr. Der Index wird in einer Datei gespeichert und alle 6 Stunden mit dem Ordner abgeglichen. Bei wenigen Blobs bleibt er aus, weil er dort nichts bringt.")
    }
}
