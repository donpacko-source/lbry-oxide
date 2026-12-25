package org.lbrynode.droid

import android.content.Context
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL

/** Projektseite: neueste Version, README, Quellcode, Diskussion und alle Versionen eines Software-Projekts. */
object Proj {
    class At(val cid: String, val project: String, val name: String)
    class D(val l: List<Soft.Z>, val rms: List<Soft.Z>, val srcs: List<Soft.Z>) {
        val all = l + rms + srcs

        /** Ohne Versionen gibt es nur Quellcode */
        val only = l.isEmpty()
        val top: Soft.Z = if (only) srcs[0] else Soft.top(l)
        val vers: List<String> = l.map { it.r.version }.distinct()
        val fit: Soft.Z? = l.filter { !it.r.gone }.ifEmpty { l }.let { a -> a.filter { !it.pre }.ifEmpty { a } }.filter { Soft.fits(it.r) > 0 }.sortedWith { a, b -> Rel.cmp(b.r.version, a.r.version).takeIf { it != 0 } ?: (Soft.fits(b.r) - Soft.fits(a.r)) }.firstOrNull()
        val best: Soft.Z = fit ?: top
        val src: String = (l + srcs).firstOrNull { it.r.source.isNotEmpty() }?.r?.source.orEmpty()
    }

    var at by mutableStateOf<At?>(null)
        private set
    var d by mutableStateOf<D?>(null)
        private set
    var msg by mutableStateOf("")
        private set
    var again by mutableStateOf(false)
        private set
    var tab by mutableStateOf("o")
    var code: Repo? = null
    var talk: Disc? = null
    private var job: Job? = null

    fun open(cid: String, project: String, name: String) {
        at = At(cid, project, Item.clean(name))
        tab = "o"
        load()
    }

    fun load() {
        val a = at ?: return
        job?.cancel()
        d = null
        code = null
        talk = null
        again = false
        msg = tr("Lädt") + " …"
        job = Store.scope.launch {
            try {
                Lib.pull()
                try {
                    Pro.call()
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                }
                val l = Soft.list(a.cid, a.project)
                val s = Soft.sources(a.cid, a.project)
                if (l.isEmpty() && s.isEmpty()) {
                    msg = "In diesem Kanal steht keine Datei zu diesem Projekt (mehr)."
                    return@launch
                }
                val x = D(l, Soft.readmes(a.cid, a.project), s)
                if (a.name.isEmpty() && x.top.x.channel.isNotEmpty()) at = At(a.cid, a.project, x.top.x.channel)
                d = x
                msg = ""
                val me = Pro.find(a.cid, a.project)
                if (me != null && !x.only && me.seen != x.top.r.version) {
                    Pro.put(a.cid, me.project, at?.name.orEmpty(), x.top.r.version)
                    Pro.count(true)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (d == null) {
                    msg = "Der Kanal ist gerade nicht erreichbar."
                    again = true
                }
            }
        }
    }

    fun close() {
        job?.cancel()
        at = null
        d = null
        code = null
        talk = null
    }

    fun follow() {
        val a = at ?: return
        val x = d ?: return
        work {
            try {
                val q = Pro.find(a.cid, a.project)
                if (q != null) Pro.drop(a.cid, q.project) else Pro.put(a.cid, a.project, a.name, x.top.r.version)
                Pro.count(true)
            } catch (e: Failed) {
                Store.say(e.message ?: "Fehler")
            }
        }
    }
}

/** Ist die Datei auf dem Node vollständig? */
fun Item.here() = Lib.all.any { it.sd == sd && it.complete } || Lib.all.isEmpty() && local

private val RED = Color(0x21ff5a5a)

@Composable
private fun Alarm(s: String, modifier: Modifier = Modifier) =
    T(s, 13f, 400, modifier = modifier.padding(vertical = 6.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(RED).padding(12.dp, 10.dp), lh = 19f, raw = true)

@Composable
fun GoneNote(r: Rel) = Alarm(tr("Der Kanal hat diese Version zurückgezogen. Benutze sie nicht mehr.") + if (r.reason.isNotEmpty()) " " + tr("Grund") + ": " + r.reason else "")

@Composable
fun ExeNote(x: Item) = Alarm(
    tr("Das ist eine Programmdatei") + " (." + FileSheet.ext(x) + "). " + tr("Sie kann dein Gerät beschädigen. Dieser Node öffnet oder startet nie etwas selbst. Lade sie nur, wenn du dem Kanal vertraust, und prüfe sie vor dem Start mit einem Virenscanner."),
)

/** Weicher Kasten, in dem Angaben zusammenstehen */
@Composable
fun Soft1(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
    Column(modifier.padding(vertical = 8.dp).fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(pal.soft).padding(14.dp, 12.dp), content = content)

@Composable
private fun Small(s: String, modifier: Modifier = Modifier, on: () -> Unit) = T(s, 13.5f, 400, pal.mut, modifier.tap(on).padding(8.dp, 8.dp))

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ProjScreen(a: Proj.At) {
    val p = pal
    val ctx = LocalContext.current
    val d = Proj.d
    BackHandler { Proj.close() }
    val r = RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)
    Box(Modifier.fillMaxSize().background(Color(0x8c000000)).tap { Proj.close() }, Alignment.BottomCenter) {
        Column(Modifier.padding(top = 44.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.padding(top = 12.dp)) {
            Row(Modifier.padding(horizontal = 16.dp), verticalAlignment = Alignment.CenterVertically) {
                T(d?.top?.r?.project ?: a.project, 16f, 700, max = 1, raw = true, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { Proj.close() }.padding(10.dp, 6.dp))
            }
            Column(Modifier.fillMaxWidth().heightIn(min = 320.dp).verticalScroll(rememberScrollState()).padding(16.dp, 6.dp, 16.dp, 24.dp)) {
                if (d == null) {
                    Hint(Proj.msg, Modifier.padding(top = 8.dp))
                    if (Proj.again) Btn("Nochmal versuchen") { Proj.load() }
                    return@Column
                }
                d.l.firstNotNullOfOrNull { thumbUrl(it.x.thumb) }?.let { AsyncImage(it, null, Modifier.fillMaxWidth().heightIn(max = 180.dp).clip(RoundedCornerShape(12.dp)).background(p.soft), contentScale = ContentScale.Fit) }
                Row(Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (a.name.isNotEmpty()) ChanChip(Item.of(JSONObject(), a.name, a.cid)) { Proj.close() }
                    Box(Modifier.weight(1f))
                    if (a.name.isNotEmpty() && !Acc.mine(a.cid)) Btn("Unterstützen") { Tip.open("@" + a.name, a.cid, "@" + a.name, true) }
                    val on = Pro.find(a.cid, a.project) != null
                    T(tr(if (on) "Gefolgt" else "Folgen") + if (on) " ✓" else "", 14.5f, 400, if (on) p.ac else p.mut, Modifier.tap { Proj.follow() }.padding(10.dp, 11.dp), raw = true)
                }
                Shots(d)
                if (!d.only && d.l.all { it.r.auto }) Hint("Der Kanal hat keine Release-Angaben gemacht. Projekt und Versionen hat der Node an den Dateinamen erkannt.")
                if ((d.l + d.srcs).any { it.r.mirror.equals("yes", true) }) Hint("Spiegel: Dieser Kanal ist nach eigener Angabe nicht der Entwickler.")
                val about = if (d.top.r.auto) "" else d.top.r.text.ifEmpty { d.l.firstOrNull { it.r.text.isNotEmpty() }?.r?.text.orEmpty() }
                if (about.isNotEmpty()) Box(Modifier.padding(vertical = 6.dp).heightIn(max = 140.dp).verticalScroll(rememberScrollState())) { T(about, 13.5f, 400, lh = 20f, raw = true) }
                if (!d.only) {
                    if (FileSheet.exe(d.best.x)) ExeNote(d.best.x)
                    if (d.best.r.gone) GoneNote(d.best.r)
                    Best(d, ctx)
                    if (!d.best.x.fee && d.best.x.sd.isNotEmpty()) key(d.best.x.sd) { GenuineBox(remember { Genuine(d.best.x, d.best.r) }) }
                }
                val mine = Acc.mine(a.cid)
                val tabs = ArrayList(listOf("o" to "Übersicht"))
                if (d.rms.isNotEmpty() || mine) tabs.add("r" to "README")
                if (d.srcs.isNotEmpty()) tabs.add("c" to "Code")
                tabs.add("d" to "Diskussion")
                if (!d.only) tabs.add("v" to "Versionen")
                Tabs(tabs, Proj.tab, Modifier.padding(top = 10.dp, bottom = 6.dp)) { Proj.tab = it }
                when (Proj.tab) {
                    "r" -> Readme(d, mine)
                    "c" -> CodeTab(d.srcs[0], a)
                    "d" -> {
                        val t = remember(d) { Proj.talk ?: Disc((d.l.ifEmpty { d.srcs }).minBy { it.x.release }.x.claim, a.cid, d.top.r.version).also { Proj.talk = it } }
                        DiscView(t)
                    }
                    "v" -> Versions(d, a, mine)
                    else -> Over(d, a, mine)
                }
            }
        }
    }
}

/** Bilder aus der README als Streifen */
@Composable
private fun Shots(d: Proj.D) {
    val c = LocalContext.current
    val x = d.rms.firstOrNull()?.x ?: return
    if (x.size !in 20_001..4_000_000) return
    var l by remember(x.sd) { mutableStateOf<List<String>>(emptyList()) }
    LaunchedEffect(x.sd) {
        try {
            l = Soft.shots(Soft.text(c, x))
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    if (l.isEmpty()) return
    Row(Modifier.padding(vertical = 8.dp).fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        l.forEachIndexed { i, f ->
            AsyncImage(File(f), tr("Bild vergrößern"), Modifier.height(170.dp).clip(RoundedCornerShape(12.dp)).tap { Pics.open(l.map { Pics.P("file://$it", "", null) }, i) }, contentScale = ContentScale.FillHeight)
        }
    }
}

/** Die Datei für dieses Gerät */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Best(d: Proj.D, ctx: Context) = Soft1 {
    val p = pal
    val x = d.best.x
    val r = d.best.r
    var note by remember(x.sd) { mutableStateOf("") }
    var busy by remember(x.sd) { mutableStateOf(false) }
    var held by remember(x.sd) { mutableStateOf("") }
    LaunchedEffect(x.sd) {
        if (x.sd.isNotEmpty()) try {
            held = Soft.heldText(Soft.held(x.sd))
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    Hint(if (r.gone) "Zurückgezogen" else if (d.fit != null) "Passt zu deinem Gerät" else "Neueste Version")
    T(r.version + if (Soft.sys(r).isNotEmpty()) " · " + Soft.sys(r) else "", 16f, 600, modifier = Modifier.padding(top = 3.dp), raw = true)
    Hint(listOf(Fmt.size(x.size), if (x.release > 0) day(x.release) else "", if (x.here()) tr("auf deinem Node") else "").filter { it.isNotEmpty() }.joinToString(" · "), Modifier.padding(top = 2.dp), raw = true)
    if (d.fit == null && d.l.any { it.r.os.isNotEmpty() }) Hint("Für dein System gibt es hier keine Datei.")
    FlowRow(Modifier.padding(top = 6.dp)) {
        if (x.fee) Btn("Ansehen", c = p.fg) { FileSheet.open(x) } else {
            T("Herunterladen", 14f, 600, Color(0xff04110f), Modifier.padding(top = 2.dp, end = 6.dp).clip(CircleShape).background(p.ac.copy(alpha = if (busy) .5f else 1f)).tap {
                if (!busy) {
                    busy = true
                    work {
                        try {
                            if (!x.here()) FileSheet.full(x) { note = it }
                            FileSheet.save(ctx, x) { note = it }
                        } catch (e: CancellationException) {
                            throw e
                        } catch (e: Exception) {
                            note = if (e.message == "timeout") "Das dauert zu lange. Es fehlen wohl Peers. Versuche es später noch einmal." else "Laden fehlgeschlagen."
                        } finally {
                            busy = false
                        }
                    }
                }
            }.padding(16.dp, 10.dp))
            Btn("Alles zur Datei") { FileSheet.open(x) }
        }
    }
    if (note.isNotEmpty()) Hint(note)
    if (held.isNotEmpty()) Hint(held, Modifier.padding(top = 4.dp), raw = true)
}

/** „Ist die Datei echt?“ mit den Bestätigungen anderer Kanäle */
@Composable
fun GenuineBox(g: Genuine) = Soft1 {
    val p = pal
    val here = g.x.here()
    LaunchedEffect(g) { if (here && g.x.size <= 500L shl 20 && g.sha.isEmpty()) g.run(true) }
    T("Ist die Datei echt?", 13.5f, 700)
    T(
        g.text.ifEmpty { tr("Der Node vergleicht die ganze Datei mit der Prüfsumme, die der Kanal unterschrieben hat.") }, 13f, if (g.good != 0) 600 else 400, if (g.good > 0) p.ac else if (g.good < 0) BAD else p.mut,
        Modifier.padding(top = 5.dp), lh = 19f, raw = true,
    )
    if (g.extra.isNotEmpty()) T(g.extra, 13f, 400, p.mut, Modifier.padding(top = 5.dp), lh = 19f, raw = true)
    if (g.differs) T("Achtung: Die SHA-256 in der Beschreibung passt nicht zu dieser Datei.", 13f, 600, BAD, Modifier.padding(top = 5.dp), lh = 19f)
    if (g.sha.isNotEmpty()) SelectionContainer { BasicText("SHA-256: " + g.sha, Modifier.padding(top = 8.dp), style = look(11f, 400, p.mut, lh = 15f).copy(fontFamily = FontFamily.Monospace)) }
    if (g.bad.isNotEmpty()) T(g.bad, 13f, 400, BAD, Modifier.padding(top = 5.dp), lh = 19f, raw = true)
    if (g.sha.isEmpty() && !g.busy) T(tr(if (here) "Jetzt prüfen" else "Laden und prüfen") + if (here || g.x.size <= 0) "" else " (" + Fmt.size(g.x.size) + ")", 14f, 400, p.mut, Modifier.tap { g.run(here) }.padding(10.dp, 11.dp), raw = true)
    if (g.sha.isNotEmpty() && g.x.claim.isNotEmpty()) Vouched(g)
}

@Composable
private fun Vouched(g: Genuine) {
    val p = pal
    val v = remember(g.sha) { Vouch(g.x, g.sha) }
    var ask by remember(g.sha) { mutableStateOf(false) }
    var done by remember(g.sha) { mutableStateOf(false) }
    var round by remember(g.sha) { mutableIntStateOf(0) }
    LaunchedEffect(v, round) {
        repeat(3) { i ->
            try {
                v.pull()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
            delay((i + 1) * 6_000L)
        }
    }
    Line(10.dp)
    val l = v.all
    if (l != null) {
        val ok = l.filter { it.sha == g.sha }
        val no = l.size - ok.size
        if (ok.isEmpty()) Hint("Noch kein anderer Kanal hat diese Datei bestätigt.", Modifier.padding(top = 9.dp)) else {
            T("✓ ${ok.size} " + tr(if (ok.size == 1) "Kanal hat dieselbe Datei geprüft" else "Kanäle haben dieselbe Datei geprüft"), 13f, 600, p.ac, Modifier.padding(top = 9.dp), lh = 19f, raw = true)
            ok.take(5).forEach { Hint(it.name.ifEmpty { it.ch.take(8) } + ": " + tr(Vouch.HOW[it.how].orEmpty()), raw = true) }
            if (ok.size > 5) Hint("+ ${ok.size - 5}", raw = true)
        }
        if (no > 0) T("$no " + tr(if (no == 1) "Kanal meldet eine andere Prüfsumme." else "Kanäle melden eine andere Prüfsumme."), 13f, 600, BAD, Modifier.padding(top = 4.dp), lh = 19f, raw = true)
        if (l.isNotEmpty()) Hint("Das sind Angaben der Kanäle, der Node kann sie nicht nachprüfen.", Modifier.padding(top = 3.dp))
    }
    val me = Acc.channel ?: return
    if (me.id == g.x.channelId) return
    if (done) return T("✓ " + tr("Geteilt"), 13f, 600, p.ac, Modifier.padding(top = 6.dp), raw = true)
    if (!ask) return Btn("Meine Prüfung teilen") { ask = true }
    Hint("Was hast du geprüft? Dein Kanal unterschreibt das öffentlich im Feed. Es kostet nichts.", Modifier.padding(top = 6.dp))
    Vouch.HOW.forEach { (k, n) ->
        Btn(n, c = p.fg) {
            ask = false
            work {
                val r = g.r
                val head = if (r != null) r.project + " " + r.version + (if (Soft.sys(r).isNotEmpty()) " (" + Soft.sys(r) + ")" else "") else g.x.head
                val e = Posts.send("post", "", "✓ $head: " + tr(n) + "\n\nCheck: $k\nSHA-256: ${g.sha}", vid = g.x.claim, channel = me.name)
                if (e == null) {
                    done = true
                    round++
                } else Store.say(e)
            }
        }
    }
}

// ---- Übersicht ----

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Over(d: Proj.D, a: Proj.At, mine: Boolean) {
    val p = pal
    val ctx = LocalContext.current
    if (d.top.r.changes.isNotEmpty() && !d.only) Soft1 {
        Hint(tr("Neu in") + " " + d.top.r.version, raw = true)
        Box(Modifier.padding(top = 4.dp).heightIn(max = 170.dp).verticalScroll(rememberScrollState())) { T(d.top.r.changes, 13.5f, 400, lh = 20f, raw = true) }
    }
    if (!d.only) Kv("Versionen", d.vers.size.toString())
    (d.l + d.srcs).firstOrNull { it.lic.isNotEmpty() }?.let { Kv("Lizenz", it.lic) }
    if (d.src.isNotEmpty()) {
        Row(Modifier.fillMaxWidth().padding(vertical = 9.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            T("Quelle laut Kanal", 14f, 400, p.mut)
            T(d.src.removePrefix("https://"), 14f, 500, p.ac, Modifier.weight(1f).tap { link(ctx, d.src) }, raw = true, lh = 19f)
        }
        Source(d.src, a.cid, mine)
    }
    if (!d.only && !d.best.x.fee && !d.best.r.gone) Command(d.best)
    val free = d.all.filter { !it.x.fee && it.x.sd.isNotEmpty() && it.x.size > 0 }
    val miss = free.filter { !it.x.here() }
    Kv("Dateien auf deinem Node", "${d.all.count { it.x.here() }} " + tr("von") + " ${d.all.size}")
    var sure by remember { mutableStateOf(false) }
    Poll(3_000, Pro.left > 0) {
        if (Pro.left > 0) {
            Pro.call()
            Lib.pull()
        }
    }
    if (miss.isNotEmpty() && Pro.left == 0) {
        val s = Fmt.size(miss.sumOf { it.x.size })
        Pill2(if (!sure) tr("Alle Versionen sichern") + " ($s)" else tr("Wirklich laden?") + " ${miss.size} " + tr(if (miss.size == 1) "Datei" else "Dateien") + ", $s", modifier = Modifier.padding(top = 10.dp)) {
            if (!sure) sure = true else work {
                sure = false
                try {
                    miss.forEach { Lib.know(it.x) }
                    Pro.call("keep", miss.joinToString("\n") { it.x.sd + "\t" + it.x.size + "\t" + it.x.head.replace(Regex("\\s+"), " ") })
                } catch (e: Failed) {
                    Store.say(e.message ?: "Fehler")
                }
            }
        }
    } else if (miss.isEmpty() && free.isNotEmpty()) Hint("✓ " + tr("Alle Versionen liegen auf deinem Node."), Modifier.padding(top = 8.dp), raw = true)
    Queue()
}

/** Stand der Warteschlange mit Knopf zum Anhalten */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Queue() {
    if (Pro.left > 0) FlowRow(Modifier.padding(top = 8.dp), verticalArrangement = Arrangement.Center) {
        Hint(tr(Pro.note.ifEmpty { "Lädt" }) + (if (Pro.current.isNotEmpty()) ": " + Pro.current else "") + " · " + tr("übrig") + ": ${Pro.left}", Modifier.padding(top = 8.dp), raw = true)
        Small("Anhalten") { work { Pro.call("cancel") } }
    }
    if (Pro.failed > 0) Hint("${Pro.failed} " + tr("Dateien waren nicht zu bekommen. Versuche es später noch einmal."), Modifier.padding(top = 4.dp), raw = true)
}

/** Gehört das GitHub-Projekt wirklich zu diesem Kanal? Der Entwickler nennt ihn dort in lbry-channel.txt. */
@Composable
private fun Source(src: String, cid: String, mine: Boolean) {
    val c = LocalContext.current
    val repo = Regex("^https://github\\.com/([\\w.-]+/[\\w.-]+)").find(src)?.groupValues?.get(1)?.removeSuffix(".git") ?: return
    val k = "srcok:$cid:" + repo.lowercase()
    var ok by remember(k) {
        mutableStateOf(Store.get(k).split("|").let { m -> if (m.size == 2 && System.currentTimeMillis() - (m[1].toLongOrNull() ?: 0) < (if (m[0] == "1") 7 else 1) * 86_400_000L) m[0] == "1" else null })
    }
    var msg by remember(k) { mutableStateOf("") }
    val ask = {
        msg = "frage GitHub …"
        work {
            msg = try {
                val j = Api.get("/api/release/source?repo=" + Api.enc(repo) + "&cid=$cid")
                if (j.optBoolean("ok")) {
                    ok = j.optBoolean("confirmed")
                    Store.put(k, (if (ok == true) "1" else "0") + "|" + System.currentTimeMillis())
                    ""
                } else j.optString("error").ifEmpty { "Fehler" }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                "nicht erreichbar"
            }
        }
    }
    when {
        msg.isNotEmpty() -> {
            Hint(msg)
            if (!msg.startsWith("frage")) Small("Nochmal versuchen") { ask() }
        }
        ok == null -> Small("Quelle prüfen") { ask() }
        ok == true -> T("✓ " + tr("Quelle bestätigt. Das GitHub-Projekt nennt diesen Kanal."), 13f, 600, pal.ac, lh = 19f, raw = true)
        else -> {
            Hint("Nicht bestätigt. Das GitHub-Projekt nennt diesen Kanal nicht. Er kann trotzdem echt sein, oder ein Spiegel.")
            if (mine) Fold("So bestätigst du dein Projekt") {
                Hint("Lege im Hauptordner des GitHub-Projekts die Datei lbry-channel.txt an, mit genau diesem Inhalt:")
                Mono(cid)
                Small("Kopieren") { copy(c, cid, "Kopiert") }
            }
            Small("Noch einmal prüfen") { ask() }
        }
    }
}

/** Fester Text zum Kopieren */
@Composable
fun Mono(s: String, modifier: Modifier = Modifier) = Box(modifier.padding(vertical = 6.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(pal.soft).padding(10.dp)) {
    SelectionContainer { BasicText(s, style = look(12f, 400, pal.fg, lh = 18f).copy(fontFamily = FontFamily.Monospace)) }
}

/** Eine Zeile zum Laden und Prüfen, für Server und Raspberry Pi */
@Composable
private fun Command(z: Soft.Z) {
    val c = LocalContext.current
    val x = z.x
    val win = z.r.os.equals("windows", true)
    val f = x.file.ifEmpty { x.name }.replace(Regex("[^A-Za-z0-9._-]+"), "_").trimStart('-', '.').ifEmpty { "datei" }.take(120)
    val u = Files.url(x)
    val h = z.r.sha
    val s = if (win) "curl.exe -fL -o '$f' '$u'" + (if (h.isEmpty()) "" else "; if ((Get-FileHash '$f').Hash -eq '$h') { 'OK' } else { 'FALSCH' }")
    else "curl -fL -o '$f' '$u'" + if (h.isEmpty()) "" else " && echo '$h  $f' | " + if (z.r.os.equals("macos", true)) "shasum -a 256 -c" else "sha256sum -c"
    Fold(tr("Per Befehl laden") + if (win) " (PowerShell)" else "") {
        Mono(s)
        Hint(tr("Geht auf jedem Gerät, das diesen Node unter der gezeigten Adresse erreicht.") + " " + tr(if (h.isEmpty()) "Dieser Eintrag nennt keine Prüfsumme." else "Die Prüfsumme wird gleich mitgeprüft."), raw = true)
        Small("Kopieren") { copy(c, s, "Kopiert") }
    }
}

// ---- README ----

@Composable
private fun Readme(d: Proj.D, mine: Boolean) {
    val c = LocalContext.current
    val z = d.rms.firstOrNull()
    var b by remember { mutableStateOf<List<Md.B>?>(null) }
    var bad by remember { mutableStateOf(false) }
    var n by remember { mutableIntStateOf(0) }
    if (mine) Btn(if (z != null) "README bearbeiten" else "README schreiben") {
        Proj.close()
        Dev.open("rm", d.top.r.project)
    }
    if (z == null) return Hint("Zu diesem Projekt gibt es noch keine README.")
    LaunchedEffect(z.x.sd, n) {
        bad = false
        try {
            val t = Soft.text(c, z.x)
            b = withContext(Dispatchers.Default) { Md.parse(t, d.src) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            bad = true
        }
    }
    if (bad) {
        Hint("Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal.")
        return Btn("Nochmal versuchen") { n++ }
    }
    val l = b ?: return Hint(tr("Lädt") + " …", raw = true)
    MdLong(l, d.src)
    Hint(tr("Stand") + " " + day(z.x.release), Modifier.padding(top = 14.dp), raw = true)
}

/** Lange Texte in Stücken, damit das Handy nicht stockt. Bilder aus dem Netz kommen erst auf Tipp. */
@Composable
fun MdLong(l: List<Md.B>, base: String = "") {
    var n by remember(l) { mutableIntStateOf(90) }
    l.take(n).forEach { MdBlock(it, .94f, base, ask = true) }
    if (l.size > n) Btn("Weiterlesen") { n += 120 }
}

// ---- Versionen ----

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Versions(d: Proj.D, a: Proj.At, mine: Boolean) {
    val p = pal
    var n by remember { mutableIntStateOf(12) }
    val held = remember { mutableStateMapOf<String, String>() }
    var asked by remember { mutableStateOf(false) }
    var open by remember { mutableStateOf("") }
    if (!asked) Small("Wie viele Nodes halten das?") {
        asked = true
        work {
            for (z in d.l.filter { it.r.version in d.vers.take(n) }) {
                held[z.x.sd] = "…"
                held[z.x.sd] = try {
                    Soft.held(z.x.sd).let { "$it " + tr(if (it == 1) "Node" else "Nodes") }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    "?"
                }
            }
        }
    } else Hint("Gezählt sind Nodes, die sich im LBRY-Netz melden. Server wie die von Odysee fehlen.", Modifier.padding(vertical = 6.dp))
    d.vers.take(n).forEach { v ->
        val f = d.l.filter { it.r.version == v }
        val dead = f.filter { it.r.gone }
        Row(Modifier.padding(top = 14.dp, bottom = 2.dp), verticalAlignment = Alignment.CenterVertically) {
            T(v, 15f, 600, raw = true)
            if (dead.isNotEmpty()) T(if (dead.size == f.size) "zurückgezogen" else "teilweise zurückgezogen", 13f, 600, BAD, Modifier.padding(start = 8.dp))
            else if (v == d.top.r.version) T("neueste", 13f, 500, p.ac, Modifier.padding(start = 8.dp))
            else if ('-' in v) T("Vorabversion", 13f, 400, p.mut, Modifier.padding(start = 8.dp))
        }
        dead.firstOrNull { it.r.reason.isNotEmpty() }?.let { Hint(it.r.reason, raw = true) }
        f.forEach { z -> VerRow(z, listOf(Fmt.size(z.x.size), if (z.x.release > 0) day(z.x.release) else "", held[z.x.sd].orEmpty()).filter { it.isNotEmpty() }.joinToString(" · "), if (z.r.gone) "zurückgezogen" else if (z.x.here()) "auf deinem Node" else if (z === d.fit) "passt zu deinem Gerät" else "", z.r.gone) { FileSheet.open(z.x) } }
        if (mine) {
            val all = dead.size == f.size
            Small(if (all) "Wieder freigeben" else "Version zurückziehen") { open = if (open == v) "" else v }
            if (open == v) key(v, all) { Withdraw(remember { Pull(f.filter { it.r.gone == all }, !all, v) }) { open = ""; Soft.forget(a.cid) } }
        }
    }
    if (d.vers.size > n) Btn(tr("Alle zeigen") + " (${d.vers.size})") { n = d.vers.size }
}

@Composable
fun VerRow(z: Soft.Z, sub: String, flag: String, bad: Boolean = false, title: String = "", on: (() -> Unit)?) {
    val p = pal
    Line()
    Row(Modifier.fillMaxWidth().let { if (on != null) it.tap(on) else it }.heightIn(min = 46.dp).padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            T(title.ifEmpty { Soft.sys(z.r).ifEmpty { z.x.file.ifEmpty { z.x.name } } }, 14.5f, 500, raw = true, lh = 19f)
            if (sub.isNotEmpty()) T(sub, 12.5f, 400, p.mut, Modifier.padding(top = 2.dp), raw = true)
        }
        if (flag.isNotEmpty()) T(flag, 12f, 600, if (bad) BAD else p.ac, Modifier.padding(start = 10.dp))
    }
}

/** Eine eigene Version zurückziehen oder wieder freigeben: ändert die Beschreibung ihrer Einträge, die Dateien bleiben im Netz. */
class Pull(private val f: List<Soft.Z>, val on: Boolean, val v: String) {
    private class Q(val z: Soft.Z, val c: Own.C, val d: String, val fee: Long)

    var why by mutableStateOf("")
        private set
    var pw by mutableStateOf("")
    var msg by mutableStateOf("")
        private set
    var ready by mutableStateOf(false)
        private set
    var busy by mutableStateOf(false)
        private set
    private var q: MutableList<Q> = ArrayList()

    fun type(s: String) {
        why = s.take(200)
        ready = false
        q.clear()
    }

    /** Beschreibung mit oder ohne die Markierung. Passt sie nicht in 1500 Zeichen, werden die Neuerungen gekürzt. */
    private fun mark(desc: String, r0: Rel): String? {
        var r = (Rel.parse(desc) ?: r0.copy(text = desc.trim(), auto = false)).copy(status = if (on) "withdrawn" else "", reason = if (on) why.trim() else "")
        var t = r.build()
        val over = t.length - 1500
        if (over > 0) {
            if (r.changes.length < over + 3) return null
            r = r.copy(changes = r.changes.dropLast(over + 3).trim() + " …")
            t = r.build()
        }
        return t.takeIf { it.length <= 1500 }
    }

    private fun body(x: Q) = JSONObject().put("txid", x.c.txid).put("vout", x.c.vout).put("title", x.c.title).put("description", x.d).put("tags", x.c.tags)
    private suspend fun post(u: String, o: JSONObject): JSONObject {
        val j = ask("/api/update/$u", o)
        if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
        return j
    }

    fun go(done: () -> Unit) {
        if (busy) return
        if (on && why.isBlank()) {
            msg = "Nenne bitte einen Grund, damit andere wissen, was los ist."
            return
        }
        if (ready && pw.isEmpty()) {
            msg = "Bitte das Wallet-Passwort eingeben"
            return
        }
        busy = true
        work {
            var n = 0
            var sending = false
            try {
                if (!ready) {
                    msg = "prüfe …"
                    val own = Own.all(true).associateBy { it.claim }
                    val l = ArrayList<Q>()
                    for (z in f) {
                        val c = own[z.x.claim] ?: throw Failed("Ein Eintrag gehört nicht zu dieser Wallet oder ist noch unbestätigt")
                        val d = mark(c.desc, z.r) ?: throw Failed("Die Beschreibung ist zu lang für den Hinweis. Kürze sie zuerst unter „Meine Inhalte“.")
                        l.add(Q(z, c, d, post("preview", body(Q(z, c, d, 0))).optLong("fee")))
                    }
                    q = l
                    msg = "${l.size} " + tr(if (l.size == 1) "Eintrag" else "Einträge") + " · " + tr("Gebühr") + " ≈ " + num(l.sumOf { it.fee } / 1e8, 4) + " LBC. " + tr("Der Einsatz bleibt unverändert.")
                    ready = true
                    return@work
                }
                val p = pw
                pw = ""
                val all = q.size
                while (q.isNotEmpty()) {
                    val x = q[0]
                    msg = tr("sende …") + " ${n + 1} / $all"
                    val fee = if (n > 0) post("preview", body(x)).optLong("fee") else x.fee
                    sending = true
                    post("send", body(x).put("pw", p).put("expect_fee", fee))
                    sending = false
                    Rel.parse(x.d)?.let { x.z.r = it }
                    n++
                    q.removeAt(0)
                }
                Own.touched()
                Store.say(if (on) "Zurückgezogen. Sichtbar für alle nach der Bestätigung, etwa 5 Minuten." else "Freigegeben. Sichtbar für alle nach der Bestätigung, etwa 5 Minuten.")
                done()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Failed) {
                msg = tr(e.message ?: "Fehler") + if (n > 0) " " + tr("Schon geändert") + ": $n. " + tr("Warte ein paar Minuten und tippe dann noch einmal.") else ""
            } catch (e: Exception) {
                msg = if (sending) LOST else "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }
}

@Composable
private fun Withdraw(x: Pull, done: () -> Unit) = Soft1 {
    T(tr(if (x.on) "Version zurückziehen" else "Wieder freigeben") + ": " + x.v, 14.5f, 600, raw = true)
    Hint(
        if (x.on) "Wer die Projektseite öffnet oder diese Version in der Bibliothek hat, sieht dann eine Warnung. Sie wird nicht mehr als neueste angeboten. Die Dateien selbst bleiben im Netz."
        else "Die Warnung verschwindet wieder.", Modifier.padding(top = 4.dp),
    )
    if (x.on) Lab("Grund (öffentlich)") { Field(x.why, "z. B. Sicherheitslücke, bitte 1.4.1 nehmen", Modifier.fillMaxWidth()) { x.type(it) } }
    if (x.ready) Lab("Wallet-Passwort") { PwField(x.pw, { x.pw = it }, "Wallet-Passwort", Modifier.fillMaxWidth()) { x.go(done) } }
    Btn(if (!x.ready) "Kosten prüfen" else if (x.on) "Jetzt zurückziehen" else "Jetzt freigeben", c = pal.fg, live = !x.busy) { x.go(done) }
    if (x.msg.isNotEmpty()) Hint(x.msg)
}

/** Beschriftung über einem Feld */
@Composable
fun Lab(s: String, content: @Composable () -> Unit) = Column(Modifier.padding(top = 12.dp)) {
    T(s, 13.5f, 400, modifier = Modifier.padding(bottom = 5.dp), lh = 19f)
    content()
}

// ---- Quellcode ----

/** Ein Git-Repo ansehen. q: „sd=…“ (veröffentlicht) oder „file=…“ (liegt hier). */
class Repo(private val q: String, val base: String) {
    class E(val name: String, val dir: Boolean, val link: Boolean)
    class C(j: JSONObject) {
        val id: String = j.optString("id")
        val subject: String = j.optString("subject")
        val author: String = j.optString("author")
        val time: Long = j.optLong("time")
        val line: String get() = author + " · " + day(time) + " · " + id.take(8)
    }

    var info by mutableStateOf<JSONObject?>(null)
        private set
    var msg by mutableStateOf("")
        private set
    var ref by mutableStateOf("")
        private set
    var refs by mutableStateOf<List<Pair<String, String>>>(emptyList())
        private set
    var path by mutableStateOf("")
        private set

    /** tree, file oder log */
    var view by mutableStateOf("")
        private set
    var commit by mutableStateOf<C?>(null)
        private set
    var entries by mutableStateOf<List<E>>(emptyList())
        private set
    var log by mutableStateOf<List<C>>(emptyList())
        private set
    var more by mutableStateOf(false)
        private set
    var size by mutableStateOf(0L)
        private set

    /** Inhalt einer Datei, null: kein Text */
    var text by mutableStateOf<String?>(null)
        private set
    var readme by mutableStateOf<List<Md.B>>(emptyList())
        private set
    var clone by mutableStateOf("")
    private var job: Job? = null

    fun name(r: String) = r.removePrefix("refs/heads/").removePrefix("refs/tags/")
    private suspend fun ask(w: String, x: String = ""): JSONObject {
        val j = Api.get("/api/git/$w?$q$x", 120_000)
        if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
        return j
    }

    private fun at(p: String = path) = "&ref=" + Api.enc(ref) + "&path=" + Api.enc(p)

    suspend fun open(): JSONObject {
        info?.let { return it }
        msg = tr("Repo wird geöffnet") + " …"
        try {
            while (true) {
                val i = ask("info")
                if (!i.optBoolean("building")) {
                    val main = i.optString("main")
                    val l = i.optJSONArray("refs")?.let { a -> (0 until a.length()).map { a.optString(it) } }.orEmpty()
                    refs = l.filter { it.startsWith("refs/heads/") }.sortedByDescending { it == main }.map { it to name(it) } + l.filter { it.startsWith("refs/tags/") }.map { it to tr("Marke") + " " + name(it) }
                    ref = main
                    msg = ""
                    info = i
                    tree()
                    return i
                }
                msg = tr("Der Node liest den Verlauf ein") + " … " + if (i.optLong("total") > 0) "${100 * i.optLong("done") / i.optLong("total")} %" else ""
                delay(700)
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = if (e is Failed) e.message!! else "nicht erreichbar"
            throw e
        }
    }

    private fun run(f: suspend () -> Unit) {
        job?.cancel()
        msg = tr("Lädt") + " …"
        job = Store.scope.launch {
            try {
                f()
                msg = ""
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = if (e is Failed) e.message!! else "nicht erreichbar"
            }
        }
    }

    fun pick(r: String, n: String = "") {
        if (refs.none { it.first == r }) refs = refs + (r to n)
        ref = r
        path = ""
        tree()
    }

    fun go(p: String, dir: Boolean = true) {
        path = p
        if (dir) tree() else file()
    }

    fun tree() {
        view = "tree"
        entries = emptyList()
        readme = emptyList()
        commit = null
        run {
            val j = ask("tree", at())
            commit = C(j.sub("commit"))
            entries = j.list("entries").map { E(it.optString("name"), it.optBoolean("dir"), it.optBoolean("link")) }
            msg = ""
            val rd = entries.firstOrNull { path.isEmpty() && !it.dir && Regex("(?i)^readme(\\.md|\\.markdown)?$").matches(it.name) } ?: return@run
            val b = ask("blob", at(rd.name))
            if (!b.isNull("text")) readme = withContext(Dispatchers.Default) { Md.parse(b.optString("text"), base) }
        }
    }

    private fun file() {
        view = "file"
        text = null
        readme = emptyList()
        run {
            val j = ask("blob", at())
            size = j.optLong("size")
            text = if (j.isNull("text")) null else j.optString("text")
            if (text != null && Regex("(?i)\\.(md|markdown)$").containsMatchIn(path)) readme = withContext(Dispatchers.Default) { Md.parse(text!!, base) }
        }
    }

    fun history(next: Boolean = false) {
        view = "log"
        if (!next) log = emptyList()
        run {
            val j = ask("log", "&ref=" + Api.enc(ref) + "&skip=${log.size}")
            log = log + j.list("items").map { C(it) }
            more = j.optBoolean("more")
        }
    }

    /** Diese Datei nach „Downloads“ */
    fun save(c: Context) = work {
        val n = path.substringAfterLast('/')
        withContext(Dispatchers.IO) {
            val h = URL(Api.BASE + "/api/git/raw?$q" + at()).openConnection() as HttpURLConnection
            try {
                FileSheet.put(c, n, h.inputStream)
            } finally {
                h.disconnect()
            }
        }
        Store.say(tr("Gespeichert in „Downloads“:") + " $n")
    }
}

private val FOLDER = listOf("M3 6h6l2 2.5h10V19H3z")
private val PAPER = listOf("M6 3h8l4 4v14H6zM14 3v4h4")

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun RepoView(g: Repo) {
    val p = pal
    val c = LocalContext.current
    if (g.info == null) return Hint(g.msg, Modifier.padding(top = 8.dp))
    if (g.clone.isNotEmpty()) {
        val s = "git clone " + Api.BASE + g.clone
        Mono(s)
        Small("Kopieren") { copy(c, s, "Kopiert") }
    }
    Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Select(g.refs, g.ref, Modifier.weight(1f), raw = true) { g.pick(it) }
        Btn("Verlauf", c = if (g.view == "log") p.ac else null) { g.history() }
    }
    if (g.view != "log" && g.path.isNotEmpty()) FlowRow(Modifier.padding(top = 6.dp)) {
        val a = g.path.split('/')
        T("Hauptordner", 14f, 400, p.ac, Modifier.tap { g.go("") }.padding(2.dp, 6.dp))
        a.forEachIndexed { i, s ->
            T(" / ", 14f, 400, p.mut, Modifier.padding(vertical = 6.dp), raw = true)
            T(s, 14f, 400, if (i == a.size - 1) p.fg else p.ac, (if (i == a.size - 1) Modifier else Modifier.tap { g.go(a.take(i + 1).joinToString("/")) }).padding(2.dp, 6.dp), raw = true)
        }
    }
    if (g.msg.isNotEmpty()) Hint(g.msg, Modifier.padding(top = 8.dp))
    when (g.view) {
        "tree" -> {
            g.commit?.let { Hint(it.subject + " · " + it.line, Modifier.padding(top = 6.dp, bottom = 8.dp), raw = true) }
            if (g.commit != null && g.entries.isEmpty()) Hint("Dieser Ordner ist leer.")
            g.entries.forEach { e ->
                Line()
                Row(Modifier.fillMaxWidth().tap { g.go((if (g.path.isEmpty()) "" else g.path + "/") + e.name, e.dir) }.padding(2.dp, 11.dp), verticalAlignment = Alignment.CenterVertically) {
                    Ic(if (e.dir) FOLDER else PAPER, 18.dp, if (e.dir) p.ac else p.mut)
                    T(e.name + if (e.link) " ↗" else "", 14f, 400, modifier = Modifier.weight(1f).padding(start = 10.dp), raw = true, lh = 18f)
                }
            }
            if (g.readme.isNotEmpty()) {
                Line(16.dp)
                MdLong(g.readme, g.base)
            }
        }
        "file" -> if (g.msg.isEmpty()) {
            var raw by remember(g.path) { mutableStateOf(false) }
            FlowRow(verticalArrangement = Arrangement.Center) {
                Hint(sz(g.size), Modifier.padding(top = 11.dp, end = 8.dp), raw = true)
                Btn("Herunterladen") { g.save(c) }
                if (g.readme.isNotEmpty()) Btn(if (raw) "Ansicht" else "Quelltext") { raw = !raw }
            }
            val t = g.text
            if (t == null) Hint("Diese Datei lässt sich hier nicht als Text zeigen.") else if (g.readme.isNotEmpty() && !raw) MdLong(g.readme, g.base) else CodeText(t)
        }
        "log" -> {
            g.log.forEach { x -> Entry2(x.subject.ifEmpty { tr("(ohne Text)") }, x.line, on = { g.pick(x.id, tr("Stand") + " " + x.id.take(8)) }) }
            if (g.more && g.msg.isEmpty()) Btn("Mehr laden") { g.history(true) }
        }
    }
}

/** Quelltext in Blöcken, damit auch lange Dateien flüssig bleiben */
@Composable
private fun CodeText(t: String) {
    var n by remember(t) { mutableIntStateOf(4) }
    val l = remember(t) { t.replace("\t", "    ").split('\n').chunked(120).map { it.joinToString("\n") } }
    val s = rememberScrollState()
    Column(Modifier.padding(top = 4.dp).fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(Color(0xff07131b)).horizontalScroll(s).padding(12.dp)) {
        l.take(n).forEach { x -> SelectionContainer { BasicText(x, style = look(12.5f, 400, Color(0xffdfe9f0), lh = 19f).copy(fontFamily = FontFamily.Monospace), softWrap = false) } }
    }
    if (l.size > n) Btn("Mehr zeigen") { n += 8 }
}

/** Reiter „Code“ der Projektseite: zuerst laden, dann zeigen */
@Composable
private fun CodeTab(z: Soft.Z, a: Proj.At) {
    val x = z.x
    if (x.release > 0) Hint(tr("Stand") + " " + day(x.release) + if (x.size > 0) " · " + Fmt.size(x.size) else "", raw = true)
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    if (!x.here()) {
        Btn(tr("Quellcode laden") + if (x.size > 0) " (" + Fmt.size(x.size) + ")" else "", c = pal.fg, live = !busy) {
            busy = true
            work {
                try {
                    FileSheet.full(x) { msg = it }
                    msg = ""
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    msg = if (e.message == "timeout") "Das dauert zu lange. Es fehlen wohl Peers. Versuche es später noch einmal." else "Laden fehlgeschlagen."
                } finally {
                    busy = false
                }
            }
        }
        if (msg.isNotEmpty()) Hint(msg)
        return
    }
    val g = remember(x.sd) { Proj.code ?: Repo("sd=" + x.sd, z.r.source).also { Proj.code = it } }
    LaunchedEffect(g) {
        try {
            val j = Api.post("/api/git/name?channel=" + Api.enc(a.name.ifEmpty { a.cid.take(8) }) + "&cid=${a.cid}&project=" + Api.enc(z.r.project) + "&sd=" + x.sd)
            if (j.optBoolean("ok")) g.clone = j.optString("path")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        try {
            g.open()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    RepoView(g)
}

// ---- Diskussion ----

/**
 * Fehler, Ideen und Fragen zu einem Projekt: unterschriebene Feed-Beiträge zu einem festen Eintrag.
 * Letzte Zeilen eines Beitrags: „Topic: bug|idea|question“ neues Thema, „Re: Kennung“ Antwort, „Topic: closed|open“ ändert den Stand.
 */
class Disc(private val vid: String, val owner: String, private val version: String) {
    class M(val id: String, val ch: String, val name: String, val ts: Long, val topic: String, val re: String, val version: String, val text: String)
    class Th(val m: M) {
        val title = m.text.substringBefore('\n').trim()
        val body = if ('\n' in m.text) m.text.substringAfter('\n').trim() else ""
        val replies = ArrayList<M>()
        var closed = false
        val last: Long get() = maxOf(m.ts, replies.maxOfOrNull { it.ts } ?: 0)
    }

    var list by mutableStateOf<List<Th>?>(null)
        private set
    var msg by mutableStateOf("")
    var show by mutableStateOf(false)
    var cur by mutableStateOf("")
    var write by mutableStateOf(false)
    var busy by mutableStateOf(false)
        private set

    private fun parse(v: JSONObject): M? {
        val p = v.optJSONObject("post") ?: v
        val l = p.optString("t").ifEmpty { p.optString("text") }.split('\n').toMutableList()
        val m = HashMap<String, String>()
        while (l.isNotEmpty()) {
            val x = Regex("^(Topic|Re|Version): (.{1,80})$").find(l.last()) ?: break
            m[x.groupValues[1]] = x.groupValues[2].trim()
            l.removeAt(l.size - 1)
        }
        val topic = m["Topic"].orEmpty().takeIf { it in setOf("bug", "idea", "question", "closed", "open") }.orEmpty()
        val re = m["Re"].orEmpty().takeIf { Regex("[0-9a-f]{64}").matches(it) }.orEmpty()
        if (topic.isEmpty() && re.isEmpty()) return null
        return M(p.optString("id"), p.optString("ch"), p.optString("name"), p.optLong("ts"), topic, re, m["Version"].orEmpty(), l.joinToString("\n").trim())
    }

    suspend fun pull() {
        try {
            val out = LinkedHashMap<String, M>()
            var before = 0L
            for (i in 0 until 6) {
                val j = Api.get("/api/feed?all=1&vid=$vid&limit=100" + if (before > 0) "&before=$before" else "")
                if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
                val l = j.list("posts")
                l.mapNotNull { parse(it) }.forEach { out.putIfAbsent(it.id, it) }
                if (l.size < 100) break
                before = l.minOf { (it.optJSONObject("post") ?: it).optLong("ts") }
            }
            val m = out.values.filter { it.topic in KIND && it.re.isEmpty() }.associate { it.id to Th(it) }
            // Schließen dürfen nur der Verfasser und der Kanal des Projekts
            out.values.filter { it.re in m }.sortedBy { it.ts }.forEach { r ->
                val t = m[r.re]!!
                if (r.topic.isNotEmpty() && (r.ch == t.m.ch || r.ch == owner)) t.closed = r.topic == "closed"
                t.replies.add(r)
            }
            list = m.values.sortedByDescending { it.last }
            msg = ""
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            if (list == null) msg = if (e is Failed) e.message!! else "nicht erreichbar"
        }
    }

    fun send(text: String, done: () -> Unit) {
        if (busy) return
        if (!Posts.may()) return
        if (text.codePointCount(0, text.length) > 1000 || text.toByteArray().size > 3000) {
            msg = "Der Text ist zu lang (höchstens 1000 Zeichen)"
            return
        }
        busy = true
        msg = ""
        work {
            try {
                val e = Posts.send("post", "", text, vid = vid)
                if (e == null) {
                    done()
                    pull()
                } else msg = e
            } finally {
                busy = false
            }
        }
    }

    fun start(kind: String, title: String, body: String) {
        val t = title.replace(Regex("\\s+"), " ").trim()
        if (t.isEmpty()) {
            msg = "Gib einen Titel ein"
            return
        }
        send(t + "\n" + (if (body.isBlank()) "" else "\n" + body.trim() + "\n") + (if (kind == "bug" && version.isNotEmpty()) "\nVersion: $version" else "") + "\nTopic: $kind") { write = false }
    }

    companion object {
        val KIND = mapOf("bug" to "Fehlerbericht", "idea" to "Idee", "question" to "Frage")
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DiscView(d: Disc) {
    val p = pal
    Poll(15_000, d) { d.pull() }
    val l = d.list ?: return Hint(d.msg.ifEmpty { tr("Lädt") + " …" })
    if (d.write) {
        var kind by remember { mutableStateOf("bug") }
        var title by remember { mutableStateOf("") }
        var text by remember { mutableStateOf("") }
        T("Neues Thema", 15f, 600, modifier = Modifier.padding(top = 8.dp))
        Lab("Art") { Select(Disc.KIND.toList(), kind) { kind = it } }
        Lab("Titel") { Field(title, "", Modifier.fillMaxWidth()) { title = it.take(120) } }
        Lab("Beschreibung") { Field(text, "", Modifier.fillMaxWidth().heightIn(min = 130.dp), single = false) { text = it } }
        Hint("Dein Kanal unterschreibt den Beitrag öffentlich. Schreibe keine Zugangsdaten hinein. Eine Sicherheitslücke meldest du besser zuerst direkt beim Entwickler.", Modifier.padding(top = 8.dp))
        Row {
            Btn("Senden", c = p.fg, live = !d.busy) { d.start(kind, title, text) }
            Btn("Abbrechen") { d.write = false; d.msg = "" }
        }
        if (d.msg.isNotEmpty()) Hint(d.msg, c = BAD)
        return
    }
    val t = l.firstOrNull { it.m.id == d.cur }
    if (t != null) return Thread1(d, t)
    val n = l.count { !it.closed }
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f)) { Tabs(listOf("0" to tr("Offen") + " $n", "1" to tr("Erledigt") + " ${l.size - n}"), if (d.show) "1" else "0") { d.show = it == "1" } }
        Btn("Neues Thema", c = p.fg) { d.msg = ""; if (Posts.may()) d.write = true }
    }
    val s = l.filter { it.closed == d.show }
    s.take(200).forEach { x ->
        val a = x.replies.count { it.text.isNotEmpty() }
        Entry2(x.title.ifEmpty { tr("(ohne Text)") }, tr(Disc.KIND[x.m.topic].orEmpty()) + " · " + x.m.name + " · " + stamp(x.m.ts) + if (a > 0) " · " + tr("Bisherige Antworten") + ": $a" else "", on = { d.cur = x.m.id; d.msg = "" })
    }
    if (s.isEmpty()) Hint(if (d.show) "Noch nichts erledigt." else "Noch keine offenen Themen.", Modifier.padding(top = 8.dp))
    Hint("Läuft über den Feed und kostet nichts. Beiträge sehen nur Nodes wie dieser, andere LBRY-Apps zeigen sie nicht.", Modifier.padding(top = 12.dp))
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Thread1(d: Disc, t: Disc.Th) {
    val p = pal
    var text by remember(t.m.id) { mutableStateOf("") }
    BackHandler { d.cur = "" }
    Btn("‹ " + tr("Alle Themen")) { d.cur = "" }
    T(t.title, 17f, 600, modifier = Modifier.padding(top = 4.dp), lh = 22f, raw = true)
    T((if (t.closed) "✓ " + tr("Erledigt") + " · " else "") + tr(Disc.KIND[t.m.topic].orEmpty()) + if (t.m.version.isNotEmpty()) " · " + tr("Version") + " " + t.m.version else "", 13f, if (t.closed) 600 else 400, if (t.closed) p.ac else p.mut, Modifier.padding(top = 3.dp), raw = true)
    (listOf(t.m to t.body) + t.replies.map { it to it.text }).forEach { (m, s) ->
        Line(12.dp)
        Hint(m.name + (if (m.ch == d.owner) " · " + tr("Projekt") else "") + " · " + stamp(m.ts), Modifier.padding(top = 10.dp), raw = true)
        if (s.isNotEmpty()) T(s, 14.5f, 400, modifier = Modifier.padding(top = 4.dp), lh = 21f, raw = true)
        if (m.re.isNotEmpty() && m.topic.isNotEmpty() && (m.ch == t.m.ch || m.ch == d.owner)) Hint(if (m.topic == "closed") "hat das Thema erledigt" else "hat das Thema wieder geöffnet", Modifier.padding(top = 4.dp))
    }
    Field(text, "Antworten …", Modifier.padding(top = 14.dp).fillMaxWidth().heightIn(min = 76.dp), single = false) { text = it }
    val send = { extra: String -> d.send((if (text.isBlank()) "" else text.trim() + "\n\n") + "Re: " + t.m.id + extra) { text = "" } }
    FlowRow {
        Btn("Antworten", c = p.fg, live = !d.busy) { if (text.isNotBlank()) send("") }
        val me = Acc.channel?.id
        if (me != null && (me == d.owner || me == t.m.ch)) Btn(if (t.closed) "Wieder öffnen" else "Als erledigt markieren", live = !d.busy) { send("\nTopic: " + if (t.closed) "open" else "closed") }
    }
    if (d.msg.isNotEmpty()) Hint(d.msg, c = BAD)
}
