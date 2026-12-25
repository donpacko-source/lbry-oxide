package org.lbrynode.droid

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.InputStream
import java.text.Normalizer
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.TimeZone

/** Viele Videos oder Dateien nacheinander veröffentlichen: Die Warteschlange läuft auf dem Node, die Dateien gehen Stück für Stück dorthin. */
class Batch(private val kind: String, private val url: String) {
    /** Ein Eintrag: open liefert den Inhalt von vorn */
    class X(val id: String, val body: JSONObject, val title: String, val size: Long, val open: (Context) -> InputStream)

    var j by mutableStateOf(JSONObject())
        private set

    /** Was gerade übertragen wird: „2 von 9 · 40 %“ */
    var line by mutableStateOf("")
        private set
    var err by mutableStateOf("")
    var job by mutableStateOf<Job?>(null)
        private set
    val on: Boolean get() = j.optBoolean("on")
    val other: Boolean get() = j.optBoolean("other")
    val sending: Boolean get() = job?.isActive == true
    val items: List<JSONObject> get() = j.list("items")

    suspend fun pull() {
        val r = Api.get(url, 10_000)
        if (r.optBoolean("ok")) j = r
    }

    private suspend fun post(p: String, o: JSONObject? = null): JSONObject {
        val r = Api.post(p, o?.toString() ?: "")
        if (!r.optBoolean("ok")) throw Failed(r.optString("error").ifEmpty { "Fehler" })
        return r
    }

    suspend fun start(channel: String, bid: String, limit: String, pw: String) {
        if (other) throw Failed("Gerade läuft eine andere Veröffentlichung. Warte, bis sie fertig ist.")
        val o = JSONObject().put("pw", pw).put("channel", channel).put("bid", bid.trim().replace(',', '.')).put("limit", limit.trim().replace(',', '.')).put("base", PicHost.address())
        if (kind != "yt") o.put("kind", kind)
        j = post("/api/yt/start", o)
    }

    fun act(a: String, id: String) = work {
        try {
            j = post("/api/yt/$a?id=$id")
            err = ""
        } catch (e: Exception) {
            err = if (e is Failed) tr(e.message ?: "Fehler") else tr("nicht erreichbar")
        }
    }

    fun stop() {
        job?.cancel()
        line = ""
        work { j = post("/api/yt/stop") }
    }

    fun hide() = work { items.filter { it.optString("state") == "fertig" }.forEach { j = post("/api/yt/drop?id=" + it.optString("id")) } }

    /** Nacheinander übertragen. Bricht etwas ab, geht es später an derselben Stelle weiter. */
    fun send(c0: Context, l: List<X>, then: () -> Unit = {}) {
        if (sending || l.isEmpty()) return
        val c = c0.applicationContext
        err = ""
        job = Store.scope.launch {
            try {
                val ok = ArrayList<X>()
                for (x in l) try {
                    post("/api/yt/add", x.body)
                    ok.add(x)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    err = x.title + ": " + tr(if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar")
                }
                pull()
                for ((n, x) in ok.withIndex()) {
                    val say = { p: Float -> line = tr("Überträgt") + " ${n + 1} " + tr("von") + " ${ok.size} · ${Math.round(p * 100)} % · " + tr("App nicht beenden") }
                    say(0f)
                    if (!on) break
                    try {
                        push(c, x, say)
                    } catch (e: CancellationException) {
                        throw e
                    } catch (e: Exception) {
                        err = x.title + ": " + tr(if (e is Failed) e.message ?: "Fehler" else "Der Node ist nicht erreichbar")
                    }
                    pull()
                }
            } finally {
                line = ""
                then()
            }
        }
    }

    private suspend fun push(c: Context, x: X, say: (Float) -> Unit) {
        val a = post("/api/yt/add", x.body)
        var off = a.optLong("have")
        when (a.optString("state")) {
            "neu" -> {}
            "fehler" -> {
                val i = post("/api/yt/retry?id=" + x.id).list("items").firstOrNull { it.optString("id") == x.id }
                if (i == null || i.optString("state") != "neu") return
                off = i.optLong("have")
            }
            else -> return
        }
        withContext(Dispatchers.IO) {
            x.open(c).use { s ->
                var skip = off
                val trash = ByteArray(1 shl 16)
                while (skip > 0) {
                    val k = s.read(trash, 0, minOf(skip, trash.size.toLong()).toInt())
                    if (k < 0) throw Failed("Die ZIP-Datei ist beschädigt")
                    skip -= k
                }
                val b = ByteArray(4 shl 20)
                while (off < x.size) {
                    var n = 0
                    while (n < b.size) {
                        val k = s.read(b, n, b.size - n)
                        if (k < 0) break
                        n += k
                    }
                    if (n == 0) throw Failed("Die ZIP-Datei ist beschädigt")
                    off = piece(x.id, off, b.copyOf(n))
                    val p = off.toFloat() / x.size
                    withContext(Dispatchers.Main) { say(p) }
                }
            }
        }
    }

    /** Ein Stück senden, bei Aussetzern mehrmals. Kam es doch an, wird es nicht noch einmal geschickt. */
    private suspend fun piece(id: String, off: Long, d: ByteArray): Long {
        var t = 0
        while (true) {
            try {
                val r = Api.bytes("/api/yt/chunk?id=$id&off=$off", "application/octet-stream", d)
                if (!r.optBoolean("ok")) throw Failed(r.optString("error").ifEmpty { "Fehler" })
                val h = r.optLong("have")
                if (h == off + d.size) return h
                if (h != off) throw Failed("Übertragung passt nicht zusammen, bitte noch einmal starten")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Failed) {
                throw e
            } catch (e: Exception) {
            }
            if (t >= 8) throw Failed("Der Node ist nicht erreichbar")
            delay(minOf(15_000L, 1000L shl t++))
            try {
                val i = Api.get(url, 10_000).list("items").firstOrNull { it.optString("id") == id }
                if (i != null && i.optLong("have") == off + d.size) return off + d.size
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
        }
    }

    companion object {
        val yt = Batch("yt", "/api/yt")
        val folder = Batch("ord", "/api/folder")
        val release = Batch("rel", "/api/release")
        val STATE = mapOf("neu" to "wird übertragen", "holen" to "wird von GitHub geladen", "da" to "wird vorbereitet", "bereit" to "wartet auf Veröffentlichung", "fertig" to "veröffentlicht", "fehler" to "Fehler")
        fun norm(s: String): String = Normalizer.normalize(s, Normalizer.Form.NFKC).lowercase()

        /** Dauer: Der Node lässt zwischen zwei Einträgen etwa drei Minuten Abstand */
        fun time(n: Int): String = tr("Dauer mindestens") + " " + if (n * 3 < 90) "${n * 3} " + tr("Minuten") else "${Math.round(n / 20.0)} " + tr("Stunden")
        fun lbc(v: Double, d: Int = 4) = num(v, d) + " LBC"
        fun up3(v: Double) = java.math.BigDecimal(Math.ceil(v * 1000) / 1000).setScale(3, java.math.RoundingMode.HALF_UP).stripTrailingZeros().toPlainString()

        /** Tabelle mit Anführungszeichen. Trennzeichen ist, was in der ersten Zeile öfter vorkommt. */
        fun csv(t0: String): List<List<String>> {
            val t = t0.removePrefix("\ufeff")
            val first = t.substringBefore('\n')
            val d = if (first.count { it == ';' } > first.count { it == ',' }) ';' else if ('\t' in first && ',' !in first) '\t' else ','
            val rows = ArrayList<List<String>>()
            var r = ArrayList<String>()
            val c = StringBuilder()
            var q = false
            var i = 0
            while (i < t.length) {
                val x = t[i]
                if (q) {
                    if (x == '"') {
                        if (i + 1 < t.length && t[i + 1] == '"') {
                            c.append('"')
                            i++
                        } else q = false
                    } else c.append(x)
                } else if (x == '"' && c.isEmpty()) q = true
                else if (x == d) {
                    r.add(c.toString())
                    c.clear()
                } else if (x == '\n') {
                    r.add(c.toString().removeSuffix("\r"))
                    rows.add(r)
                    r = ArrayList()
                    c.clear()
                } else c.append(x)
                i++
            }
            if (c.isNotEmpty() || r.isNotEmpty()) {
                r.add(c.toString())
                rows.add(r)
            }
            return rows
        }
    }
}

/** Kosten für viele Einträge, vom Node gerechnet */
private class Cost(val fees: JSONObject, val balance: Long) {
    fun of(ids: List<String>) = ids.sumOf { fees.optLong(it) } / 1e8
}

private suspend fun cost(l: List<JSONObject>): Cost {
    val r = ask("/api/yt/cost", JSONObject().put("base", PicHost.address()).put("items", JSONArray(l)))
    if (!r.optBoolean("ok")) throw Failed(r.optString("error").ifEmpty { "Fehler" })
    return Cost(r.sub("fees"), r.optLong("balance"))
}

@Composable
private fun Label(s: String, content: @Composable () -> Unit) = Column(Modifier.padding(top = 12.dp)) {
    T(s, 13.5f, 400, modifier = Modifier.padding(bottom = 5.dp), lh = 19f)
    content()
}

@Composable
private fun Warn(s: String) = T(s, 13f, 400, modifier = Modifier.padding(top = 14.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Color(0x1fffaa3c)).padding(12.dp, 10.dp), lh = 19.5f)

/** Stand der Warteschlange: wie viel fertig ist, was gerade läuft, was hängt */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.Runs(b: Batch, word: String, missing: String, done: String, free: Boolean, resume: Boolean) {
    val p = pal
    Poll(if (b.on || b.sending) 4_000 else 15_000, b.on || b.sending) { b.pull() }
    if (b.other) Hint("Gerade läuft eine andere Veröffentlichung. Warte, bis sie fertig ist.", Modifier.padding(top = 12.dp))
    val l = b.items
    if (l.isEmpty() && !b.on) return
    val n = l.count { it.optString("state") == "fertig" }
    val open = l.filter { it.optString("state") != "fertig" }.sortedByDescending { it.optString("state") == "fehler" }
    Line(16.dp)
    Row(Modifier.fillMaxWidth().padding(top = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        T(nf(n) + " " + tr("von") + " " + nf(l.size) + " " + tr(word), 15f, 600, modifier = Modifier.weight(1f), raw = true)
        if (b.on) Hint(num(b.j.optLong("spent") / 1e8, 3) + " / " + num(b.j.optLong("limit") / 1e8, 3) + " LBC", raw = true)
    }
    Bar(if (l.isEmpty()) 0f else n.toFloat() / l.size, modifier = Modifier.padding(vertical = 10.dp))
    if (b.line.isNotEmpty()) T(b.line, 13.5f, 400, lh = 19f, raw = true)
    else if (b.on) T(if (l.any { it.optString("state") == "neu" }) missing else done, 13.5f, 400, lh = 19.5f)
    if (b.j.optString("msg").isNotEmpty()) Hint(b.j.optString("msg"), Modifier.padding(top = 3.dp))
    if (b.err.isNotEmpty()) T(b.err, 13.5f, 400, BAD, Modifier.padding(top = 4.dp), lh = 19f, raw = true)
    open.take(40).forEach { i ->
        val bad = i.optString("state") == "fehler"
        val id = i.optString("id")
        Entry2(i.optString("title"), i.optString("err").ifEmpty { if (!b.on) "wartet auf den Start" else Batch.STATE[i.optString("state")] ?: "" }.let { tr(it) }) {
            if (bad) Btn("Nochmal") { b.act("retry", id) }
            if (!b.on) Btn("Entfernen") { b.act("drop", id) }
        }
    }
    if (open.size > 40) Hint("… " + tr("und") + " ${open.size - 40} " + tr("weitere"), raw = true)
    if (b.on) return Btn(if (b.j.optBoolean("stopping")) "hält an …" else "Anhalten", Modifier.padding(top = 6.dp), live = !b.j.optBoolean("stopping")) { b.stop() }
    if (n > 0 && !b.other && kindOf(b) != "yt") Btn("Fertige ausblenden", Modifier.padding(top = 6.dp)) { b.hide() }
    val ready = open.count { it.optString("state") in setOf("da", "bereit", "holen") }
    if (!free || b.other || b.sending || open.isEmpty()) return
    if (resume && open.any { it.optString("state") == "neu" }) Hint("Zum Fortsetzen wähle oben denselben Export noch einmal aus. Schon Übertragenes bleibt erhalten.", Modifier.padding(top = 8.dp))
    if (ready == 0) return
    if (resume && open.none { it.optString("state") == "neu" }) Hint("Alles ist übertragen. Gib dein Passwort ein, dann macht der Node weiter.", Modifier.padding(top = 8.dp))
    var ch by remember { mutableStateOf(Acc.channel?.name ?: Acc.chans.firstOrNull()?.name.orEmpty()) }
    var lim by remember { mutableStateOf(Batch.up3(open.size * .021)) }
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val go = {
        busy = true
        msg = "prüfe …"
        work {
            msg = try {
                b.start(ch, "0.001", lim, pw)
                pw = ""
                ""
            } catch (e: Exception) {
                if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
            } finally {
                busy = false
            }
        }
        Unit
    }
    Label("Kanal") { Select(Acc.chans.map { it.name to it.name }, ch, raw = true) { ch = it } }
    Label("Höchstens ausgeben, mit Einsatz (LBC)") { Field(lim, "", Modifier.fillMaxWidth(), number = true) { lim = it } }
    Label("Wallet-Passwort") { PwField(pw, { pw = it }, "Wallet-Passwort", Modifier.fillMaxWidth()) { go() } }
    Btn("Fortsetzen", Modifier.padding(top = 6.dp), c = p.fg, live = !busy) { go() }
    if (msg.isNotEmpty()) Hint(msg)
}

private fun kindOf(b: Batch) = if (b === Batch.yt) "yt" else "ord"

/* ---- YouTube ---- */

/** Eigene YouTube-Videos aus dem Google-Export. Das ZIP wird hier auf dem Handy gelesen, an den Node gehen nur die ausgewählten Videos. */
object Tube {
    class M(val id: String, val title: String, val desc: String, val open: Boolean, val priv: String, val lang: String, val date: Long, val tags: String) {
        val key = clean(title)
    }

    class V(val e: Zip.E?, val uri: Uri, val id: String, val title: String, val desc: String, val tags: String, val lang: String, val ext: String, val size: Long, val date: Long, val open: Boolean, var note: String) {
        var done = false
        fun body(keep: Boolean) = JSONObject().put("id", id).put("title", title).put("desc", desc.take(1500)).put("tags", tags).put("lang", lang).put("ext", ext).put("size", size).put("date", if (keep) date else 0)
    }

    var list by mutableStateOf<List<V>>(emptyList())
        private set
    val sel = mutableStateMapOf<String, Boolean>()
    var msg by mutableStateOf("")
    var keep by mutableStateOf(Store.get("yt_date") == "1")
    private val VID = Regex("\\.(mp4|m4v|mov|webm|mkv|avi|mpe?g|3gp|wmv|flv)$", RegexOption.IGNORE_CASE)

    fun clean(s: String): String = Batch.norm(s).replace(Regex("[^\\p{L}\\p{N}]"), "")

    fun drop() {
        list = emptyList()
        sel.clear()
    }

    /** Angaben zu den Videos: Spalten am Namen (deutsch, englisch) oder am Inhalt erkennen */
    fun meta(t: String): List<M> {
        val rows = Batch.csv(t)
        if (rows.size < 2) return emptyList()
        val h = rows[0].map { it.trim().lowercase() }
        val d = rows.drop(1).filter { it.size > 1 }
        fun col(r: String, no: String = "") = h.indexOfFirst { Regex(r).containsMatchIn(it) && (no.isEmpty() || !Regex(no).containsMatchIn(it)) }
        fun most(r: String) = h.indices.firstOrNull { i -> d.count { Regex(r).containsMatchIn(it.getOrElse(i) { "" }.trim()) } >= maxOf(1.0, d.size * .8) } ?: -1
        var id = col("^video[- ]?id$")
        if (id < 0) id = most("^[\\w-]{11}$")
        val ti = col("titel|title", "sprache|language|segment")
        val de = col("beschreibung|description", "sprache|language|segment")
        val pr = col("datenschutz|privacy|sichtbarkeit")
        val la = col("(titel|title).*(sprache|language)|(sprache|language).*(titel|title)")
        var da = col("(veröffentlich|publish).*(zeit|time)|publish")
        if (da < 0 || d.none { it.getOrElse(da) { "" }.isNotEmpty() }) da = col("(erstell|creat).*(zeit|time)")
        if (da < 0) da = most("^\\d{4}-\\d\\d-\\d\\dT")
        val tg = h.indices.filter { Regex("(^|\\W)(tag|schlagwort|keyword)").containsMatchIn(h[it]) }
        if (id < 0 || ti < 0) return emptyList()
        return d.map { r ->
            fun g(i: Int) = if (i < 0) "" else r.getOrElse(i) { "" }.trim()
            M(g(id), g(ti), g(de), Regex("(?i)^(public|öffentlich)$").matches(g(pr)), g(pr), g(la).take(2).lowercase(), time(g(da)), tg.map { g(it) }.filter { it.isNotEmpty() }.take(5).joinToString(", "))
        }.filter { Regex("[\\w-]{11}").matches(it.id) && it.title.isNotEmpty() }
    }

    private fun time(s: String): Long {
        val m = Regex("^(\\d{4})-(\\d\\d)-(\\d\\d)(?:T(\\d\\d):(\\d\\d):(\\d\\d))?").find(s) ?: return 0
        val c = Calendar.getInstance(TimeZone.getTimeZone("UTC"))
        c.clear()
        val g = m.groupValues.map { it.toIntOrNull() ?: 0 }
        c.set(g[1], g[2] - 1, g[3], g[4], g[5], g[6])
        val z = Regex("([+-])(\\d\\d):?(\\d\\d)$").find(s)?.takeIf { s.length > 19 }?.let { (if (it.groupValues[1] == "-") -1 else 1) * (it.groupValues[2].toInt() * 3600 + it.groupValues[3].toInt() * 60) } ?: 0
        return c.timeInMillis / 1000 - z
    }

    private class R(val e: Zip.E?, val uri: Uri, val name: String, val size: Long)

    /** Dateien und Angaben zusammenführen. Google kürzt lange Dateinamen, deshalb zählt auch ein langer gemeinsamer Anfang. */
    private fun match(files: List<R>, ms: List<M>): List<V> {
        val m = ms.distinctBy { it.id }
        val used = HashSet<String>()
        return files.map { r ->
            val base = r.name.substringAfterLast('/')
            val stem = base.replace(Regex("\\.[^.]+$"), "")
            val plain = stem.replace(Regex("\\s*\\(\\d+\\)$"), "")
            val k = clean(plain)
            var c = m.filter { it.key == clean(stem) }
            if (c.isEmpty()) c = m.filter { it.key == k }
            if (c.isEmpty() && k.length >= 20) c = m.filter { it.key.startsWith(k) }
            val x = c.singleOrNull()?.takeIf { used.add(it.id) }
            val ext = base.substringAfterLast('.').lowercase()
            if (x != null) return@map V(r.e, r.uri, x.id, x.title, x.desc, x.tags, x.lang, ext, r.size, x.date, x.open, if (x.open) "" else if (x.priv.isNotEmpty()) "Auf YouTube nicht öffentlich" else "Sichtbarkeit unbekannt")
            var h = 5381L
            val s = base + r.size
            var i = 0
            while (i < s.length) {
                val q = s.codePointAt(i)
                h = (h * 33 and 0xffffffffL) xor q.toLong()
                i += Character.charCount(q)
            }
            V(r.e, r.uri, "datei-" + java.lang.Long.toString(h, 36) + "-" + java.lang.Long.toString(r.size, 36), plain, "", "", "", ext, r.size, 0, false, if (c.isNotEmpty()) "Mehrere Videos mit diesem Titel, ohne Beschreibung" else "Ohne Angaben im Export")
        }
    }

    fun read(c0: Context, l: List<Uri>) {
        if (l.isEmpty()) return
        val c = c0.applicationContext
        drop()
        msg = "lese den Export …"
        work {
            try {
                val vs = withContext(Dispatchers.IO) {
                    val all = ArrayList<R>()
                    for (u in l) {
                        val (n, s) = Bulky.info(c, u)
                        if (n.endsWith(".zip", true)) all.addAll(Zip.list(c, u).map { R(it, u, it.name, it.size) })
                        else if (Regex("\\.(tgz|gz|tar)$", RegexOption.IGNORE_CASE).containsMatchIn(n)) throw Failed("Bitte den Export als ZIP erstellen, nicht als TGZ")
                        else all.add(R(null, u, n, s))
                    }
                    val ms = ArrayList<M>()
                    all.filter { it.name.endsWith(".csv", true) && it.size < 50_000_000 }.forEach { r ->
                        try {
                            ms.addAll(meta(if (r.e != null) Zip.read(c, r.e) { String(it.readBytes()) } else c.contentResolver.openInputStream(r.uri)!!.use { String(it.readBytes()) }))
                        } catch (e: Exception) {
                        }
                    }
                    match(all.filter { VID.containsMatchIn(it.name) && it.size > 0 }, ms).sortedByDescending { it.date }
                }
                if (vs.isEmpty()) {
                    msg = "In dieser Auswahl sind keine Videos. Hast du alle ZIP-Dateien des Exports ausgewählt und „Videos“ angehakt?"
                    return@work
                }
                Batch.yt.pull()
                // Schon veröffentlicht? Titel mit den eigenen Einträgen vergleichen
                val own = try {
                    Own.all().map { clean(it.title) }.toSet()
                } catch (e: Exception) {
                    null
                }
                val by = Batch.yt.items.associateBy { it.optString("id") }
                vs.forEach { v ->
                    val i = by[v.id]
                    v.done = i?.optString("state") == "fertig"
                    if (!v.done && own != null && clean(v.title) in own) v.note = "Vermutlich schon auf deinem Kanal" else if (!v.done && v.open) sel[v.id] = true
                    if (i != null && !v.done) sel[v.id] = true
                }
                list = vs
                msg = if (own == null) "Dein Kanal ließ sich nicht abfragen. Achte selbst darauf, was schon veröffentlicht ist." else ""
            } catch (e: Exception) {
                msg = if (e is Failed) e.message ?: "Fehler" else "Diese Datei lässt sich nicht lesen."
            }
        }
    }

    fun send(c: Context) {
        val l = list.filter { sel[it.id] == true && !it.done }.sortedBy { it.date }
        drop()
        Batch.yt.send(c, l.map { v ->
            Batch.X(v.id, v.body(keep), v.title, v.size) { x -> if (v.e == null) x.contentResolver.openInputStream(v.uri)!! else Zip.stream(x, v.e) }
        }) {}
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.TubePage() {
    val p = pal
    val c = LocalContext.current
    val t = Tube
    val b = Batch.yt
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { t.read(c, it) }
    val go = { pick.launch(arrayOf("application/zip", "application/x-zip-compressed", "text/*", "video/*", "application/octet-stream")) }
    Lead("YouTube")
    if (t.list.isEmpty()) {
        T("Hol deine YouTube-Videos samt Titel und Beschreibung auf deinen Kanal.", 14f, 400, lh = 20f)
        Fold("So bekommst du den Export") {
            T("1. " + tr("Google Takeout öffnen"), 14f, 500, p.ac, Modifier.tap { link(c, "https://takeout.google.com/") }.padding(vertical = 5.dp), raw = true)
            listOf(
                "Erst „Auswahl aufheben“, dann nur YouTube ankreuzen. Bei den YouTube-Daten nur „Videos“ angehakt lassen.", "Als Dateityp ZIP wählen und den Export erstellen",
                "Google schickt dir eine E-Mail. Lade alle ZIP-Dateien herunter und wähle sie hier aus.",
            ).forEachIndexed { i, s -> T("${i + 2}. " + tr(s), 13.5f, 400, modifier = Modifier.padding(top = 6.dp), lh = 20f, raw = true) }
        }
    }
    Btn("Export auswählen", Modifier.padding(top = 6.dp), main = t.list.isEmpty(), live = !b.sending) { go() }
    if (t.msg.isNotEmpty()) T(t.msg, 13.5f, 400, modifier = Modifier.padding(top = 6.dp), lh = 19.5f)
    Runs(
        b, "übernommen", "Es fehlen noch Videos. Wähle oben denselben Export noch einmal aus, dann geht es weiter.", "Alles übertragen. Du kannst die Seite schließen, der Node macht allein weiter.", t.list.isEmpty(), true,
    )
    val l = t.list
    if (l.isEmpty() || b.sending) return
    val on = l.filter { t.sel[it.id] == true && !it.done }
    val fee = Pricer(l.filter { !it.done }.map { it.id to { it.body(false) } })
    Row(Modifier.fillMaxWidth().padding(top = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        T("${on.size} " + tr("von") + " ${l.size} " + tr("ausgewählt") + if (on.isNotEmpty()) " · " + Fmt.size(on.sumOf { it.size }) else "", 14.5f, 600, modifier = Modifier.weight(1f), raw = true)
        Btn("Alle") { l.forEach { if (!it.done) t.sel[it.id] = true } }
        Btn("Keine") { t.sel.clear() }
    }
    LazyColumn(Modifier.fillMaxWidth().heightIn(max = 420.dp).padding(top = 6.dp)) {
        items(l, key = { it.id }) { v ->
            Line()
            Row(Modifier.fillMaxWidth().alpha(if (v.done) .55f else 1f).tap { if (!v.done) t.sel[v.id] = t.sel[v.id] != true }.padding(2.dp, 11.dp), verticalAlignment = Alignment.CenterVertically) {
                TickBox(t.sel[v.id] == true && !v.done, !v.done)
                Column(Modifier.weight(1f).padding(start = 12.dp)) {
                    T(v.title, 14.5f, 400, max = 1, raw = true)
                    T(listOf(if (v.date > 0) day(v.date) else "", Fmt.size(v.size), if (v.done) tr("übernommen") else tr(v.note)).filter { it.isNotEmpty() }.joinToString(" · "), 12.5f, 400, p.mut, Modifier.padding(top = 3.dp), raw = true)
                }
            }
        }
    }
    Pay3(fee, on.map { it.id }, "Das Guthaben reicht nicht für alle ausgewählten Videos.", "Videos übernehmen", b, l.any { it.date > 0 }) { t.send(c) }
}

/** Gebühren für die Liste, einmal je Liste gerechnet */
@Composable
private fun Pricer(l: List<Pair<String, () -> JSONObject>>, key: Any = l.size): Pair<Cost?, String> {
    var r by remember(key) { mutableStateOf<Cost?>(null) }
    var e by remember(key) { mutableStateOf("") }
    LaunchedEffect(key) {
        delay(600)
        if (l.isEmpty()) return@LaunchedEffect
        try {
            r = cost(l.map { it.second() })
        } catch (x: CancellationException) {
            throw x
        } catch (x: Exception) {
            e = if (x is Failed) x.message ?: "Fehler" else "nicht erreichbar"
        }
    }
    return r to e
}

/** Kosten, Kanal, Höchstbetrag und Passwort, danach starten */
@Composable
private fun ColumnScope.Pay3(fee: Pair<Cost?, String>, ids: List<String>, short: String, label: String, b: Batch, dates: Boolean, check: () -> String = { "" }, then: suspend () -> Unit) {
    val p = pal
    val n = ids.size
    var ch by remember { mutableStateOf(Acc.channel?.name ?: Acc.chans.firstOrNull()?.name.orEmpty()) }
    var lim by remember { mutableStateOf("") }
    var typed by remember { mutableStateOf(false) }
    var bid by remember { mutableStateOf("0.001") }
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val one = bid.replace(',', '.').toDoubleOrNull() ?: 0.0
    val f = fee.first
    val c = f?.of(ids) ?: 0.0
    LaunchedEffect(n, one, f) { if (!typed) lim = if (n == 0) "" else Batch.up3(if (f != null) c * 1.25 + n * one else n * (one + .02)) }
    if (n > 0) {
        Line(16.dp)
        if (f != null) {
            Kv("Kosten", "≈ " + Batch.lbc(c))
            Kv("Einsatz, bleibt dein Geld", Batch.lbc(n * one))
            Kv("Dein Guthaben", Batch.lbc(f.balance / 1e8))
            if (f.balance / 1e8 < c + n * one) T(short, 13.5f, 400, BAD, lh = 19f)
        } else Hint(if (fee.second.isNotEmpty()) tr("Kosten gerade nicht berechenbar") + ": " + tr(fee.second) else tr("Kosten werden berechnet …"), Modifier.padding(top = 10.dp), raw = true)
        Line(8.dp)
    }
    if (Acc.chans.isEmpty()) return T("Du brauchst zuerst einen Kanal und ein Wallet.", 13.5f, 400, modifier = Modifier.padding(top = 12.dp), lh = 19f)
    val go = {
        val e = check()
        if (e.isNotEmpty()) msg = e else if (pw.isEmpty()) msg = "Bitte das Wallet-Passwort eingeben" else if (!busy && n > 0) {
            busy = true
            msg = "prüfe …"
            work {
                msg = try {
                    b.pull()
                    if (!b.on) b.start(ch, bid, lim, pw)
                    pw = ""
                    then()
                    ""
                } catch (x: Exception) {
                    if (x is Failed) x.message ?: "Fehler" else "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    Label("Kanal") { Select(Acc.chans.map { it.name to it.name }, ch, raw = true) { ch = it } }
    Label("Höchstens ausgeben, mit Einsatz (LBC)") { Field(lim, "", Modifier.fillMaxWidth(), number = true) { lim = it; typed = true } }
    Label("Wallet-Passwort") { PwField(pw, { pw = it }, "Wallet-Passwort", Modifier.fillMaxWidth()) { go() } }
    if (n > 0) Hint(tr("Den Einsatz bekommst du zurück, wenn du ein Video wieder löschst. Mehr als der Höchstbetrag wird nie ausgegeben.") + " " + Batch.time(n) + ".", Modifier.padding(top = 10.dp), raw = true)
    var more by remember { mutableStateOf(false) }
    T((if (more) "▾ " else "▸ ") + tr("Einsatz je Video ändern"), 13.5f, 400, p.mut, Modifier.tap { more = !more }.padding(vertical = 8.dp), raw = true)
    if (more) Field(bid, "0.001", Modifier.fillMaxWidth(), number = true) { bid = it }
    if (dates) Tick(Tube.keep, "Datum von YouTube behalten") {
        Tube.keep = it
        Store.put("yt_date", if (it) "1" else "0")
    }
    Btn(label, Modifier.padding(top = 6.dp), c = p.fg, live = !busy && n > 0) { go() }
    if (msg.isNotEmpty()) T(msg, 13.5f, 400, modifier = Modifier.padding(top = 4.dp), lh = 19f)
}

/* ---- Ordner ---- */

/** Viele Dateien auf einmal, mit Titeln und Schlagworten aus einer Tabelle oder aus den Ordnernamen */
object Bulky {
    class F(val name: String, val path: String, val size: Long, val uri: Uri?) {
        val id = id(path + "|" + size)
        var title by mutableStateOf(name.replace(Regex("\\.[^.]+$"), "").replace(Regex("_+"), " ").replace(Regex("\\s{2,}"), " ").trim().ifEmpty { name }.take(200))
        var desc = ""
        var tags = path.split('/').dropLast(1).takeLast(2).map { tag(it) }.filter { it.isNotEmpty() }.joinToString(", ")
        var lang = ""
        var lic = ""
        var date = 0L
        var on by mutableStateOf(true)
        var done = false
        var note = ""
        var row = false
    }

    var list by mutableStateOf<List<F>>(emptyList())
        private set
    var msg by mutableStateOf("")
    var rows by mutableIntStateOf(0)
        private set
    private val JUNK = Regex("^(\\.|~\\$)|^(thumbs\\.db|desktop\\.ini)$", RegexOption.IGNORE_CASE)
    val PHOTO = Regex("\\.(jpe?g|heic|heif|tiff?|dng|raw)$", RegexOption.IGNORE_CASE)

    private fun id(s: String): String {
        var a = 5381L
        var b = 52711L
        var i = 0
        while (i < s.length) {
            val k = s.codePointAt(i).toLong()
            a = (a * 33 and 0xffffffffL) xor k
            b = (b * 31 and 0xffffffffL) xor k
            i += Character.charCount(k.toInt())
        }
        return "ord-" + java.lang.Long.toString(a, 36) + java.lang.Long.toString(b, 36)
    }

    fun tag(s: String): String = Batch.norm(s).replace(Regex("[,\\t\\n]"), " ").trim().take(50)

    fun info(c: Context, u: Uri): Pair<String, Long> {
        var n = u.lastPathSegment?.substringAfterLast('/') ?: "datei"
        var s = 0L
        c.contentResolver.query(u, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use {
            if (it.moveToFirst()) {
                it.getString(0)?.let { x -> n = x }
                if (!it.isNull(1)) s = it.getLong(1)
            }
        }
        if (s <= 0) c.contentResolver.openFileDescriptor(u, "r")?.use { s = maxOf(0, it.statSize) }
        return n to s
    }

    /** Einen Ordner samt Unterordnern lesen */
    fun folder(c0: Context, root: Uri) = read(c0) { c ->
        val out = ArrayList<F>()
        fun walk(doc: String, path: String, deep: Int) {
            if (out.size >= 2100 || deep > 12) return
            val u = DocumentsContract.buildChildDocumentsUriUsingTree(root, doc)
            val sub = ArrayList<Pair<String, String>>()
            c.contentResolver.query(
                u, arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_MIME_TYPE, DocumentsContract.Document.COLUMN_SIZE), null, null, null,
            )?.use {
                while (it.moveToNext()) {
                    val n = it.getString(1) ?: continue
                    val at = if (path.isEmpty()) n else "$path/$n"
                    if (it.getString(2) == DocumentsContract.Document.MIME_TYPE_DIR) sub.add(it.getString(0) to at)
                    else out.add(F(n, at, if (it.isNull(3)) 0 else it.getLong(3), DocumentsContract.buildDocumentUriUsingTree(root, it.getString(0))))
                }
            }
            sub.forEach { (d, n) -> walk(d, n, deep + 1) }
        }
        val id = DocumentsContract.getTreeDocumentId(root)
        walk(id, id.substringAfterLast(':').substringAfterLast('/'), 0)
        out
    }

    fun files(c0: Context, l: List<Uri>) = read(c0) { c -> l.map { u -> info(c, u).let { (n, s) -> F(n, n, s, u) } } }

    /** Was schon im Ordner des Nodes liegt */
    fun node() = work {
        msg = ""
        try {
            val l = Api.get("/api/upload").list("files").filter { it.optLong("size") > 0 }
            if (l.isEmpty()) msg = "Auf dem Node liegen noch keine Dateien. Lade sie zuerst unter „Hochladen“ hoch." else take(l.map { F(it.optString("name"), it.optString("name"), it.optLong("size"), null) }, emptyList())
        } catch (e: Exception) {
            msg = "nicht erreichbar"
        }
    }

    private class R(val m: Map<String, String>)

    private fun read(c0: Context, f: (Context) -> List<F>) {
        val c = c0.applicationContext
        msg = "lade …"
        work {
            try {
                val tab = ArrayList<R>()
                val l = withContext(Dispatchers.IO) {
                    f(c).filter { x ->
                        if (x.path.split('/').any { JUNK.containsMatchIn(it) } || x.size <= 0) return@filter false
                        if (Regex("\\.(csv|tsv)$", RegexOption.IGNORE_CASE).containsMatchIn(x.name) && x.size < 5_000_000 && x.uri != null) {
                            val t = table(c.contentResolver.openInputStream(x.uri)?.use { String(it.readBytes()) }.orEmpty())
                            if (t != null) {
                                tab.addAll(t)
                                return@filter false
                            }
                        }
                        true
                    }
                }
                msg = ""
                if (l.isEmpty() && tab.isNotEmpty() && list.isNotEmpty()) {
                    list.forEach { fill(it, tab) }
                    rows = list.count { it.row }
                    list = list.toList()
                } else if (l.isEmpty()) msg = "Hier sind keine Dateien zum Veröffentlichen." else take(l, tab)
            } catch (e: Exception) {
                msg = if (e is Failed) e.message ?: "Fehler" else "Diese Datei lässt sich nicht lesen."
            }
        }
    }

    /** Tabelle mit Angaben: Spaltennamen deutsch oder englisch */
    private fun table(t: String): List<R>? {
        val r = Batch.csv(t)
        if (r.size < 2) return null
        val h = r[0].map { Batch.norm(it).trim() }
        fun c(x: String) = h.indexOfFirst { Regex(x).matches(it) }
        val f = c("datei|dateiname|file|filename")
        if (f < 0) return null
        val k = mapOf("title" to c("titel|title"), "desc" to c("beschreibung|description"), "tags" to c("schlagworte|schlagwörter|tags|keywords"), "lang" to c("sprache|language"), "lic" to c("lizenz|licen[sc]e"), "date" to c("datum|date"))
        return r.drop(1).filter { it.getOrElse(f) { "" }.isNotBlank() }.map { x -> R(k.mapValues { (_, i) -> if (i < 0) "" else x.getOrElse(i) { "" }.trim() } + ("file" to Batch.norm(x[f].trim()).replace('\\', '/'))) }
    }

    /** Datum: 2020-05-31 oder 31.5.2020 */
    private fun date(s: String): Long {
        val a = Regex("^(\\d{4})-(\\d\\d?)-(\\d\\d?)").find(s)?.groupValues?.drop(1)?.map { it.toInt() }
        val b = Regex("^(\\d\\d?)\\.(\\d\\d?)\\.(\\d{4})").find(s)?.groupValues?.drop(1)?.map { it.toInt() }?.reversed()
        val d = a ?: b ?: return 0
        return Calendar.getInstance(TimeZone.getTimeZone("UTC")).apply {
            clear()
            set(d[0], d[1] - 1, d[2], 12, 0)
        }.timeInMillis / 1000
    }

    private fun fill(x: F, tab: List<R>) {
        val p = Batch.norm(x.path)
        val n = Batch.norm(x.name)
        val r = tab.firstOrNull { val f = it.m["file"]!!; p == f || p.endsWith("/$f") } ?: tab.filter { it.m["file"] == n }.singleOrNull() ?: return
        x.row = true
        fun g(k: String) = r.m[k].orEmpty()
        if (g("title").isNotEmpty()) x.title = g("title").take(200)
        if (g("desc").isNotEmpty()) x.desc = g("desc")
        if (g("tags").isNotEmpty()) x.tags = g("tags")
        if (g("lic").isNotEmpty()) x.lic = g("lic")
        if (g("lang").isNotEmpty()) x.lang = g("lang").take(2).lowercase()
        if (g("date").isNotEmpty()) x.date = date(g("date"))
    }

    private suspend fun take(l0: List<F>, tab: List<R>) {
        val l = l0.sortedWith(compareBy(String.CASE_INSENSITIVE_ORDER) { it.path }).take(2000).distinctBy { it.id }
        l.forEach { fill(it, tab) }
        val b = Batch.folder
        b.pull()
        val by = b.items.associateBy { it.optString("id") }
        val own = try {
            Own.all().map { Batch.norm(it.title) }.toSet()
        } catch (e: Exception) {
            emptySet()
        }
        l.forEach { x ->
            if (by[x.id]?.optString("state") == "fertig") {
                x.done = true
                x.on = false
            } else if (Batch.norm(x.title) in own) {
                x.note = "Vermutlich schon auf deinem Kanal"
                x.on = false
            }
        }
        rows = l.count { it.row }
        list = l
        if (l0.size > 2000) msg = "Es werden nur die ersten 2000 Dateien genommen."
    }

    fun drop() {
        list = emptyList()
        rows = 0
    }

    /** Tabelle zum Ausfüllen */
    fun template(): String {
        fun q(s: String) = "\"" + s.replace("\"", "\"\"") + "\""
        val f = SimpleDateFormat("yyyy-MM-dd", java.util.Locale.US).apply { timeZone = TimeZone.getTimeZone("UTC") }
        return "\ufeffdatei,titel,beschreibung,schlagworte,sprache,lizenz,datum\n" + list.joinToString("") { x -> listOf(x.path, x.title, x.desc, x.tags, x.lang, x.lic, if (x.date > 0) f.format(Date(x.date * 1000)) else "").joinToString(",") { q(it) } + "\n" }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.FolderPage() {
    val p = pal
    val c = LocalContext.current
    val o = Bulky
    val b = Batch.folder
    val dir = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { if (it != null) o.folder(c, it) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { if (it.isNotEmpty()) o.files(c, it) }
    val save = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/csv")) { u ->
        if (u != null) work {
            withContext(Dispatchers.IO) { c.contentResolver.openOutputStream(u)?.use { it.write(o.template().toByteArray()) } }
            Store.say("Gespeichert")
        }
    }
    Lead("Ordner", "Veröffentliche viele Dateien auf einmal: Dokumente, Bilder, Musik, Videos. Jede Datei wird ein eigener Eintrag.")
    FlowRow(Modifier.padding(top = 6.dp)) {
        Btn("Ordner wählen", c = p.fg) { dir.launch(null) }
        Btn("Dateien wählen") { pick.launch(arrayOf("*/*")) }
        Btn("Dateien auf dem Node") { o.node() }
    }
    if (o.msg.isNotEmpty()) T(o.msg, 13.5f, 400, modifier = Modifier.padding(top = 6.dp), lh = 19.5f)
    Runs(b, "veröffentlicht", "Es fehlen noch Dateien. Halte an und wähle denselben Ordner noch einmal, dann geht es weiter.", "Du kannst die Seite schließen, der Node macht allein weiter.", o.list.isEmpty(), false)
    val l = o.list
    if (l.isEmpty() || b.sending) return
    val on = l.filter { it.on && !it.done }
    var most by remember { mutableIntStateOf(60) }
    var desc by remember { mutableStateOf("") }
    var tags by remember { mutableStateOf("") }
    var lang by remember { mutableStateOf(if (Pub.LANGS.any { it.first == Lang.code }) Lang.code else "") }
    var lic by remember { mutableStateOf("") }
    var mine by remember { mutableStateOf(false) }
    Line(16.dp)
    Row(Modifier.fillMaxWidth().padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        T("${on.size} " + tr("von") + " ${l.size} " + tr("ausgewählt") + " · " + Fmt.size(on.sumOf { it.size }), 14.5f, 600, modifier = Modifier.weight(1f), raw = true)
        Btn("Alle") { l.forEach { it.on = !it.done } }
        Btn("Keine") { l.forEach { it.on = false } }
    }
    if (o.rows > 0) Hint("${o.rows} " + tr("Dateien mit Angaben aus der Tabelle"), raw = true)
    LazyColumn(Modifier.fillMaxWidth().heightIn(max = 460.dp).padding(top = 6.dp)) {
        items(l.take(most), key = { it.id }) { x ->
            Line()
            Row(Modifier.fillMaxWidth().alpha(if (x.done) .55f else 1f).padding(vertical = 10.dp)) {
                androidx.compose.foundation.layout.Box(Modifier.tap { if (!x.done) x.on = !x.on }.padding(top = 12.dp, end = 10.dp, bottom = 12.dp)) { TickBox(x.on, !x.done) }
                Column(Modifier.weight(1f)) {
                    Field(x.title, "Titel", Modifier.fillMaxWidth()) { x.title = it.take(200) }
                    T(listOf(x.path, Fmt.size(x.size), x.tags, if (x.done) tr("veröffentlicht") else tr(x.note)).filter { it.isNotEmpty() }.joinToString(" · "), 12.5f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 17f, raw = true)
                }
            }
        }
        if (l.size > most) item("mehr") { Btn("Mehr zeigen") { most += 200 } }
    }
    Hint("Titel, Beschreibungen und Schlagworte kannst du bequem in einer Tabelle pflegen: Vorlage speichern, ausfüllen und über „Dateien wählen“ wieder öffnen.", Modifier.padding(top = 10.dp))
    Btn("Tabelle als Vorlage speichern") { save.launch("angaben.csv") }
    T("Für alle, wenn nichts Eigenes angegeben ist", 14f, 600, modifier = Modifier.padding(top = 12.dp))
    Label("Beschreibung") { Field(desc, "", Modifier.fillMaxWidth().heightIn(min = 78.dp), single = false) { desc = it.take(1500) } }
    Label("Schlagworte, mit Komma getrennt") { Field(tags, "", Modifier.fillMaxWidth()) { tags = it.take(200) } }
    Label("Sprache") { Select(listOf("" to tr("Keine Angabe")) + Pub.LANGS, lang, raw = true) { lang = it } }
    Label("Lizenz") { Select(Pub.LICENCES, lic) { lic = it } }
    val body = { x: Bulky.F ->
        val tg = (x.tags.split(',') + tags.split(',')).map { Bulky.tag(it) }.filter { it.isNotEmpty() }.distinct().take(5)
        JSONObject().put("id", x.id).put("name", x.name).put("file", x.name).put("title", x.title.trim()).put("desc", x.desc.ifEmpty { desc }.trim()).put("tags", tg.joinToString(", ")).put("lang", x.lang.ifEmpty { lang })
            .put("lic", x.lic.ifEmpty { lic }).put("ext", Up.ext(x.name).ifEmpty { "bin" }).put("size", x.size).put("date", x.date)
    }
    val fee = Pricer(on.map { it.id to { body(it) } }, on.map { it.id }.hashCode() + desc.length + tags.length)
    if (on.any { Bulky.PHOTO.containsMatchIn(it.name) }) Warn("In Fotos steckt oft der Aufnahmeort. Er wird mit veröffentlicht und lässt sich nicht zurückholen.")
    Tick(mine, "Ich darf diese Dateien veröffentlichen. Mir ist klar, dass sie danach öffentlich bleiben.", Modifier.padding(top = 10.dp)) { mine = it }
    Pay3(fee, on.map { it.id }, "Das Guthaben reicht nicht für alle Dateien.", "Alle veröffentlichen", b, false, {
        if (on.isEmpty()) "Wähle mindestens eine Datei" else if (on.any { it.title.isBlank() }) "Eine Datei hat keinen Titel"
        else if (on.any { it.desc.ifEmpty { desc }.length > 1500 }) "Eine Beschreibung ist zu lang (höchstens 1500 Zeichen)"
        else if (!mine) "Bestätige bitte, dass du die Dateien veröffentlichen darfst." else ""
    }) {
        val here = on.filter { it.uri == null }
        here.chunked(200).forEach { x ->
            val r = ask("/api/release/add", JSONObject().put("items", JSONArray(x.map { body(it).apply { remove("ext") } })))
            if (!r.optBoolean("ok")) throw Failed(r.optString("error").ifEmpty { "Fehler" })
        }
        val up = on.filter { it.uri != null }.map { x -> Batch.X(x.id, body(x), x.title, x.size) { it.contentResolver.openInputStream(x.uri!!)!! } }
        o.drop()
        b.send(c, up)
    }
}
