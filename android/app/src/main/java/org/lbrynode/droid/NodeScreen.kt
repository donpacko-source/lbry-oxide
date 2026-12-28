package org.lbrynode.droid

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/** Stand des Nodes, so wie ihn die Seite „Node“ zeigt. */
object Nd {
    var st by mutableStateOf(JSONObject())
    var res by mutableStateOf(JSONObject())
    var br by mutableStateOf(JSONObject())

    suspend fun pull() {
        st = Api.get("/api/status", 6_000)
        res = Api.get("/api/resources", 6_000)
        br = Api.get("/api/bridge", 6_000)
        if (!Cfg.known) Cfg.pull()
    }

    val on: Boolean get() = Cfg["node_on"] != "0"
    val running: Boolean get() = st.optBoolean("dht_running")
    val contacts: Int get() = st.optInt("dht_contacts")
    val giving: String get() = st.sub("way").optString("giving")

    /** Rolle der iroh-Brücke: was gewählt ist. */
    val role: String
        get() {
            if (listOf("offer_seed", "offer_dir", "offer_onramp").any { Cfg.raw(it).isNotEmpty() }) {
                return if (Cfg["offer_dir"] == "1" || Cfg["offer_onramp"] == "1") "serve" else if (Cfg["offer_seed"] == "1") "seed" else "off"
            }
            return Cfg["bridge_mode"].takeIf { it == "serve" || it == "seed" } ?: "off"
        }

    fun roleName(r: String) = tr(if (r == "serve") "Brücke" else if (r == "seed") "Seeder" else "aus")

    suspend fun setRole(r: String): String? {
        val e = when (r) {
            "serve" -> Cfg.set("offer_seed" to "0", "offer_dir" to "1", "offer_onramp" to "1")
            "seed" -> Cfg.set("offer_seed" to "1", "offer_dir" to "0", "offer_onramp" to "0")
            else -> Cfg.set("offer_seed" to "0", "offer_dir" to "0", "offer_onramp" to "0")
        }
        // Mit der Rolle schaltet der Node auch „Direkt abgeben“ ein
        if (e == null) try {
            Cfg.pull()
        } catch (x: kotlinx.coroutines.CancellationException) {
            throw x
        } catch (x: Exception) {
        }
        return e
    }
}

/** Reiter der vier Seiten, die zum Node gehören. */
@Composable
fun NodeTabs() = Tabs(listOf("node" to "Übersicht", "speicher" to "Speicher", "traffic" to "Datenverkehr", "blobs" to "Blobs"), Store.area) { Store.area = it }

@Composable
fun NodeScreen() {
    val p = pal
    val ctx = LocalContext.current
    Poll(4_000) { Nd.pull() }
    val s = Nd.st
    val r = Nd.res
    var note by remember { mutableStateOf("") }
    var raw by remember { mutableStateOf("") }
    Page {
        NodeTabs()
        val head = headline(s, r)
        Row(Modifier.fillMaxWidth().padding(top = 26.dp, bottom = 14.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f).padding(end = 14.dp)) {
                if (p.kl) KTitle(head.title, 32f, c = if (head.bad == 2) BAD else if (head.bad == 1) WARN else p.fg)
                else T(head.title, 25f, 600, if (head.bad == 2) BAD else if (head.bad == 1) WARN else p.fg, ls = -.02f, lh = 30f)
                if (head.text.isNotEmpty()) T(head.text, 13.5f, 400, p.mut, Modifier.padding(top = 6.dp), lh = 18.5f, raw = true)
            }
            Toggle(Nd.on, "Node an oder aus") { on -> work { Cfg.set("node_on" to if (on) "1" else "0")?.let { Store.say(it) } } }
        }
        DirectAsk(s.sub("way"), Modifier.padding(bottom = 14.dp))
        Line()
        val way = s.sub("way")
        val seed = way.optString("role") == "seed"
        val shares = seed || way.sub("share").optString("set") == "1"
        val good = Nd.running && Nd.contacts >= 5
        Topic(Icons.globe, if (good) p.ac else if (Nd.running) WARN else BAD, if (good) "Verbunden" else "Verbindung", nf(Nd.contacts) + " " + tr("Kontakte im LBRY-Netz")) {
            Kv("DHT", tr(if (!Nd.running) "aus" else if (Nd.contacts >= 5) "verbunden" else if (Nd.contacts > 0) "schwach" else "keine Kontakte"), dot = if (Nd.running) p.ac else BAD)
            if (shares) way.sub("mesh").let { m ->
                val on = m.optBoolean("on")
                val n = m.optInt("entered")
                val all = m.optInt("videos")
                Kv(
                    "Direkt ohne offenen Port", tr(if (on) (if (n >= all) "an" else "trägt ein …") else if (!seed && way.optBoolean("mobile")) "erst im WLAN" else if (seed && !m.optBoolean("asked")) "noch nicht gewählt" else "aus"),
                    sub = if (on) nf(n) + " " + tr("von") + " " + nf(all) + " " + tr("Videos") else "", dot = if (on && n >= all) p.ac else WARN,
                )
            }
        }
        // Von sich aus gibt das Handy nichts ab, dann stünde hier nur eine Null
        val day = s.sub("traffic").sub("day")
        if (shares || day.optLong("bytes") > 0) {
            val sub = if (day.optLong("blobs") > 0) nf(day.optLong("blobs")) + (if (german) " Blobs in 24 Std, " else " blobs in 24 h, ") + nf(day.optLong("peers")) + (if (german) " Anfragen" else " requests") else tr("in 24 Std nichts")
            Topic(Icons.give, p.ac, "Abgegeben", sub, szs(day.optLong("bytes"))) {
                Row(Modifier.fillMaxWidth().tap { Store.area = "traffic" }.padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                    T("Verlauf, Verbindungen, Tage und Monate", 14f, 400, p.mut, Modifier.weight(1f))
                    T("Details ›", 13.5f, 500, p.ac)
                }
            }
        }
        val lim = s.optLong("limit_bytes")
        val used = s.optLong("used_bytes")
        val full = if (lim > 0) Math.round(100.0 * used / lim) else -1L
        val tight = r.optBoolean("disk_warning")
        Topic(
            Icons.disk, if (tight) WARN else p.ac, "Speicher", if (tight) tr("Limit passt nicht auf die Platte") else (if (lim > 0) szOf(used, lim) else szs(used)) + ", " + nf(s.optLong("blobs")) + " Blobs",
            if (full >= 0) "$full %" else "", if (lim > 0) used.toFloat() / lim else -1f, tight,
        ) {
            if (tight) DiskWarn(r)
            Kv("Blob-Speicher", (if (lim > 0) szOf(used, lim) else szs(used)), sub = if (tight) nf(s.optLong("blobs")) + " Blobs" else "")
            val dt = r.optLong("disk_total")
            Kv("Ganze Platte", szOf(r.optLong("disk_used"), dt) + ", " + szs(r.optLong("disk_avail")) + " " + tr("frei"), note = "(alles, nicht nur LBRY)")
            Bar(if (dt > 0) r.optLong("disk_used").toFloat() / dt else 0f, if (tight) BAD else p.ac)
        }
        if (Nd.br.optBoolean("available")) {
            val run = Nd.br.optString("mode").takeIf { it == "serve" || it == "seed" } ?: "off"
            val want = Nd.role
            val link = Nd.br.optBoolean("connected")
            val sub = if (run != want) tr("schaltet um: gewählt ist") + " " + Nd.roleName(want) else tr(
                if (run == "serve") "hilft Nodes ohne offenen Port" else if (run == "off") "aus" else if (link) "gibt deine Videos über eine Brücke ab" else if (Nd.giving == "mesh") "keine verbunden, andere LBRY Oxide laden direkt bei dir" else "sucht eine Brücke",
            )
            Topic(Icons.net, if (run == "off") p.mut else if (run == want && (run == "serve" || link || Nd.giving == "mesh")) p.ac else WARN, "Brücke", sub, end = {
                Toggle(want != "off", "Brücke an oder aus") { on ->
                    work {
                        val last = Store.get("br_last").ifEmpty { "seed" }
                        if (!on) Store.put("br_last", want)
                        Nd.setRole(if (on) last else "off")?.let { Store.say(it) }
                    }
                }
            })
        }
        val cpu = r.optDouble("cpu", -1.0)
        val load = if (cpu >= 0) "CPU " + dec(cpu, 1) + " %" else ""
        Topic(
            Icons.chip, p.ac, "Dieses Gerät", if (Fresh.version.isNotEmpty()) tr("Neue Version") + " " + Fresh.version else listOf(load, tr("Version") + " " + r.optString("ver")).filter { it.isNotEmpty() }.joinToString(", "),
            szs(r.optLong("rss")),
        ) {
            if (Fresh.version.isNotEmpty()) Kv("Neue Version", Fresh.version) { T("Ansehen ›", 14f, 500, p.ac, Modifier.tap { Fresh.go(ctx) }.padding(start = 12.dp, top = 6.dp, bottom = 6.dp)) }
            Kv("Version", BuildInfo.text, sub = r.optString("ver").let { if (it.isEmpty()) "" else "Node $it" })
            Kv("Arbeitsspeicher", sz(r.optLong("rss")), note = "(App mit Node)", sub = load)
            Fold("Systemanalyse: was dieses Gerät kann") { SystemCheck() }
            Fold("Arbeitsdaten anzeigen") { Work(r) }
        }
        Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Btn("Diagnose kopieren") {
                work {
                    Nd.pull()
                    val t = Diag.text()
                    (ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("LBRY Oxide", t))
                    note = "kopiert"
                }
            }
            Btn("Rohdaten (JSON)") { raw = if (raw.isEmpty()) JSONObject().put("status", Nd.st).put("resources", Nd.res).toString(1) else "" }
            T(note, 13f, 400, p.mut)
        }
        if (raw.isNotEmpty()) T(raw, 11f, 400, p.mut, Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(p.card).horizontalScroll(rememberScrollState()).padding(10.dp), raw = true, lh = 15f)
    }
}

/** Der Satz oben auf der Seite. bad: 1 Hinweis, 2 schlecht. Stimmt etwas nicht, steht dort der Grund. */
private class Headline(val title: String, val text: String, val bad: Int = 0)

private fun headline(s: JSONObject, r: JSONObject): Headline {
    if (s.length() == 0) return Headline("…", "")
    val t = s.optLong("uptime")
    val since = if (german) "Läuft seit ${up(t)}" else "Running for ${up(t)}"
    val few = nf(Nd.contacts) + if (german) " Kontakte, Netz wird noch erkundet" else " contacts, still exploring the network"
    return when {
        !Nd.on -> Headline("Node ist aus", tr("Er nimmt keine Verbindungen an und kündigt nichts an. Die Oberfläche bleibt erreichbar."))
        // Die ersten zwei Minuten hat jeder Node noch kaum Kontakte
        t < 120 && (!Nd.running || Nd.contacts < 5) -> Headline("Node startet …", if (Nd.contacts > 0) few else since)
        !Nd.running -> Headline("DHT aus", since, 1)
        Nd.contacts == 0 -> Headline("Keine Verbindung zum Netz", tr("Dein Node findet gerade keinen anderen Node. Prüfe die Internetverbindung."), 2)
        Nd.contacts < 5 -> Headline("Verbindet sich noch", few, 1)
        r.optBoolean("disk_warning") -> Headline("Speicher prüfen", tr("Das Speicher-Limit passt nicht auf die Platte."), 1)
        Nd.giving == "search" -> Headline("Noch keine Brücke verbunden", tr("Bis dahin kann niemand bei dir laden, dein Node sucht weiter"), 1)
        Nd.giving == "bridge" -> Headline("Alles in Ordnung", since + if (german) ", erreichbar über eine Brücke" else ", reachable through a bridge")
        Nd.giving == "mesh" || Nd.giving == "share" -> Headline("Alles in Ordnung", since + if (german) ", erreichbar ohne offenen Port" else ", reachable without an open port")
        else -> Headline("Alles in Ordnung", since)
    }
}

@Composable
fun DiskWarn(r: JSONObject) {
    val g = r.optLong("limit_gb")
    T(
        if (german) "Achtung: Das Speicher-Limit ($g GB) passt nicht auf die Platte. Wenn die Blobs bis zum Limit wachsen, wird sie voll. Setze das Limit niedriger, so dass mindestens etwa 5 % der Platte frei bleiben."
        else "Attention: the storage limit ($g GB) does not fit on the disk. If the blobs grow to the limit, the disk fills up. Lower the limit so that at least about 5 % of the disk stay free.",
        13f, 400, BAD, Modifier.padding(top = 10.dp).fillMaxWidth().border(1.dp, BAD, RoundedCornerShape(8.dp)).padding(10.dp, 8.dp), raw = true, lh = 18f,
    )
}

@Composable
private fun ColumnScope.SystemCheck() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    Poll(10_000) { j = Api.get("/api/sysinfo", 8_000) }
    val x = j ?: return Hint("lade …")
    val e = !german
    val gb = { n: Long -> if (n >= 1L shl 30) num(n / 1073741824.0, if (n >= 10L shl 30) 0 else 1) + " GB" else "${Math.round(n / 1048576.0)} MB" }
    val ram = x.optLong("ram_total")
    val swap = x.optLong("swap_total")
    val cores = x.optInt("cores")
    val row = @Composable { k: String, v: String -> Kv(k, v, line = true) }
    row("Gerätetyp", if (e) "Android phone or tablet" else "Android-Handy oder Tablet")
    row("System", x.optString("os") + " · " + x.optString("arch") + x.optString("kernel").let { if (it.isEmpty()) "" else " · $it" })
    row("Prozessor", x.optString("cpu").ifEmpty { x.optString("model").ifEmpty { "?" } } + " · $cores " + if (e) "cores" else "Kerne")
    if (x.optBoolean("known")) {
        row("Arbeitsspeicher (gesamt)", gb(ram))
        row("Swap", if (swap > 0) gb(x.optLong("swap_free")) + (if (e) " free of " else " frei von ") + gb(swap) else if (e) "none" else "keiner")
    }
    row("Offene Dateien", "${x.optInt("fds_open")} / ${x.optInt("fds_limit")}")
    row("Gerät läuft seit", up(x.optLong("uptime")))
    row("Erlaubte Verbindungen", "${x.optInt("max_sessions")} · " + (if (e) "per peer " else "je Gegenstelle ") + x.optInt("max_per_ip"))
    row("Gleichzeitige Kanal-Zähler", x.optInt("workers").toString())
    Line()
    val head = @Composable { s: String -> T(s, 13.5f, 700, modifier = Modifier.padding(top = 14.dp, bottom = 4.dp)) }
    val note = @Composable { k: Int, s: String ->
        Row(Modifier.padding(vertical = 4.dp)) {
            T(if (k == 0) "✓" else if (k == 1) "•" else "!", 13.5f, 700, if (k == 0) p.ac else if (k == 1) p.mut else if (k == 2) WARN else BAD, Modifier.padding(start = 1.dp, end = 12.dp), raw = true)
            T(s, 13.5f, 400, lh = 19f, raw = true)
        }
    }
    head("Bewertung")
    var bad = 0
    if (x.optBoolean("known")) {
        if (ram < 1536L shl 20) { bad++; note(2, if (e) "Little memory: the node works as a seeder with few connections." else "Wenig Speicher: Der Node arbeitet als Seeder mit wenigen Verbindungen.") }
        if (swap > 0 && x.optLong("swap_free") < swap / 2) { bad++; note(2, if (e) "Swap is heavily used: the device is short of memory." else "Swap ist stark belegt: Dem Gerät fehlt Arbeitsspeicher.") }
    }
    val dt = x.optLong("disk_total")
    if (dt > 0) {
        val f = x.optLong("disk_free").toDouble() / dt
        if (f < .1) { bad++; note(3, if (e) "Data disk almost full (under 10 % free). Lower the storage limit or free space." else "Datenplatte fast voll (unter 10 % frei). Speicherlimit senken oder Platz schaffen.") }
        else if (f < .2) { bad++; note(2, if (e) "Data disk under 20 % free." else "Datenplatte unter 20 % frei.") }
    }
    if (x.optDouble("load1") > cores) { bad++; note(2, if (e) "Load is above the number of cores: background work slows down on its own." else "Die Last liegt über der Kernzahl: Hintergrundarbeit bremst sich selbst.") }
    if (x.optInt("fds_limit") < 4096) { bad++; note(2, if (e) "File limit is low (${x.optInt("fds_limit")})." else "Dateilimit ist niedrig (${x.optInt("fds_limit")}).") }
    if (x.optBoolean("pressure")) { bad++; note(2, if (e) "The device is under load right now: counting and other background work pause." else "Das Gerät ist gerade stark ausgelastet: Zählen und andere Hintergrundarbeit pausieren.") }
    if (cores < 2) note(1, if (e) "One core: channel counting runs one at a time." else "Ein Kern: Die Kanalzählung läuft einzeln.")
    if (!Droid.battery) note(1, if (e) "Android may stop background apps: allow it under Settings → Phone & battery." else "Android kann Hintergrund-Apps beenden: unter Einstellungen → Handy & Akku erlauben.")
    if (bad == 0) note(0, if (e) "No problems found for this device." else "Für dieses Gerät wurden keine Probleme gefunden.")
    head("Geeignet für")
    note(0, if (e) "Seeder: yes" else "Seeder: ja")
    val full = ram >= 2L shl 30
    note(if (full) 0 else 2, (if (e) "Full node with interface: " else "Voller Node mit Oberfläche: ") + if (full) (if (e) "yes" else "ja") else if (e) "only limited" else "nur eingeschränkt")
}

/** Dauer in Worten wie „12 Min“ */
private fun dur(n0: Double): String {
    val n = Math.round(n0)
    val h = if (german) "Std" else "h"
    val m = if (german) "Min" else "min"
    return if (n < 60) "$n s" else if (n < 3600) "${Math.round(n / 60.0)} $m" else "${n / 3600} $h ${Math.round(n % 3600 / 60.0)} $m"
}

@Composable
private fun ColumnScope.Work(r: JSONObject) {
    val p = pal
    Kv("Laufzeit des Nodes", up(r.optLong("uptime")))
    Kv("Verbindungen", r.optInt("conns").toString())
    Kv("Last (1 Min)", r.optString("load1"))
    Kv("Arbeitsspeicher des Handys", sz(r.optLong("mem_total") - r.optLong("mem_avail")) + " " + tr("von") + " " + sz(r.optLong("mem_total")))
    Kv("Blobs auf der Platte", nf(r.optLong("blob_files")), note = "(Anzahl)")
    Kv("Header-Datei", sz(r.optLong("headers")))
    Kv("Upload-Zwischenspeicher", sz(r.optLong("uploads")))
    Line(8.dp)
    Sec("Last und Ressourcen", 18.dp)
    Hint("Messung alle 5 Sekunden. Verlauf der letzten Stunde, Auswertung seit dem Start des Nodes.", Modifier.padding(bottom = 4.dp))
    var j by remember { mutableStateOf<JSONObject?>(null) }
    Poll(5_000) { j = Api.get("/api/perf", 8_000) }
    val x = j ?: return Hint("lade …")
    val n = x.sub("now")
    val k = x.sub("peaks")
    val at = { q: String ->
        val a = k.optJSONArray(q)
        val t = a?.optLong(1) ?: 0
        if (t <= 0) "" else " (" + (if (german) "vor " else "") + dur(maxOf(1.0, (n.optLong("t") - t).toDouble())) + (if (german) ")" else " ago)")
    }
    val pk = { q: String -> k.optJSONArray(q)?.optDouble(0) ?: 0.0 }
    Kv("Arbeitsspeicher, Spitze", sz(pk("rss").toLong()) + at("rss"))
    Kv("CPU, Spitze", num(pk("cpu"), 1) + " %" + at("cpu"))
    Kv("Peer-Sitzungen (jetzt / Spitze)", "${n.optInt("sessions")} / ${pk("sessions").toInt()}" + at("sessions"))
    Kv("Threads (jetzt / Spitze)", "${n.optInt("threads")} / ${pk("threads").toInt()}")
    Kv("Senderate jetzt", sz(n.optLong("tx")) + "/s")
    Kv("Downloads / Videoauslieferungen aktiv", "${n.optInt("jobs")} Downloads · ${n.optInt("plays")} Videos")
    val cols = x.optJSONArray("cols")
    val ix = { c: String -> (0 until (cols?.length() ?: 0)).firstOrNull { cols?.optString(it) == c } ?: 0 }
    val series = x.rows("series")
    val col = { c: String -> ix(c).let { i -> series.map { it.optDouble(i, 0.0) } } }
    Chart("Arbeitsspeicher", col("rss"), Color(0xff4f9e86)) { sz(it.toLong()) }
    Chart("CPU", col("cpu"), Color(0xff2f7df6)) { num(it, 1) + " %" }
    Chart("Peer-Sitzungen", col("sessions"), Color(0xffc9a14f)) { it.toInt().toString() }
    Chart("Senderate", col("tx"), Color(0xff8a6fd1)) { sz(it.toLong()) + "/s" }
    val all = maxOf(1, x.sub("all").optInt("n", 1))
    val part = @Composable { m: JSONObject, names: List<Pair<String, String>> ->
        var any = false
        names.forEach { (key, name) ->
            val q = m.optJSONObject(key)?.takeIf { it.optInt("n") > 0 } ?: return@forEach
            any = true
            Row(Modifier.fillMaxWidth().padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                T(name, 15f, 600, modifier = Modifier.weight(1f))
                T(num(100.0 * q.optInt("n") / all, 1).removeSuffix(".0") + " % " + tr("der Zeit") + " (" + dur(q.optInt("n") * 5.0) + ")", 12f, 400, p.mut, raw = true)
            }
            listOf(
                listOf("CPU" to num(q.optDouble("cpu_avg"), 1) + " / " + num(q.optDouble("cpu_max"), 1) + " %", "RAM" to sz(q.optLong("rss_avg")) + " / " + sz(q.optLong("rss_max"))),
                listOf("Senden" to sz(q.optLong("tx_avg")) + "/s", "Sitzungen max" to q.optInt("sess_max").toString()),
            ).forEach { l ->
                Row(Modifier.padding(top = 6.dp)) {
                    l.forEach { (a, b) ->
                        Column(Modifier.weight(1f)) {
                            T(a, 11.5f, 400, p.mut)
                            T(b, 13.5f, 400, modifier = Modifier.padding(top = 3.dp), raw = true)
                        }
                    }
                }
            }
        }
        if (!any) Hint("noch keine Messung")
    }
    Line(14.dp)
    Sec("Last nach Tätigkeit", 18.dp)
    part(x.sub("act"), listOf("idle" to "Leerlauf", "serve" to "Liefert an Peers", "load" to "Lädt herunter", "mixed" to "Lädt und liefert", "play" to "Spielt Video aus"))
    Line(14.dp)
    Sec("Last nach parallelen Peer-Sitzungen", 18.dp)
    part(x.sub("par"), listOf("0" to "Keine Sitzung", "1-4" to "1 bis 4 Sitzungen", "5-16" to "5 bis 16 Sitzungen", "17+" to "Über 16 Sitzungen"))
    Hint(
        "CPU und RAM: Durchschnitt / Spitze. CPU in Prozent eines Kerns, bei mehreren Kernen sind Werte über 100 % möglich. Die Auswertung liegt nur im Arbeitsspeicher und beginnt nach einem Neustart von vorn. \"Spielt Video aus\" zählt auch, solange ein pausiertes Video seine Verbindung offen hält.",
        Modifier.padding(top = 12.dp),
    )
}

/** Kleine Kurve mit Fläche, Höchstwert steht rechts darüber. */
@Composable
fun Chart(title: String, v: List<Double>, c: Color, show: (Double) -> String) {
    val p = pal
    val mx = v.maxOrNull() ?: 0.0
    Row(Modifier.fillMaxWidth().padding(top = 10.dp)) {
        T(title, 12f, 400, p.mut, Modifier.weight(1f))
        T("max " + show(mx), 12f, 400, p.mut, raw = true)
    }
    Canvas(Modifier.padding(top = 5.dp).fillMaxWidth().height(54.dp).clip(RoundedCornerShape(8.dp)).background(p.soft)) {
        if (v.size < 2 || mx <= 0) return@Canvas
        val line = Path()
        v.forEachIndexed { i, y ->
            val a = Offset(i * size.width / (v.size - 1), size.height - 3.dp.toPx() - (y / mx).toFloat() * (size.height - 8.dp.toPx()))
            if (i == 0) line.moveTo(a.x, a.y) else line.lineTo(a.x, a.y)
        }
        val area = Path().apply {
            addPath(line)
            lineTo(size.width, size.height)
            lineTo(0f, size.height)
            close()
        }
        drawPath(area, c.copy(alpha = .18f))
        drawPath(line, c, style = Stroke(1.5.dp.toPx()))
    }
}

/** Diagnose zum Weitergeben: dieselben Zeilen wie auf der Webseite, dazu Stand und Art der App. */
object Diag {
    private val EN = listOf(
        "LBRY Oxide Diagnose ·" to "LBRY Oxide diagnosis ·", "Eigene Android-Oberfläche" to "Native Android interface",
        "Akku-Ausnahme " to "battery exemption ", "Mitteilung " to "notification ", "Mobilnetz " to "mobile data ", " · Stufe " to " · level ",
        "Arbeitsspeicher der Oberfläche (Java/Kotlin): " to "Interface memory (Java/Kotlin): ", "Speicher je Menge (Anzahl · geschaetzt):" to "Memory per set (count · estimated):",
        "CPU-Zeit je Aufgabe (Name, Threads, gesamt s, zuletzt s in " to "CPU time per task (name, threads, total s, recent s in ",
        "Threads nach Name (mehr als einer): " to "Threads by name (more than one): ",
        "CPU-Zeit Prozess gesamt (s) · davon laufende Threads · davon bereits beendete Threads: " to "CPU time of the process (s) · running threads · finished threads: ",
        "Beendete Threads nach Name (Name, Anzahl, CPU s): " to "Finished threads by name (name, count, CPU s): ",
        "Ankündigungen seit Start: neu " to "Announcements since start: new ", " · erneut " to " · repeated ", " · aus Merkzettel gestrichen " to " · removed from the list ",
        "Blob-Index (Schwelle ab " to "Blob index (from ", "): aktiv, " to "): active, ", "): wird aufgebaut" to "): being built", "): nicht aktiv" to "): not active",
        "Signaturprüfung, verschiedene Claims seit Start: gültig " to "Signature check, distinct claims since start: valid ", " · ungültig " to " · invalid ", " · nicht prüfbar " to " · not checkable ",
        "Anfragen an den Node nach Adresse, Server-Zeit (Adresse · Anzahl · Dauer gesamt s · CPU s):" to "Requests to the node by address, server time (address · count · total s · CPU s):",
        "Arbeitsspeicher nach Bereich (gesamt " to "Memory by area (total ", " MB, davon Heap/anonym " to " MB, heap/anonymous ", " MB, Dateien " to " MB, files ",
    )

    fun text(): String {
        val s = Nd.st
        val r = Nd.res
        val l = ArrayList<String>()
        val yes = { b: Boolean -> if (german) (if (b) "ja" else "nein") else if (b) "yes" else "no" }
        l += "LBRY Oxide Diagnose · " + stamp(System.currentTimeMillis() / 1000)
        l += "Eigene Android-Oberfläche ${BuildInfo.text} · Node ${r.optString("ver")} · Android ${android.os.Build.VERSION.RELEASE} · ${android.os.Build.MANUFACTURER} ${android.os.Build.MODEL}"
        l += "Akku-Ausnahme ${yes(Droid.battery)}, Mitteilung ${yes(Droid.notif)}, Mobilnetz ${yes(Droid.metered)} · Stufe ${Prefs.energy}"
        l += "Node: " + tr(if (Nd.on) "An" else "Aus") + " · " + tr("seit") + " " + up(s.optLong("uptime"))
        l += "DHT: " + (if (Nd.running) "" else tr("aus") + " · ") + "${Nd.contacts} " + tr("Kontakte") + s.optLong("netsize").let { if (it > 0) " · ≈ ${nf(it)}" else "" }
        l += tr("iroh-Brücke") + ": " + Nd.roleName(Nd.br.optString("mode"))
        l += "Blobs: ${nf(s.optLong("blobs"))} · ${sz(s.optLong("used_bytes"))} · " + tr("Limit") + " " + sz(s.optLong("limit_bytes"))
        val rt = Runtime.getRuntime()
        l += tr("Arbeitsspeicher") + ": " + sz(r.optLong("rss")) + " · CPU " + num(maxOf(0.0, r.optDouble("cpu", 0.0)), 1) + " % · Threads ${r.optInt("threads")}"
        l += "Arbeitsspeicher der Oberfläche (Java/Kotlin): " + sz(rt.totalMemory() - rt.freeMemory()) + " · " + sz(android.os.Debug.getNativeHeapAllocatedSize()) + " native"
        l += tr("Arbeitsspeicher des Handys") + ": " + sz(r.optLong("mem_total") - r.optLong("mem_avail")) + " / " + sz(r.optLong("mem_total"))
        l += tr("Ganze Platte") + ": " + sz(r.optLong("disk_used")) + " / " + sz(r.optLong("disk_total")) + " · " + sz(r.optLong("disk_avail")) + " " + tr("frei")
        r.rows("ds").takeIf { it.isNotEmpty() }?.let { d ->
            l += "Speicher je Menge (Anzahl · geschaetzt):"
            d.forEach { l += " ${it.opt(0)} · ${it.opt(1)} · " + num(it.optDouble(2) / 1048576, 1) + " MB" }
        }
        val th = r.sub("thr")
        th.rows("top").takeIf { it.isNotEmpty() }?.let { t ->
            l += "CPU-Zeit je Aufgabe (Name, Threads, gesamt s, zuletzt s in ${th.opt("win")} s):"
            t.forEach { l += " ${it.opt(0)} · ${it.opt(1)} · ${it.opt(2)} · ${it.opt(3)}" }
            th.rows("cnt").takeIf { it.isNotEmpty() }?.let { c -> l += "Threads nach Name (mehr als einer): " + c.joinToString(", ") { "${it.opt(0)} ×${it.opt(1)}" } }
            val pr = th.optDouble("proc", -1.0)
            val lv = th.optDouble("live", 0.0)
            if (pr >= 0) l += "CPU-Zeit Prozess gesamt (s) · davon laufende Threads · davon bereits beendete Threads: $pr · $lv · " + num(maxOf(0.0, pr - lv), 1)
            th.rows("exited").takeIf { it.isNotEmpty() }?.let { c -> l += "Beendete Threads nach Name (Name, Anzahl, CPU s): " + c.joinToString(", ") { "${it.opt(0)} ×${it.opt(1)} ${it.opt(2)}" } }
            th.optJSONArray("ann")?.let { l += "Ankündigungen seit Start: neu ${it.opt(0)} · erneut ${it.opt(1)} · aus Merkzettel gestrichen ${it.opt(2)}" }
            th.optJSONArray("bi")?.let {
                l += "Blob-Index (Schwelle ab ${nf(it.optLong(7))} Blobs" + if (it.optInt(0) != 0) "): aktiv, ${it.opt(2)} Blobs, ${sz(it.optLong(3))}" else if (it.optInt(1) != 0) "): wird aufgebaut" else "): nicht aktiv"
            }
            th.optJSONArray("sig")?.let { l += "Signaturprüfung, verschiedene Claims seit Start: gültig ${it.opt(0)} · ungültig ${it.opt(1)} · nicht prüfbar ${it.opt(2)}" }
            th.rows("reqs").takeIf { it.isNotEmpty() }?.let { q ->
                l += "Anfragen an den Node nach Adresse, Server-Zeit (Adresse · Anzahl · Dauer gesamt s · CPU s):"
                q.forEach { l += " ${it.opt(0)} · ${it.opt(1)} · ${it.opt(2)} · ${it.opt(3)}" }
            }
        }
        val mm = r.sub("mem")
        mm.rows("top").takeIf { it.isNotEmpty() }?.let { t ->
            l += "Arbeitsspeicher nach Bereich (gesamt ${mm.optLong("rss") / 1024} MB, davon Heap/anonym ${mm.optLong("anon") / 1024} MB, Dateien ${mm.optLong("file") / 1024} MB):"
            t.forEach { l += " ${it.opt(0)} · " + num(it.optDouble(1) / 1024, 1) + " MB" }
        }
        var t = l.joinToString("\n")
        if (!german) EN.forEach { (a, b) -> t = t.replace(a, b) }
        return t
    }
}

object BuildInfo {
    var name = ""
        private set

    /** Nummer und Bauzeit in Ortszeit */
    val text: String get() = name + " · " + stamp(BuildConfig.BUILT)

    fun load(c: Context) {
        name = try {
            c.packageManager.getPackageInfo(c.packageName, 0).versionName ?: ""
        } catch (e: Exception) {
            ""
        }
    }
}
