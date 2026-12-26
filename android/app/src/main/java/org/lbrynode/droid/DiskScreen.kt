package org.lbrynode.droid

import android.content.Context
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.text.DateFormat
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min

private const val GIB = 1073741824L

/** Seite „Speicher“: Limit, Belegung, Bestandsprüfung, Seltenes, Listen und Laufwerke. */
@Composable
fun DiskScreen() = Page {
    NodeTabs()
    Limit()
    Sec("Was belegt den Speicher?")
    Used()
    Sec("Bestandsprüfung")
    Scrub()
    Sec("Seltenes sichern")
    Keeper()
    Sec("Bestandsliste")
    Inventory()
    Deleted()
    Sec("Externe Speicher")
    Volumes()
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Limit() {
    val p = pal
    Poll(5_000) { Nd.pull() }
    val r = Nd.res
    val now = r.optLong("limit_gb")
    var v by remember { mutableStateOf("") }
    var own by remember { mutableStateOf(false) }
    var msg by remember { mutableStateOf("") }
    LaunchedEffect(now) { if (!own && now > 0) v = now.toString() }
    Sec("Speicherplatz")
    Row {
        T("Speicher-Limit", 14f, 600)
        T(" " + tr("für Blobs (GB)"), 14f, 400, raw = true)
    }
    val save: () -> Unit = {
        val n = v.toDoubleOrNull()?.let { floor(it).toLong() } ?: 0
        if (n < 1) msg = "Bitte eine Zahl ab 1 eingeben" else work {
            msg = "…"
            val j = Api.post("/api/limit/$n")
            if (j.optBoolean("ok")) {
                own = false
                msg = tr("Gespeichert") + ": ${j.optLong("limit_gb")} GB"
                Nd.pull()
            } else msg = j.optString("error").ifEmpty { "Nicht gespeichert" }
        }
    }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(v, "GB", Modifier.width(120.dp), number = true, done = save) { v = it; own = true; msg = "" }
        Btn("Limit setzen", Modifier.padding(start = 12.dp), main = true, on = save)
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 6.dp))
    if (r.has("disk_total")) {
        val other = max(0L, r.optLong("disk_used") - r.optLong("blobs"))
        val rest = r.optLong("reserve")
        val free = max(0L, (r.optLong("disk_total") - other - rest) / GIB)
        if (free >= 1) FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            listOf(25 to "25 %", 50 to "50 %", 75 to "75 %", 100 to "Maximum").forEach { (k, n) ->
                val g = max(1L, free * k / 100)
                T("$n · $g GB", 14f, 400, if (g == now) p.ac else p.mut, Modifier.tap { v = g.toString(); own = true; msg = "Noch nicht gespeichert – „Limit setzen“ drücken" }.padding(vertical = 9.dp), raw = true)
            }
        }
        Hint(
            if (german) "Gemessen: Platte ${sz(r.optLong("disk_total"))}, davon ${sz(other)} von System und anderen Dateien belegt. ${sz(rest)} bleiben immer frei. Du kannst bis zu $free GB für LBRY freigeben."
            else "Measured: disk ${sz(r.optLong("disk_total"))}, of which ${sz(other)} used by the system and other files. ${sz(rest)} always stay free. You can give up to $free GB to LBRY.",
            Modifier.padding(top = 6.dp), raw = true,
        )
        if (r.optBoolean("disk_warning")) DiskWarn(r)
    }
    Tick(Cfg["evict_oldest"] == "1", "Älteste Videos automatisch löschen, wenn das Limit erreicht ist", Modifier.padding(top = 6.dp)) { on ->
        work { Store.say(Cfg.set("evict_oldest" to if (on) "1" else "0") ?: "Gespeichert") }
    }
    Info("Was bedeutet das?") {
        Hint("Statt neue Blobs abzulehnen, werden ganze, vollständig geladene Videos gelöscht, das am längsten veröffentlichte zuerst. Videos, die gerade laden, bleiben geschützt. Achtung: Das gilt auch für eigene Uploads.")
    }
    Info("Hinweis") { Hint("Gilt sofort. Ist die Reflector-Quota größer als das neue Limit, wird sie mit gesenkt. Beim Senken wird nichts sofort gelöscht. Ist „Älteste Videos automatisch löschen“ an, räumt der Node erst auf, wenn neue Blobs ankommen. Sonst nimmt er neue Blobs nicht mehr an, bis wieder Platz ist.") }
}

private class Kept(val name: String, val c: Color, val text: String)

private val PARTS = mapOf(
    "done" to Kept("Fertige Videos und Dateien", Color(0xff4f9e86), "Vollständig geladene Streams. Das ist dein eigentlicher Bestand."),
    "part" to Kept("Unvollständige Downloads", Color(0xff2f7df6), "Blobs von Streams, die noch nicht ganz da sind."),
    "loose" to Kept("Lose Blobs", Color(0xffc9a14f), "Blobs ohne bekannten Stream, zum Beispiel von Reflector-Annahmen oder Streams, deren Beschreibung fehlt."),
    "sd" to Kept("Stream-Beschreibungen", Color(0xff8a6fd1), "Kleine Dateien, die sagen, aus welchen Blobs ein Stream besteht."),
    "export" to Kept("Export-Cache", Color(0xffc9786f), "Zusammengebaute Kopien fertiger Dateien. Werden bei Bedarf neu erzeugt."),
    "uploads" to Kept("Uploads", Color(0xff5fb3d4), "Dateien, die du veröffentlichen willst oder gerade hochlädst."),
    "geo" to Kept("Geo-Datenbank", Color(0xff7a8794), "Ortsangaben für die Weltkugel."),
    "streams" to Kept("Stream-Dateien", Color(0xffa0a86b), "Beschreibungen deiner eigenen Veröffentlichungen."),
    "headers" to Kept("Block-Header", Color(0xff9a7fb5), "Kettenindex für die Prüfung von Zahlungen und Kanälen."),
    "state" to Kept("Listen und Einstellungen", Color(0xff6c757d), "Kleine Arbeitsdateien des Nodes."),
)

@Composable
private fun ColumnScope.Used() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var open by remember { mutableStateOf(setOf<String>()) }
    var msg by remember { mutableStateOf("") }
    val load: suspend () -> Unit = { j = Api.get("/api/storage/map", 60_000).takeIf { it.optBoolean("ok") } ?: j }
    Poll(60_000) { load() }
    val x = j ?: return Hint("lade …")
    val l = x.list("items").filter { it.optLong("bytes") > 0 || it.optLong("count") > 0 }.sortedWith(compareBy<JSONObject> { it.optString("k") != "done" }.thenByDescending { it.optLong("bytes") })
    val tot = max(1L, x.optLong("total"))
    Row(Modifier.fillMaxWidth().height(12.dp).clip(CircleShape).background(p.soft)) {
        l.filter { it.optLong("bytes") > 0 }.forEach { Box(Modifier.fillMaxHeight().weight(max(.0005f, it.optLong("bytes").toFloat() / tot)).background(PARTS[it.optString("k")]?.c ?: p.mut)) }
    }
    l.forEach { i ->
        val k = i.optString("k")
        val m = PARTS[k] ?: Kept(k, p.mut, "")
        val b = i.optLong("bytes")
        val on = k in open
        Row(Modifier.fillMaxWidth().tap { if (k == "done") openArea("videos") else open = if (on) open - k else open + k }.padding(vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(10.dp).clip(RoundedCornerShape(3.dp)).background(m.c))
            T(m.name, 14.5f, 400, modifier = Modifier.weight(1f).padding(start = 13.dp), lh = 18f)
            T(sz(b) + " · " + num(100.0 * b / tot, 1).removeSuffix(".0") + " %", 14f, 600, raw = true)
            T(if (on) "⌄" else "›", 14f, 400, p.mut, Modifier.padding(start = 12.dp), raw = true)
        }
        if (on) {
            Hint(tr(m.text) + i.optLong("count").let { n -> if (n > 0) " (${nf(n)} " + (if (german) (if (n == 1L) "Datei" else "Dateien") else if (n == 1L) "file" else "files") + ")" else "" }, Modifier.padding(start = 23.dp, bottom = 8.dp), raw = true)
            Column(Modifier.padding(start = 23.dp)) {
                when (k) {
                    "part" -> Unfinished { work(load) }
                    "loose" -> Loose({ msg = it }) { work(load) }
                    "export" -> Btn(tr("Cache leeren") + " (" + sz(b) + ")") {
                        Ask.open("Export-Cache leeren? Die Dateien werden bei Bedarf neu zusammengebaut.", "Leeren") {
                            work {
                                val r = Api.post("/api/storage/export/clear")
                                msg = if (r.optBoolean("ok")) nf(r.optLong("files")) + " " + tr("Dateien gelöscht") + " · " + sz(r.optLong("bytes")) else "Fehler"
                                load()
                            }
                        }
                    }
                }
            }
        }
        Line()
    }
    Row(Modifier.fillMaxWidth().padding(vertical = 12.dp)) {
        T("Gesamt", 14.5f, 400, modifier = Modifier.weight(1f).padding(start = 23.dp))
        T(sz(x.optLong("total")), 14f, 600, raw = true)
    }
    Row {
        Btn("Neu messen") { work { msg = "messe … (bei großen Speichern einen Moment)"; load(); msg = "" } }
        Btn("Alle auf-/zuklappen") { open = if (open.isEmpty()) l.map { it.optString("k") }.filter { it != "done" }.toSet() else emptySet() }
    }
    if (msg.isNotEmpty()) Hint(msg)
}

private suspend fun drop(x: Lib.S) = try {
    Api.post("/api/streams/del/" + x.sd + if (x.pin) "?pinned=1" else "").optBoolean("ok")
} catch (e: Exception) {
    false
}

@Composable
private fun ColumnScope.Unfinished(done: () -> Unit) {
    var n by remember { mutableStateOf("") }
    LaunchedEffect(Unit) { Lib.pull() }
    val l = Lib.all.filter { !it.complete }.sortedByDescending { it.size }
    if (l.isEmpty()) return Hint("Nichts vorhanden.", Modifier.padding(bottom = 8.dp))
    val part = l.filter { !it.pin } // Gesichertes lädt der Node von selbst weiter
    if (part.isNotEmpty()) Btn(n.ifEmpty { tr("Alle unvollständigen löschen") + " (${nf(part.size)})" }) {
        Ask.open(tr("Alle unvollständigen Downloads löschen?") + " " + nf(part.size) + " " + tr("Streams, bereits geladene Teile gehen verloren."), "Löschen") {
            work {
                part.forEachIndexed { i, x -> drop(x); n = tr("lösche") + " … ${i + 1}/${part.size}" }
                n = ""
                Lib.pull()
                done()
            }
        }
    }
    l.take(100).forEach { x ->
        Entry2(Lib.title(x), sz(x.size) + " · ${x.pct} % " + tr("geladen")) {
            Btn("Löschen") { Ask.open(tr("Diesen Stream löschen?") + "\n" + Lib.title(x) + if (x.pin) "\n\n" + tr("Achtung: Es ist langfristig gesichert.") else "", "Löschen") { work { drop(x); Lib.pull(); done() } } }
        }
    }
    if (l.size > 100) Hint(tr("… und") + " " + nf(l.size - 100) + " " + tr("weitere. Nutze die Bibliothek."), Modifier.padding(vertical = 8.dp), raw = true)
}

@Composable
private fun ColumnScope.Loose(say: (String) -> Unit, done: () -> Unit) {
    var j by remember { mutableStateOf<JSONObject?>(null) }
    val load: suspend () -> Unit = { j = Api.get("/api/storage/loose?limit=100", 60_000) }
    LaunchedEffect(Unit) { try { load() } catch (e: Exception) { } }
    val x = j ?: return Hint("lade …", Modifier.padding(bottom = 8.dp))
    val n = x.optLong("count")
    val r = x.optLong("reflected")
    val b = x.optLong("bytes")
    if (n <= 0) return Hint("Nichts vorhanden.", Modifier.padding(bottom = 8.dp))
    val run = { body: JSONObject, q: String ->
        Ask.open(q, "Löschen") {
            work {
                val k = Api.post("/api/storage/loose/del", body.toString())
                say(if (k.optBoolean("ok")) nf(k.optLong("blobs")) + " " + tr("Blobs gelöscht") + " · " + sz(k.optLong("bytes")) else k.optString("error").ifEmpty { "Fehler" })
                load()
                done()
            }
        }
    }
    val all = JSONObject().put("all", true)
    if (n > r) Btn(tr("Lose Blobs löschen, nicht vom Reflector") + " (${nf(n - r)})") {
        run(JSONObject().put("all", true).put("keep_reflected", true), tr("Alle losen Blobs löschen, die nicht vom Reflector stammen?") + " " + nf(n - r) + " · " + sz(b - x.optLong("reflected_bytes")))
    }
    if (r > 0) {
        Btn(tr("Alle löschen, auch vom Reflector") + " (${nf(n)})") {
            run(all, tr("Alle losen Blobs löschen?") + " " + nf(n) + " · " + sz(b) + "\n" + tr("Darunter sind") + " " + nf(r) + " " + tr("Blobs, die andere über den Reflector bei dir abgelegt haben. Sie fehlen danach im Angebot deines Nodes."))
        }
        Hint("Mit „Reflector“ gekennzeichnet: Blobs, die andere bei dir abgelegt haben. Ältere Reflector-Blobs aus der Zeit vor dieser Kennzeichnung erkennt der Node nicht.")
    } else Btn(tr("Alle löschen") + " (${nf(n)})") { run(all, tr("Alle losen Blobs löschen?") + " " + nf(n) + " · " + sz(b)) }
    val l = x.list("items")
    l.forEach { i ->
        val h = i.optString("h")
        val age = i.optLong("age")
        val refl = i.optBoolean("r") || i.optInt("r") == 1
        val a = if (age >= 86400) "${age / 86400} " + (if (german) "T" else "d") else if (age >= 3600) "${age / 3600} h" else "${max(1L, age / 60)} min"
        Entry2(h.take(16) + "…", sz(i.optLong("size")) + " · " + tr("seit") + " " + a + if (refl) " · " + tr("Reflector") else "") {
            Btn("Löschen") {
                val go: () -> Unit = { work { Api.post("/api/storage/loose/del", JSONObject().put("hashes", org.json.JSONArray().put(h)).toString()); load(); done() } }
                if (refl) Ask.open("Dieser Blob kam über den Reflector. Wirklich löschen?", "Löschen", go) else go()
            }
        }
    }
    if (n > l.size) Hint("… " + tr("und") + " " + nf(n - l.size) + " " + tr("weitere. Mit den Knöpfen oben löschst du alle auf einmal."), Modifier.padding(vertical = 8.dp), raw = true)
}

private fun long(t: Long) = day(t, DateFormat.LONG)

@Composable
private fun State(c: Color?, s: String, sub: String = "") {
    val p = pal
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Dot(c ?: p.mut.copy(alpha = .35f), 9.dp)
        T(s, 14f, 600, modifier = Modifier.padding(start = 9.dp), lh = 19f, raw = true)
    }
    if (sub.isNotEmpty()) Hint(sub, Modifier.padding(top = 4.dp))
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Scrub() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var msg by remember { mutableStateOf("") }
    var all by remember { mutableStateOf(false) }
    val load: suspend () -> Unit = { Api.get("/api/scrub", 8_000).let { if (it.optBoolean("ok")) j = it } }
    Poll(5_000) { load() }
    Hint("Der Node liest nach und nach alle Blobs und findet so Schäden auf der Festplatte. Defekte Blobs holt er neu aus dem Netz.")
    val x = j ?: return
    val open = x.optLong("open")
    val fast = x.optBoolean("fast")
    val days = x.optInt("days")
    val halted = x.optBoolean("halted")
    val viewer = x.optBoolean("viewer")
    when {
        halted -> State(BAD, tr("Angehalten: viele Schäden kurz hintereinander"), "Das spricht für ein defektes Laufwerk oder Kabel. Sichere wichtige Daten, prüfe das Laufwerk und starte dann neu.")
        open > 0 -> State(BAD, nf(open) + " " + tr(if (open == 1L) "Blob beschädigt" else "Blobs beschädigt"), if (x.optBoolean("repairing")) "Der Node sucht gerade Ersatz." else "Der Node sucht Ersatz im Netz und versucht es von selbst wieder.")
        viewer -> State(null, tr("Ausgeschaltet"), "Dieser Node läuft als reiner Zuschauer, Blobs liegen hier nur kurz.")
        days == 0 && !fast -> State(null, tr("Ausgeschaltet"), "Schäden auf der Festplatte bleiben unbemerkt.")
        x.optLong("prev_done") == 0L && x.optLong("checked") == 0L -> State(null, tr("Noch nicht geprüft"), if (fast) "" else "Die Prüfung beginnt eine Viertelstunde nach dem Start des Nodes.")
        else -> State(p.ac, tr("Keine Schäden bekannt"))
    }
    if (x.optLong("started") > 0) {
        val t = x.optLong("total")
        val n = x.optLong("checked")
        Bar(if (t > 0) max(.01f, n.toFloat() / t) else 0f, modifier = Modifier.padding(top = 12.dp))
        Hint(
            tr(if (!fast && (days == 0 || halted)) "Pausiert" else if (fast) "Prüft zügig" else "Prüft langsam im Hintergrund") + " · " + nf(n) + " " + tr("von") + " " + nf(t) + " Blobs · " + sz(x.optLong("bytes")),
            Modifier.padding(top = 6.dp), raw = true,
        )
    }
    if (x.optLong("prev_done") > 0) {
        val f = x.optLong("prev_found")
        Hint(
            tr("Letzter Durchgang") + ": " + long(x.optLong("prev_done")) + " · " + nf(x.optLong("prev_checked")) + " Blobs · " + (if (f > 0) nf(f) + " " + tr(if (f == 1L) "Schaden" else "Schäden") else tr("keine Schäden")) +
                if (x.optLong("next") > 0) " · " + tr("nächster ab") + " " + long(x.optLong("next")) else "",
            Modifier.padding(top = 6.dp), raw = true,
        )
    }
    val fl = x.optLong("flaky")
    if (fl > 0) Hint(nf(fl) + " " + tr(if (fl == 1L) "Blob war" else "Blobs waren") + " " + tr("erst beim zweiten Lesen in Ordnung. Häuft sich das, können Kabel oder Arbeitsspeicher die Ursache sein."), Modifier.padding(top = 6.dp), raw = true)
    val send = { act: String -> work { Api.post("/api/scrub?act=$act").let { msg = if (it.optBoolean("ok")) "" else it.optString("error").ifEmpty { "Fehler" } }; load() } }
    FlowRow(Modifier.padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.Center) {
        Btn(if (fast) "Zügiges Prüfen beenden" else if (halted) "Weiter prüfen" else "Jetzt prüfen", c = p.fg) { send(if (fast) "stop" else "start") }
        if (!viewer) {
            val o = listOf("30" to "Einmal im Monat", "90" to "Alle 3 Monate", "180" to "Alle 6 Monate", "0" to "Nicht von selbst")
            Choice(if (o.any { it.first == "$days" }) o else listOf("$days" to "$days " + tr("Tage")) + o, "$days") { v -> work { msg = Cfg.set("scrub_days" to v) ?: ""; load() } }
        }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 8.dp), c = BAD)
    val items = x.list("items")
    (if (all) items else items.take(5)).forEach { i ->
        val fx = i.optLong("fixed")
        val st = if (fx > 0) tr("ersetzt am") + " " + long(fx) else if (i.optInt("tries") > 0) tr("kein Ersatz gefunden") + " · " + tr("nächster Versuch") + " " + long(i.optLong("next")) else tr("Ersatz wird gesucht")
        Entry2(i.optString("title").ifEmpty { tr("Blob ohne Video") }, tr(if (i.optBoolean("io") || i.optInt("io") == 1) "nicht lesbar" else if (i.optLong("size") > 0) "Inhalt verändert" else "Datei leer") + " · " + st + " · " + i.optString("h").take(12) + "…") {
            T(if (fx > 0) "✓" else "!", 14f, 700, if (fx > 0) p.ac else BAD, Modifier.padding(6.dp), raw = true)
        }
    }
    Row {
        if (items.size > 5) Btn(if (all) tr("Weniger zeigen") else tr("Alle zeigen") + " (${items.size})") { all = !all }
        if (items.any { it.optLong("fixed") == 0L && it.optInt("tries") > 0 }) Btn("Ersatz jetzt noch einmal suchen") { send("retry") }
    }
    Info("Wie funktioniert das?") {
        Hint("Der Name jedes Blobs ist seine Prüfsumme. Passt der Inhalt nicht mehr dazu, liest der Node ihn ein zweites Mal und sucht dann Ersatz. Die alte Datei bleibt liegen, bis ein geprüfter Ersatz da ist. Hat niemand im Netz den Blob, lässt er sich nicht reparieren. Die Prüfung ersetzt deshalb keine Sicherungskopie deiner eigenen Uploads. „Jetzt prüfen“ geht schneller und kann die Festplatte spürbar beschäftigen.")
    }
}

@Composable
private fun PickRow(name: String, l: List<Pair<String, String>>, on: String, set: (String) -> Unit) {
    Row(Modifier.fillMaxWidth().padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        T(name, 14f, 400, modifier = Modifier.weight(1f).padding(end = 12.dp), lh = 19f)
        Choice(if (l.any { it.first == on }) l else listOf(on to on) + l, on, pick = set)
    }
}

@Composable
private fun ColumnScope.Keeper() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var msg by remember { mutableStateOf("") }
    val load: suspend () -> Unit = { Api.get("/api/keeper", 8_000).let { if (it.optBoolean("ok")) j = it } }
    Poll(5_000) { load() }
    Hint("Der Node füllt einen festen Anteil mit Videos, die sonst kaum jemand anbietet, und stellt sie dem Netz bereit. So geht weniger verloren.")
    val x = j ?: return
    val g = x.optLong("gb")
    val on = g > 0
    val off = x.optBoolean("off")
    val note = x.optString("note")
    val cur = x.optString("current")
    State(if (on && !off) p.ac else null, if (!on) tr("Ausgeschaltet") else if (off) tr("Pausiert, der Node ist unsichtbar") else tr(note.ifEmpty { "Startet" }) + if (note.isNotEmpty() && cur.isNotEmpty()) " …" else "")
    if (on && cur.isNotEmpty()) Hint(cur, Modifier.padding(top = 4.dp), raw = true)
    val n = x.optLong("count")
    if (on || n > 0) {
        val b = x.optLong("bytes")
        if (on) Bar(if (b > 0) max(.01f, (b.toDouble() / (g * GIB)).toFloat()) else 0f, modifier = Modifier.padding(top = 12.dp))
        Hint(nf(n) + " " + tr(if (n == 1L) "Video gesichert" else "Videos gesichert") + " · " + sz(b) + if (on) " " + tr("von") + " " + nf(g) + " GB · " + tr("heute") + " " + sz(x.optLong("day_bytes")) else "", Modifier.padding(top = 6.dp), raw = true)
        if (on && x.optLong("asked") > 0) Hint(
            nf(x.optLong("asked")) + " " + tr("geprüft") + " · " + nf(x.optLong("common")) + " " + tr("sind schon gut verteilt") + x.optLong("failed").let { if (it > 0) " · " + nf(it) + " " + tr("nicht mehr ladbar") else "" }, raw = true,
        )
    }
    val set = { k: String, v: String -> work { msg = Cfg.set(k to v) ?: ""; load() } }
    val gb = { l: List<Long> -> l.map { "$it" to if (it >= 1000) nf(it / 1000) + " TB" else "$it GB" } }
    PickRow("Dein Anteil", listOf("0" to "Aus") + gb(listOf(10, 50, 100, 250, 500, 1000, 2000, 5000, 10000, 20000)), "$g") { set("rescue_gb", it) }
    if (on) {
        PickRow("Höchstens am Tag", gb(listOf(5, 20, 50, 100, 250, 1000)), x.optString("day_gb")) { set("rescue_day_gb", it) }
        PickRow("Nur wenn es höchstens so viele andere haben", listOf(0, 1, 2, 5, 10).map { "$it" to if (it == 0) "niemand" else "$it" }, x.optString("max")) { set("rescue_max", it) }
        val src = x.optString("src").split(',').filter { it.isNotEmpty() }
        T("Woher", 13.5f, 400, modifier = Modifier.padding(top = 14.dp, bottom = 2.dp))
        val put = { l: List<String> -> if (l.isNotEmpty()) set("rescue_src", l.joinToString(",")) }
        (listOf("subs" to "Kanäle, denen du folgst", "top" to "Die beliebtesten Inhalte im ganzen Netz") + if (x.optBoolean("list") || "list" in src) listOf("list" to "Eigene Liste (rescue_list.csv)") else emptyList()).forEach { (k, s) ->
            Tick(k in src, s) { v ->
                if (!v) put(src - k) else if (k != "top") put(src + k) else Ask.open(
                    "Dein Node lädt dann Inhalte fremder Kanäle, die du nicht ausgesucht hast, und bietet sie anderen an. Du bist dafür verantwortlich, was dein Gerät verbreitet. Gesperrte Kanäle und Inhalte für Erwachsene bleiben außen vor. Einschalten?",
                    "Einschalten",
                ) { put(src + k) }
            }
        }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 8.dp), c = BAD)
    val l = x.list("items")
    if (l.isNotEmpty()) Info("Zuletzt gesichert") {
        l.take(20).forEach { i ->
            val h = i.optInt("holders")
            Entry2(i.optString("title").ifEmpty { i.optString("sd").take(16) + "…" }, day(i.optLong("t")) + " · " + sz(i.optLong("bytes")) + " · " + if (h > 0) "$h " + tr(if (h == 1) "anderer Anbieter" else "andere Anbieter") else tr("kein anderer Anbieter gefunden"))
        }
    }
    Info("Wie funktioniert das?") {
        Hint("Der Node fragt im LBRY-Netz, wie viele andere ein Video anbieten, und lädt die seltensten zuerst. Server, die sich dort nicht melden, zum Beispiel die von Odysee, zählt er nicht mit. Dein Speicher-Limit gilt weiter, und für Seltenes wird nie etwas anderes gelöscht. Schaltest du es aus, bleibt das Gesicherte da.")
    }
}

@Composable
private fun ColumnScope.Deleted() {
    var l by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var n by remember { mutableStateOf(5) }
    var asked by remember { mutableStateOf(setOf<String>()) }
    Poll(30_000) { l = Api.get("/api/deleted", 8_000).list("items").filter { !it.optBoolean("have") } }
    if (l.isEmpty()) return
    Sec("Zuletzt gelöscht")
    Hint("Hier steht jedes gelöschte Video mit dem Grund. „Wieder laden“ klappt nur, wenn es noch jemand im Netz hat.", Modifier.padding(bottom = 8.dp))
    l.take(n).forEach { x ->
        val sd = x.optString("sd")
        val why = when (val w = x.optString("why")) { "hand" -> "von Hand"; "limit" -> "Speicher-Limit erreicht"; "viewer" -> "Zuschauer-Modus"; else -> w }
        Entry2(x.optString("title").ifEmpty { sd.take(16) + "…" }, day(x.optLong("t")) + " · " + sz(x.optLong("bytes")) + " · " + tr(why)) {
            if (sd in asked) T("lädt …", 13.5f, 400, pal.mut, Modifier.padding(10.dp)) else Btn("Wieder laden") {
                asked = asked + sd
                work { if (!Api.post("/api/get/$sd").optBoolean("ok")) { asked = asked - sd; Store.say("Fehler") } }
            }
        }
    }
    if (l.size > n) Btn(tr("Mehr zeigen") + " (${nf(l.size)})") { n += 30 }
}

/** Bestandsliste: herunterladen, mit einer anderen vergleichen, Fehlendes holen. */
private object Inv {
    class E(val sd: String, val size: Long, val title: String, val ch: String)

    /** CSV mit Anführungszeichen lesen */
    fun rows(s: String): List<List<String>> {
        val out = ArrayList<List<String>>()
        var row = ArrayList<String>()
        val b = StringBuilder()
        var q = false
        var i = 0
        while (i < s.length) {
            val c = s[i]
            when {
                q && c == '"' && i + 1 < s.length && s[i + 1] == '"' -> { b.append('"'); i++ }
                c == '"' -> q = !q
                q -> b.append(c)
                c == ',' -> { row.add(b.toString()); b.setLength(0) }
                c == '\n' -> { row.add(b.toString()); b.setLength(0); out.add(row); row = ArrayList() }
                c != '\r' && c != '\uFEFF' -> b.append(c)
            }
            i++
        }
        if (b.isNotEmpty() || row.isNotEmpty()) { row.add(b.toString()); out.add(row) }
        return out
    }

    fun list(t: String): Map<String, E> {
        val r = rows(t)
        val h = r.firstOrNull()?.map { it.trim().lowercase() } ?: emptyList()
        val sd = h.indexOf("sd_hash")
        if (sd < 0) throw IllegalArgumentException("Das ist keine Bestandsliste. Es fehlt die Spalte sd_hash.")
        val z = h.indexOf("size_bytes")
        val ti = h.indexOf("title")
        val ch = h.indexOf("channel")
        val co = h.indexOf("complete")
        val m = LinkedHashMap<String, E>()
        r.drop(1).forEach { x ->
            // Halb geladen zählt nicht als vorhanden
            if (co >= 0 && x.getOrNull(co)?.trim() == "0") return@forEach
            val k = x.getOrNull(sd)?.trim()?.lowercase() ?: ""
            if (k.length == 96 && k.all { it in "0123456789abcdef" } && k !in m) m[k] = E(k, x.getOrNull(z)?.toLongOrNull() ?: 0, x.getOrNull(ti)?.trim() ?: "", x.getOrNull(ch)?.trim() ?: "")
        }
        return m
    }

    private fun q(s: String) = "\"" + s.replace("\"", "\"\"") + "\""
    fun csv(l: List<E>) = "rank,support_lbc,own_plus_support_lbc,size_bytes,cum_gb,release_time,claim_id,channel_id,sd_hash,channel,title\n" +
        l.mapIndexed { i, x -> listOf(i + 1, 0, 0, x.size, 0, 0, "", "", x.sd, q(x.ch), q(x.title)).joinToString(",") }.joinToString("\n") + "\n"
}

private suspend fun toDownloads(c: Context, name: String, text: String) {
    withContext(Dispatchers.IO) { FileSheet.put(c, name, text.byteInputStream()) }
    Store.say("✓ " + tr("Gespeichert in „Downloads“:") + " $name")
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Inventory() {
    val ctx = LocalContext.current.applicationContext
    var msg by remember { mutableStateOf("") }
    var miss by remember { mutableStateOf<List<Inv.E>?>(null) }
    var only by remember { mutableStateOf<List<Inv.E>>(emptyList()) }
    var both by remember { mutableStateOf(0) }
    var busy by remember { mutableStateOf(false) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { u: Uri? ->
        if (u != null) work {
            msg = "vergleiche …"
            miss = null
            try {
                val (o, m) = withContext(Dispatchers.IO) {
                    Inv.list(ctx.contentResolver.openInputStream(u)?.bufferedReader()?.use { it.readText() } ?: "") to Inv.list(Api.text("/api/inventory.csv", 120_000))
                }
                val a = o.values.filter { it.sd !in m }
                only = m.values.filter { it.sd !in o }
                both = o.size - a.size
                miss = a
                msg = ""
            } catch (e: IllegalArgumentException) {
                msg = e.message ?: "Fehler"
            } catch (e: Exception) {
                msg = "Die Liste ließ sich nicht lesen"
            }
        }
    }
    Hint("Alles, was auf deinem Node liegt, als Tabelle: Titel, Kanal, Größe und Hash. Zum Aufheben, Weitergeben und Vergleichen.")
    FlowRow(Modifier.padding(top = 6.dp)) {
        Btn("Liste herunterladen", c = pal.fg) {
            work {
                val d = java.text.SimpleDateFormat("yyyy-MM-dd", java.util.Locale.US).format(java.util.Date())
                toDownloads(ctx, "lbry-bestand-$d.csv", Api.text("/api/inventory.csv", 120_000))
            }
        }
        Btn("Mit einer Liste vergleichen") { pick.launch("*/*") }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 6.dp))
    miss?.let { l ->
        val sum = { x: List<Inv.E> -> sz(x.sumOf { it.size }) }
        Kv("Auf beiden Seiten", nf(both), line = true)
        Kv("Fehlt bei dir", nf(l.size) + " · " + sum(l), line = true)
        Kv("Nur bei dir", nf(only.size) + " · " + sum(only), line = true)
        if (l.isNotEmpty()) Info("Was fehlt bei mir?") {
            l.take(50).forEach { Entry2(it.title.ifEmpty { it.sd.take(16) + "…" }, listOf(it.ch, sz(it.size)).filter { s -> s.isNotEmpty() }.joinToString(" · ")) }
            if (l.size > 50) Hint("… " + tr("und") + " " + nf(l.size - 50) + " " + tr("weitere"), Modifier.padding(top = 8.dp), raw = true)
        }
        FlowRow {
            if (l.isNotEmpty()) {
                Btn("Fehlendes sichern", main = true, live = !busy) {
                    val need = l.sumOf { it.size }
                    Ask.open(
                        nf(l.size) + " Videos · " + sz(need) + "\n" + tr("Dein Node lädt sie im Hintergrund, die seltensten zuerst, und bietet sie anderen an. Nimm nur Listen von Leuten, denen du vertraust: Du bist dafür verantwortlich, was dein Gerät verbreitet. Weiter?"),
                        "Weiter",
                    ) {
                        busy = true
                        work {
                            val r = Api.bytes("/api/keeper/list", "text/csv", Inv.csv(l).toByteArray())
                            if (!r.optBoolean("ok")) msg = r.optString("error").ifEmpty { "Fehler" } else {
                                val k = Api.get("/api/keeper")
                                val g = max(k.optLong("gb"), ceil((k.optLong("bytes") + need) / GIB.toDouble() * 1.02).toLong() + 1)
                                val src = (if (k.optLong("gb") > 0) k.optString("src").split(',').filter { it.isNotEmpty() && it != "list" } else emptyList()) + "list"
                                msg = Cfg.set("rescue_gb" to "${min(100_000L, g)}", "rescue_src" to src.joinToString(","))
                                    ?: "Läuft. Den Stand siehst du oben bei „Seltenes sichern“. Es gelten deine Tagesmenge und dein Speicher-Limit."
                            }
                            busy = false
                        }
                    }
                }
                Btn("Als Liste speichern") { work { toDownloads(ctx, "lbry-fehlt.csv", Inv.csv(l)) } }
            }
            if (only.isNotEmpty()) Btn("Nur-bei-mir-Liste speichern") { work { toDownloads(ctx, "lbry-nur-bei-mir.csv", Inv.csv(only)) } }
        }
    }
    Info("Wofür ist das gut?") {
        Hint("Geht eine Festplatte kaputt, weißt du mit der Liste genau, was fehlt, und kannst es neu laden lassen, soweit es noch jemand hat. Archivare können ihre Listen vergleichen und sich absprechen, wer was aufhebt. In der Liste stehen keine Passwörter und keine Wallet-Daten, sie zeigt aber, was du gespeichert hast.")
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Volumes() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var msg by remember { mutableStateOf("") }
    val load: suspend () -> Unit = { Api.get("/api/volumes", 15_000).let { if (it.optBoolean("ok")) j = it } }
    Poll(5_000) { load() }
    val post = { u: String, m: String -> work { msg = m; Api.post(u).let { msg = if (it.optBoolean("ok")) it.optString("msg").ifEmpty { "gestartet" } else it.optString("error").ifEmpty { "Fehler" } }; load() } }
    Hint("Festplatten, SSDs, USB-Sticks, SD-Karten und Netzlaufwerke, die an dieser Node hängen. Neue Laufwerke erscheinen hier von selbst.")
    val x = j ?: return
    val c = x.sub("current")
    if (c.optBoolean("missing")) T(
        tr("Achtung: Der Blob-Speicher ist nicht erreichbar") + " (" + c.optString("link_target") + "). " + tr("Laufwerk angeschlossen und eingebunden? Solange es fehlt, speichert die Node nichts Neues."), 13.5f, 600, BAD, Modifier.padding(top = 8.dp), lh = 19f, raw = true,
    ) else Hint(tr("Blobs liegen auf") + ": " + c.optString("path").ifEmpty { "blobs" } + " · " + nf(c.optLong("files")) + " Blobs · " + sz(c.optLong("bytes")), Modifier.padding(top = 8.dp), raw = true)
    x.optJSONObject("job")?.takeIf { it.optBoolean("running") || it.optString("error").isNotEmpty() }?.let { b ->
        val t = b.optLong("bytes_total")
        val f = if (t > 0) b.optLong("bytes_done").toFloat() / t else 0f
        Hint((if (b.optBoolean("running")) tr("Wechsel läuft") + ": " else "") + tr(b.optString("phase")) + " · ${Math.round(f * 100)} %" + b.optString("error").let { if (it.isEmpty() || it == "null") "" else " · $it" }, Modifier.padding(top = 6.dp), raw = true)
        if (b.optBoolean("running")) Bar(f, modifier = Modifier.padding(top = 5.dp))
    }
    val l = x.list("devices").filter { !it.optBoolean("system") || it.optBoolean("active") }
    if (l.isEmpty()) Hint("Kein externes Laufwerk erkannt. Schließe eines an, es erscheint hier von selbst.", Modifier.padding(top = 8.dp))
    l.forEach { d ->
        val mount = d.optString("mount")
        val act = d.optBoolean("active")
        Card(Modifier.padding(top = 8.dp), 11.dp) {
            Row {
                T(d.optString("name").ifEmpty { d.optString("dev") }, 14f, 600, modifier = Modifier.weight(1f), raw = true)
                T(listOf(d.optString("kind"), d.optString("fstype")).filter { it.isNotEmpty() }.joinToString(" · "), 12.5f, 400, p.mut, raw = true)
            }
            Hint(listOfNotNull(sz(d.optLong("size")), if (mount.isNotEmpty()) tr("frei") + " " + sz(d.optLong("avail")) else null, mount.ifEmpty { tr("nicht eingebunden") }).joinToString(" · "), Modifier.padding(top = 4.dp), raw = true)
            val st = listOfNotNull(if (act) "● " + tr("aktiv für Blobs") else null, if (d.optBoolean("system")) tr("Systemlaufwerk") else null, if (d.optBoolean("readonly")) tr("schreibgeschützt") else null, if (d.optBoolean("network")) tr("Netzwerk, kann langsam sein") else null)
            if (st.isNotEmpty()) T(st.joinToString(" · "), 13f, 400, modifier = Modifier.padding(top = 4.dp), raw = true)
            FlowRow {
                if (d.optBoolean("mountable")) Btn("Einbinden") { post("/api/volumes/mount?dev=" + Api.enc(d.optString("dev")), "binde ein …") }
                if (d.optBoolean("usable") && !act) Btn("Als Blob-Speicher nutzen", c = p.fg) {
                    Ask.open("Alle Blobs auf dieses Laufwerk kopieren und die Node darauf umstellen? Das kann bei vielen Blobs lange dauern, die Node läuft weiter.", "Weiter") { post("/api/volumes/use?mount=" + Api.enc(mount), "starte …") }
                }
                if (act && c.optBoolean("link")) Btn("Zurück auf internen Speicher") { Ask.open("Alle Blobs zurück auf den internen Speicher kopieren?", "Weiter") { post("/api/volumes/intern", "starte …") } }
                if (mount.isNotEmpty() && !d.optBoolean("system") && !act && d.optBoolean("removable")) Btn("Sicher entfernen") { post("/api/volumes/unmount?mount=" + Api.enc(mount), "löse …") }
            }
        }
    }
    val old = x.optJSONArray("old_copies")
    for (i in 0 until (old?.length() ?: 0)) {
        val n = old?.optString(i) ?: continue
        Row(verticalAlignment = Alignment.CenterVertically) {
            Hint(tr("Alte Kopie") + ": $n", Modifier.weight(1f), raw = true)
            Btn("Löschen") { Ask.open("Die alte Kopie wirklich löschen? Die Blobs liegen dann nur noch auf dem neuen Speicher.", "Löschen") { post("/api/volumes/delold?name=" + Api.enc(n), "lösche …") } }
        }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 6.dp))
    Info("Wie funktioniert das?") {
        Hint("„Als Blob-Speicher nutzen“ kopiert alle Blobs auf das Laufwerk, prüft die Kopie und stellt die Node dann um. Währenddessen läuft alles weiter. Die alte Kopie bleibt liegen, bis du sie löschst. Wird das Laufwerk später abgezogen, hält die Node an, statt die Systemplatte vollzuschreiben. Das Laufwerk vor dem Abziehen mit „Sicher entfernen“ lösen. Android: Wechselspeicher sind dort meist nicht erreichbar, hier hilft nur der interne Speicher.")
    }
}
