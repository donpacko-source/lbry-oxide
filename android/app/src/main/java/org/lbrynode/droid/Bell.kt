package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date

/** Benachrichtigungen. Gesammelt wird im Node (`notes.rs`). Hier werden sie gezeigt und, solange die App nicht zu sehen ist, an Android gegeben. */
object Bell {
    /** k: Art, g: Bereich in der Auswahl, to: wohin ein Tipp führt (Claim, Beitrag, Live-Sitzung), num: LBC in Dewies oder Länge des Videos */
    class N(
        val id: String, val k: String, val g: String, val t: Long, val ch: String, val name: String, val text: String, val about: String, val to: String, val thumb: String, val num: Long,
        val n: Long, val read: Boolean, val on: Boolean,
    )

    class Kind(val k: String, val name: String, val note: String = "")
    class Area(val k: String, val name: String, val kinds: List<Kind>)

    /** Bereiche in der Liste und in der Auswahl */
    val AREAS = listOf(
        Area("v", "Deine Videos", listOf(Kind("comment", "Kommentare und Antworten"), Kind("lbc", "LBC bekommen", "Trinkgeld, Unterstützung, Verkäufe und Überweisungen"))),
        Area("f", "Feed", listOf(Kind("reply", "Antworten und Erwähnungen"), Kind("like", "Likes, Zitate und Weitergaben"))),
        Area("a", "Abos", listOf(Kind("video", "Neue Videos"), Kind("live", "Live-Streams"))),
        Area("h", "Handel", listOf(Kind("swap", "Fertige Swaps und Preisalarme"))),
        Area("n", "Node", listOf(Kind("update", "Neue Version"))),
    )

    var items by mutableStateOf<List<N>>(emptyList())
        private set
    var unread by mutableIntStateOf(0)
        private set
    var off by mutableStateOf<Set<String>>(emptySet())
        private set

    /** Diese App bekommt Hinweise auf neue Versionen */
    var version by mutableStateOf(false)
        private set
    var known by mutableStateOf(false)
        private set
    var show by mutableStateOf(false)
    var choose by mutableStateOf(false)
    private var rev = -1L

    /** Bis zu dieser Nummer ist alles schon bei Android angekommen oder in der App zu sehen gewesen */
    private var told: Long
        get() = Store.get("bell:told").toLongOrNull() ?: -1
        set(v) = Store.put("bell:told", v.toString())

    fun pair(x: N) = x.k == "like" || x.k == "repost"

    private fun take(j: JSONObject) {
        if (!j.optBoolean("ok")) return
        rev = j.optLong("rev")
        if (j.optBoolean("same")) return
        items = j.list("items").map {
            N(
                it.optString("id"), it.optString("k"), it.optString("g"), it.optLong("t"), it.optString("ch"), it.optString("name"), it.optString("text"), it.optString("about"), it.optString("to"),
                it.optString("thumb"), it.optLong("num"), it.optLong("n"), it.optBoolean("read"), it.optBoolean("on"),
            )
        }
        off = j.optJSONArray("off")?.let { a -> (0 until a.length()).map { a.getString(it) }.toSet() } ?: emptySet()
        version = j.optBoolean("version")
        unread = if (show) 0 else j.optInt("new")
        known = true
        val top = j.optLong("n")
        val from = told
        if (from in 0 until top) News.tell(items.filter { it.n > from && !it.read })
        if (from != top) told = top
        if (show && j.optInt("new") > 0) post("seen", JSONObject().put("n", top))
    }

    private suspend fun pull(more: String = "") = take(Api.get("/api/notes?rev=$rev$more", if (more == "&round=1") 34_000 else 8_000))

    private fun post(p: String, j: JSONObject) = work { take(Api.post("/api/notes/$p", j.toString())) }

    fun open() {
        show = true
        choose = false
        unread = 0
        News.clear()
        rev = -1
        work { pull("&look=1") }
    }

    fun readAll() = post("read", JSONObject().put("n", items.maxOfOrNull { it.n } ?: 0))

    fun toggle(k: String) = work {
        val on = k in off
        val e = if (k == "update") Cfg.set("update_hint" to if (on) "1" else "0") else Cfg.set("notes_off" to (if (on) off - k else off + k).filter { it != "update" }.joinToString(","))
        if (e != null) Store.say(e)
        rev = -1
        pull()
        if (k == "update") Fresh.look()
    }

    /** Dorthin, worum es geht. `chan`: Kanal, wenn es keinen Eintrag gibt */
    fun go(k: String, to: String, chan: String = "", name: String = "", id: String = "") {
        if (id.isNotEmpty()) post("read", JSONObject().put("id", id))
        show = false
        when {
            k == "bell" -> open()
            k == "update" -> News.version()
            k == "lbc" -> {
                openArea("wallet")
                Wal.tab = "hist"
            }
            k == "swap" || k == "alarm" -> {
                openArea("wallet")
                Wal.tab = "trade"
            }
            (k == "video" || k == "comment") && to.isNotEmpty() -> work { Item.list(Api.get("/api/claims?ids=$to").optJSONArray("items")).firstOrNull()?.let { Play.open(it) } ?: Store.say(tr("Das Video lässt sich gerade nicht öffnen")) }
            chan.isNotEmpty() && k == "video" -> Chan.open(chan, name)
            k == "comment" -> {
                openArea("upload")
                Make.go("km")
            }
            else -> {
                openArea("feed")
                if (to.isNotEmpty()) work {
                    val live = k == "live"
                    val ok = if (live) Posts.watchLive(to) else Posts.openPost(to)
                    if (!ok) Store.say(tr(if (live) "Der Stream ist vorbei" else "Der Beitrag ist nicht mehr da"))
                }
            }
        }
    }

    private var last = 0L

    /** Eine Runde, solange die App nicht auf dem Bildschirm ist. `woken`: Android hat sie dafür kurz geweckt, dann sieht der Node gleich selbst nach */
    suspend fun away(woken: Boolean = false) {
        val now = android.os.SystemClock.elapsedRealtime()
        if (!Store.ready || Store.visible || !(Acc.on || Acc.exists != true) || now - last < (if (woken) 60_000 else 170_000)) return
        last = now
        part { pull(if (woken) "&round=1" else "") }
    }

    private suspend fun part(f: suspend () -> Unit) = try {
        f()
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: Exception) {
    }

    private var running = false
    fun start() {
        if (running) return
        running = true
        Store.scope.launch {
            var n = 0
            delay(4_000)
            while (true) {
                // Abgemeldet: nichts zeigen. Ohne Konto gibt es trotzdem Neues aus Feed und Abos.
                if (Store.ready && (Acc.on || Acc.exists != true)) {
                    if (n == 0) part { move() }
                    if (Store.visible) {
                        part { pull() }
                        // Kurz nach dem Start hat der Node vielleicht gerade erst nachgesehen
                        if (n % 180 == 0 || n == 21) part { Fresh.look() }
                        n++
                    } else away()
                }
                delay(if (Store.visible) 20_000 else 60_000)
            }
        }
    }

    /** Bis 0.8.1 führte die App ihre eigene Liste. Übernommen wird, was dort abgewählt war. */
    private suspend fun move() {
        val o = Store.get("bell:off").split(',').mapNotNull { mapOf("comment" to "comment", "reply" to "reply", "mention" to "", "live" to "live", "video" to "video", "like" to "like", "swap" to "swap")[it] }.filter { it.isNotEmpty() }
        if (o.isNotEmpty() && Cfg.set("notes_off" to o.joinToString(",")) != null) return
        listOf("bell:off", "bell:items", "bell:seen", "bell:base").forEach { if (Store.get(it).isNotEmpty()) Store.put(it, "") }
    }

    /** Zeit einer Nachricht: bis zu einer Stunde wie lange her, heute die Uhrzeit, davor das Datum */
    fun time(t: Long): String {
        val s = System.currentTimeMillis() / 1000 - t
        val d = Calendar.getInstance().apply { timeInMillis = t * 1000 }
        val n = Calendar.getInstance()
        val clock = SimpleDateFormat("HH:mm", Fmt.loc).format(Date(t * 1000))
        fun same(a: Calendar, b: Calendar) = a[Calendar.YEAR] == b[Calendar.YEAR] && a[Calendar.DAY_OF_YEAR] == b[Calendar.DAY_OF_YEAR]
        return when {
            s < 60 -> if (german) "gerade eben" else "just now"
            s < 3600 -> if (german) "vor ${s / 60} min" else "${s / 60} min ago"
            same(d, n) -> clock
            same(d, (n.clone() as Calendar).apply { add(Calendar.DAY_OF_YEAR, -1) }) -> (if (german) "gestern " else "yesterday ") + clock
            d[Calendar.YEAR] == n[Calendar.YEAR] -> SimpleDateFormat(if (german) "dd.MM. HH:mm" else "d MMM HH:mm", Fmt.loc).format(Date(t * 1000))
            else -> SimpleDateFormat(if (german) "dd.MM.yyyy" else "d MMM yyyy", Fmt.loc).format(Date(t * 1000))
        }
    }

    /** Fett, blass dahinter, und was darunter steht. Auch für die Mitteilungen von Android. */
    fun words(x: N, more: Int = 0): Triple<String, String, String> {
        val g = german
        val who = Item.clean(x.name).ifEmpty { tr("anonym") }
        val on = if (g) "„${x.about}“" else "“${x.about}”"
        return when (x.k) {
            "comment" -> Triple(who, if (x.num > 0) tr("antwortet unter") + " " + x.about else (if (g) "zu " else "on ") + x.about, x.text)
            "reply" -> Triple(who, tr("hat dir geantwortet"), x.text)
            "mention" -> Triple(who, tr("hat dich erwähnt"), x.text)
            "quote" -> Triple(who, tr("hat dich zitiert"), x.text)
            "like", "repost" -> {
                val verb = if (x.k == "like") (if (g) (if (more > 0) "mögen" else "mag") else if (more > 0) "like" else "likes") else if (g) (if (more > 0) "teilen" else "teilt") else "shared"
                Triple(who, if (more == 0) "" else if (g) "und $more " + (if (more == 1) "weiterer" else "weitere") else "and $more " + if (more == 1) "other" else "others", "$verb $on")
            }
            "lbc" -> Triple(
                Fmt.lbc(x.num) + " " + if (x.text == "boost") (if (g) "Unterstützung" else "support") else if (g) "bekommen" else "received", "",
                when (x.text) {
                    "tip" -> tr("Trinkgeld für") + " " + x.about
                    "sale" -> tr("Verkauf von") + " " + x.about
                    "boost" -> x.about
                    "mining" -> "Mining"
                    else -> if (g) "Überweisung" else "Transfer"
                },
            )
            "swap" -> Triple(
                tr(when (x.num) { 0L -> "Swap fertig"; 1L -> "Swap gescheitert"; else -> "Deine Order wurde angenommen" }), "",
                (if (x.num == 2L) tr("Der Swap läuft, lass Node und KDF an.") + " " else "") + sum(x.text) + (if (g) " gegen " else " for ") + sum(x.about),
            )
            "alarm" -> Triple((if (g) "Preisalarm" else "Price alert") + " LBC/" + x.name, "", x.text + (if (g) ", jetzt " else ", now ") + x.about.toBigDecimalOrNull()?.round(java.math.MathContext(4))?.toPlainString().orEmpty())
            "update" -> Triple(tr("Neue Version") + " " + x.name, "", tr("Du hast") + " " + x.text)
            "live" -> Triple(who, tr("ist live"), x.text)
            else -> Triple(who, tr("Neues Video"), x.text)
        }
    }

    /** „1840.50000000 DOGE“ als „1.840,5 DOGE“ */
    private fun sum(s: String): String = s.split(' ').let { p ->
        (p[0].toDoubleOrNull()?.let { v -> java.text.NumberFormat.getInstance(Fmt.loc).apply { maximumFractionDigits = 8 }.format(v) } ?: p[0]) + " " + p.getOrElse(1) { "" }
    }
}

private val COINS_IN = listOf("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0z", "M12 8v8M8.500 12.500L12 16l3.500-3.500")
private val SWAP = listOf("M7.500 20V4.500M4 8l3.500-3.500L11 8M16.500 4v15.500M13 16l3.500 3.500L20 16")
private val ALL = listOf("M3 12.500l4.500 4.500L17 7M12 16.500l.5.500L21.500 8")

@Composable
fun BellSheet() {
    if (!Bell.show) return
    val p = pal
    val hide = { Bell.show = false }
    BackHandler { if (Bell.choose) Bell.choose = false else hide() }
    Column(Modifier.fillMaxSize().background(p.bg).tap { }) {
        Row(Modifier.fillMaxWidth().padding(start = if (Bell.choose) 6.dp else 18.dp, end = 6.dp, top = 8.dp, bottom = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            if (Bell.choose) Knob(Icons.back, "Zurück") { Bell.choose = false }
            val t = if (Bell.choose) "Was soll erscheinen?" else "Benachrichtigungen"
            if (p.kl) KTitle(t, 23f, Modifier.weight(1f)) else T(t, 21f, 600, modifier = Modifier.weight(1f), max = 1)
            if (!Bell.choose) {
                Knob(ALL, "Alle gelesen") { Bell.readAll() }
                Knob(Icons.gear, "Auswählen, was hier erscheint") { Bell.choose = true }
            }
            Knob(Icons.close, "Schließen", hide)
        }
        Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(18.dp, 0.dp, 18.dp, 24.dp)) { if (Bell.choose) Chooser() else Listing() }
    }
}

@Composable
private fun Knob(i: List<String>, say: String, on: () -> Unit) {
    val s = tr(say)
    Box(Modifier.size(42.dp).tap(on).semantics { contentDescription = s }, Alignment.Center) { Ic(i, 22.dp, pal.mut) }
}

/** Dieselben Schalter wie unter Einstellungen, Benachrichtigungen */
@Composable
private fun Chooser() {
    val p = pal
    T("Abgewähltes erscheint nicht in der Glocke und kommt auch nicht als Mitteilung.", 14f, 400, p.mut, Modifier.padding(bottom = 4.dp), lh = 19.5f)
    Bell.AREAS.filter { it.k != "n" || Bell.version }.forEachIndexed { i, a ->
        if (i > 0) Line(6.dp)
        T(a.name, 15.5f, 600, modifier = Modifier.padding(top = 13.dp, bottom = 3.dp))
        a.kinds.forEach { x ->
            Row(Modifier.fillMaxWidth().tap { Bell.toggle(x.k) }.padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                TickBox(x.k !in Bell.off)
                Column(Modifier.padding(start = 12.dp)) {
                    T(x.name, 15f, 400, coin = false)
                    if (x.note.isNotEmpty()) T(x.note, 13f, 400, p.mut, Modifier.padding(top = 2.dp), lh = 17f)
                }
            }
        }
    }
    Allowed()
}

/** Ohne die Erlaubnisse von Android kommt bei geschlossener App nichts an */
@Composable
fun Allowed() {
    if (Droid.notif && Droid.battery) return
    val act = LocalContext.current as? android.app.Activity
    Row(Modifier.padding(top = 18.dp), verticalAlignment = Alignment.CenterVertically) {
        T(
            if (!Droid.notif) "Android zeigt von dieser App keine Mitteilungen." else "Ohne Akku-Ausnahme kommen Mitteilungen verspätet oder gar nicht, wenn das Handy ruht.",
            13f, 400, pal.mut, Modifier.weight(1f).padding(end = 10.dp), lh = 18f,
        )
        Btn("Erlauben", c = pal.ac) { act?.let { Droid.ask(it, if (!Droid.notif) "notif" else "battery") } }
    }
}

@Composable
private fun Listing() {
    val p = pal
    // Reaktionen auf denselben Beitrag stehen zusammen
    val l = remember(Bell.items) { Bell.items.groupBy { if (Bell.pair(it)) it.k + it.to else it.id }.values.toList() }
    var any = false
    Bell.AREAS.forEach { a ->
        val mine = l.filter { x -> a.kinds.any { it.k == x[0].g } }
        if (mine.isEmpty()) return@forEach
        if (any) Line(7.dp)
        var all by remember(a.k) { mutableStateOf(false) }
        val fresh = mine.count { x -> x.any { !it.read } }
        val n = if (all) mine.size else maxOf(3, minOf(fresh, 6)).coerceAtMost(mine.size)
        Row(Modifier.padding(top = if (any) 15.dp else 4.dp, bottom = 6.dp)) {
            T(a.name, 15.5f, 600, modifier = Modifier.weight(1f))
            if (fresh > 0) T("$fresh " + if (german) "neu" else "new", 13.5f, 500, p.ac, raw = true)
        }
        any = true
        mine.take(n).forEach { x -> if (a.k == "a") Film(x[0]) else Said(x) }
        val rest = mine.size - n
        if (rest > 0) Row(Modifier.padding(start = if (a.k == "a") 0.dp else 50.dp).tap { all = true }.padding(0.dp, 7.dp, 12.dp, 5.dp), verticalAlignment = Alignment.CenterVertically) {
            T("$rest " + if (a.k == "a") (if (german) (if (rest == 1) "weiteres" else "weitere") else "more") else if (german) "ältere" else "older", 14f, 400, p.ac, raw = true)
            Ic(Icons.down, 15.dp, p.ac, Modifier.padding(start = 5.dp))
        }
    }
    if (!any) Hint(if (Bell.known) "Noch nichts da. Hier erscheinen Kommentare, Antworten, neue Videos deiner Abos und alles andere, was du über das Zahnrad auswählst." else "lade …", Modifier.padding(top = 14.dp))
    Allowed()
}

/** Kleiner Punkt am Rand: noch nicht gelesen */
@Composable
private fun Fresh1(on: Boolean, y: Int, content: @Composable () -> Unit) = Box {
    if (on) Dot(pal.ac, 6.dp, Modifier.offset((-12).dp, y.dp))
    content()
}

@Composable
private fun Face(x: Bell.N, size: Int) {
    LaunchedEffect(x.ch) { if (x.ch.isNotEmpty()) Chans.want(x.ch, x.name) }
    Avatar(x.name, size.dp, Chans.img[x.ch])
}

/** Eine Nachricht mit Bild, Text und Zeit. Mehrere: Reaktionen auf denselben Beitrag */
@Composable
private fun Said(l: List<Bell.N>) {
    val p = pal
    val x = l[0]
    val (a, b, c) = Bell.words(x, l.size - 1)
    val own = x.g == "lbc" || x.g == "swap" || x.g == "update"
    Fresh1(l.any { !it.read }, 25) {
        Row(Modifier.fillMaxWidth().tap { Bell.go(x.k, x.to, x.ch, x.name, x.id) }.padding(vertical = 9.dp)) {
            Box(Modifier.size(38.dp)) {
                if (own) Box(Modifier.fillMaxSize().background(p.soft, CircleShape), Alignment.Center) { Ic(if (x.g == "lbc") COINS_IN else if (x.k == "swap") SWAP else if (x.k == "alarm") Icons.bell else Icons.load, 19.dp, p.ac) }
                else if (l.size == 1) Face(x, 38) else l.take(2).forEachIndexed { i, y -> Box(Modifier.offset((i * 16).dp).background(p.bg, CircleShape).padding(2.dp)) { Face(y, 25) } }
            }
            Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
                if ("LBC" in a) T(a, 14.5f, 600, raw = true) else androidx.compose.foundation.text.BasicText(
                    buildAnnotatedString {
                        withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append(a) }
                        if (b.isNotEmpty()) withStyle(SpanStyle(color = p.mut)) { append(" $b") }
                    },
                    style = look(14.5f, 400, p.fg, lh = 20f), maxLines = 2, overflow = TextOverflow.Ellipsis,
                )
                if (c.isNotEmpty()) T(c, if (own) 13.5f else 14.5f, 400, if (own) p.mut else p.fg, Modifier.padding(top = 2.dp), lh = 20f, max = if (own && x.num != 2L) 1 else 2, raw = true, coin = false)
            }
            T(Bell.time(x.t), 13f, 400, p.mut, raw = true)
        }
    }
}

/** Neues Video oder Livestream eines Abos */
@Composable
private fun Film(x: Bell.N) {
    val p = pal
    val r = RoundedCornerShape(7.dp)
    Fresh1(!x.read, 37) {
        Row(Modifier.fillMaxWidth().tap { Bell.go(x.k, x.to, x.ch, x.name, x.id) }.padding(vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(Modifier.width(112.dp).aspectRatio(16 / 9f).clip(r).background(p.soft), Alignment.Center) {
                val u = thumbUrl(x.thumb)
                Face(x, 38)
                if (u != null) AsyncImage(u, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
                if (x.on) T("Live", 11.5f, 600, Color.White, Modifier.align(Alignment.TopStart).padding(5.dp).background(Color(0xffc8372d), RoundedCornerShape(4.dp)).padding(5.dp, 2.dp), raw = true)
                else if (x.num > 0) T(Fmt.dur(x.num), 11.5f, 500, Color.White, Modifier.align(Alignment.BottomEnd).padding(5.dp).background(Color(0xb8000000), RoundedCornerShape(4.dp)).padding(5.dp, 2.dp), raw = true)
            }
            Column(Modifier.weight(1f)) {
                T(x.text.ifEmpty { "Live" }, 14.5f, 600, lh = 19f, max = 2, raw = true)
                T(Item.clean(x.name), 13.5f, 400, p.mut, Modifier.padding(top = 2.dp), max = 1, raw = true)
                T(if (x.k == "live") live(x) else Bell.time(x.t), 13.5f, 400, p.mut, Modifier.padding(top = 1.dp), max = 1, raw = true)
            }
        }
    }
}

private fun live(x: Bell.N): String {
    val m = maxOf(1L, (System.currentTimeMillis() / 1000 - x.t) / 60)
    return if (!x.on) tr("war live") + ", " + Bell.time(x.t) else if (m < 60) (if (german) "live seit $m min" else "live for $m min") else tr("live seit") + " " + Bell.time(x.t)
}
