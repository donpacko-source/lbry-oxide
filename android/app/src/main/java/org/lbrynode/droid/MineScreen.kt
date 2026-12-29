package org.lbrynode.droid

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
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
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File

/** Mein Kanal: Ansicht wie für Besucher und Bearbeiten, je Kanal */
object Mine {
    var sel by mutableStateOf(Store.get("mych"))
        private set
    var edit by mutableStateOf(false)

    /** Geöffneter Teil beim Bearbeiten: post, prof, man, talk, rep, fan */
    var part by mutableStateOf("")
    var tab by mutableStateOf(Store.get("mtab").ifEmpty { "v" })
        private set
    val chan: Acc.Ch? get() = if (!Acc.on) null else Acc.chans.firstOrNull { it.id == sel } ?: Acc.channel

    /** Kanaleintrag mit Bild, Banner und Beschreibung */
    var info by mutableStateOf<JSONObject?>(null)
        private set
    var size by mutableStateOf<JSONObject?>(null)
        private set
    var types by mutableStateOf<JSONObject?>(null)
        private set
    var items by mutableStateOf<List<Item>?>(null)
        private set
    var total by mutableStateOf(0)
        private set
    var msg by mutableStateOf("")
        private set
    var list by mutableStateOf<List<JSONObject>>(emptyList())
        private set
    private var of = ""

    fun pick(c: Acc.Ch) {
        sel = c.id
        Store.put("mych", c.id)
    }

    fun tab(t: String) {
        tab = t
        Store.put("mtab", t)
    }

    private suspend fun get(u: String): JSONObject? = try {
        Api.get(u).takeIf { it.optBoolean("ok") }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        null
    }

    suspend fun load(c: Acc.Ch) {
        if (of != c.id) {
            of = c.id
            info = null
            size = null
            types = null
            items = null
            total = 0
        }
        msg = ""
        val n = Item.clean(c.name)
        get("/api/resolve?u=" + Api.enc("lbry://@$n#${c.id}"))?.list("items")?.firstOrNull { it.optString("kind") == "channel" && it.optString("claim_id") == c.id }?.let { info = it }
        val j = get("/api/channel?id=${c.id}&offset=0&order=release_time")
        if (j == null) msg = "Videos gerade nicht abrufbar." else {
            items = Item.list(j.optJSONArray("items"), n, c.id)
            total = j.optInt("total")
        }
        types = get("/api/chantypes?id=${c.id}")
        list = get("/api/channel/list")?.list("channels").orEmpty()
        // Der Node zählt die Größe im Hintergrund und merkt sich den Stand
        repeat(30) { k ->
            val s = get("/api/chansize?ids=${c.id}&want=1")?.sub("sizes")?.optJSONObject(c.id)
            if (s != null) size = s
            if (s != null && s.optLong("upd") > 0 && !s.optBoolean("counting")) return
            delay(if (k < 3) 2_500 else 6_000)
        }
    }
}

private fun big(b: Long) = Fmt.size(b)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MineScreen() {
    val p = pal
    val c = Mine.chan
    LaunchedEffect(Unit) { Acc.pull() }
    LaunchedEffect(c?.id) { if (c != null) Mine.load(c) }
    Page {
        if (c == null) {
            if (Acc.exists == null) return@Page Hint("lade …")
            Sec("Kanal verwalten", 4.dp)
            Manage()
            return@Page
        }
        val i = Mine.info
        LaunchedEffect(c.id) { Chans.want(c.id, c.name) }
        Box(Modifier.fillMaxWidth().height(148.dp)) {
            Box(Modifier.fillMaxWidth().height(104.dp).background(Brush.linearGradient(listOf(Color(0xff0f5f4c), Color(0xff1d3a6e))))) {
                thumbUrl(i?.optString("cover").orEmpty())?.let { AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
            }
            Box(Modifier.padding(start = 14.dp, top = 76.dp).size(60.dp).background(p.bg, CircleShape), Alignment.Center) { Avatar(c.name, 54.dp, Chans.img[c.id] ?: thumbUrl(i?.optString("thumbnail").orEmpty())) }
            T(if (Mine.edit) "← Zur Ansicht" else "✎ Bearbeiten", 14.5f, 400, p.mut, Modifier.align(Alignment.TopEnd).padding(top = 104.dp).tap { Mine.edit = !Mine.edit; Mine.part = "" }.padding(14.dp, 12.dp))
        }
        Column(Modifier.padding(horizontal = 14.dp)) {
            T(Item.clean(c.name), 19f, 600, raw = true)
            T("lbry://" + c.name, 15.5f, 400, modifier = Modifier.padding(top = 4.dp), raw = true)
            if (Acc.chans.size > 1) Chips(Acc.chans.map { Triple(it.id, it.name, -1) }, c.id, raw = true) { k -> Acc.chans.firstOrNull { it.id == k }?.let { Mine.pick(it) } }
        }
        if (Mine.edit) Menu(c) else View(c)
    }
}

// ---- Ansicht ----

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.View(c: Acc.Ch) {
    val p = pal
    val all = Mine.items
    val vids = all?.filter { !it.isText }
    val posts = all?.filter { it.isText }
    LaunchedEffect(Unit) { Lists.load() }
    val reps = Lists.reposts
    val tabs = listOf(
        Triple("v", "Videos", Mine.types?.optInt("video") ?: 0), Triple("p", "Beiträge", Mine.types?.optInt("doc") ?: 0), Triple("r", "Reposts", reps.size), Triple("f", "Feed", 0), Triple("i", "Info", 0),
    ).filter { (k, _, _) -> !(k == "p" && posts != null && posts.isEmpty()) && !(k == "r" && reps.isEmpty()) }
    val at = if (tabs.any { it.first == Mine.tab }) Mine.tab else "v"
    Column(Modifier.padding(horizontal = 14.dp)) {
        Tabs(tabs.map { (k, n, x) -> k to tr(n).replaceFirstChar { it.uppercase() } + if (x > 0) " " + nf(x) else "" }, at, Modifier.padding(top = 4.dp)) { Mine.tab(it) }
        when (at) {
            "v" -> {
                Row(Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 8.dp), Arrangement.SpaceBetween) {
                    T(tr("Videos").caps(), 12f, 600, p.mut, ls = .08f, raw = true)
                    T("Alle ansehen", 13f, 400, p.ac, Modifier.tap { Store.channel(c.id, c.name) })
                }
                if (vids == null) Hint(Mine.msg.ifEmpty { "lade …" }) else if (vids.isEmpty()) Hint("Noch keine Videos auf diesem Kanal.")
                else Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(12.dp)) { vids.take(4).forEach { Box(Modifier.width(230.dp)) { VideoCard(it, true) } } }
            }
            "p" -> posts?.take(3)?.forEach { Post(it, c) }
            "r" -> Recs()
            "f" -> ChanFeed(c.id)
            else -> {
                val s = Mine.size
                val part = s?.optJSONObject("part")
                val done = (s?.optLong("upd") ?: 0) > 0
                val by = if (done) s!!.optLong("bytes") else part?.optLong("bytes") ?: 0
                val pre = if (done) (if (s!!.optInt("approx") == 1) "≈ " else "") else "≥ "
                if (by > 0) Hint(
                    pre + big(by) + " " + tr("aller Inhalte") + (s!!.optInt("cnt").let { if (it > 0) " · " + nf(it) + " " + tr(kindOf(Mine.types)) else "" }) + (s.optLong("local").let { if (it > 0) " · " + big(it) + " " + tr("auf deinem Node") else "" }) +
                        if (s.optBoolean("counting")) " · " + tr("aktualisiere …") else "",
                    Modifier.padding(top = 10.dp), raw = true,
                )
                val bid = Mine.list.firstOrNull { it.optString("claim_id") == c.id }?.optLong("bid") ?: 0
                val sup = Mine.info?.let { maxOf(it.optLong("effective_amount"), it.optLong("amount")) } ?: 0
                FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    if (bid > 0) Hint(tr("Einsatz") + " " + Fmt.lbc(bid), raw = true)
                    if (Mine.total > 0) Hint(many(Mine.types, maxOf(Mine.total, Mine.types?.optInt("total") ?: 0)) + " " + tr("Einträge"), raw = true)
                    if (sup > 0) Hint(tr("Unterstützt mit") + " " + Fmt.lbc(sup), raw = true)
                }
                Mine.info?.let { i ->
                    val ctx = LocalContext.current
                    if (i.optString("description").isNotBlank()) T(i.optString("description"), 14f, 400, modifier = Modifier.padding(top = 10.dp), lh = 20f, raw = true)
                    val w = i.optString("website")
                    if (w.startsWith("http")) T(w.substringAfter("://").trimEnd('/'), 14f, 400, p.ac, Modifier.tap { link(ctx, w) }.padding(vertical = 8.dp), raw = true)
                }
            }
        }
    }
}

/** Beitrag des Kanals mit Auszug */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Post(x: Item, c: Acc.Ch) {
    val p = pal
    var full by remember(x.claim) { mutableStateOf(false) }
    var talk by remember(x.claim) { mutableStateOf(false) }
    Column(Modifier.padding(top = 14.dp)) {
        T(x.head, 15.5f, 600, lh = 21f, raw = true)
        val long = x.desc.length > 280
        T(if (long && !full) x.desc.take(280) + " …" else x.desc, 14f, 400, modifier = Modifier.padding(top = 5.dp), lh = 20f, raw = true)
        T(listOf(Fmt.ago(x.release), if (x.amount > 0) Fmt.lbc(x.amount) else "").filter { it.isNotEmpty() }.joinToString(" · "), 13.5f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
        FlowRow {
            if (x.sd.isNotEmpty()) Btn("Lesen") { Play.open(x) }
            if (long) Btn(if (full) "Weniger zeigen" else "Mehr") { full = !full }
            Btn("Tip") { Tip.open(x.name, x.claim, x.head) }
            Btn(if (x.claim in Lists.picks) "Empfohlen ✓" else "Repost") { Lists.pick(x) }
            Btn("Kommentare") { talk = !talk }
        }
        if (talk) Remarks(x.claim, c.name)
    }
}

/** Kommentare unter einem eigenen Eintrag: lesen und einzeln für alle entfernen */
@Composable
private fun Remarks(claim: String, chan: String) {
    var l by remember { mutableStateOf<List<JSONObject>?>(null) }
    var msg by remember { mutableStateOf("lade …") }
    var more by remember { mutableStateOf(false) }
    LaunchedEffect(claim) {
        msg = try {
            val j = Api.get("/api/comments?claim_id=$claim&page=1", 25_000)
            if (!j.optBoolean("ok")) j.optString("error").ifEmpty { "Fehler" } else {
                l = j.list("items")
                more = j.optInt("total_pages") > 1
                if (l!!.isEmpty()) "Noch keine Kommentare." else ""
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            "Kommentar-Server nicht erreichbar"
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
    l?.forEach { k -> androidx.compose.runtime.key(k.optString("id")) { Remark(k, "", chan) { id -> l = l?.filter { it.optString("id") != id && it.optString("parent_id") != id } } } }
    if (more) Hint("Es werden die ersten Kommentare gezeigt.")
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Remark(k: JSONObject, on: String, chan: String, gone: (String) -> Unit) {
    val p = pal
    val id = k.optString("channel_id")
    val n = k.optString("channel_name").ifEmpty { tr("anonym") }
    var sure by remember { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    LaunchedEffect(sure) {
        if (sure) {
            delay(4_000)
            sure = false
        }
    }
    LaunchedEffect(id) { if (id.isNotEmpty()) Chans.want(id, n) }
    val open = { if (id.isNotEmpty()) Store.channel(id, n) }
    Row(Modifier.fillMaxWidth().padding(top = 12.dp)) {
        Avatar(n, 32.dp, Chans.img[id], Modifier.tap { open() })
        Column(Modifier.weight(1f).padding(start = 10.dp)) {
            FlowRow {
                T(n, 13f, 600, modifier = Modifier.tap { open() }, raw = true)
                T(" · " + (if (on.isNotEmpty()) tr("bei") + " „$on“ · " else "") + Fmt.ago(k.optLong("time")), 13f, 400, p.mut, raw = true)
            }
            T(k.optString("text").let { if (on.isNotEmpty() && it.length > 200) it.take(200) + " …" else it }, 14f, 400, modifier = Modifier.padding(top = 4.dp), lh = 19.5f, raw = true)
            Btn(if (sure) "Wirklich für alle entfernen?" else "Entfernen", c = if (sure) BAD else null, live = !busy) {
                if (!sure) {
                    sure = true
                    return@Btn
                }
                sure = false
                busy = true
                work {
                    try {
                        val j = ask("/api/comments/remove", JSONObject().put("channel", chan).put("comment_id", k.optString("id")))
                        if (j.optBoolean("ok")) gone(k.optString("id")) else Store.say(tr("Nicht entfernt") + ": " + tr(j.optString("error").ifEmpty { "Fehler" }))
                    } catch (e: Exception) {
                        Store.say(tr("Nicht entfernt") + ": " + tr("nicht erreichbar"))
                    } finally {
                        busy = false
                    }
                }
            }
        }
    }
}

/** Empfehlungen auf der eigenen Seite */
@Composable
private fun Recs() {
    val l = Lists.reposts
    if (l.isEmpty()) return Hint("Noch nichts repostet. Tippe bei Videos, Beiträgen oder Kommentaren auf „Repost“.", Modifier.padding(top = 10.dp))
    l.forEach { r ->
        Entry2(r.title, listOf(r.author, if (r.t > 0) Fmt.ago(r.t) else "").filter { it.isNotEmpty() }.joinToString(" · "), on = { Lists.go(r.name, r.claim.ifEmpty { r.id }) }) { Btn("Entfernen") { Lists.unpick(r.id) } }
    }
}

/** Beiträge eines Kanals im Feed, soweit der Node sie kennt */
@Composable
fun ChanFeed(id: String) {
    val l = remember(id) { mutableStateListOf<Posts.V>() }
    var msg by remember(id) { mutableStateOf("lade …") }
    var more by remember(id) { mutableStateOf(false) }
    val next = suspend {
        msg = try {
            val b = l.lastOrNull()?.post?.ts ?: 0
            val j = Api.get("/api/feed?limit=20&ch=$id" + if (b > 0) "&before=$b" else "")
            if (!j.optBoolean("ok")) j.optString("error").ifEmpty { "Fehler" } else {
                val g = Posts.list(j)
                val have = l.map { it.post.id }.toSet()
                l.addAll(g.filter { it.post.id !in have })
                more = g.size >= 20
                if (l.isEmpty()) "Von diesem Kanal ist noch kein Beitrag auf deinem Node." else ""
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            "nicht erreichbar"
        }
    }
    LaunchedEffect(id) { if (Posts.status()) next() else msg = "Der Feed ist aus. Schalte ihn in den Einstellungen ein." }
    Column(Modifier.padding(top = 10.dp)) {
        l.forEach { v -> androidx.compose.runtime.key(v.post.id) { PostCard(v) } }
        if (msg.isNotEmpty()) Hint(msg)
        if (more) Btn("Mehr laden") { work { next() } }
        if (l.isNotEmpty()) Hint("Gezeigt werden die Beiträge dieses Kanals, die dein Node kennt. Folge dem Kanal, damit neue Beiträge ankommen.", Modifier.padding(top = 6.dp))
    }
}

// ---- Bearbeiten ----

private val UPI = listOf("M12 16V4", "M7 9l5-5 5 5", "M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3")
private val PEN = listOf("M4 20h4L19 9l-4-4L4 16z", "M13.5 6.5l4 4")
private val MSG = listOf("M4 5h16v11H9l-5 4z")

@Composable
private fun Head1(s: String) = T(tr(s).caps(), 12f, 600, pal.mut, Modifier.padding(start = 14.dp, top = 18.dp, bottom = 6.dp), ls = .08f, raw = true)

@Composable
private fun Item1(icon: List<String>, a: String, b: String, key: String = "", soon: Boolean = false, on: () -> Unit = { Mine.part = if (Mine.part == key) "" else key }, body: (@Composable ColumnScope.() -> Unit)? = null) {
    val p = pal
    val open = key.isNotEmpty() && Mine.part == key
    Column {
        Row(Modifier.fillMaxWidth().let { if (soon) it.alpha(.5f) else it.tap(on) }.padding(14.dp, 11.dp), verticalAlignment = Alignment.CenterVertically) {
            Ic(icon, 20.dp, p.ac)
            Column(Modifier.weight(1f).padding(start = 14.dp)) {
                T(a, 15f, 500)
                T(b, 13f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 17f)
            }
            if (soon) T(tr("bald").caps(), 11f, 400, p.mut, Modifier.border(1.dp, p.bd, CircleShape).padding(10.dp, 4.dp), ls = .06f, raw = true)
            else T(if (open) "⌄" else "›", 18f, 400, p.mut, raw = true)
        }
        if (open && body != null) Column(Modifier.padding(14.dp, 0.dp, 14.dp, 16.dp), content = body)
        Line()
    }
}

@Composable
private fun ColumnScope.Menu(c: Acc.Ch) {
    Head1("Erstellen")
    Item1(UPI, "Video hochladen", "Datei wählen, Kosten vorher sehen", on = { Make.go("up") })
    Item1(PEN, "Beitrag schreiben", "Text mit Titel veröffentlichen", "post") { Compose1(c) }
    Item1(listOf("M7 6h10a4 4 0 0 1 4 4v4a4 4 0 0 1-4 4h-10a4 4 0 0 1-4-4v-4a4 4 0 0 1 4-4z", "M10 9.5v5l4.5-2.5z"), "YouTube-Videos holen", "Aus deinem Google-Export übernehmen", on = { Make.go("yt") })
    Head1("Verwalten")
    Item1(listOf("M4 6h16M4 12h16M4 18h10"), "Meine Inhalte", "Ändern und löschen", on = { Make.go("pub") })
    Item1(listOf("M5 5h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-10a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2z", "M7 19h14"), "Listen", "Später ansehen und Playlists", on = { openArea("lists") })
    Item1(Icons.gear, "Kanal bearbeiten", "Bild, Banner, Links, Einsatz", "prof") { Profile(c) }
    Item1(UPI, "Kanal verwalten", "Kanäle suchen, importieren oder neu anlegen", "man") { Manage() }
    Item1(Icons.bin, "Kanal löschen", "Einsatz zurückholen, der Kanal verschwindet", "del") {
        LaunchedEffect(c.id) { Del.start(c) }
        if (Del.id == c.id) DelBody { Mine.part = "" }
    }
    Head1("Community & Auswertung")
    Item1(MSG, "Kommentare", "Neueste Kommentare ansehen", "talk") { Community(c) }
    Item1(listOf("M12 4l2.5 5 5.5.8-4 3.9.9 5.5-4.9-2.6-4.9 2.6.9-5.5-4-3.9 5.5-.8z"), "Reposts", "Empfehlungen auf deinem Kanal", "rep") {
        LaunchedEffect(Unit) { Lists.load() }
        Recs()
    }
    Item1(MSG, "Follower", "Anzeige ein- oder ausschalten", "fan") { Fans(c) }
    Item1(listOf("M4 12a8 8 0 1 0 16 0a8 8 0 1 0-16 0z", "M12 8v8M9.5 10.5c0-1 1-1.5 2.5-1.5s2.5.6 2.5 1.6-1 1.4-2.5 1.4-2.5.5-2.5 1.5 1 1.6 2.5 1.6 2.5-.6 2.5-1.6"), "Einnahmen & Statistik", "Tips, Abrufe, Seeder", soon = true)
}

/** Textbeitrag: wird eine kleine Datei und geht denselben Weg wie ein Video, mit Kosten vor dem Senden */
@Composable
private fun ColumnScope.Compose1(c: Acc.Ch) {
    var t by remember { mutableStateOf("") }
    var s by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    Field(t, "Titel", Modifier.fillMaxWidth()) { t = it.take(120) }
    Field(s, "Was gibt’s Neues?", Modifier.padding(top = 7.dp).fillMaxWidth().heightIn(min = 120.dp), single = false) { s = it.take(1500) }
    Btn("Weiter zur Veröffentlichung", Modifier.padding(top = 4.dp), c = pal.fg, live = !busy) {
        msg = if (t.isBlank()) "Bitte einen Titel angeben" else if (s.isBlank()) "Bitte einen Text schreiben" else ""
        if (msg.isNotEmpty()) return@Btn
        busy = true
        msg = "bereite vor …"
        work {
            try {
                val base = Pub.slug(t).ifEmpty { "beitrag" }.take(60) + "-" + java.lang.Long.toString(System.currentTimeMillis(), 36).takeLast(4)
                val n = "$base.md"
                withContext(Dispatchers.IO) { File(Studio.dir.apply { mkdirs() }, n).writeText(s.trim()) }
                val sd = Box1.prepare(n, true) { _, _ -> }
                Make.go("ve")
                Pub.post(JSONObject().put("sd_hash", sd).put("name", n).put("size", s.trim().toByteArray().size), c.name, t.trim(), base, s.trim())
                Mine.part = ""
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
    Hint("Bis 1.500 Zeichen. Ein Beitrag wird wie ein Video im Netz veröffentlicht (Einsatz + kleine Gebühr). Auf der nächsten Seite siehst du die Kosten, bevor etwas gesendet wird.", Modifier.padding(top = 4.dp))
}

@Composable
private fun ColumnScope.Profile(c: Acc.Ch) {
    val p = pal
    val ctx = LocalContext.current
    var ti by remember(c.id) { mutableStateOf("") }
    var de by remember(c.id) { mutableStateOf("") }
    var web by remember(c.id) { mutableStateOf("") }
    var mail by remember(c.id) { mutableStateOf("") }
    var tags by remember(c.id) { mutableStateOf("") }
    var thumb by remember(c.id) { mutableStateOf("") }
    var cover by remember(c.id) { mutableStateOf("") }
    var q by remember(c.id) { mutableStateOf<JSONObject?>(null) }
    var pw by remember(c.id) { mutableStateOf("") }
    var msg by remember(c.id) { mutableStateOf("") }
    var sent by remember(c.id) { mutableStateOf("") }
    var busy by remember(c.id) { mutableStateOf(false) }
    val i = Mine.info
    LaunchedEffect(c.id, i != null) {
        if (i == null) return@LaunchedEffect
        ti = i.optString("title")
        de = i.optString("description")
        web = i.optString("website")
        mail = i.optString("email")
        tags = i.optJSONArray("tags")?.let { a -> (0 until a.length()).joinToString(", ") { a.optString(it) } }.orEmpty()
        thumb = i.optString("thumbnail")
        cover = i.optString("cover")
    }
    if (i == null) Hint("lade …")
    val dirty = {
        q = null
        pw = ""
        sent = ""
    }
    var to by remember { mutableStateOf("") }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { u: Uri? ->
        if (u != null) {
            msg = "lade hoch …"
            work {
                msg = try {
                    val b = PicHost.read(ctx.applicationContext, u, 3200)
                    val (a, m) = PicHost.send(withContext(Dispatchers.Default) { if (to == "cover") PicHost.crop(b, 1600, 500) else PicHost.crop(b, 400, 400) })
                    if (to == "cover") cover = a else thumb = a
                    dirty()
                    m
                } catch (e: Exception) {
                    if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
                }
            }
        }
    }
    val choose = { k: String ->
        to = k
        pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
    }
    T("Profilbild", 13.5f, 600, modifier = Modifier.padding(top = 4.dp, bottom = 7.dp))
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(66.dp).clip(CircleShape).background(p.soft).border(1.dp, p.bd, CircleShape)) { if (thumb.isNotEmpty()) AsyncImage(thumbUrl(thumb) ?: thumb, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
        Btn("Bild wählen …", Modifier.padding(start = 8.dp)) { choose("thumb") }
        if (thumb.isNotEmpty()) Btn("Entfernen") { thumb = ""; dirty() }
    }
    T("Banner", 13.5f, 600, modifier = Modifier.padding(top = 12.dp, bottom = 7.dp))
    val r = RoundedCornerShape(12.dp)
    Box(Modifier.fillMaxWidth().aspectRatio(5.2f).clip(r).background(p.soft).border(1.dp, p.bd, r)) { if (cover.isNotEmpty()) AsyncImage(thumbUrl(cover) ?: cover, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
    Row {
        Btn("Bild wählen …") { choose("cover") }
        if (cover.isNotEmpty()) Btn("Entfernen") { cover = ""; dirty() }
    }
    val f = Modifier.padding(top = 7.dp).fillMaxWidth()
    Field(ti, "Anzeigename des Kanals", f) { ti = it.take(200); dirty() }
    Field(de, "Beschreibung", f.heightIn(min = 100.dp), single = false) { de = it.take(1500); dirty() }
    Field(web, "Website (https://…)", f) { web = it.take(300); dirty() }
    Field(mail, "E-Mail (optional, öffentlich sichtbar)", f) { mail = it.take(100); dirty() }
    Field(tags, "Tags, durch Komma getrennt (höchstens 5)", f) { tags = it.take(300); dirty() }
    q?.let { j ->
        Column(Modifier.padding(top = 9.dp)) {
            Say("Kanal", j.optString("name"))
            Say("Gebühr", feeLine(j))
            Say("Einsatz", tr("bleibt unverändert") + " (" + Fmt.lbc(j.optLong("bid")) + ")")
            Hint("Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.")
        }
    }
    val go = go@{
        if (busy) return@go
        val old = q
        if (old != null && pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return@go
        }
        busy = true
        msg = if (old == null) "prüfe …" else "signiere und sende …"
        work {
            try {
                val o = JSONObject().put("claim_id", c.id).put("title", ti).put("description", de).put("thumb", thumb).put("cover", cover).put("website", web.trim()).put("email", mail.trim()).put("tags", tags)
                if (old == null) {
                    val j = ask("/api/channel/edit/preview", o)
                    if (j.optBoolean("ok")) {
                        q = j
                        msg = ""
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } else {
                    val j = ask("/api/channel/edit/send", o.put("pw", pw).put("expect_fee", old.optLong("fee")))
                    pw = ""
                    if (j.optBoolean("ok")) {
                        dirty()
                        sent = j.optString("txid")
                        msg = ""
                        Wal.fresh()
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                }
            } catch (e: Exception) {
                msg = if (old == null) "nicht erreichbar" else LOST
            } finally {
                busy = false
            }
        }
        Unit
    }
    if (q != null) PwField(pw, { pw = it }, "Passwort zur Bestätigung", f) { go() }
    Btn(if (q == null) "Kosten prüfen" else "Änderung senden", Modifier.padding(top = 5.dp), c = p.fg, live = !busy && i != null) { go() }
    if (sent.isNotEmpty()) Sent("Gesendet. Transaktion", sent, "Die Änderung erscheint nach der Bestätigung.")
    if (msg.isNotEmpty()) Hint(msg)
    Hint("Bilder werden auf deinem Node gespeichert und über deine öffentliche Adresse angezeigt. Ändern kostet nur die kleine Netzwerkgebühr, der Einsatz bleibt.", Modifier.padding(top = 6.dp))
}

/** Kanäle suchen, aus einer Datei übernehmen oder neu anlegen */
@Composable
private fun ColumnScope.Manage() {
    val p = pal
    val ctx = LocalContext.current
    var found by remember { mutableStateOf("") }
    var l by remember { mutableStateOf<List<JSONObject>?>(null) }
    val pull = suspend {
        try {
            l = Api.get("/api/channel/list").list("channels")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    LaunchedEffect(Acc.chans.size) { pull() }
    if (l?.isEmpty() == true) Hint("Noch kein Kanal.")
    l?.forEach { c ->
        Row(Modifier.tap { link(ctx, Wal.tx(c.optString("txid"))) }.padding(vertical = 3.dp)) { Hint(c.optString("name") + " · " + tr("Einsatz") + " " + f8(c.optLong("bid")) + " · " + day(c.optLong("time")), raw = true) }
    }
    if (Acc.exists == false) {
        Hint("Es gibt noch kein Wallet auf diesem Node. Lege zuerst eines an.", Modifier.padding(top = 6.dp))
        return Btn("Zum Wallet") { openArea("wallet") }
    }
    Btn("Meine Kanäle suchen", Modifier.padding(top = 4.dp)) {
        found = "lade …"
        work {
            found = Wal.find()
            pull()
        }
    }
    if (found.isNotEmpty()) Hint(found)
    Btn("Alten Kanal aus LBRY Desktop übernehmen") { Wal.dlg = "key" }
    var n by remember { mutableStateOf("") }
    var ti by remember { mutableStateOf("") }
    var bid by remember { mutableStateOf("0.01") }
    var q by remember { mutableStateOf<JSONObject?>(null) }
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var sent by remember { mutableStateOf<Pair<String, String>?>(null) }
    val dirty = {
        q = null
        pw = ""
    }
    val body = { JSONObject().put("name", n.trim()).put("bid", bid.trim().replace(',', '.')).put("title", ti.trim()) }
    T("Neuen Kanal anlegen", 15f, 600, modifier = Modifier.padding(top = 12.dp))
    val f = Modifier.padding(top = 7.dp).fillMaxWidth()
    PlainField(n, "@name", f) { n = it; dirty() }
    Field(ti, "Titel (optional, z. B. Anzeigename)", f) { ti = it.take(120); dirty() }
    Row(Modifier.padding(top = 7.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(bid, "0.01", Modifier.width(110.dp), number = true) { bid = it; dirty() }
        T("LBC Einsatz", 13.5f, 400, p.mut, Modifier.padding(start = 10.dp))
    }
    Btn("Name prüfen", Modifier.padding(top = 4.dp), c = p.fg, live = !busy) {
        dirty()
        sent = null
        if (n.isBlank()) {
            msg = "Name eingeben"
            return@Btn
        }
        busy = true
        msg = "prüfe Namen und Münzen beim Server … (kann etwas dauern)"
        work {
            msg = try {
                val j = ask("/api/channel/preview", body())
                if (!j.optBoolean("ok")) j.optString("error").ifEmpty { "Fehler" }
                else if (j.optBoolean("taken")) j.optString("name") + " " + tr("ist schon vergeben (Einsatz des Besitzers") + " " + f8(j.optLong("owner_amount")) + ", ID " + j.optString("claim_id").take(10) + "…). " + tr("Nimm einen anderen Namen, z. B. mit Zusatz.")
                else {
                    q = j
                    j.optString("name") + " " + tr("ist frei.")
                }
            } catch (e: Exception) {
                "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
    q?.let { j ->
        val a = j.optLong("bid")
        val g = j.optLong("fee")
        Column(Modifier.padding(top = 8.dp)) {
            Say("Name", j.optString("name"), true)
            Say("Einsatz", f8(a), true)
            Say("Gebühr", feeLine(j), true)
            Say("Gesamt", f8(a + g), true)
            Say("Wechselgeld", j.optLong("change").let { if (it > 0) f8(it) else tr("keines") }, true)
            Say("Münzen", j.optInt("inputs").toString(), true)
        }
        val go = {
            if (pw.isEmpty()) msg = "Bitte das Passwort eingeben" else if (!busy) {
                busy = true
                msg = "signiere und sende …"
                work {
                    try {
                        val r = ask("/api/channel/create", body().put("pw", pw).put("expect_bid", a).put("expect_fee", g))
                        pw = ""
                        if (r.optBoolean("ok")) {
                            sent = r.optString("name") to r.optString("txid")
                            dirty()
                            msg = ""
                            Wal.fresh()
                            Acc.pull()
                        } else msg = r.optString("error").ifEmpty { "Fehler" }
                    } catch (e: Exception) {
                        msg = LOST
                    } finally {
                        busy = false
                    }
                }
            }
        }
        PwField(pw, { pw = it }, "Passwort zur Bestätigung", f) { go() }
        Row {
            Btn("Kanal jetzt anlegen", c = p.fg, live = !busy) { go() }
            Btn("Abbrechen") { dirty(); msg = "" }
        }
    }
    sent?.let { (a, t) -> Sent(tr("Kanal") + " " + a + " " + tr("gesendet. Transaktion"), t) }
    Hint("Der Einsatz bleibt auf dem Kanal liegen (du bekommst ihn beim Aufgeben zurück) und schützt den Namen. Der Kanalschlüssel wird aus deinen 12 Wörtern abgeleitet, ein zusätzliches Backup brauchst du nicht. Nach etwa ein bis zwei Blöcken (ca. 5 Minuten) ist der Kanal im Netz sichtbar. Der Name lässt sich später nicht ändern.", Modifier.padding(top = 8.dp))
}

/** Neueste Kommentare unter den neuesten Videos */
@Composable
private fun ColumnScope.Community(c: Acc.Ch) {
    var l by remember(c.id) { mutableStateOf<List<Pair<JSONObject, String>>?>(null) }
    val vids = Mine.items?.take(6)
    LaunchedEffect(c.id, vids?.size) {
        if (vids == null) return@LaunchedEffect
        val out = ArrayList<Pair<JSONObject, String>>()
        vids.forEach { x ->
            try {
                Api.get("/api/comments?claim_id=${x.claim}&page=1", 20_000).list("items").filter { k -> k.optString("parent_id").let { it.isEmpty() || it == "null" } }.forEach { out.add(it to x.head) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
        }
        l = out.sortedByDescending { it.first.optLong("time") }
    }
    val a = l ?: return Hint("lade …")
    if (a.isEmpty()) return Hint(if (vids.isNullOrEmpty()) "Sobald Videos da sind, erscheinen hier die Kommentare." else "Noch keine Kommentare unter den neuesten Videos.")
    a.take(5).forEach { (k, t) -> androidx.compose.runtime.key(k.optString("id")) { Remark(k, t, c.name) { id -> l = l?.filter { it.first.optString("id") != id } } } }
    val who = a.map { it.first.optString("channel_id").ifEmpty { it.first.optString("channel_name") } }.distinct().size
    Hint("$who " + tr("Kommentierende unter den neuesten") + " ${vids?.size ?: 0} " + tr("Videos"), Modifier.padding(top = 8.dp), raw = true)
}

@Composable
private fun ColumnScope.Fans(c: Acc.Ch) {
    var j by remember(c.id) { mutableStateOf<JSONObject?>(null) }
    var msg by remember(c.id) { mutableStateOf("lade …") }
    val take = { r: JSONObject -> if (r.optBoolean("ok")) { j = r; msg = "" } else msg = r.optString("error").ifEmpty { "Fehler" } }
    LaunchedEffect(c.id) {
        try {
            take(Api.get("/api/followers?ch=" + c.id))
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = "nicht erreichbar"
        }
    }
    j?.let { x ->
        val v = x.optInt("vis")
        Select(listOf("0" to "Aus (niemand sieht Follower)", "1" to "Nur die Anzahl zeigen", "2" to "Anzahl und Namen zeigen"), v.toString()) { k -> work { take(ask("/api/followers/vis", JSONObject().put("ch", c.id).put("vis", k.toInt()))) } }
        Hint(if (v == 0) tr("Aus: die Anzeige ist abgeschaltet.") else "${x.optInt("count")} " + tr("Follower"), Modifier.padding(top = 8.dp), raw = true)
        x.list("items").forEach { T(it.optString("name").ifEmpty { it.optString("id").take(8) }, 13.5f, 400, modifier = Modifier.padding(top = 4.dp), raw = true) }
    }
    if (msg.isNotEmpty()) Hint(msg)
    Hint("Follower werden nur von Nodes gemeldet, die das freiwillig tun. Odysee und die LBRY-Desktop-App melden nichts. Der Austausch zwischen den Nodes kommt in einem der nächsten Updates.", Modifier.padding(top = 8.dp))
}
