package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.nio.ByteBuffer
import java.nio.charset.CodingErrorAction

private const val GH = "https://github.com/"
private fun repoOf(s: String): String = Regex("(?i)^(?:https?://)?(?:www\\.)?(?:github\\.com/)?([\\w.-]+/[\\w.-]+?)(?:\\.git)?(?:[/?#].*)?$").find(s.trim())?.groupValues?.get(1).orEmpty()

/** Kennung einer Datei: dieselbe wird nicht zweimal angemeldet. Gleiche Rechnung wie auf der Webseite. */
fun hashId(s: String, pre: String): String {
    var a = 5381L
    var b = 52711L
    var i = 0
    while (i < s.length) {
        val k = s.codePointAt(i)
        a = (a * 33 and 0xffffffffL) xor k.toLong()
        b = (b * 31 and 0xffffffffL) xor k.toLong()
        i += Character.charCount(k)
    }
    return pre + java.lang.Long.toString(a, 36) + java.lang.Long.toString(b, 36)
}

private fun oops(e: Exception) = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
private suspend fun ok(j: JSONObject): JSONObject {
    if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
    return j
}

/** Creator → Software: oben das Projekt, daneben Release, README, Quellcode, Projektseite und Spiegel. */
object Dev {
    class Pr(val project: String, var source: String)

    val TABS = listOf("rel" to "Release", "rm" to "README", "gc" to "Quellcode", "view" to "Projektseite", "sp" to "Spiegel")
    var tab by mutableStateOf("")
        private set
    var now by mutableStateOf<Pr?>(null)
        private set
    val all = mutableStateListOf<Pr>()
    var state by mutableStateOf("")
        private set

    /** Noch nichts veröffentlicht: aus der Merkliste nehmen */
    var loose by mutableStateOf(false)
        private set
    var off by mutableStateOf(false)
        private set
    private var job: Job? = null
    private var want = ""

    /** Eigene Merkliste: Projekte, zu denen noch nichts veröffentlicht ist, und ihre GitHub-Adresse */
    private fun mem(): List<Pr> = try {
        JSONArray(Store.get("sw_projects").ifEmpty { "[]" }).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it) }.map { Pr(it.optString("project"), it.optString("source")) }.filter { it.project.isNotEmpty() } }
    } catch (e: Exception) {
        emptyList()
    }

    private fun store(l: List<Pr>) = Store.put("sw_projects", JSONArray(l.takeLast(200).map { JSONObject().put("project", it.project).put("source", it.source) }).toString())
    private fun keep(p: String, src: String) {
        val l = mem().toMutableList()
        val o = l.firstOrNull { Rel.key(it.project) == Rel.key(p) }
        if (o == null) l.add(Pr(p, src)) else if (src.isNotEmpty()) o.source = src
        store(l)
    }

    private fun put(p: String, src: String): Pr {
        val o = all.firstOrNull { Rel.key(it.project) == Rel.key(p) }
        if (o != null) return o.also { if (it.source.isEmpty()) it.source = src }
        return Pr(p, src).also {
            all.add(it)
            all.sortBy { x -> x.project.lowercase() }
        }
    }

    /** Alle eigenen Projektnamen, zum Beispiel für die Zuordnung beim Hochladen */
    suspend fun names(): List<String> {
        val l = mem().map { it.project }.toMutableList()
        try {
            l.addAll(Api.get("/api/readme").list("items").map { it.optString("project") })
            Acc.channel?.let { a -> l.addAll(Soft.chan(a.id).filter { !it.r.auto && it.r.mirror.isEmpty() }.map { it.r.project }) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        return l.distinctBy { Rel.key(it) }
    }

    /** GitHub-Adresse des Projekts merken */
    fun link(src: String) {
        val c = now ?: return
        c.source = src
        keep(c.project, src)
    }

    /** Von außen direkt zu einem Teil eines Projekts */
    fun open(k: String, project: String, source: String = "") {
        val p = put(project, source.ifEmpty { mem().firstOrNull { Rel.key(it.project) == Rel.key(project) }?.source.orEmpty() })
        if (source.isNotEmpty()) p.source = source
        want = "x"
        use(p, k)
        Make.go("sw")
    }

    fun use(p: Pr, k: String) {
        now = p
        Store.put("sw_last", p.project)
        show(k)
    }

    fun show(k: String) {
        if (tab == "rm" && k != "rm") Draft.flush()
        tab = k
        if (k != "sp") look()
    }

    fun fresh() {
        if (tab == "rm") Draft.flush()
        tab = "new"
    }

    fun cancel() = show("rel")

    fun begin(project: String, src: String) {
        keep(project, src)
        val p = put(project, src)
        if (src.isNotEmpty()) p.source = src
        use(p, "rel")
    }

    fun forget() {
        val c = now ?: return
        store(mem().filter { Rel.key(it.project) != Rel.key(c.project) })
        all.removeAll { Rel.key(it.project) == Rel.key(c.project) }
        now = null
        home()
    }

    /** Projekte sammeln: erst die gemerkten, dann Entwürfe, dann was der Kanal veröffentlicht hat */
    fun home() {
        if (want.isNotEmpty()) {
            want = ""
            return
        }
        job?.cancel()
        if (now != null && tab !in setOf("", "new")) return look()
        tab = ""
        job = Store.scope.launch {
            mem().forEach { put(it.project, it.source) }
            try {
                Api.get("/api/readme").list("items").forEach { put(it.optString("project"), "") }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
            val last = Rel.key(Store.get("sw_last"))
            all.firstOrNull { Rel.key(it.project) == last }?.let { use(it, "rel") }
            off = false
            Acc.channel?.let { a ->
                try {
                    Soft.chan(a.id).forEach { if (!it.r.auto && it.r.mirror.isEmpty()) put(it.r.project, it.r.source) }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    off = true
                }
            }
            if (tab.isEmpty()) all.firstOrNull()?.let { use(it, "rel") } ?: fresh()
        }
    }

    /** Eine Zeile zum Stand: was der aktive Kanal zu diesem Projekt schon veröffentlicht hat */
    private fun look() {
        val c = now ?: return
        state = tr("Lädt") + " …"
        loose = false
        job?.cancel()
        job = Store.scope.launch {
            val a = Acc.channel
            state = try {
                val l = if (a == null) emptyList() else Soft.list(a.id, c.project)
                val r = if (a == null) emptyList() else Soft.readmes(a.id, c.project)
                val s = if (a == null) emptyList() else Soft.sources(a.id, c.project)
                (l + s).firstOrNull { it.r.source.isNotEmpty() }?.let { if (c.source.isEmpty()) c.source = it.r.source }
                if (l.isEmpty() && r.isEmpty() && s.isEmpty()) loose = mem().any { Rel.key(it.project) == Rel.key(c.project) }
                listOf(
                    if (l.isNotEmpty()) tr("Neueste Version") + " " + Soft.top(l).r.version else "", if (r.isNotEmpty()) "README " + tr("vom") + " " + day(r[0].x.release) else "",
                    if (s.isNotEmpty()) tr("Quellcode") + " " + tr("vom") + " " + day(s[0].x.release) else "",
                ).filter { it.isNotEmpty() }.joinToString(" · ").ifEmpty { tr("Noch nichts veröffentlicht") }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                tr("Der Kanal ist gerade nicht erreichbar.")
            }
            if (tab == "view" && a != null && (Soft.chan(a.id).any { Soft.shows(it) && Rel.key(it.r.project) == Rel.key(c.project) })) Proj.open(a.id, c.project, a.name)
        }
    }

    val LIC = listOf("", "MIT", "Apache-2.0", "GPL-3.0-only", "GPL-3.0-or-later", "GPL-2.0-only", "LGPL-3.0-only", "AGPL-3.0-only", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0", "ISC", "Unlicense", "Zlib", "0BSD")
    fun licences() = LIC.map { it to it.ifEmpty { tr("keine Angabe") } }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.SoftPage() {
    val p = pal
    LaunchedEffect(Unit) { Dev.home() }
    DisposableEffect(Unit) { onDispose { Draft.flush() } }
    Lead("Software")
    RunRel()
    val t = Dev.tab
    if (t.isEmpty()) return Hint(tr("Lädt") + " …", raw = true)
    if (Dev.all.isNotEmpty()) Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        Select(Dev.all.map { it.project to it.project }, if (t == "new") "" else Dev.now?.project.orEmpty(), Modifier.weight(1f), raw = true) { k ->
            Dev.all.firstOrNull { it.project == k }?.let { Dev.use(it, if (t in setOf("sp", "view", "new")) "rel" else t) }
        }
        Btn("Neu") { Dev.fresh() }
    }
    if (t == "new") return NewPro()
    Tabs(Dev.TABS, t, Modifier.padding(top = 8.dp)) { Dev.show(it) }
    if (t != "sp") FlowRow(Modifier.padding(top = 6.dp)) {
        Hint(Dev.state, raw = true)
        if (Dev.loose) T("Aus der Liste entfernen", 13.5f, 400, p.mut, Modifier.tap { Dev.forget() }.padding(start = 10.dp), lh = 19.5f)
    }
    val c = Dev.now
    if (t == "sp") return MirrorPane()
    if (c == null) return NewPro()
    key(c.project) {
        when (t) {
            "rel" -> RelPane(c)
            "rm" -> DraftPane(c)
            "gc" -> CodePane(c)
            "view" -> if (Dev.loose || Dev.state == tr("Noch nichts veröffentlicht")) Hint("Die Projektseite gibt es, sobald ein Release oder der Quellcode veröffentlicht ist.", Modifier.padding(top = 12.dp))
            else Acc.channel?.let { a -> Btn("Projektseite ansehen", c = p.fg) { Proj.open(a.id, c.project, a.name) } }
        }
    }
}

@Composable
private fun NewPro() {
    var g by remember { mutableStateOf("") }
    var n by remember { mutableStateOf("") }
    var own by remember { mutableStateOf(false) }
    var msg by remember { mutableStateOf("") }
    T("Neues Projekt", 14f, 600, modifier = Modifier.padding(top = 14.dp))
    if (Dev.off) Hint("Der Kanal ist gerade nicht erreichbar.")
    Lab("GitHub-Projekt (freiwillig)") {
        Field(g, "name/projekt oder GitHub-Adresse", Modifier.fillMaxWidth()) {
            g = it.take(200)
            val r = repoOf(it)
            if (!own && r.isNotEmpty()) n = r.substringAfter('/')
        }
    }
    Lab("Name des Projekts") { Field(n, "So heißt es überall, zum Beispiel Mein Tool", Modifier.fillMaxWidth()) { n = it.take(60); own = it.isNotEmpty() } }
    Hint("Der Name verbindet Release, README und Quellcode. Ändere ihn später nicht mehr.", Modifier.padding(top = 5.dp))
    Row(Modifier.padding(top = 6.dp)) {
        Btn("Weiter", c = pal.fg) {
            val r = repoOf(g)
            val x = n.replace(Regex("\\s+"), " ").trim()
            if (g.isNotBlank() && r.isEmpty()) msg = "Gib das Projekt als name/projekt ein, zum Beispiel lbryio/lbcd" else if (x.isEmpty()) msg = "Gib einen Namen ein" else Dev.begin(x, if (r.isEmpty()) "" else GH + r)
        }
        if (Dev.now != null) Btn("Abbrechen") { Dev.cancel() } else Btn("Fremde Projekte spiegeln") { Dev.show("sp") }
    }
    if (msg.isNotEmpty()) Hint(msg)
}

/** Stand der Software-Warteschlange, gleich für Release, README und Quellcode */
@Composable
private fun ColumnScope.RunRel() {
    val b = Batch.release
    Runs(b, "veröffentlicht", "Du kannst die Seite schließen, der Node macht allein weiter.", "Du kannst die Seite schließen, der Node macht allein weiter.", Dev.tab !in setOf("rel", "gc") || Release.f == null && Dev.tab == "rel", false)
}

// ---- Kosten und Bestätigung, für alle drei Arten gleich ----

/** Was veröffentlicht werden soll. items leer: noch nicht vollständig, dann sagt no warum. */
class Bill {
    var ch by mutableStateOf(Acc.channel?.name ?: Acc.chans.firstOrNull()?.name.orEmpty())
    var lim by mutableStateOf("")
    var typed = false
    var pw by mutableStateOf("")
    var msg by mutableStateOf("")
    var busy by mutableStateOf(false)
    var note by mutableStateOf("")
    var fee by mutableStateOf(-1.0)
    var have by mutableStateOf(0L)
    var n by mutableStateOf(0)
    val cid: String get() = Acc.chans.firstOrNull { it.name == ch }?.id.orEmpty()

    suspend fun look(l: List<JSONObject>, no: String) {
        fee = -1.0
        note = tr("Kosten werden berechnet …")
        delay(500)
        if (no.isNotEmpty() || l.isEmpty()) {
            note = tr(no)
            return
        }
        n = l.size
        try {
            val r = ok(ask("/api/yt/cost", JSONObject().put("base", "").put("items", JSONArray(l))))
            val f = r.sub("fees")
            fee = l.sumOf { f.optLong(it.optString("id")) } / 1e8
            have = r.optLong("balance")
            note = ""
            if (!typed) lim = Batch.up3(fee * 1.25 + n * .001)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            note = tr("Kosten gerade nicht berechenbar") + ": " + tr(oops(e))
            if (!typed) lim = Batch.up3(n * .021)
        }
    }

    /** Anmelden und starten. Ab hier macht der Node allein weiter. */
    fun go(items: suspend () -> List<JSONObject>, done: () -> Unit) {
        if (busy) return
        if (pw.isEmpty()) {
            msg = "Bitte das Wallet-Passwort eingeben"
            return
        }
        busy = true
        msg = "prüfe …"
        work {
            try {
                val b = Batch.release
                b.pull()
                if (b.other || b.on) throw Failed("Gerade läuft eine andere Veröffentlichung. Warte, bis sie fertig ist.")
                val l = items()
                if (l.any { x -> b.items.any { it.optString("id") == x.optString("id") && it.optString("state") == "fertig" } }) throw Failed("Genau dieser Stand ist schon veröffentlicht.")
                ok(ask("/api/release/add", JSONObject().put("items", JSONArray(l))))
                b.start(ch, "0.001", lim, pw)
                pw = ""
                msg = ""
                Soft.forget(cid)
                done()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = oops(e)
            } finally {
                busy = false
            }
        }
    }
}

@Composable
private fun BillTop(b: Bill, many: Boolean) {
    Lab("Kanal") { Select(Acc.chans.map { it.name to it.name }, b.ch, raw = true) { b.ch = it } }
    if (b.note.isNotEmpty()) Hint(b.note, Modifier.padding(top = 12.dp), raw = true)
    if (b.fee >= 0) Column(Modifier.padding(top = 8.dp)) {
        Kv(if (many) "${b.n} " + tr(if (b.n == 1) "Eintrag" else "Einträge") + ", " + tr("Gebühr") else "Gebühr", "≈ " + Batch.lbc(b.fee))
        Kv("Einsatz, bleibt dein Geld", num(b.n * .001, 3) + " LBC")
        Kv("Dein Guthaben", Batch.lbc(b.have / 1e8))
        if (many) Hint(Batch.time(b.n), raw = true)
        if (b.have / 1e8 < b.fee + b.n * .001) T(if (many) "Das Guthaben reicht nicht für alle Dateien." else "Das Guthaben reicht nicht.", 13.5f, 400, BAD, lh = 19f)
    }
    Lab("Höchstens ausgeben, mit Einsatz (LBC)") { Field(b.lim, "", Modifier.fillMaxWidth(), number = true) { b.lim = it; b.typed = true } }
}

@Composable
private fun BillPw(b: Bill, go: () -> Unit) = Lab("Wallet-Passwort") { PwField(b.pw, { b.pw = it }, "Wallet-Passwort", Modifier.fillMaxWidth(), go) }

// ---- Release ----

/** Alle Dateien einer Version auf einmal, aus GitHub oder aus Dateien auf dem Node */
object Release {
    private val SKIP = Regex("\\.(sha\\d*|sha\\d*sum|asc|sig|minisig|blockmap|ya?ml|json|txt|md|pem|crt|sbom|intoto\\.jsonl)$|checksum|sha256sum", RegexOption.IGNORE_CASE)
    val OS = listOf("" to "System: egal", "Windows" to "Windows", "Linux" to "Linux", "macOS" to "macOS", "Android" to "Android")
    val CPU = listOf("" to "Prozessor: egal", "x86-64" to "x86-64", "ARM64" to "ARM64", "x86" to "x86", "ARM" to "ARM")

    class F(val name: String, val size: Long, val url: String, val sha: String, os: String, cpu: String, on: Boolean) {
        var os by mutableStateOf(os)
        var cpu by mutableStateOf(cpu)
        var on by mutableStateOf(on)
    }

    class R(val tag: String, val pre: Boolean, val body: String, val files: List<JSONObject>)
    class Form(project: String, version: String, val changes0: String, about: String, lic: String, val src: String, val files: List<F>, val rels: List<R>, val cur: Int) {
        var project by mutableStateOf(project)
        var version by mutableStateOf(version)
        var changes by mutableStateOf("")
        var about by mutableStateOf(about)
        var lic by mutableStateOf(lic)
        var mirror by mutableStateOf(src.isNotEmpty() && Mirror.has(src.removePrefix(GH)))
        var own by mutableStateOf(false)
        val bill = Bill()

        /** README gleich mitveröffentlichen, wenn es einen neuen Entwurf gibt */
        var rm by mutableStateOf<Draft.Ready?>(null)
        var rmOn by mutableStateOf(true)

        init {
            // Neuerungen so kürzen, dass Beschreibung und Block zusammen passen
            val room = maxOf(0, 1500 - Rel(about.trim(), project.ifEmpty { "x" }, version.ifEmpty { "x" }, "Windows", "x86-64", "0".repeat(64), src, mirror = "yes", changes = "x").build().length)
            changes = if (changes0.length <= room) changes0 else changes0.take(maxOf(0, room - 2)).replace(Regex("\\s+\\S*$"), "") + " …"
        }

        fun items(): List<JSONObject> = files.filter { it.on }.map { f ->
            val p = project.trim()
            val v = version.trim()
            val n = listOf(f.os, f.cpu).filter { it.isNotEmpty() }.joinToString(", ")
            JSONObject().put("id", hashId(listOf(p, v, f.name, f.size.toString(), f.sha).joinToString("|"), "rel-")).put("title", (p + " " + v + if (n.isEmpty()) "" else " ($n)").take(200))
                .put("desc", Rel(about.trim(), p, v, f.os, f.cpu, "0".repeat(64), src, mirror = if (mirror) "yes" else "", changes = changes.trim()).build())
                .put("tags", listOf("software", f.os.lowercase()).filter { it.isNotEmpty() }.joinToString(", ")).put("lic", lic).put("file", f.name)
                .put("ext", Regex("\\.([a-zA-Z0-9]{1,5})$").find(f.name)?.groupValues?.get(1) ?: "bin").put("url", f.url).put("size", f.size).put("sha", f.sha)
        }

        fun no(l: List<JSONObject>): String {
            if (l.isEmpty()) return "Wähle mindestens eine Datei"
            if (project.isBlank() || version.isBlank()) return "Projekt und Version fehlen"
            if (l.any { it.optString("desc").length > 1500 }) return "Beschreibung und Neuerungen sind zusammen zu lang"
            if (l.map { it.optString("title") }.toSet().size != l.size) return "Zwei Dateien haben dasselbe System und denselben Prozessor. Unterscheide sie oder nimm eine heraus."
            return ""
        }
    }

    var f by mutableStateOf<Form?>(null)
    var of = ""
    var msg by mutableStateOf("")
    var busy by mutableStateOf(false)
        private set

    /** Markdown aus GitHub zu schlichtem Text */
    private fun plain(s: String): String = s.replace(Regex("<!--[\\s\\S]*?-->"), "").replace(Regex("!\\[[^\\]]*\\]\\([^)]*\\)"), "").replace(Regex("\\[([^\\]]+)\\]\\([^)]*\\)"), "$1").replace(Regex("(?m)^#{1,6}\\s*"), "")
        .replace(Regex("\\*\\*([^*]+)\\*\\*"), "$1").replace(Regex("`([^`]+)`"), "$1").replace(Regex("<[^>]+>"), "").replace(Regex("(?m)^\\s*\\*\\s"), "- ").replace(Regex("\\n{3,}"), "\n\n").trim()

    private fun files(l: List<JSONObject>, on: Boolean) = l.map { j ->
        val n = j.optString("name")
        val g = Rel.guess(n)
        F(n, j.optLong("size"), j.optString("url"), j.optString("sha"), g.os, g.cpu, on && !SKIP.containsMatchIn(n))
    }

    private var hub = JSONObject()

    fun github(repo: String, project: String) {
        if (busy) return
        busy = true
        msg = "frage GitHub …"
        work {
            try {
                val j = ok(Api.get("/api/release/github?repo=" + Api.enc(repo)))
                hub = j
                Store.put("sw_repo", j.optString("repo"))
                Dev.link(GH + j.optString("repo"))
                val l = j.list("releases").map { r -> R(r.optString("tag"), r.optBoolean("pre"), r.optString("body"), r.list("files")) }.filter { it.files.isNotEmpty() }
                if (l.isEmpty()) {
                    f = null
                    msg = "Dieses Projekt hat keine Releases mit Dateien."
                } else {
                    msg = ""
                    pick(l, l.indexOfFirst { !it.pre }.coerceAtLeast(0), project)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = oops(e)
            } finally {
                busy = false
            }
        }
    }

    fun pick(l: List<R>, i: Int, project: String) {
        val r = l[i]
        val lic = hub.optString("license")
        f = Form(project.ifEmpty { hub.optString("name") }, r.tag.replace(Regex("^[vV](?=\\d)"), ""), plain(r.body), hub.optString("about"), if (lic in Dev.LIC) lic else "", GH + hub.optString("repo"), files(r.files, true), l, i)
    }

    /** Was schon auf dem Node liegt. names: frisch Hochgeladenes, dann ist es gleich angehakt. */
    fun local(project: String, names: Map<String, Triple<String, String, Boolean>>? = null, version: String = "") = work {
        msg = ""
        try {
            val l = Api.get("/api/upload").list("files").filter { it.optLong("size") > 0 && (names == null || it.optString("name") in names) }
            if (l.isEmpty()) {
                msg = "Auf dem Node liegen noch keine Dateien. Lade sie zuerst unter „Hochladen“ hoch."
                return@work
            }
            val fs = files(l, names != null)
            fs.forEach { x ->
                names?.get(x.name)?.let { (os, cpu, side) ->
                    if (os.isNotEmpty()) x.os = os
                    if (cpu.isNotEmpty()) x.cpu = cpu
                    x.on = !side
                }
            }
            f = Form(project, version.ifEmpty { fs.map { Rel.guess(it.name).version }.firstOrNull { it.isNotEmpty() }.orEmpty() }, "", "", "", "", fs, emptyList(), -1)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = "nicht erreichbar"
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun RelPane(c: Dev.Pr) {
    val p = pal
    var repo by remember { mutableStateOf(c.source.removePrefix(GH)) }
    LaunchedEffect(Dev.state) { if (repo.isEmpty()) repo = c.source.removePrefix(GH) }
    LaunchedEffect(c.project) {
        if (Release.of != c.project) {
            if (Release.of.isNotEmpty()) Release.f = null
            Release.of = c.project
            Release.msg = ""
        }
    }
    Hint("Veröffentliche alle Dateien einer Version auf einmal. Du gibst das Passwort nur einmal ein.", Modifier.padding(top = 10.dp))
    Lab("Aus einem öffentlichen GitHub-Projekt") { Field(repo, "name/projekt oder GitHub-Adresse", Modifier.fillMaxWidth()) { repo = it.take(200) } }
    FlowRow(Modifier.padding(top = 4.dp)) {
        Btn("Releases ansehen", c = p.fg, live = !Release.busy) { Release.github(repo, c.project) }
        Btn("Dateien auf dem Node") { Release.local(c.project) }
    }
    if (Release.msg.isNotEmpty()) Hint(Release.msg)
    val f = Release.f ?: return
    val b = f.bill
    Line(12.dp)
    if (f.rels.isNotEmpty()) Lab("Release") {
        Select(f.rels.mapIndexed { i, r -> "$i" to r.tag + (if (r.pre) " (" + tr("Vorabversion") + ")" else "") + " · ${r.files.size} " + tr(if (r.files.size == 1) "Datei" else "Dateien") }, "${f.cur}", raw = true) { Release.pick(f.rels, it.toInt(), c.project) }
    }
    T("Dateien", 14f, 600, modifier = Modifier.padding(top = 14.dp, bottom = 4.dp))
    f.files.forEach { x ->
        Line()
        Column(Modifier.padding(vertical = 10.dp)) {
            Row(Modifier.fillMaxWidth().tap { x.on = !x.on }, verticalAlignment = Alignment.CenterVertically) {
                TickBox(x.on)
                T(x.name, 14f, 400, modifier = Modifier.weight(1f).padding(horizontal = 10.dp), raw = true, lh = 18f)
                Hint(Fmt.size(x.size), raw = true)
            }
            if (x.on) Row(Modifier.padding(top = 7.dp)) {
                Select(Release.OS, x.os, Modifier.weight(1f)) { x.os = it }
                Box(Modifier.padding(4.dp))
                Select(Release.CPU, x.cpu, Modifier.weight(1f)) { x.cpu = it }
            }
        }
    }
    val w = Modifier.fillMaxWidth()
    Lab("Projekt") { Field(f.project, "immer gleich schreiben", w) { f.project = it.take(60) } }
    Lab("Version") { Field(f.version, "z. B. 1.2.0", w) { f.version = it.take(40) } }
    Lab("Beschreibung") { Field(f.about, "", w.heightIn(min = 62.dp), single = false) { f.about = it } }
    Lab("Was ist neu") { Field(f.changes, "", w.heightIn(min = 118.dp), single = false) { f.changes = it } }
    Lab("Lizenz") { Select(Dev.licences(), f.lic, raw = true) { f.lic = it } }
    LaunchedEffect(b.ch, f.project) {
        delay(400)
        f.rm = try {
            Draft.ready(f.project.trim(), b.cid)?.takeIf { !it.same }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            null
        }
    }
    val l = f.items()
    val no = f.no(l)
    val all = l + listOfNotNull(f.rm?.item?.takeIf { f.rmOn })
    LaunchedEffect(all.joinToString { it.toString() }, no) { b.look(all, no) }
    BillTop(b, true)
    f.rm?.let { r -> Tick(f.rmOn, tr("README mitveröffentlichen, Entwurf vom") + " " + stamp(r.at), Modifier.padding(top = 8.dp)) { f.rmOn = it } }
    if (f.src.isNotEmpty()) Tick(f.mirror, "Als Spiegel kennzeichnen, ich bin nicht der Entwickler.") { f.mirror = it }
    Tick(f.own, "Das ist meine Software, oder ihre Lizenz erlaubt die Weitergabe.") { f.own = it }
    val go = {
        if (no.isNotEmpty()) b.msg = no else if (!f.own) b.msg = "Bestätige bitte, dass du die Dateien veröffentlichen darfst." else b.go({
            val r = if (f.rmOn && f.rm != null) Draft.ready(f.project.trim(), b.cid)?.takeIf { !it.same } else null
            l + if (r != null) listOf(Draft.stage(f.project.trim(), r)) else emptyList()
        }) { Release.f = null }
    }
    BillPw(b, go)
    Btn("Alle veröffentlichen", Modifier.padding(top = 6.dp), c = p.fg, live = !b.busy) { go() }
    if (b.msg.isNotEmpty()) T(b.msg, 13.5f, 400, lh = 19f)
}

// ---- README ----

/** README schreiben. Der Entwurf liegt auf dem Node und wird von selbst gespeichert, auf die Chain kommt er erst mit dem Knopf. */
object Draft {
    class Ready(val at: Long, val sha: String, val same: Boolean, val item: JSONObject)

    var project by mutableStateOf("")
        private set
    var text by mutableStateOf(TextFieldValue(""))
    var info by mutableStateOf<JSONObject?>(null)
        private set
    var err by mutableStateOf("")
        private set
    var clash by mutableStateOf(false)
        private set
    var dirty by mutableStateOf(false)
        private set
    var msg by mutableStateOf("")

    private val lock = Mutex()
    private var timer: Job? = null
    private fun q(k: String = "") = "project=" + Api.enc(k.ifEmpty { project })

    suspend fun open(p: String, force: Boolean = false) {
        if (!force && Rel.key(project) == Rel.key(p) && info != null) return
        if (dirty) save()
        info = null
        project = p
        clash = false
        err = ""
        msg = ""
        try {
            val j = ok(Api.get("/api/readme?" + q()))
            project = j.optString("project").ifEmpty { p }
            text = TextFieldValue(j.optString("text"))
            dirty = false
            info = j
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            err = oops(e)
        }
    }

    fun type(v: TextFieldValue) {
        val same = v.text == text.text
        text = v
        if (same) return
        dirty = true
        if (clash) return
        timer?.cancel()
        timer = Store.scope.launch {
            delay(1_200)
            save()
        }
    }

    fun flush() {
        if (dirty && !clash) work { save() }
    }

    /** Immer nur eines zugleich. Der Node vergleicht, ob woanders weitergeschrieben wurde. */
    suspend fun save(keep: Boolean = false): Boolean = lock.withLock {
        val i = info ?: return false
        if (clash) return false
        if (!dirty && !keep) return true
        val t = text.text
        dirty = false
        try {
            val j = Api.bytes("/api/readme/save?" + q() + "&base=" + i.optString("sha384") + "&keep=" + if (keep) 1 else 0, "text/plain; charset=utf-8", t.toByteArray())
            if (!j.optBoolean("ok")) {
                if ("woanders" in j.optString("error")) clash = true
                throw Failed(j.optString("error"))
            }
            info = j
            err = ""
            if (text.text != t) dirty = true
            true
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            dirty = true
            err = oops(e)
            if (!clash) {
                timer?.cancel()
                timer = Store.scope.launch {
                    delay(8_000)
                    save()
                }
            }
            false
        }
    }

    /** Fremder Text ersetzt den Entwurf nie stillschweigend: Der bisherige Stand wird vorher als Fassung aufgehoben. */
    suspend fun replace(t: String) {
        if (t.length > 8_000_000) {
            msg = "Der Text ist zu groß (höchstens 8 MB)"
            return
        }
        if (text.text.isNotBlank() && !save(true)) return
        text = TextFieldValue(t)
        dirty = true
        if (save(true)) msg = "Übernommen. Der vorige Stand steht unter „Frühere Fassungen“."
    }

    fun mine() = work {
        val j = ok(Api.get("/api/readme?" + q()))
        info?.put("sha384", j.optString("sha384"))
        clash = false
        dirty = true
        save(true)
    }

    fun rev(at: Long) = work {
        try {
            replace(ok(Api.get("/api/readme?" + q() + "&rev=$at")).optString("text"))
        } catch (e: Failed) {
            msg = e.message!!
        }
    }

    fun drop() = Ask.open(tr("Entwurf und alle früheren Fassungen löschen? Schon Veröffentlichtes bleibt."), "Entwurf löschen") {
        timer?.cancel()
        dirty = false
        work {
            try {
                ok(Api.post("/api/readme/del?" + q()))
                open(project, true)
            } catch (e: Failed) {
                msg = e.message!!
            }
        }
    }

    fun github(repo: String, done: () -> Unit) = work {
        msg = "frage GitHub …"
        try {
            val j = ok(Api.get("/api/readme/github?repo=" + Api.enc(repo)))
            val src = GH + j.optString("repo")
            Dev.link(src)
            done()
            msg = ""
            replace(full(j.optString("text").replace("\r\n", "\n").replace('\r', '\n'), src))
        } catch (e: Failed) {
            msg = e.message!!
        }
    }

    /** Relative Adressen einer README von GitHub ausschreiben, damit Links und Bilder überall gehen */
    private fun full(s: String, base: String): String {
        fun f(u: String, img: Boolean) = Md.url(u, img, base).ifEmpty { u }
        return s.replace(Regex("(!?)(\\[[^\\]]*\\]\\()([^)\\s]+)")) { it.groupValues[1] + it.groupValues[2] + f(it.groupValues[3], it.groupValues[1].isNotEmpty()) }
            .replace(Regex("(\\]\\([^)\\s]+\\)\\]\\()([^)\\s]+)")) { it.groupValues[1] + f(it.groupValues[2], false) }
            .replace(Regex("(<img\\b[^>]*?\\ssrc=[\"'])([^\"'>]+)", RegexOption.IGNORE_CASE)) { it.groupValues[1] + f(it.groupValues[2], true) }
            .replace(Regex("(<a\\b[^>]*?\\shref=[\"'])([^\"'>]+)", RegexOption.IGNORE_CASE)) { it.groupValues[1] + f(it.groupValues[2], false) }
    }

    fun file(c0: Context, u: Uri) = work {
        val c = c0.applicationContext
        val b = withContext(Dispatchers.IO) { c.contentResolver.openInputStream(u)?.use { it.readBytes() } } ?: return@work
        if (b.size > 8_388_608) {
            msg = "Der Text ist zu groß (höchstens 8 MB)"
            return@work
        }
        try {
            replace(Charsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(b)).toString())
        } catch (e: java.nio.charset.CharacterCodingException) {
            msg = "Das ist keine Textdatei (UTF-8)"
        }
    }

    // ---- Bilder ----

    private val PIC = Regex("!\\[[^\\]]*\\]\\((https://[^)\\s]+)")
    private val TAG = Regex("<img\\b[^>]*?\\ssrc=[\"'](https://[^\"'>]+)", RegexOption.IGNORE_CASE)
    private val BADGE = Regex("shields\\.io|badge|\\.svg(\\?|$)|travis-ci|codecov|circleci", RegexOption.IGNORE_CASE)

    /** Bilder aus dem Netz im Text, Statusplaketten zählen nicht */
    fun nets(t: String): List<String> = (PIC.findAll(t) + TAG.findAll(t)).map { it.groupValues[1] }.filter { !BADGE.containsMatchIn(it) }.distinct().toList()

    /** Auf höchstens 1600 Pixel verkleinern. Kameradaten wie der Aufnahmeort fallen dabei weg. */
    private suspend fun put(b0: Bitmap): String {
        val d = withContext(Dispatchers.Default) {
            var max = 1600
            var q = 85
            var out = ByteArray(0)
            for (i in 0 until 7) {
                val s = minOf(1f, max.toFloat() / maxOf(b0.width, b0.height))
                val b = if (s < 1f) Bitmap.createScaledBitmap(b0, maxOf(1, (b0.width * s).toInt()), maxOf(1, (b0.height * s).toInt()), true) else b0
                val o = java.io.ByteArrayOutputStream()
                @Suppress("DEPRECATION")
                b.compress(Bitmap.CompressFormat.WEBP, q, o)
                out = o.toByteArray()
                if (out.size <= 600_000) break
                max = max * 8 / 10
                q = maxOf(55, q - 7)
            }
            out
        }
        if (d.size > 1_400_000) throw Failed("Das Bild ist zu groß")
        return ok(Api.bytes("/api/readme/img?" + q(), "image/webp", d)).optString("name")
    }

    private suspend fun load(c: Context, u: Uri): Bitmap = PicHost.read(c, u, 1600)

    fun insert(c0: Context, l: List<Uri>) = work {
        val c = c0.applicationContext
        var n = 0
        for (u in l) {
            val name = Bulky.info(c, u).first
            msg = "Bild wird verkleinert …"
            try {
                val k = put(load(c, u))
                val at = text.selection.start.coerceIn(0, text.text.length)
                val pre = if (at > 0 && text.text[at - 1] != '\n') "\n\n" else ""
                val s = pre + "![" + name.substringBeforeLast('.').replace(Regex("[\\[\\]()]"), "") + "](bild:$k)\n"
                text = TextFieldValue(text.text.substring(0, at) + s + text.text.substring(text.selection.end.coerceIn(at, text.text.length)), TextRange(at + s.length))
                dirty = true
                n++
            } catch (e: Failed) {
                msg = name + ": " + tr(e.message!!)
            }
        }
        if (n > 0) {
            save()
            msg = "$n " + tr(if (n == 1) "Bild eingesetzt." else "Bilder eingesetzt.") + " " + tr("Sie erscheinen auch oben auf der Projektseite.")
        }
    }

    /** Bilder aus dem Netz in die README holen */
    fun embed() = work {
        val l = nets(text.text)
        if (!save(true)) return@work
        var ok = 0
        var no = 0
        for (u in l) {
            msg = tr("Bild wird geladen") + " … ${ok + no + 1} / ${l.size}"
            try {
                val b = withContext(Dispatchers.IO) {
                    val h = URL(Api.BASE + "/api/thumb?u=" + Api.enc(u)).openConnection() as HttpURLConnection
                    try {
                        h.connectTimeout = 8_000
                        h.readTimeout = 60_000
                        if (h.responseCode >= 400) null else h.inputStream.use { android.graphics.BitmapFactory.decodeStream(it) }
                    } finally {
                        h.disconnect()
                    }
                } ?: throw Failed("Bild nicht lesbar")
                val k = put(b)
                val e = Regex.escape(u)
                val t = text.text.replace(Regex("(!\\[[^\\]]*\\]\\()$e[^)]*\\)")) { it.groupValues[1] + "bild:$k)" }
                    .replace(Regex("<img\\b[^>]*?\\ssrc=[\"']$e[\"'][^>]*>", RegexOption.IGNORE_CASE)) { m -> "![" + (Regex("\\salt=[\"']([^\"']*)", RegexOption.IGNORE_CASE).find(m.value)?.groupValues?.get(1).orEmpty()).replace(Regex("[\\[\\]]"), "") + "](bild:$k)" }
                text = TextFieldValue(t)
                ok++
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                no++
            }
        }
        dirty = true
        save(true)
        msg = "$ok " + tr(if (ok == 1) "Bild ist jetzt Teil der README." else "Bilder sind jetzt Teil der README.") + if (no > 0) " $no " + tr("ließen sich nicht laden (zu groß oder kein übliches Format).") else ""
    }

    /** Text für die Vorschau: „bild:name“ zeigt auf den Entwurf im Node */
    fun preview(): String = text.text.replace(Regex("\\]\\(bild:([\\w.-]+)\\)")) { "](" + Api.BASE + "/api/readme/img?" + q() + "&name=" + it.groupValues[1] + ")" }

    /** Veröffentlichte Fassung zurück in den Entwurf holen, eingebettete Bilder wieder als Bilder */
    fun live(c: Context, x: Item) = work {
        try {
            var t = withContext(Dispatchers.IO) { Files.get(c, x, 8L shl 20).readText() }
            val m = HashMap<String, String>()
            for (i in Regex("(?m)^\\[([^\\]\\n]+)\\]: data:image/(png|jpeg|webp);base64,([A-Za-z0-9+/=]+)$").findAll(t)) try {
                m[i.groupValues[1]] = ok(Api.bytes("/api/readme/img?" + q(), "image/" + i.groupValues[2], android.util.Base64.decode(i.groupValues[3], android.util.Base64.DEFAULT))).optString("name")
            } catch (e: Failed) {
            }
            t = t.replace(Regex("(?m)^\\[([^\\]\\n]+)\\]: data:image/[^\\n]*\\n?")) { if (it.groupValues[1] in m) "" else it.value }
                .replace(Regex("(!\\[[^\\]\\n]*\\])\\[([^\\]\\n]+)\\]")) { i -> m[i.groupValues[2]]?.let { i.groupValues[1] + "(bild:$it)" } ?: i.value }.trimEnd() + "\n"
            replace(t)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = "Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal."
        }
    }

    // ---- Auf die Chain ----

    suspend fun ready(p: String, cid: String): Ready? {
        if (p.isEmpty()) return null
        val d = ok(Api.get("/api/readme?" + q(p)))
        if (!d.optBoolean("exists") || d.optString("text").isBlank()) return null
        val live = try {
            if (cid.isEmpty()) null else Soft.readmes(cid, p).firstOrNull()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            null
        }
        val sha = d.optString("sha256")
        return Ready(
            d.optLong("at"), sha, live != null && live.x.hash == d.optString("full"),
            JSONObject().put("id", hashId(listOf("readme", p, sha, live?.x?.claim.orEmpty()).joinToString("|"), "rel-")).put("title", "$p README".take(200)).put("desc", Rel(tr("README zum Projekt") + " " + p, p, type = "README").build())
                .put("tags", "readme").put("lic", "").put("file", "README.md").put("ext", "md").put("url", "").put("size", d.optLong("full_size")).put("sha", sha),
        )
    }

    suspend fun stage(p: String, r: Ready): JSONObject = JSONObject(r.item.toString()).put("file", ok(Api.post("/api/readme/stage?" + q(p) + "&sha=" + r.sha)).optString("file"))
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DraftPane(pr: Dev.Pr) {
    val p = pal
    val c = LocalContext.current
    val d = Draft
    LaunchedEffect(pr.project) { d.open(pr.project) }
    val i = d.info ?: return Hint(d.err.ifEmpty { tr("Lädt") + " …" }, Modifier.padding(top = 10.dp))
    var view by remember { mutableStateOf(false) }
    var sub by remember { mutableStateOf("") }
    Tabs(listOf("w" to "Schreiben", "v" to "Vorschau"), if (view) "v" else "w", Modifier.padding(vertical = 6.dp)) { view = it == "v" }
    val r = RoundedCornerShape(12.dp)
    if (view) {
        if (d.text.text.isBlank()) Hint("Noch leer") else {
            val b = remember(d.text.text) { Md.parse(d.preview()) }
            MdLong(b)
        }
    } else BasicTextField(
        d.text, { d.type(it) }, Modifier.fillMaxWidth().heightIn(min = 340.dp).clip(r).background(p.soft).border(1.dp, p.bd, r).padding(12.dp).semantics { contentDescription = "README" },
        textStyle = look(14f, 400, p.fg, lh = 21f).copy(fontFamily = FontFamily.Monospace), cursorBrush = SolidColor(p.ac), keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences),
        decorationBox = { inner ->
            Box {
                if (d.text.text.isEmpty()) T("# " + d.project + "\n\n" + tr("Was macht das Programm? Wie installiert man es?"), 14f, 400, p.mut, lh = 21f, raw = true)
                inner()
            }
        },
    )
    if (d.clash) {
        T("Der Entwurf wurde woanders geändert, zum Beispiel auf einem anderen Gerät. Hier wird nichts überschrieben.", 13.5f, 400, BAD, Modifier.padding(top = 6.dp), lh = 19f)
        FlowRow {
            Btn("Anderen Stand laden") { Ask.open(tr("Deine Änderungen in diesem Fenster gehen dabei verloren. Weiter?"), "Anderen Stand laden") { work { d.open(d.project, true) } } }
            Btn("Meinen Stand behalten") { d.mine() }
        }
    } else T(
        if (d.err.isNotEmpty()) tr("Nicht gespeichert") + ": " + tr(d.err) else if (d.dirty) tr("Speichert") + " …" else if (i.optBoolean("exists")) "✓ " + tr("Entwurf gespeichert") + " " + stamp(i.optLong("at")) + " · " + sz(i.optLong("size")) + " · " + tr("nur auf deinem Node")
        else tr("Noch leer"), 13f, 400, if (d.err.isNotEmpty()) BAD else p.mut, Modifier.padding(top = 6.dp), lh = 18f, raw = true,
    )
    val pics = rememberLauncherForActivityResult(ActivityResultContracts.GetMultipleContents()) { if (it.isNotEmpty()) d.insert(c, it) }
    val file = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { if (it != null) d.file(c, it) }
    val nets = remember(d.text.text) { Draft.nets(d.text.text).size }
    FlowRow(Modifier.padding(top = 4.dp)) {
        Btn("Bild einfügen") { pics.launch("image/*") }
        if (nets > 0) Btn(tr("Bilder aus dem Netz übernehmen") + " ($nets)") { d.embed() }
        Btn("Datei wählen") { file.launch("*/*") }
        Btn("Von GitHub holen") { sub = if (sub == "gh") "" else "gh" }
        Btn("Frühere Fassungen") { if (i.list("revs").isEmpty()) d.msg = "Noch keine früheren Fassungen." else sub = if (sub == "rev") "" else "rev" }
        Btn("Entwurf löschen") { d.drop() }
    }
    if (d.msg.isNotEmpty()) Hint(d.msg)
    if (sub == "gh") {
        var repo by remember { mutableStateOf(pr.source.removePrefix(GH).ifEmpty { Store.get("sw_repo") }) }
        Lab("GitHub-Projekt") { Field(repo, "name/projekt oder GitHub-Adresse", Modifier.fillMaxWidth()) { repo = it.take(200) } }
        Btn("Holen", c = p.fg) { d.github(repo) { sub = "" } }
    }
    if (sub == "rev") i.list("revs").forEach { x -> Entry2(stamp(x.optLong("at")), sz(x.optLong("size"))) { Btn("Zurückholen") { sub = ""; d.rev(x.optLong("at")) } } }
    Line(16.dp)
    DraftOut(d, pr)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DraftOut(d: Draft, pr: Dev.Pr) {
    val p = pal
    val c = LocalContext.current
    val b = remember { Bill() }
    var open by remember { mutableStateOf(false) }
    var live by remember { mutableStateOf<Item?>(null) }
    var info by remember { mutableStateOf("") }
    LaunchedEffect(b.ch, Batch.release.on) {
        info = try {
            live = if (b.cid.isEmpty()) null else Soft.readmes(b.cid, d.project).firstOrNull()?.x
            live?.let { tr("Zuletzt veröffentlicht") + ": " + day(it.release) + " " + tr("in") + " " + b.ch } ?: tr("Noch nicht veröffentlicht.")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            tr("Der Kanal ist gerade nicht erreichbar.")
        }
    }
    Hint(info, Modifier.padding(top = 12.dp), raw = true)
    live?.let { x -> if (d.text.text.isBlank()) Btn("Veröffentlichte Fassung laden") { d.live(c, x) } }
    if (!open) return Btn("Veröffentlichen …", c = p.fg) { open = true }
    LaunchedEffect(b.ch, d.text.text) {
        b.fee = -1.0
        b.note = tr("Kosten werden berechnet …")
        delay(700)
        try {
            d.save()
            val r = Draft.ready(d.project, b.cid)
            if (r == null) b.look(emptyList(), "Der Entwurf ist leer") else if (r.same) b.look(emptyList(), "Genau diese Fassung ist schon veröffentlicht.") else b.look(listOf(r.item), "")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            b.note = tr(oops(e))
        }
    }
    BillTop(b, false)
    val go = {
        b.go({
            if (!d.save()) throw Failed("Der Entwurf ist nicht gespeichert")
            val r = Draft.ready(d.project, b.cid) ?: throw Failed("Der Entwurf ist leer")
            if (r.same) throw Failed("Genau diese Fassung ist schon veröffentlicht.")
            listOf(Draft.stage(d.project, r))
        }) {
            open = false
            info = tr("Wird veröffentlicht. Der Stand steht oben. Du kannst am Entwurf weiterschreiben.")
        }
    }
    BillPw(b, go)
    Hint("Danach ist diese Fassung öffentlich und lässt sich nicht sicher zurückholen. Eine spätere Änderung ist ein neuer Eintrag, die Projektseite zeigt immer den neuesten.", Modifier.padding(top = 12.dp))
    Row {
        Btn("Jetzt auf die Chain", c = p.fg, live = !b.busy) { go() }
        Btn("Noch nicht") { open = false }
    }
    if (b.msg.isNotEmpty()) T(b.msg, 13.5f, 400, lh = 19f)
}

// ---- Quellcode ----

/** Ein Git-Repo mit Verlauf veröffentlichen, von GitHub oder als eigenes Bundle */
object Code {
    var of = ""
    var job by mutableStateOf(JSONObject())
        private set
    var msg by mutableStateOf("")
    var own by mutableStateOf<List<JSONObject>>(emptyList())
        private set

    /** Geöffnetes Bundle: Datei und GitHub-Projekt */
    var file by mutableStateOf("")
        private set
    var repo = ""
        private set
    var view: Repo? = null
        private set
    private var was = false

    fun fetch(r: String) = work {
        msg = ""
        try {
            ok(Api.post("/api/git/fetch?repo=" + Api.enc(r)))
            Store.put("sw_repo", r.trim())
            was = true
            pull()
        } catch (e: Failed) {
            msg = e.message!!
        }
    }

    suspend fun pull() {
        val j = Api.get("/api/git/job")
        job = j
        if (j.optBoolean("on")) {
            was = true
            return
        }
        if (!was) return
        was = false
        if (j.optString("err").isNotEmpty()) msg = j.optString("err") else if (j.optString("file").isNotEmpty()) open(j.optString("file"), j.optString("repo"))
    }

    suspend fun files() {
        own = Api.get("/api/upload").list("files").filter { it.optString("name").endsWith(".bundle", true) }
    }

    fun open(f: String, r: String) {
        repo = r
        val src = if (Regex("[\\w.-]+/[\\w.-]+").matches(r)) GH + r else ""
        view = Repo("file=" + Api.enc(f), src)
        file = f
        if (src.isNotEmpty()) Dev.link(src)
    }

    /** Gerade hochgeladen: gleich zu diesem Projekt öffnen */
    fun show(project: String, f: String) {
        of = project
        msg = ""
        open(f, "")
    }

    fun close() {
        file = ""
        view = null
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CodePane(c: Dev.Pr) {
    val p = pal
    LaunchedEffect(c.project) {
        if (Code.of != c.project) {
            if (Code.of.isNotEmpty()) Code.close()
            Code.of = c.project
            Code.msg = ""
        }
    }
    if (Code.file.isNotEmpty()) return key(Code.file) { CodeOut(c) }
    var repo by remember { mutableStateOf(c.source.removePrefix(GH)) }
    LaunchedEffect(Dev.state) { if (repo.isEmpty()) repo = c.source.removePrefix(GH) }
    Poll(1_000, Code.job.optBoolean("on")) { Code.pull() }
    LaunchedEffect(Unit) {
        try {
            Code.files()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    val on = Code.job.optBoolean("on")
    Hint("Veröffentliche dein Repo mit dem ganzen Verlauf. Andere sehen es auf der Projektseite an und holen es mit git clone.", Modifier.padding(top = 10.dp))
    Lab("Aus einem öffentlichen GitHub-Projekt") { Field(repo, "name/projekt oder GitHub-Adresse", Modifier.fillMaxWidth()) { repo = it.take(200) } }
    Row {
        Btn("Repo holen", c = p.fg, live = !on) { Code.fetch(repo) }
        if (on) Btn("Anhalten") { work { Api.post("/api/git/stop") } }
    }
    if (on) Hint(tr("hole") + " " + Code.job.optString("repo") + " … " + Code.job.optLong("bytes").let { if (it > 0) Fmt.size(it) else "" }, raw = true) else if (Code.msg.isNotEmpty()) Hint(Code.msg)
    Line(14.dp)
    T("Eigenes Repo vom Rechner", 14f, 600, modifier = Modifier.padding(top = 14.dp))
    Hint("Erzeuge im Ordner des Repos ein Bundle und lade es unter „Hochladen“ hoch:", Modifier.padding(top = 3.dp))
    Mono("git bundle create projekt.bundle --all")
    if (Code.own.isNotEmpty()) {
        Hint(tr("Bundles auf dem Node") + ":", Modifier.padding(top = 6.dp), raw = true)
        Code.own.forEach { f -> Entry2(f.optString("name"), Fmt.size(f.optLong("size"))) { Btn("Öffnen") { Code.open(f.optString("name"), "") } } }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CodeOut(c: Dev.Pr) {
    val p = pal
    val g = Code.view ?: return
    val repo = Code.repo
    val src = g.base
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Btn("‹ " + tr("Zurück")) { Code.close() }
        T(repo.ifEmpty { Code.file }, 14f, 600, modifier = Modifier.weight(1f).padding(start = 8.dp), raw = true, lh = 18f)
    }
    LaunchedEffect(g) {
        try {
            g.open()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    val i = g.info ?: return Hint(g.msg)
    val found = i.list("found")
    var seen by remember { mutableStateOf(false) }
    if (found.isNotEmpty()) Column(Modifier.padding(vertical = 10.dp).fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(Color(0x21ff5a5a)).padding(14.dp, 12.dp)) {
        T("Achtung, mögliche Zugangsdaten im Verlauf", 14f, 600, BAD, lh = 19f)
        T(found.groupingBy { it.optString("kind") }.eachCount().map { (k, n) -> "$n × " + tr(k) }.joinToString(", "), 13.5f, 400, modifier = Modifier.padding(top = 4.dp), raw = true, lh = 19f)
        Hint("Auch gelöschte Dateien stecken noch im Verlauf. Veröffentlicht kann sie jeder lesen, für immer. Ersetze echte Schlüssel zuerst.", Modifier.padding(top = 4.dp))
        Tick(seen, "Ich habe das geprüft, es sind nur Beispiele oder Testschlüssel.") { seen = it }
    }
    val b = remember { Bill() }
    var name by remember { mutableStateOf(c.project) }
    var about by remember { mutableStateOf("") }
    var lic by remember { mutableStateOf("") }
    var mirror by remember { mutableStateOf(src.isNotEmpty() && Mirror.has(repo)) }
    var own by remember { mutableStateOf(false) }
    var same by remember { mutableStateOf(false) }
    var done by remember { mutableStateOf(false) }
    if (done) Hint("Wird veröffentlicht. Der Stand steht oben.", Modifier.padding(top = 10.dp)) else {
        LaunchedEffect(repo) {
            if (src.isNotEmpty()) try {
                val j = ok(Api.get("/api/release/github?repo=" + Api.enc(repo)))
                if (about.isEmpty()) about = j.optString("about").take(900)
                if (lic.isEmpty() && j.optString("license") in Dev.LIC) lic = j.optString("license")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
        }
        val h = i.sub("head")
        val x = JSONObject().put("id", hashId(listOf("source", name.trim(), h.optString("id"), i.optString("nrefs")).joinToString("|"), "rel-"))
            .put("title", (name.trim() + " " + tr("Quellcode") + " " + java.text.SimpleDateFormat("yyyy-MM-dd", java.util.Locale.US).apply { timeZone = java.util.TimeZone.getTimeZone("UTC") }.format(java.util.Date(h.optLong("time") * 1000))).take(200))
            .put("desc", Rel(about.trim(), name.trim(), type = "Source", source = src, commit = h.optString("id"), mirror = if (mirror) "yes" else "").build()).put("tags", "source code").put("lic", lic).put("file", Code.file).put("ext", "bundle")
            .put("url", "").put("size", i.optLong("size")).put("sha", "")
        val w = Modifier.fillMaxWidth()
        Lab("Projekt") { Field(name, "immer gleich schreiben", w) { name = it.take(60) } }
        Lab("Beschreibung") { Field(about, "", w.heightIn(min = 62.dp), single = false) { about = it.take(900) } }
        Lab("Lizenz") { Select(Dev.licences(), lic, raw = true) { lic = it } }
        LaunchedEffect(x.toString(), b.ch) {
            same = try {
                b.cid.isNotEmpty() && Soft.sources(b.cid, name.trim()).firstOrNull()?.r?.commit == h.optString("id")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                false
            }
            b.look(listOf(x), if (name.isBlank()) "Projekt fehlt" else if (same) "Genau dieser Stand ist schon veröffentlicht." else "")
        }
        BillTop(b, false)
        Hint("Mit dem Verlauf werden auch Namen und Mail-Adressen aus den Commits öffentlich.", Modifier.padding(top = 12.dp))
        if (src.isNotEmpty()) Tick(mirror, "Als Spiegel kennzeichnen, ich bin nicht der Entwickler.") { mirror = it }
        Tick(own, "Das ist mein Code, oder seine Lizenz erlaubt die Weitergabe.") { own = it }
        val go = {
            val no = if (name.isBlank()) "Projekt fehlt" else if (same) "Genau dieser Stand ist schon veröffentlicht." else if (found.isNotEmpty() && !seen) "Prüfe zuerst die Warnung oben." else if (!own) "Bestätige bitte, dass du die Dateien veröffentlichen darfst." else ""
            if (no.isNotEmpty()) b.msg = no else b.go({ listOf(x) }) { done = true }
        }
        BillPw(b, go)
        Btn("Quellcode veröffentlichen", c = p.fg, live = !b.busy) { go() }
        if (b.msg.isNotEmpty()) T(b.msg, 13.5f, 400, lh = 19f)
    }
    Line(16.dp)
    RepoView(g)
}

// ---- Spiegel ----

/** Öffentliche GitHub-Projekte im Blick behalten. Der Node sieht zweimal am Tag nach, veröffentlicht wird nur mit deinem Knopf. */
object Mirror {
    var list by mutableStateOf<List<JSONObject>?>(null)
        private set
    var on by mutableStateOf(false)
        private set
    var msg by mutableStateOf("")

    fun has(repo: String) = list?.any { it.optString("repo").equals(repo, true) } == true
    private fun take(j: JSONObject) {
        list = j.list("items")
        on = j.optBoolean("on")
    }

    suspend fun pull() = take(ok(Api.get("/api/mirror")))
    fun call(p: String, done: () -> Unit = {}) = work {
        try {
            take(ok(Api.post("/api/mirror/$p")))
            msg = ""
            done()
        } catch (e: Failed) {
            msg = e.message!!
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MirrorPane() {
    val p = pal
    var g by remember { mutableStateOf("") }
    var have by remember { mutableStateOf<List<Soft.Z>>(emptyList()) }
    Poll(if (Mirror.on) 3_000 else 30_000, Mirror.on) { Mirror.pull() }
    LaunchedEffect(Acc.channel?.id) {
        Acc.channel?.let {
            try {
                have = Soft.chan(it.id)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Mirror.msg = "Der Kanal ist gerade nicht erreichbar."
            }
        }
    }
    Hint("Behalte öffentliche GitHub-Projekte im Blick, damit sie im LBRY-Netz erhalten bleiben. Der Node sieht zweimal am Tag nach. Er gibt nie von selbst LBC aus, du bestätigst jede Veröffentlichung.", Modifier.padding(top = 10.dp))
    Lab("GitHub-Projekt") { Field(g, "name/projekt oder GitHub-Adresse", Modifier.fillMaxWidth()) { g = it.take(200) } }
    Btn("Projekt aufnehmen", c = p.fg) {
        if (g.isNotBlank()) {
            Mirror.msg = "frage GitHub …"
            Mirror.call("add?repo=" + Api.enc(g)) { g = "" }
        }
    }
    if (Mirror.msg.isNotEmpty()) Hint(Mirror.msg)
    val l = Mirror.list.orEmpty()
    if (l.isEmpty()) return
    Row(Modifier.fillMaxWidth().padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        T(tr("Projekte") + " (${l.size})", 14f, 600, modifier = Modifier.weight(1f), raw = true)
        Btn(if (Mirror.on) "prüft …" else "Jetzt nachsehen", live = !Mirror.on) { Mirror.call("check") }
    }
    var sure by remember { mutableStateOf("") }
    l.forEach { z ->
        val repo = z.optString("repo")
        val mine = have.filter { it.r.source.removePrefix(GH).trimEnd('/').equals(repo, true) }
        val v = z.optString("tag").replace(Regex("^[vV](?=\\d)"), "")
        val rel = v.isNotEmpty() && mine.none { it.r.type.isEmpty() && it.r.version == v }
        val code = z.optString("commit").isNotEmpty() && mine.none { it.r.type.equals("source", true) && it.r.commit == z.optString("commit") }
        val name = mine.firstOrNull()?.r?.project ?: repo.substringAfter('/')
        val err = z.optString("err")
        Line()
        T(repo, 14.5f, 600, modifier = Modifier.padding(top = 10.dp), raw = true)
        T(
            if (err.isNotEmpty()) tr(err) else if (z.optLong("checked") == 0L) tr("noch nicht geprüft") else if (!rel && !code) "✓ " + tr("Alles gesichert")
            else listOf(if (rel) tr("Release") + " $v " + tr("fehlt") else "", if (code) tr("neuer Quellcode") else "").filter { it.isNotEmpty() }.joinToString(" · "),
            12.5f, 400, if (err.isNotEmpty()) BAD else if (rel || code) p.ac else p.mut, Modifier.padding(top = 3.dp), raw = true, lh = 17f,
        )
        FlowRow {
            if (rel) Btn("Release vorbereiten") {
                Dev.open("rel", name, GH + repo)
                Release.of = name
                Release.f = null
                Release.github(repo, name)
            }
            if (code) Btn("Quellcode vorbereiten") {
                Dev.open("gc", name, GH + repo)
                Code.of = name
                Code.close()
                Code.fetch(repo)
            }
            Btn(if (sure == repo) "Wirklich entfernen?" else "Entfernen") { if (sure != repo) sure = repo else Mirror.call("del?repo=" + Api.enc(repo)) }
        }
    }
}
