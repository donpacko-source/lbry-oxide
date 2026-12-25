package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import org.json.JSONObject

/** Creator: eine Seite mit allem, was offen ist, den Kacheln und den eigenen Inhalten. Jeder Bereich ist einen Tipp entfernt. */
object Make {
    var page by mutableStateOf("pub")
        private set

    /** Was liegt wo noch? */
    var work by mutableStateOf<JSONObject?>(null)
        private set
    var lists by mutableIntStateOf(0)
    var talk by mutableIntStateOf(Store.get("kmn").toIntOrNull() ?: 0)

    fun go(k: String) {
        when (k) {
            "st" -> return Studio.enter()
        }
        if (Studio.open) Studio.leave()
        Play.min = true
        Store.area = "upload"
        page = k
    }

    fun home() {
        page = "pub"
    }

    suspend fun pull() {
        val j = Api.get("/api/upload/open", 10_000)
        if (j.optBoolean("ok")) work = j
    }

    /** Läuft gerade etwas auf dem Node? Dann öfter nachsehen. */
    val runs: Boolean
        get() {
            val j = work ?: return false
            val q = j.sub("queue")
            return j.optJSONObject("job") != null || listOf("yt", "ord", "rel").any { q.sub(it).optBoolean("on") } || j.sub("studio").sub("job").optString("state") == "läuft"
        }

    private fun left(k: String) = work?.sub("queue")?.sub(k)?.let { it.optInt("n") - it.optInt("done") } ?: 0

    /** Zahlen auf den Kacheln */
    fun count(k: String): Int = when (k) {
        "up" -> work?.sub("files")?.optInt("n") ?: 0
        "ve" -> work?.let { it.sub("ready").optInt("n") + it.sub("old").optInt("n") } ?: 0
        "od" -> left("ord")
        "st" -> work?.optInt("vids") ?: 0
        "sw" -> Own.projects().size
        "rt" -> left("yt") + Own.list.count { Own.missing(it) }
        "pl" -> Plan.notes.size + Own.list.count { it.release > System.currentTimeMillis() / 1000 }
        "pq" -> lists
        "bk" -> Own.list.size
        "km" -> talk
        else -> 0
    }

    /** Ein vorbereitetes Stück gleich im Formular öffnen */
    fun publish(sd: String) = work {
        val x = Api.get("/api/upload").list("mine").firstOrNull { it.optString("sd_hash") == sd && it.optBoolean("publishable") }
        go("ve")
        if (x != null) Pub.open(x)
    }

    /** Kommentare zählen, höchstens alle sechs Stunden */
    suspend fun comments() {
        val now = System.currentTimeMillis()
        if (Own.list.isEmpty() || now - (Store.get("kmat").toLongOrNull() ?: 0) < 21_600_000) return
        Store.put("kmat", now.toString())
        var n = 0
        var ok = false
        for (c in Own.list.take(25)) {
            if (!Store.visible) return
            try {
                val j = Api.get("/api/comments?claim_id=${c.claim}&page=1", 20_000)
                if (j.optBoolean("ok")) {
                    ok = true
                    n += j.list("items").size
                }
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
            }
        }
        if (ok) counted(n)
    }

    fun counted(n: Int) {
        talk = n
        Store.put("kmn", n.toString())
    }
}

val GOLD = Color(0xffd3a95f)
val ROSE = Color(0xffdd8781)

/** Zeile „Bezeichnung: Wert“, die bei Bedarf umbricht. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Say(k: String, v: String, bold: Boolean = false, c: Color = pal.fg, size: Float = 14f) = FlowRow(Modifier.padding(vertical = 2.dp)) {
    T(tr(k) + ": ", size, 400, pal.mut, raw = true, lh = size * 1.4f)
    T(v, size, if (bold) 600 else 400, c, raw = true, lh = size * 1.4f)
}

/** Auswahl über die ganze Breite. */
@Composable
fun Select(l: List<Pair<String, String>>, on: String, modifier: Modifier = Modifier, raw: Boolean = false, pick: (String) -> Unit) {
    val p = pal
    val r = RoundedCornerShape(12.dp)
    var at by remember { mutableStateOf(Rect.Zero) }
    Row(
        modifier.fillMaxWidth().clip(r).background(p.soft).border(1.dp, p.bd, r).onGloballyPositioned { at = it.boundsInRoot() }
            .tap { Pop.open(at, l.map { (k, n) -> Pop.I(n, raw = raw, on = k == on) { pick(k) } }) }.padding(14.dp, 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        T(l.firstOrNull { it.first == on }?.second ?: on, 15f, 400, modifier = Modifier.weight(1f), max = 1, raw = raw)
        Ic(Icons.down, 14.dp, p.fg, stroke = 2f)
    }
}

/** Knopf in Akzentfarbe mit Rahmen, sonst ruhig. */
@Composable
fun Pill2(s: String, quiet: Boolean = false, modifier: Modifier = Modifier, live: Boolean = true, on: () -> Unit) {
    val p = pal
    val r = RoundedCornerShape(16.dp)
    val c = (if (quiet) p.mut else p.ac).copy(alpha = if (live) 1f else .45f)
    T(s, 14f, 500, c, modifier.clip(r).background(if (quiet) Color.Transparent else p.glow).border(1.dp, if (quiet) p.bd else c, r).tap { if (live) on() }.padding(15.dp, 10.dp), max = 1)
}

/** Kosten einer Änderung, wie der Node sie nennt */
fun feeLine(j: JSONObject) = f8(j.optLong("fee")) + " (" + j.optString("rate") + " " + tr("Dewies/Byte") + ", " + tr(j.optString("fee_source")) + ")"

/** „Gesendet. Transaktion …“ mit Verweis auf den Block-Explorer */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Sent(before: String, id: String, after: String = "") {
    val c = LocalContext.current
    FlowRow(Modifier.padding(top = 10.dp)) {
        T(tr(before) + " ", 13.5f, 400, raw = true, lh = 19f)
        T(id.take(16) + "…", 13.5f, 500, pal.ac, Modifier.tap { link(c, Wal.tx(id)) }, raw = true, lh = 19f)
        if (after.isNotEmpty()) T(". " + tr(after), 13.5f, 400, raw = true, lh = 19f)
    }
}

const val LOST = "Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst."
suspend fun ask(path: String, o: JSONObject): JSONObject = Api.post(path, o.toString())

private val TILES = listOf(
    Triple("ve", "Vorbereitet", listOf("M4 12l5 5L20 6")),
    Triple("od", "Ordner", listOf("M3 6h6l2 2.5h10V19H3z")),
    Triple("st", "Studio", listOf("M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-10a2 2 0 0 1 2-2z", "M8 5v14M16 5v14M3 12h18")),
    Triple("sw", "Software", listOf("M12 3l8 4.5v9L12 21l-8-4.5v-9z", "M4 7.5l8 4.5 8-4.5M12 12v9")),
    Triple("rt", "Sichern", listOf("M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z", "M8.5 12l2.5 2.5 4.5-5")),
    Triple("pl", "Planung", listOf("M6 5h12a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2h-12a2 2 0 0 1-2-2v-11a2 2 0 0 1 2-2z", "M4 10h16M8 3v4M16 3v4")),
    Triple("pq", "Playlists", listOf("M4 6h12M4 11h12M4 16h7", "M15 14v6l5-3z")),
    Triple("bk", "Viele ändern", listOf("M4 20h4L19 9l-4-4L4 16z", "M13.5 6.5l4 4")),
    Triple("km", "Kommentare", listOf("M4 5h16v11H11l-5 4v-4H4z")),
    Triple("sx", "Statistik", listOf("M4 20h16M7 20v-7M12 20V5M17 20v-10")),
)
private val HOT = setOf("ve", "od", "rt")

@Composable
fun MakerScreen() {
    BackHandler(Make.page != "pub") { Make.home() }
    Poll(4_000) { if (Make.page == "pub" && (Make.runs || Make.work == null) || System.currentTimeMillis() / 1000 % 28 < 4) Make.pull() }
    key(Make.page) {
        if (Make.page == "pub") Home() else Page {
            T("‹ " + tr("Creator"), 15f, 500, pal.mut, Modifier.tap { Make.home() }.padding(top = 4.dp, end = 14.dp, bottom = 10.dp), raw = true)
            if (Make.page in setOf("rt", "yt", "sg")) Tabs(listOf("rt" to "Odysee", "yt" to "YouTube", "sg" to "Status"), Make.page, Modifier.padding(bottom = 4.dp)) { Make.go(it) }
            when (Make.page) {
                "up" -> UpPage()
                "ve" -> ReadyPage()
                "sx" -> StatPage()
                "pl" -> PlanPage()
                "pq" -> PlayPage()
                "bk" -> BulkPage()
                "km" -> TalkPage()
                "rt" -> OdyseePage()
                "yt" -> TubePage()
                "od" -> FolderPage()
                "sg" -> SafePage()
                "sw" -> SoftPage()
            }
        }
    }
}

private class Todo(val a: String, val b: String, val btn: String = "", val quiet: Boolean = false, val on: () -> Unit = {})

/** Was noch offen ist, mit dem nächsten Schritt */
private fun todo(j: JSONObject): List<Todo> {
    val l = ArrayList<Todo>()
    val s = j.sub("studio").optJSONObject("job")
    j.optJSONObject("job")?.let { l.add(Todo(it.optString("name"), tr("wird vorbereitet") + " · " + it.optInt("pct") + " %")) }
    if (s != null && s.optString("state") == "läuft") l.add(Todo(tr("Studio") + ": " + s.optString("out"), tr("wird erstellt") + " · " + s.optDouble("pct", 0.0).toInt() + " %", "Ansehen", true) { Make.go("st") })
    val r = j.sub("ready")
    val n = r.optInt("n")
    val open = "Bereit. Es fehlen nur noch Titel und Bestätigung."
    if (n == 1) r.list("first").firstOrNull()?.let { x -> l.add(Todo(x.optString("name"), tr(open), "Veröffentlichen") { Make.publish(x.optString("sd")) }) }
    else if (n > 1) l.add(Todo("$n " + tr("Dateien sind bereit"), tr("Es fehlen nur noch Titel und Bestätigung."), "Veröffentlichen") { Make.go("ve") })
    listOf(Triple("yt", "YouTube", "yt"), Triple("ord", "Ordner", "od"), Triple("rel", "Software", "sw")).forEach { (k, name, to) ->
        val q = j.sub("queue").sub(k)
        val on = q.optBoolean("on")
        if (q.optInt("n") - q.optInt("done") <= 0 && !on) return@forEach
        val f = q.optInt("fail")
        val b = listOf(if (on) tr(q.optString("msg").ifEmpty { "läuft" }) else tr("angehalten"), if (f > 0) "$f " + tr("mit Fehler") else "").filter { it.isNotEmpty() }.joinToString(" · ")
        l.add(Todo(tr(name) + ": ${q.optInt("done")} " + tr("von") + " ${q.optInt("n")} " + tr("veröffentlicht"), b, if (on) "Ansehen" else "Fortsetzen", on) { Make.go(to) })
    }
    val f = j.sub("files")
    val m = f.optInt("n")
    if (m > 0) l.add(Todo(if (m == 1) f.list("first").firstOrNull()?.optString("name").orEmpty() else "$m " + tr("Dateien liegen auf dem Node"), tr("Hochgeladen, aber noch nicht vorbereitet"), "Weiter") { Make.go("up") })
    val o = j.sub("old")
    val k = o.optInt("n")
    if (k > 0) l.add(Todo(if (k == 1) o.list("first").firstOrNull()?.optString("name").orEmpty() else "$k " + tr("alte Einträge"), tr("Aus einer älteren Version, lässt sich nicht mehr veröffentlichen"), "Aufräumen", true) { Make.go("ve") })
    return l
}

@Composable
private fun TodoRow(t: Todo) {
    val p = pal
    Column {
        Line()
        Row(Modifier.fillMaxWidth().padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f).padding(end = 12.dp)) {
                T(t.a, 14.5f, 600, lh = 19.5f, raw = true)
                T(t.b, 12.5f, 400, p.mut, Modifier.padding(top = 2.dp), lh = 17.5f, raw = true)
            }
            if (t.btn.isNotEmpty()) Pill2(t.btn, t.quiet, on = t.on)
        }
    }
}

@Composable
private fun Tile(k: String, name: String, icon: List<String>, modifier: Modifier) {
    val p = pal
    val r = RoundedCornerShape(14.dp)
    val n = Make.count(k)
    Row(modifier.heightIn(min = 50.dp).clip(r).background(p.card).border(1.dp, p.bd, r).tap { Make.go(k) }.padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Ic(icon, 20.dp, p.ac)
        T(name, 14.5f, 500, modifier = Modifier.weight(1f).padding(start = 10.dp), max = 1)
        if (n > 0) Num(n, k in HOT)
    }
}

@Composable
private fun Num(n: Int, hot: Boolean, edge: Boolean = false) {
    val p = pal
    T(
        if (n > 9999) "${n / 1000}k" else n.toString(), 13f, if (hot) 600 else 500, if (hot) p.ac else p.mut,
        Modifier.widthIn(min = 22.dp).clip(CircleShape).background(if (hot) p.glow else Color.Transparent).border(1.dp, if (edge) p.ac else Color.Transparent, CircleShape).padding(7.dp, 2.dp),
        align = TextAlign.Center, raw = true,
    )
}

/** Suche und Format in den eigenen Inhalten, bleiben beim Wechseln stehen */
private object Sel {
    var kind by mutableStateOf("")
    var find by mutableStateOf(false)
    var q by mutableStateOf("")
    var most by mutableIntStateOf(30)

    /** Eintrag, dessen Menü offen ist, und was darin gerade läuft: edit oder del */
    var open by mutableStateOf("")
    var form by mutableStateOf("")
}

@Composable
private fun Home() {
    val p = pal
    val s = rememberLazyListState()
    LaunchedEffect(Unit) {
        Own.load()
        try {
            Make.lists = Api.get("/api/lists").list("lists").count { it.optString("id") != "later" }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    LaunchedEffect(Own.at) { if (Own.at > 0) Make.comments() }
    val all = Own.list
    val reps = Own.reposts
    val info = Own.info.size
    val kinds = remember(all, info) { all.groupingBy { Own.kind(it) }.eachCount() }
    val have = Own.KINDS.filter { (k, _, _) -> if (k == "rep") reps.isNotEmpty() else (kinds[k] ?: 0) > 0 }
    if (Sel.kind.isNotEmpty() && have.none { it.first == Sel.kind }) Sel.kind = ""
    val q = Sel.q.trim().lowercase()
    val shown = remember(all, info, q, Sel.kind) {
        if (Sel.kind == "rep") emptyList() else all.filter { (q.isEmpty() || q in (it.title + " " + it.name).lowercase()) && (Sel.kind.isEmpty() || Own.kind(it) == Sel.kind) }
            .sortedWith(compareBy<Own.C> { if (it.waits) 0 else 1 }.thenByDescending { it.release }.thenByDescending { it.height })
    }
    val rr = remember(reps, info, q, Sel.kind) { if (Sel.kind.isNotEmpty() && Sel.kind != "rep") emptyList() else reps.filter { q.isEmpty() || q in (it.name + " " + Own.info[it.of]?.title.orEmpty()).lowercase() } }
    val cut = shown.take(Sel.most)
    LazyColumn(Modifier.fillMaxSize(), s, contentPadding = PaddingValues(Side, 10.dp, Side, 100.dp)) {
        item("up") {
            val r = RoundedCornerShape(14.dp)
            Row(
                Modifier.fillMaxWidth().heightIn(min = 52.dp).clip(r).background(p.glow).border(1.dp, p.ac, r).tap { Make.go("up"); Up.pick = true }.padding(horizontal = 12.dp),
                Arrangement.Center, Alignment.CenterVertically,
            ) {
                Ic(listOf("M12 16V4M7 9l5-5 5 5", "M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3"), 20.dp, p.ac)
                T("Video oder Datei hochladen", 15.5f, 600, p.ac, Modifier.padding(horizontal = 10.dp), max = 1)
                Make.count("up").let { if (it > 0) Num(it, true, true) }
            }
        }
        val t = Make.work?.let { todo(it) }.orEmpty()
        if (t.isNotEmpty()) {
            item("offen") { T("Noch offen", 13f, 600, p.mut, Modifier.padding(top = 18.dp, bottom = 6.dp)) }
            items(t) { TodoRow(it) }
        }
        items(TILES.chunked(2), key = { "k" + it[0].first }) { r ->
            Row(Modifier.padding(top = if (r[0].first == "ve") 14.dp else 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) { r.forEach { (k, n, i) -> Tile(k, n, i, Modifier.weight(1f)) } }
        }
        item("kopf") {
            Column {
                Row(Modifier.fillMaxWidth().padding(top = 30.dp).heightIn(min = 44.dp), verticalAlignment = Alignment.CenterVertically) {
                    T("Meine Inhalte", 20f, 600)
                    val n = all.size + reps.size
                    T(if (n > 0) nf(n) else "", 14f, 400, p.mut, Modifier.weight(1f).padding(start = 9.dp), raw = true)
                    if (n >= 8 || Sel.q.isNotEmpty()) Box(Modifier.size(44.dp).tap {
                        Sel.find = !Sel.find
                        if (!Sel.find) Sel.q = ""
                    }, Alignment.Center) { Ic(Icons.search, 20.dp, p.mut) }
                }
                if (Sel.find) Field(Sel.q, "In deinen Inhalten suchen …", Modifier.fillMaxWidth().padding(bottom = 6.dp), search = true) { Sel.q = it; Sel.most = 30; Sel.open = "" }
                if (have.size > 1) Chips(listOf(Triple("", "Alle", -1)) + have.map { (k, n, _) -> Triple(k, tr(n).replaceFirstChar { it.uppercase() }, if (k == "rep") reps.size else kinds[k] ?: 0) }, Sel.kind) {
                    Sel.kind = it
                    Sel.most = 30
                    Sel.open = ""
                }
                if (Own.note.isNotEmpty()) T(Own.note, 13f, 400, p.mut, Modifier.padding(vertical = 14.dp), lh = 19f, raw = true)
                if (all.isEmpty() && reps.isEmpty() && Own.note.isEmpty()) T(if (Own.at > 0) "Noch nichts veröffentlicht oder noch nicht bestätigt." else "Lädt …", 13f, 400, p.mut, Modifier.padding(vertical = 14.dp), lh = 19f)
                else if (shown.isEmpty() && rr.isEmpty() && all.isNotEmpty()) T("Nichts gefunden.", 13f, 400, p.mut, Modifier.padding(vertical = 14.dp))
            }
        }
        var mo = ""
        cut.forEach { c ->
            val m = Own.month(c.release)
            if (m != mo) {
                mo = m
                item("m$m" + c.claim) { T(m, 12.5f, 400, p.mut, Modifier.padding(top = 20.dp, bottom = 2.dp), raw = true) }
            }
            item(c.claim, "row") { Entry1(c, false) }
        }
        if (shown.size > Sel.most) item("mehr") { Btn(tr("Mehr zeigen") + " (" + nf(shown.size - Sel.most) + ")", Modifier.padding(top = 12.dp)) { Sel.most += 30 } }
        else if (rr.isNotEmpty()) {
            if (Sel.kind.isEmpty()) item("rep") { T("Reposts", 12.5f, 400, p.mut, Modifier.padding(top = 20.dp, bottom = 2.dp)) }
            items(rr, key = { "r" + it.claim }) { Entry1(it, true) }
        }
    }
}

/** Den Eintrag so öffnen, wie es zum Format passt */
private fun openIt(c: Own.C, k: String) {
    val i = Own.info[if (k == "rep") c.of else c.claim]
    if (i == null || i.sd.isEmpty()) return Store.say(if (k == "rep") "nicht erreichbar" else "Der Eintrag ist noch nicht im Netz lesbar. Versuche es nach der Bestätigung noch einmal.")
    val x = i.copy(local = Own.here(c) == true)
    if (k != "image") return Play.open(x)
    val l = Own.list.filter { Own.kind(it) == "image" }.mapNotNull { z -> Own.info[z.claim]?.takeIf { it.sd.isNotEmpty() }?.copy(local = Own.here(z) == true) }
    Pics.open(l.map { Pics.P(Files.url(it), it.head, it) }, l.indexOfFirst { it.claim == x.claim })
}

@Composable
private fun Entry1(c: Own.C, rep: Boolean) {
    val p = pal
    val ctx = LocalContext.current
    val i = Own.info[if (rep) c.of else c.claim]
    val k = if (rep) "rep" else Own.kind(c)
    val open = Sel.open == c.claim
    Column {
        Row(Modifier.fillMaxWidth().tap { openIt(c, k) }.padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.width(124.dp).aspectRatio(16 / 9f).clip(RoundedCornerShape(11.dp)).background(p.soft), Alignment.Center) {
                Ic(Own.KINDS.first { it.first == k }.third, 26.dp, p.ac.copy(alpha = .85f), stroke = 1.6f)
                thumbUrl(i?.thumb.orEmpty())?.let { AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
                val lab = when (k) {
                    "video", "audio" -> Fmt.dur(i?.duration ?: 0)
                    "post", "image", "rep" -> ""
                    else -> i?.file.orEmpty().substringAfterLast('.', "").uppercase().take(8)
                }
                if (lab.isNotEmpty()) T(lab, 11f, 400, Color(0xffeef1f4), Modifier.align(Alignment.BottomEnd).padding(6.dp).clip(RoundedCornerShape(5.dp)).background(Color(0xd1080a0d)).padding(6.dp, 1.dp), raw = true)
            }
            Column(Modifier.weight(1f).padding(start = 14.dp)) {
                T(if (rep) i?.title.orEmpty().ifEmpty { c.name } else c.head, 15f, 600, max = 2, lh = 20f, raw = true)
                val m = ArrayList<String>()
                price(c.fee).let { if (it.isNotEmpty()) m.add(it) }
                val n = if (rep) 0 else Own.views[i?.sd.orEmpty()]?.optLong("t") ?: 0
                if (n > 0) m.add(nf(n) + " " + tr(if (n == 1L) "Aufruf" else "Aufrufe"))
                if (rep) m.add(tr("Repost")) else if (k !in setOf("video", "audio", "post", "image") && c.size > 0) m.add(Fmt.size(c.size))
                if (c.release > 0) m.add((if (c.release > System.currentTimeMillis() / 1000) tr("Premiere am") + " " else "") + Own.day(c.release))
                T(m.joinToString(" · "), 12.5f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 18f, raw = true, coin = false)
                if (c.waits) Flag(if (c.changed) "Änderung wird bestätigt" else "wird bestätigt", GOLD)
                else if (!rep && Own.missing(c)) Flag(if (Own.partly(c)) "nicht vollständig auf deinem Node" else "fehlt auf deinem Node", ROSE)
            }
            Box(Modifier.size(40.dp, 48.dp).tap {
                Sel.open = if (open) "" else c.claim
                Sel.form = ""
            }, Alignment.Center) { Ic(Icons.more, 18.dp, p.mut, fill = true) }
        }
        if (!open) return@Column
        val r = RoundedCornerShape(14.dp)
        Column(Modifier.padding(bottom = 12.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r)) {
            val note = @Composable { s: String -> T(s, 12.5f, 400, p.mut, Modifier.padding(14.dp, 11.dp), lh = 18.5f, raw = true, coin = false); Line() }
            note(tr("Adresse") + ": " + c.name + " · " + tr("Einsatz") + " " + Fmt.lbc(c.bid) + if (c.size > 0) " · " + Fmt.size(c.size) else "")
            if (c.waits) note(tr("Ändern und Löschen geht, sobald der Eintrag bestätigt ist. Das dauert meist wenige Minuten."))
            if (!rep) {
                if (!c.waits) Act(EDIT, "Ändern") { Edit.start(c); Sel.form = "edit" }
                if (i != null && i.sd.isNotEmpty()) {
                    Act(Icons.share, "Teilen") { share(ctx, i) }
                    if (Own.missing(c)) Act(Icons.load, "Auf den Node laden") { Store.load(i) }
                }
                Act(listOf("M4 20h16M7 20v-7M12 20V5M17 20v-10"), "Statistik") { Make.go("sx") }
            }
            if (!c.waits) Act(Icons.bin, "Löschen", ROSE) { Del.start(c); Sel.form = "del" }
        }
        if (Sel.form == "edit" && Edit.c?.claim == c.claim) EditForm()
        if (Sel.form == "del" && Del.c?.claim == c.claim) DelForm()
    }
}

private val EDIT = listOf("M4 20h4L19 9l-4-4L4 16z", "M13.500 6.500l4 4")

@Composable
private fun Flag(s: String, c: Color) = Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
    Dot(c, 6.dp)
    T(s, 12f, 400, c, Modifier.padding(start = 6.dp), max = 1)
}

@Composable
private fun Act(icon: List<String>, s: String, c: Color = pal.fg, on: () -> Unit) {
    Row(Modifier.fillMaxWidth().heightIn(min = 48.dp).tap(on).padding(horizontal = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        Ic(icon, 20.dp, c, stroke = 1.6f)
        T(s, 14.5f, 500, c, Modifier.padding(start = 13.dp))
    }
    Line()
}

/** Preis eines Eintrags. Dollar-Preise stehen in Cent. */
fun price(f: JSONObject?): String = if (f == null) "" else if (f.optString("cur") == "USD") num(f.optLong("amount") / 100.0, 2) + " $"
else java.text.NumberFormat.getInstance(Fmt.loc).apply { maximumFractionDigits = 8 }.format(f.optLong("amount") / 1e8) + " " + f.optString("cur")

/** Titel, Beschreibung, Tags und Preis eines Eintrags ändern: erst Kosten prüfen, dann mit Passwort senden. */
object Edit {
    var c by mutableStateOf<Own.C?>(null)
        private set
    var title by mutableStateOf("")
    var desc by mutableStateOf("")
    var tags by mutableStateOf("")

    /** leer: kostenlos, lbc, alt: bisheriger Preis in anderer Währung bleibt stehen */
    var cur by mutableStateOf("")
    var amt by mutableStateOf("")
    var quote by mutableStateOf<JSONObject?>(null)
    var pw by mutableStateOf("")
    var msg by mutableStateOf("")
    var busy by mutableStateOf(false)
    var sent by mutableStateOf("")

    fun start(x: Own.C) {
        c = x
        title = x.title
        desc = x.desc
        tags = x.tags
        val f = x.fee
        cur = if (f == null) "" else if (f.optString("cur") == "LBC") "lbc" else "alt"
        amt = if (cur == "lbc") java.math.BigDecimal(f!!.optLong("amount")).movePointLeft(8).stripTrailingZeros().toPlainString() else ""
        sent = ""
        dirty()
        msg = ""
    }

    fun dirty() {
        quote = null
        pw = ""
    }

    /** Preis nur mitschicken, wenn er sich geändert hat */
    private fun fee(o: JSONObject): Boolean {
        val f = c?.fee
        if (cur == "alt") return false
        val a = amt.trim().replace(',', '.')
        if (f == null && cur.isEmpty() || f != null && f.optString("cur") == "LBC" && cur == "lbc" && a.toDoubleOrNull() == f.optLong("amount") / 1e8) return false
        o.put("fee_cur", cur).put("fee_amt", if (cur.isEmpty()) "" else a)
        return true
    }

    private fun body() = JSONObject().put("txid", c!!.txid).put("vout", c!!.vout).put("title", title).put("description", desc).put("tags", tags)

    fun newPrice(): String? = JSONObject().let { if (fee(it)) it.optString("fee_amt").ifEmpty { null }?.let { a -> "$a LBC" } ?: tr("Kostenlos") else null }

    fun go() {
        if (busy || c == null) return
        if (title.isBlank()) {
            msg = "Bitte einen Titel angeben"
            return
        }
        val q = quote
        if (q != null && pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return
        }
        busy = true
        msg = if (q == null) "prüfe …" else "signiere und sende …"
        work {
            try {
                val o = body()
                fee(o)
                if (q == null) {
                    val j = ask("/api/update/preview", o)
                    if (j.optBoolean("ok")) {
                        quote = j
                        msg = ""
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } else {
                    val j = ask("/api/update/send", o.put("pw", pw).put("expect_fee", q.optLong("fee")))
                    pw = ""
                    if (j.optBoolean("ok")) {
                        sent = j.optString("txid")
                        quote = null
                        msg = ""
                        Own.touched()
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                }
            } catch (e: Exception) {
                msg = if (q == null) "nicht erreichbar" else LOST
            } finally {
                busy = false
            }
        }
    }
}

/** Käufer zahlen direkt an die Wallet, mehr kann der Preis nicht leisten. */
const val PAYNOTE = "Käufer zahlen in LBC direkt an deine Wallet. Bezahlen ist Vertrauenssache: Die Daten liegen offen im Netz, wer technisch versiert ist, kommt auch ohne Kauf daran."

@Composable
private fun EditForm() = Card(Modifier.padding(bottom = 14.dp), 13.dp) {
    val e = Edit
    if (e.sent.isNotEmpty()) return@Card Sent("Gesendet. Transaktion", e.sent, "Die Änderung erscheint nach der Bestätigung.")
    T(if (german) "„${e.c?.head}“ ändern" else "Edit “${e.c?.head}”", 15f, 600, lh = 20f, raw = true)
    Field(e.title, "Titel", Modifier.padding(top = 9.dp).fillMaxWidth()) { e.title = it.take(200); e.dirty() }
    Field(e.desc, "Beschreibung", Modifier.padding(top = 9.dp).fillMaxWidth().heightIn(min = 96.dp), single = false) { e.desc = it.take(1500); e.dirty() }
    Field(e.tags, "Tags, durch Komma getrennt (höchstens 5)", Modifier.padding(top = 9.dp).fillMaxWidth()) { e.tags = it; e.dirty() }
    Price(e.cur, e.amt, e.c?.fee?.let { it.optString("cur") != "LBC" } == true) { c, a -> e.cur = c; e.amt = a; e.dirty() }
    e.quote?.let { q ->
        Column(Modifier.padding(top = 9.dp)) {
            Say("Adresse", q.optString("name"))
            e.newPrice()?.let { Say("Neuer Preis", it) }
            Say("Gebühr", feeLine(q))
            Say("Einsatz", tr("bleibt unverändert") + " (" + Fmt.lbc(q.optLong("bid")) + ")")
            Hint("Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.", Modifier.padding(top = 4.dp))
        }
        PwField(e.pw, { e.pw = it }, "Passwort zur Bestätigung", Modifier.padding(top = 9.dp).fillMaxWidth()) { e.go() }
    }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn(if (e.quote == null) "Kosten prüfen" else "Änderung senden", main = true, live = !e.busy) { e.go() }
        Btn("Abbrechen", Modifier.padding(start = 8.dp)) { Sel.form = "" }
    }
    if (e.msg.isNotEmpty()) Hint(e.msg, Modifier.padding(top = 2.dp, bottom = 4.dp))
}

/** Preis: kostenlos oder in LBC. old: Es gibt schon einen Preis in anderer Währung. */
@Composable
fun Price(cur: String, amt: String, old: Boolean = false, set: (String, String) -> Unit) {
    Row(Modifier.padding(top = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        val l = listOf("" to "Kostenlos", "lbc" to "Preis in LBC") + if (old) listOf("alt" to "Bisheriger Preis (nicht in LBC)") else emptyList()
        Select(l, cur, Modifier.weight(1f)) { set(it, amt) }
        if (cur == "lbc") Field(amt, "Betrag", Modifier.padding(start = 8.dp).width(110.dp), number = true) { set(cur, it) }
    }
    if (cur == "lbc") Hint(PAYNOTE, Modifier.padding(top = 6.dp))
}

/** Einen Eintrag aus dem Netz löschen: Der Einsatz kommt zurück. */
object Del {
    var c by mutableStateOf<Own.C?>(null)
        private set
    var quote by mutableStateOf<JSONObject?>(null)
        private set
    var pw by mutableStateOf("")
    var msg by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set
    var sent by mutableStateOf("")
        private set

    fun start(x: Own.C) {
        c = x
        quote = null
        pw = ""
        sent = ""
        msg = "prüfe …"
        work {
            msg = try {
                val j = ask("/api/abandon/preview", JSONObject().put("txid", x.txid).put("vout", x.vout))
                if (c !== x) return@work
                if (j.optBoolean("ok")) {
                    quote = j
                    ""
                } else j.optString("error").ifEmpty { "Fehler" }
            } catch (e: Exception) {
                "nicht erreichbar"
            }
        }
    }

    fun go() {
        val x = c ?: return
        val q = quote ?: return
        if (busy) return
        if (pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return
        }
        busy = true
        msg = "signiere und sende …"
        work {
            try {
                val j = ask("/api/abandon/send", JSONObject().put("pw", pw).put("txid", x.txid).put("vout", x.vout).put("expect_amount", q.optLong("amount")).put("expect_fee", q.optLong("fee")))
                pw = ""
                if (j.optBoolean("ok")) {
                    sent = j.optString("txid")
                    msg = ""
                    Own.touched()
                } else msg = j.optString("error").ifEmpty { "Fehler" }
            } catch (e: Exception) {
                msg = LOST
            } finally {
                busy = false
            }
        }
    }
}

@Composable
fun DelBody(cancel: () -> Unit) {
    val d = Del
    if (d.sent.isNotEmpty()) return Sent("Gesendet. Transaktion", d.sent, "Der Eintrag verschwindet nach der Bestätigung.")
    val q = d.quote ?: return Hint(d.msg)
    val n = q.optString("title").ifEmpty { q.optString("name") }
    T(if (german) "„$n“ löschen?" else "Delete “$n”?", 15f, 600, lh = 20f, raw = true)
    Column(Modifier.padding(top = 6.dp)) {
        Say("Adresse", q.optString("name"))
        Say("Einsatz zurück", f8(q.optLong("amount")))
        Say("Gebühr", feeLine(q))
        Hint("Der Eintrag verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Wer ihn schon geladen hat, behält seine Kopie.", Modifier.padding(top = 6.dp))
    }
    PwField(d.pw, { d.pw = it }, "Passwort zur Bestätigung", Modifier.padding(top = 10.dp).fillMaxWidth()) { d.go() }
    Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        T("Endgültig löschen", 14.5f, 500, Color.White, Modifier.clip(RoundedCornerShape(10.dp)).background(BAD.copy(alpha = if (d.busy) .5f else 1f)).tap { d.go() }.padding(13.dp, 11.dp))
        Btn("Abbrechen", Modifier.padding(start = 8.dp), on = cancel)
    }
    if (d.msg.isNotEmpty()) Hint(d.msg, Modifier.padding(top = 6.dp))
}

@Composable
private fun DelForm() = Card(Modifier.padding(bottom = 14.dp), 13.dp) { DelBody { Sel.form = "" } }

/** Kopf eines Bereichs mit kurzer Erklärung */
@Composable
fun ColumnScope.Lead(title: String, s: String = "") {
    Sec(title, 8.dp)
    if (s.isNotEmpty()) Hint(s, Modifier.padding(bottom = 4.dp))
}
