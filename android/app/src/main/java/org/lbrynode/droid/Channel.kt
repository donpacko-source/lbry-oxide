package org.lbrynode.droid

import android.content.Intent
import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.Job
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.text.DateFormat
import java.util.Calendar
import java.util.Date
import java.util.TimeZone

/** Kanalseite: Kopf, Reiter, Videos, Artikel, Reposts, Diskussion und Info. Dieselben Abfragen wie auf der Webseite. */
object Chan {
    var id by mutableStateOf("")
        private set
    var name by mutableStateOf("")
        private set
    var info by mutableStateOf<JSONObject?>(null)
    var infoDone by mutableStateOf(false)
    val list = mutableStateListOf<Item>()
    var total by mutableIntStateOf(0)
    var fans by mutableIntStateOf(0)
    var tab by mutableStateOf("v")
        private set
    var order by mutableStateOf("release_time")
        private set
    var len by mutableStateOf("")
    var year by mutableIntStateOf(0)
        private set
    val years = mutableStateListOf<Pair<Int, Int>>()
    var filter by mutableStateOf(false)
    var busy by mutableStateOf(false)
    var more by mutableStateOf(false)
    var msg by mutableStateOf("")
    var subbed by mutableStateOf(false)
    var auto by mutableStateOf(false)
    var size by mutableStateOf<JSONObject?>(null)
    var talk by mutableStateOf<Talk?>(null)

    /** Wie viele Beiträge, Artikel und Videos es im ganzen Kanal sind, und von wann der neueste ist. `total` zählt nur die gezeigte Art. */
    var types by mutableStateOf<JSONObject?>(null)
    var newest by mutableLongStateOf(0)
    private var chosen = false
    var menu by mutableStateOf(false)
    private var off = 0
    private var job: Job? = null
    private val before = ArrayDeque<Pair<String, String>>()

    /** Zuletzt geöffnete Kanäle: Wer zurückkommt, sieht sie sofort. Fünf Minuten lang, die Angaben im Kopf fragt die App trotzdem neu. */
    private class Seen(val at: Long, val list: List<Item>, val total: Int, val off: Int, val more: Boolean, val info: JSONObject?, val fans: Int, val size: JSONObject?, val types: JSONObject?, val newest: Long, val years: List<Pair<Int, Int>>)

    private val seen = LinkedHashMap<String, Seen>()

    private fun leave() {
        if (id.isEmpty() || busy || list.isEmpty() || tab != "v" || year != 0 || len.isNotEmpty() || order != "release_time") return
        seen.remove(id)
        seen[id] = Seen(System.currentTimeMillis(), list.toList(), total, off, more, info, fans, size, types, newest, years.toList())
        while (seen.size > 10) seen.remove(seen.keys.first())
    }

    fun open(i: String, n: String) {
        if (i.length != 40) return
        Play.min = true
        if (id.isNotEmpty() && id != i) before.addLast(id to name)
        set(i, n)
    }

    private fun set(i: String, n: String) {
        if (id == i) return
        leave()
        id = i
        name = Item.clean(n)
        info = null
        infoDone = false
        total = 0
        fans = 0
        tab = "v"
        year = 0
        len = ""
        filter = false
        years.clear()
        subbed = false
        size = null
        talk = null
        types = null
        newest = 0
        chosen = false
        menu = false
        val s = seen[i]?.takeIf { order == "release_time" && System.currentTimeMillis() - it.at < 300_000 }
        if (s == null) load() else {
            job?.cancel()
            busy = false
            msg = ""
            list.clear()
            list.addAll(s.list)
            total = s.total
            off = s.off
            more = s.more
            info = s.info
            infoDone = s.info != null
            fans = s.fans
            size = s.size
            types = s.types
            newest = s.newest
            years.addAll(s.years)
        }
        Store.scope.launch { head(i) }
    }

    /** Zurück zum Kanal davor, sonst schließen. */
    fun back() {
        val b = before.removeLastOrNull()
        if (b == null) close() else {
            leave()
            id = ""
            set(b.first, b.second)
        }
    }

    fun close() {
        leave()
        job?.cancel()
        before.clear()
        id = ""
        list.clear()
        talk = null
    }

    /** Angaben im Kopf. Alles zugleich fragen: Nacheinander stünde der letzte Teil erst nach mehreren Sekunden da. */
    private suspend fun head(i: String) = coroutineScope {
        suspend fun get(p: String): JSONObject? = try {
            Api.get(p).takeIf { it.optBoolean("ok") && id == i }
        } catch (e: Exception) {
            null
        }
        launch {
            get("/api/resolve?u=" + Api.enc("lbry://@$name#$i"))?.optJSONArray("items")?.let { a ->
                info = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.firstOrNull { it.optString("kind") == "channel" && it.optString("claim_id") == i }
            }
            if (id == i) infoDone = true
        }
        launch { subs(get("/api/subs")) }
        launch { get("/api/followers?ch=$i")?.let { fans = it.optInt("count") } }
        launch { get("/api/chansize?ids=$i&want=1")?.optJSONObject("sizes")?.optJSONObject(i)?.let { size = it } }
        launch { get("/api/channel?id=$i&offset=0&n=1&order=release_time")?.optJSONArray("items")?.optJSONObject(0)?.let { newest = it.optLong("release_time") } }
        val t = launch {
            get("/api/chantypes?id=$i")?.let { types = it }
            // Nur Artikel im Kanal: gleich die zeigen
            if (id == i && tab == "v" && !chosen && types?.let { it.optInt("doc") > 0 && it.optInt("doc") == it.optInt("total") } == true) {
                tab = "p"
                load()
            }
        }
        launch {
            get("/api/chanyears?id=$i&type=media")?.optJSONArray("years")?.let { a ->
                years.clear()
                for (k in 0 until a.length()) a.optJSONArray(k)?.let { years.add(it.optInt(0) to it.optInt(1)) }
                // Mit den Jahren kennt der Node auch die ganze Zahl
                t.join()
                if (types?.optBoolean("more") == true) get("/api/chantypes?id=$i")?.let { types = it }
            }
        }
    }

    private fun subs(j: JSONObject?) {
        val a = j?.optJSONArray("items") ?: j?.optJSONArray("subs") ?: return
        val s = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.firstOrNull { it.optString("id") == id }
        subbed = s != null
        auto = s?.optBoolean("auto") == true
    }

    fun subscribe() {
        val i = id
        Store.scope.launch {
            try {
                val j = Api.post(if (subbed) "/api/subs/del?id=$i" else "/api/subs/add?id=$i&name=" + Api.enc("@$name") + "&auto=" + (if (Prefs.on("subauto")) 1 else 0) + "&announce=" + (if (Prefs.on("subann")) 1 else 0) + "&backfill=0")
                if (!j.optBoolean("ok")) return@launch Store.say(j.optString("error", "Fehler"))
                if (id == i) subbed = !subbed
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
        }
    }

    fun show(t: String) {
        chosen = true
        if (t == tab) return
        tab = t
        when (t) {
            "v", "p", "r" -> load()
            "d" -> talk = Talk(id, id).also { it.load() }
        }
    }

    fun sort(o: String) {
        order = o
        load()
    }

    fun pickYear(y: Int) {
        year = if (y == year) 0 else y
        if (year != 0 && !order.startsWith("release_time")) order = "release_time"
        load()
    }

    fun load() {
        job?.cancel()
        list.clear()
        off = 0
        msg = ""
        more = false
        job = Store.scope.launch { next() }
    }

    fun loadMore() {
        if (busy || !more) return
        job = Store.scope.launch { next() }
    }

    /** Grenze für ein Jahr: der Hub liefert ab dort rückwärts (oder vorwärts bei „Älteste zuerst“). */
    private fun edge(y: Int): Long {
        val c = Calendar.getInstance(TimeZone.getTimeZone("UTC"))
        c.clear()
        c.set(if (order == "release_time_asc") y else y + 1, 0, 1)
        return c.timeInMillis / 1000
    }

    private suspend fun next() {
        busy = true
        val i = id
        try {
            var tries = 0
            do {
                val j = if (tab == "r") Api.get("/api/channel/reposts?id=$i&offset=$off")
                else Api.get("/api/channel?id=$i&offset=$off&order=$order" + "&type=" + (if (tab == "p") "document" else "media") + if (year > 0) "&before=${edge(year)}" else "")
                if (id != i) return
                if (!j.optBoolean("ok")) {
                    msg = j.optString("error", "Fehler")
                    more = false
                    return
                }
                val a = Item.list(j.optJSONArray("items"), if (tab == "r") "" else name, if (tab == "r") "" else i)
                val step = if (tab == "r") 20 else 12
                val all = if (year > 0) years.firstOrNull { it.first == year }?.second ?: 0 else j.optInt("total")
                if (year == 0 && tab == "v") total = all
                val use = if (year > 0) a.take(maxOf(0, all - off)) else a
                off += step
                // Steht da die Grenze des Suchservers, zeigt erst eine leere Seite das Ende
                more = a.isNotEmpty() && (off < all || year == 0 && capped(all))
                val have = list.map { it.claim }.toHashSet()
                val add = use.filter { x -> fits(x) && x.claim !in have }
                list.addAll(add)
            } while (add.isEmpty() && more && ++tries < 9)
            if (list.isEmpty()) msg = when {
                len.isNotEmpty() -> "Nichts in dieser Länge gefunden."
                tab == "p" -> "Noch keine Artikel."
                tab == "r" -> "Noch keine Reposts."
                else -> "Noch keine Videos."
            }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = "nicht erreichbar"
            more = false
        } finally {
            if (id == i) busy = false
        }
    }

    private fun fits(x: Item): Boolean = when (tab) {
        // Videos und Artikel hat schon der Suchserver getrennt
        "v" -> x.kind != "channel" && Feed.fits(x, len)
        else -> x.kind != "channel"
    }
}

private val ORDERS = listOf(
    "release_time" to "Neueste zuerst", "release_time_asc" to "Älteste zuerst", "effective_amount" to "Höchster Einsatz (mit Support)",
    "support_amount" to "Meister Support", "creation_height" to "Nach Eintrag in der Kette",
)

@Composable
fun ChannelScreen() {
    val s = rememberLazyListState()
    val p = pal
    BackHandler { Chan.back() }
    val end by remember {
        derivedStateOf {
            val i = s.layoutInfo
            i.totalItemsCount > 0 && (i.visibleItemsInfo.lastOrNull()?.index ?: 0) >= i.totalItemsCount - 3
        }
    }
    LaunchedEffect(Chan.id) { s.scrollToItem(0) }
    val lists = Chan.tab in listOf("v", "p", "r")
    LaunchedEffect(end, Chan.list.size, Chan.busy) { if (end && lists) Chan.loadMore() }
    LazyColumn(Modifier.fillMaxSize(), s, contentPadding = PaddingValues(Side, 0.dp, Side, 24.dp)) {
        item(key = "head") { ChanHead() }
        when (Chan.tab) {
            "d" -> Chan.talk?.let { talk(it) }
            "sw" -> item(key = "sw") { Box(Modifier.padding(horizontal = 14.dp)) { ChanProjects(Chan.id, Chan.name) } }
            "f" -> item(key = "feed") { Box(Modifier.padding(horizontal = 14.dp)) { ChanFeed(Chan.id) } }
            "i" -> item(key = "info") { ChanInfo() }
            else -> videos()
        }
    }
}

private fun LazyListScope.videos() {
    if (Chan.msg.isNotEmpty()) item(key = "msg") { T(Chan.msg, 14f, 400, pal.mut, Modifier.padding(vertical = 12.dp), lh = 20f) }
    if (Feed.view == "grid") {
        items(Chan.list.chunked(2), key = { it[0].claim }) { r ->
            Row(Modifier.padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                r.forEach { Box(Modifier.weight(1f)) { VideoCard(it, true) } }
                if (r.size == 1) Box(Modifier.weight(1f))
            }
        }
    } else {
        items(Chan.list, key = { it.claim }, contentType = { Feed.view }) { x ->
            Box(Modifier.padding(top = 12.dp, bottom = if (Feed.view == "cards") 10.dp else 2.dp)) { if (Feed.view == "list") VideoRow(x, 152.dp) else VideoCard(x, false) }
        }
    }
    if (Chan.busy) item(key = "busy") { Box(Modifier.fillMaxWidth().padding(24.dp), Alignment.Center) { Spinner() } }
}

/** Weiter zählt kein Suchserver: ältere bis 10.000, neuere bis 1.000. Steht eine dieser Zahlen da, können es mehr sein. */
private fun capped(n: Int) = n >= 10_000 || n == 1_000

/** Eine Zahl aus [Chan.types]. Darüber hinaus weiß es erst die eigene Zählung des Nodes, bis dahin steht ein „+“ dahinter. */
fun many(t: JSONObject?, n: Int) = (if (t?.optBoolean("approx") == true && n >= 10_000) "≈ " else "") + nf(n) + if (capped(n) && t?.optBoolean("more", true) != false) "+" else ""

/** Wovon der Kanal handelt: nur Videos, nur Artikel oder beides */
fun kindOf(t: JSONObject?): String {
    val all = t?.optInt("total") ?: 0
    return when {
        t == null || all == 0 || t.optInt("video") >= all && t.optInt("doc") + t.optInt("audio") + t.optInt("image") == 0 -> "Videos"
        t.optInt("doc") >= all -> "Artikel"
        else -> "Beiträge"
    }
}

/** „30.512 Beiträge · 3 Artikel · 30.500 Videos“. [total]: was die Liste meldet, solange die Arten fehlen */
fun kinds(t: JSONObject?, total: Int): String {
    val all = t?.optInt("total") ?: total
    if (all <= 0) return ""
    val head = many(t, all) + " " + tr(kindOf(t)).replaceFirstChar { it.uppercase() }
    if (t == null || kindOf(t) != "Beiträge") return head
    val part = listOf("doc" to "Artikel", "video" to "Videos", "audio" to "Audio", "image" to "Bilder").map { (k, n) -> t.optInt(k) to n }
    return (listOf(head) + (part + (all - part.sumOf { it.first } to "Sonstige")).filter { it.first > 0 }.map { (n, k) -> many(t, n).removePrefix("≈ ") + " " + tr(k).replaceFirstChar { it.uppercase() } }).joinToString(" · ")
}

@Composable
private fun ChanHead() {
    val p = pal
    val ctx = LocalContext.current
    val j = Chan.info
    Column {
        Row(Modifier.fillMaxWidth().height(52.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(44.dp).tap { Chan.back() }, Alignment.Center) { Ic(Icons.back, 20.dp, p.fg) }
            T(Chan.name, 16f, 500, modifier = Modifier.weight(1f).padding(start = 6.dp), max = 1, raw = true)
            Box(Modifier.size(44.dp).tap { Chan.menu = true }, Alignment.Center) { Ic(Icons.more, 20.dp, p.mut, fill = true) }
        }
        Box(Modifier.fillMaxWidth().height(100.dp).background(Brush.linearGradient(listOf(Color(0xff0f5f4c), Color(0xff1d3a6e))))) {
            thumbUrl(j?.optString("cover") ?: "")?.let { AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
        }
        LaunchedEffect(Chan.id) { Chans.want(Chan.id, Chan.name) }
        Box(Modifier.padding(start = 14.dp).offset(y = (-28).dp).size(58.dp).background(p.bg, CircleShape), Alignment.Center) { Avatar(Chan.name, 52.dp, Chans.img[Chan.id]) }
        Column(Modifier.offset(y = (-18).dp).padding(horizontal = 14.dp)) {
            T(Chan.name, 19f, 700, raw = true, max = 2)
            val t = Chan.types
            T(
                listOf(kinds(t, Chan.total).ifEmpty { tr("Kanal") }, if (Chan.fans > 0) "${Chan.fans} " + tr("Follower") else "").filter { it.isNotEmpty() }.joinToString(" · "),
                13f, 400, p.mut, Modifier.padding(top = 8.dp), raw = true,
            )
            val d = j?.optString("description") ?: ""
            var full by remember(Chan.id) { mutableStateOf(false) }
            if (d.isNotBlank() && Chan.tab != "i") T(d, 14f, 400, p.fg, Modifier.padding(top = 8.dp).tap { full = !full }, lh = 19f, max = if (full) Int.MAX_VALUE else 3, raw = true)
            val w = j?.optString("website") ?: ""
            if (w.startsWith("http") && Chan.tab != "i") T(
                w.substringAfter("://").trimEnd('/'), 13f, 400, p.ac,
                Modifier.padding(top = 6.dp).tap { link(ctx, w) }.padding(vertical = 3.dp), max = 1, raw = true,
            )
            Row(Modifier.padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                if (Acc.mine(Chan.id)) T("✎ Bearbeiten", 14f, 500, modifier = Modifier.tap { openArea("kanal") }.padding(10.dp, 8.dp)) else {
                    T(if (Chan.subbed) "Abonniert ✓" else "Abonnieren", 14f, if (Chan.subbed) 400 else 500, if (Chan.subbed) p.mut else p.fg, Modifier.tap { Chan.subscribe() }.padding(10.dp, 8.dp))
                    T("Unterstützen", 14f, 400, p.mut, Modifier.tap { Tip.open("", Chan.id, Chan.name, true) }.padding(10.dp, 8.dp))
                }
            }
            OdBar(Chan.id, Chan.name)
            Tabs(listOf("v" to "Videos", "p" to "Artikel", "sw" to "Projekte", "r" to "Reposts", "d" to "Diskussion", "f" to "Feed", "i" to "Info"), Chan.tab, Modifier.padding(top = 4.dp)) {
                Chan.show(it)
            }
        }
        if (Chan.tab == "v" || Chan.tab == "p") Controls()
        if (Chan.tab == "v") Filters()
    }
}

fun link(c: android.content.Context, u: String) {
    try {
        c.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    } catch (e: Exception) {
    }
}

@Composable
private fun Controls() {
    val p = pal
    var open by remember { mutableStateOf(false) }
    val r = RoundedCornerShape(10.dp)
    Column(Modifier.padding(horizontal = 14.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Row(Modifier.width(210.dp).clip(r).background(p.soft).border(1.dp, p.bd, r).tap { open = !open }.padding(12.dp, 10.dp), verticalAlignment = Alignment.CenterVertically) {
                T(ORDERS.first { it.first == Chan.order }.second, 14f, 400, modifier = Modifier.weight(1f), max = 1)
                Ic(Icons.down, 16.dp, p.mut, stroke = 2f)
            }
            Box(Modifier.padding(start = 8.dp)) { ViewSwitch() }
        }
        if (open) Column(Modifier.padding(top = 4.dp).width(280.dp).clip(r).background(p.card).border(1.dp, p.bd, r)) {
            ORDERS.forEach { (k, n) ->
                T(n, 14f, if (k == Chan.order) 600 else 400, if (k == Chan.order) p.ac else p.fg, Modifier.fillMaxWidth().tap { open = false; Chan.sort(k) }.padding(12.dp, 11.dp))
            }
        }
    }
}

@Composable
private fun Filters() {
    val p = pal
    Row(Modifier.fillMaxWidth().padding(top = 10.dp).tap { Chan.filter = !Chan.filter }.padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        T(if (Chan.filter) "▼" else "▶", 10f, 400, p.mut)
        T("Filter", 14f, 400, p.mut, Modifier.padding(start = 7.dp))
    }
    if (!Chan.filter) return
    val chip = @Composable { s: String, on: Boolean, act: () -> Unit ->
        T(s, 13f, 600, if (on) p.ac else p.mut, Modifier.clip(CircleShape).background(if (on) p.glow else p.card).border(1.dp, if (on) p.ac else p.bd, CircleShape).tap(act).padding(13.dp, 7.dp))
    }
    val row = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(vertical = 4.dp)
    if (Chan.years.size > 1) Row(row, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        chip("Alle", Chan.year == 0) { if (Chan.year != 0) Chan.pickYear(Chan.year) }
        Chan.years.forEach { (y, n) -> chip("$y (${nf(n)})", Chan.year == y) { Chan.pickYear(y) } }
    }
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        listOf("" to "Alle", "s" to "bis 5 Min", "m" to "5–20 Min", "l" to "20–60 Min", "xl" to "über 1 Std").forEach { (k, n) ->
            chip(n, Chan.len == k) {
                Chan.len = k
                Chan.load()
            }
        }
    }
}

@Composable
private fun ChanInfo() {
    val p = pal
    val ctx = LocalContext.current
    val j = Chan.info
    OdSwitch(Chan.id)
    if (j == null) return T(if (Chan.infoDone) "Keine Kanalinfo gefunden." else "lade Kanalinfo …", 14f, 400, p.mut, Modifier.padding(vertical = 12.dp))
    val s = Chan.size
    val sum = s?.optLong("bytes") ?: 0
    val d = j.optString("description")
    val day = { t: Long -> DateFormat.getDateInstance(DateFormat.MEDIUM, Fmt.loc).format(Date(t * 1000)) }
    Column(Modifier.padding(top = 4.dp)) {
        T(d.ifBlank { tr("Der Kanal hat keine Beschreibung.") }, 14f, 400, if (d.isBlank()) p.mut else p.fg, lh = 20f, raw = true)
        val rows = ArrayList<Pair<String, String>>()
        val here = s?.optLong("local") ?: 0
        rows.add("Auf deinem Node" to (if (here > 0) Fmt.size(here) else tr("Noch nichts auf deinem Node")) + if (Chan.subbed) " · " + tr("Neue automatisch laden") + ": " + tr(if (Chan.auto) "an" else "aus") else "")
        if (sum > 0) rows.add("Alle Inhalte" to (if (s?.optInt("approx") == 1) "≈ " else "") + Fmt.size(sum) + " · " + nf(s?.optInt("cnt") ?: 0) + " " + tr("Beiträge"))
        j.optString("website").takeIf { it.startsWith("http") }?.let { rows.add("Website" to it) }
        j.optString("email").takeIf { it.isNotBlank() }?.let { rows.add("E-Mail" to it) }
        j.optJSONArray("tags")?.let { a -> if (a.length() > 0) rows.add("Tags" to (0 until a.length()).joinToString(" ") { "#" + a.optString(it) }) }
        j.optString("short_url").ifBlank { j.optString("url") }.takeIf { it.isNotBlank() }?.let { rows.add("Adresse" to it) }
        val t = Chan.types
        rows.add(kindOf(t) to many(t, t?.optInt("total") ?: Chan.total))
        j.optLong("effective_amount").takeIf { it > 0 }?.let { rows.add("Unterstützt mit" to String.format(java.util.Locale.US, "%.2f LBC", it / 1e8)) }
        if (Chan.newest > 0) rows.add("Zuletzt aktualisiert" to day(Chan.newest))
        j.optLong("release_time").takeIf { it > 0 }?.let { rows.add("Erstellt" to day(it)) }
        j.optLong("height").takeIf { it > 0 }?.let { rows.add("Block" to it.toString()) }
        rows.add("Kanal-ID" to Chan.id)
        Column(Modifier.padding(top = 14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            rows.forEach { (k, v) ->
                Row {
                    T(k, 14f, 400, p.mut, Modifier.width(132.dp), lh = 19f)
                    if (k == "Website") T(v.substringAfter("://").trimEnd('/'), 14f, 400, p.ac, Modifier.tap { link(ctx, v) }, lh = 19f, raw = true)
                    else SelectionContainer { T(v, 14f, 400, lh = 19f, raw = true) }
                }
            }
        }
    }
}
