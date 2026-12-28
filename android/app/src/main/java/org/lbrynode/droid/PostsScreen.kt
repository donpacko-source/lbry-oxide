package org.lbrynode.droid

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import coil.compose.AsyncImagePainter
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.text.DateFormat
import java.util.Date

private val GREEN = Color(0xff3aa76d)
private val RED = Color(0xffe5486a)
private val WORDS = Regex("#[\\p{L}\\p{N}_]{1,40}|@[\\p{L}\\p{N}_.\\-]{1,40}")
private val LBRY = Regex("lbry://\\S{3,300}")
private val HEX = Regex("[0-9a-f]{40}")

private fun num(n: Int): String = when {
    n < 1_000 -> "$n"
    n < 1_000_000 -> String.format(Fmt.loc, if (n < 10_000) "%.1f" else "%.0f", n / 1e3).removeSuffix(",0").removeSuffix(".0") + if (german) " Tsd." else "k"
    else -> String.format(Fmt.loc, "%.1f", n / 1e6).removeSuffix(",0").removeSuffix(".0") + if (german) " Mio." else "m"
}

/** Text eines Beitrags: #Themen und @Kanäle lassen sich antippen. */
@Composable
private fun Rich(s: String, modifier: Modifier = Modifier, size: Float = 15f, max: Int = Int.MAX_VALUE) {
    val p = pal
    BasicText(
        remember(s, p.ac) {
            buildAnnotatedString {
                var i = 0
                for (m in WORDS.findAll(s)) {
                    append(s.substring(i, m.range.first))
                    withLink(LinkAnnotation.Clickable(m.value, TextLinkStyles(SpanStyle(color = p.ac))) { Posts.find(m.value) }) { append(m.value) }
                    i = m.range.last + 1
                }
                append(s.substring(i))
            }
        },
        modifier, style = look(size, 400, p.fg, lh = size * 1.5f), maxLines = max,
    )
}

@Composable
private fun Pill(d: List<String>, n: Int, on: Boolean, color: Color, count: (() -> Unit)? = null, act: () -> Unit) {
    val p = pal
    val c = if (on) color else p.mut
    Row(
        Modifier.height(34.dp).clip(CircleShape).background(if (on) color.copy(alpha = .12f) else Color.Transparent).border(1.dp, if (on) color.copy(alpha = .8f) else p.bd, CircleShape).tap(act).padding(horizontal = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Ic(d, 17.dp, c, stroke = 1.9f, fill = on && color == RED)
        if (n > 0) T(num(n), 13f, 500, c, Modifier.padding(start = 6.dp).tap { (count ?: act)() }, raw = true)
    }
}

private val BARS = listOf("M18 20V10", "M12 20V4", "M6 20v-6")

@Composable
private fun PostImage(h: String, small: Boolean = false) {
    val p = pal
    var n by remember(h) { mutableIntStateOf(0) }
    var bad by remember(h) { mutableStateOf(false) }
    val u = "${Api.BASE}/api/feed/img?h=$h"
    if (bad) {
        LaunchedEffect(n) {
            if (n < 3) {
                delay(8_000)
                n++
                bad = false
            }
        }
        Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            T("Bild wird von Nachbarn geladen …", 13f, 400, p.mut, Modifier.weight(1f, false))
            T("Erneut versuchen", 13f, 500, p.ac, Modifier.tap { n++; bad = false }.padding(10.dp, 6.dp))
        }
    } else AsyncImage(
        if (n == 0) u else "$u&n=$n", null,
        Modifier.padding(top = 8.dp).fillMaxWidth().heightIn(max = if (small) 160.dp else 420.dp).clip(RoundedCornerShape(12.dp)).background(p.soft).tap { Pics.open(listOf(Pics.P(u, "")), 0) },
        contentScale = ContentScale.Fit, onState = { if (it is AsyncImagePainter.State.Error) bad = true },
    )
}

/** Vorschau mit Abspielknopf. Das Video läuft gleich hier, „Größer“ öffnet den Player. */
@Composable
private fun Clip(id: String, x: Item?, modifier: Modifier, radius: Int, else_: () -> Unit) {
    val p = pal
    val on = Posts.play == id && Play.item != null
    Box(modifier.clip(RoundedCornerShape(radius.dp)).background(Color(0xff07131b)), Alignment.Center) {
        if (on) {
            DisposableEffect(id) {
                onDispose {
                    if (Posts.play == id) {
                        Posts.play = ""
                        Play.pause()
                    }
                }
            }
            Video(Modifier.fillMaxSize(), true)
            Row(Modifier.align(Alignment.TopEnd).padding(6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                T("⤢ " + tr("Größer"), 12.5f, 500, Color.White, Modifier.background(Color(0xb3041014), CircleShape).tap { Posts.play = ""; Play.min = false }.padding(11.dp, 6.dp), raw = true)
                T("✕", 12.5f, 500, Color.White, Modifier.background(Color(0xb3041014), CircleShape).tap { Posts.play = ""; Play.close() }.padding(10.dp, 6.dp))
            }
            return@Box
        }
        x?.let { thumbUrl(it.thumb) }?.let { AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
        Box(Modifier.fillMaxSize().tap {
            if (x == null || x.sd.isEmpty()) return@tap else_()
            if (Play.other(x)) return@tap
            Play.open(x)
            Play.min = true
            Posts.play = id
        })
        val s = if (radius > 11) 46 else 32
        Box(Modifier.size(s.dp).background(Color(0xa6041014), CircleShape), Alignment.Center) { Ic(Icons.play, (s * .4f).dp, Color.White, Modifier.padding(start = 2.dp), fill = true) }
        if (x != null && x.duration > 0) T(Fmt.dur(x.duration), 12f, 700, Color.White, Modifier.align(Alignment.BottomEnd).padding(8.dp).background(Color(0xb8000000), RoundedCornerShape(6.dp)).padding(6.dp, 2.dp), raw = true)
        if (x != null && x.local) T("Auf deinem Node", 11f, 600, Color.White, Modifier.align(Alignment.TopStart).padding(8.dp).background(Color(0xb3041014), CircleShape).padding(8.dp, 3.dp))
        if (x != null && x.fee) T("kostet LBC", 11f, 700, Color.White, Modifier.align(Alignment.TopEnd).padding(8.dp).background(Color(0xc7041014), CircleShape).padding(8.dp, 4.dp))
    }
}

@Composable
private fun Frame(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val p = pal
    val r = RoundedCornerShape(14.dp)
    Box(modifier.fillMaxWidth().padding(bottom = 9.dp).clip(r).background(p.card).border(1.dp, p.bd, r).padding(12.dp)) { content() }
}

@Composable
private fun Face(p: Posts.P, size: Int = 38) {
    LaunchedEffect(p.ch) { Chans.want(p.ch, p.name) }
    Avatar(p.name, size.dp, Chans.img[p.ch], Modifier.tap { if (p.ch.isNotEmpty()) Store.channel(p.ch, p.name) })
}

/** Ein Beitrag. open: Antippen öffnet ihn. vid: Videokarte zeigen. */
@Composable
fun PostCard(v: Posts.V, open: Boolean = true, vid: Boolean = true) {
    val p = pal
    val ctx = LocalContext.current
    val m = v.main
    val go = { if (open) Posts.detail(v) }
    Frame {
        Row(Modifier.fillMaxWidth()) {
            Face(m)
            Column(Modifier.weight(1f).padding(start = 10.dp)) {
                if (v.post.k == "repost") {
                    T("↻ ${v.post.name} " + tr("hat geteilt"), 12.5f, 400, p.mut, Modifier.padding(bottom = 4.dp), max = 1, raw = true)
                    if (v.target == null) {
                        T("Der geteilte Beitrag ist noch nicht auf diesem Node.", 13f, 400, p.mut, lh = 19f)
                        return@Column
                    }
                }
                Row(verticalAlignment = Alignment.CenterVertically) {
                    T(m.name, 15f, 700, max = 1, raw = true, modifier = Modifier.weight(1f, false).tap { if (m.ch.isNotEmpty()) Store.channel(m.ch, m.name) })
                    T(" · " + Fmt.ago(m.ts), 12.5f, 400, p.mut, Modifier.tap(go), max = 1, raw = true)
                }
                val clip = m.vid.isNotEmpty() && vid
                val url = LBRY.find(m.t)?.value
                val text = if (clip && url != null) m.t.replace(Regex("(?:^|\\n)▶[^\\n]*"), "").replace(Regex("(?:^|\\n)[ \\t]*lbry://\\S+"), "").trim() else m.t
                if (text.isNotEmpty() || m.img.isEmpty() && !clip) Rich(text, Modifier.fillMaxWidth().padding(top = 4.dp).tap(go))
                if (m.img.isNotEmpty()) PostImage(m.img)
                if (clip) {
                    val name = Regex("(?:^|\\n)▶\\s*([^\\n]{1,200})").find(m.t)?.groupValues?.get(1)?.trim().orEmpty()
                    val key = url ?: "id:" + m.vid
                    if (url != null || HEX.matches(m.vid)) {
                        LaunchedEffect(key) { Posts.clip(key) }
                        val x = Posts.clips[key]
                        val talk = { Posts.discuss(Posts.Th(m.vid, name.ifEmpty { x?.head.orEmpty() }, x?.channel.orEmpty(), x?.thumb.orEmpty())) }
                        val r = RoundedCornerShape(12.dp)
                        Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(r).border(1.dp, p.bd, r)) {
                            Clip(v.post.id, x, Modifier.fillMaxWidth().aspectRatio(16 / 9f), 0, talk)
                            Column(Modifier.padding(12.dp, 10.dp)) {
                                T(name.ifEmpty { x?.head ?: tr("Zu einem Video") }, 14f, 600, lh = 18.5f, max = 2, raw = true)
                                Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                                    T(url?.removePrefix("lbry://")?.substringBefore('#') ?: x?.channel?.let { "@$it" }.orEmpty(), 12.5f, 400, p.mut, Modifier.weight(1f), max = 1, raw = true)
                                    T("Diskussion", 12.5f, 500, p.ac, Modifier.tap(talk).padding(4.dp))
                                }
                            }
                        }
                    } else T("▶ " + name.ifEmpty { tr("Zu einem Video") } + " · " + tr("Diskussion"), 13f, 500, p.ac, Modifier.tap { Posts.discuss(Posts.Th(m.vid, name, "", "")) }.padding(vertical = 6.dp), max = 1, raw = true)
                }
                if (v.post.k == "quote" && v.target != null) {
                    val q = v.target
                    val r = RoundedCornerShape(12.dp)
                    Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(r).border(1.dp, p.bd, r).padding(11.dp, 9.dp)) {
                        T(q.name + " · " + Fmt.ago(q.ts), 12.5f, 600, p.mut, max = 1, raw = true)
                        Rich(q.t, Modifier.padding(top = 4.dp), 14f)
                        if (q.img.isNotEmpty()) PostImage(q.img, true)
                    }
                }
                Row(Modifier.fillMaxWidth().padding(top = 10.dp), Arrangement.SpaceBetween) {
                    val see = { Posts.reacts = v }
                    Pill(Icons.msg, v.replies, false, p.ac, see) { if (Posts.may()) Posts.write = Posts.Draft("reply", m.id, m.name + ": " + m.t.take(160)) }
                    var at by remember { mutableStateOf(Rect.Zero) }
                    Box(Modifier.onGloballyPositioned { at = it.boundsInRoot() }) {
                        Pill(Icons.repost, v.reposts, v.shared, p.ac, see) {
                            Pop.open(at, listOf(Pop.I("Teilen") { Posts.share(v) }, Pop.I("Mit Kommentar") { if (Posts.may()) Posts.write = Posts.Draft("quote", m.id, m.name + ": " + m.t.take(160)) }))
                        }
                    }
                    Pill(Icons.heart, v.likes, v.liked, RED, see) { Posts.like(v) }
                    Pill(BARS, v.views, false, p.ac, {}) {}
                    var am by remember { mutableStateOf(Rect.Zero) }
                    Box(Modifier.onGloballyPositioned { am = it.boundsInRoot() }) {
                        Pill(Icons.out, 0, false, p.ac) {
                            Pop.open(am, buildList {
                                val to = if (HEX.matches(m.vid)) m.vid else m.ch
                                if (HEX.matches(to)) add(Pop.I("Unterstützen") { Tip.open("", to, if (m.vid.isEmpty()) m.name else "") })
                                add(Pop.I(if (url != null) "Adresse kopieren" else "Text kopieren") { copy(ctx, url ?: (m.t + "\n— " + m.name), "Kopiert") })
                                add(Pop.I(if (Posts.has(m.id)) "Gespeichert · entfernen" else "Speichern") { Posts.mark(v) })
                                if (v.mine) add(Pop.I("Löschen", danger = true) { Posts.delete(v) })
                            })
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ChainCard(c: Posts.Card) {
    val p = pal
    val x = c.item
    val big = c.why == "new"
    val talk = { Posts.thread(x) }
    val lbc = { n: Long -> java.text.NumberFormat.getInstance(Fmt.loc).apply { maximumFractionDigits = if (n < 1_000_000_000) 2 else 0 }.format(n / 1e8) + " LBC" }
    Frame {
        Column {
            Row(Modifier.padding(bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                if (c.why == "sup") {
                    T("+" + lbc(c.add), 14f, 700, GREEN, raw = true)
                    T("Unterstützung", 13f, 400, p.mut, Modifier.padding(start = 9.dp))
                } else T(mapOf("new" to "Neues Video", "trend" to "Im Trend", "top" to "Viel unterstützt")[c.why].orEmpty(), 14f, 600)
                if (c.ts > 0 && (big || c.why == "sup")) T(Fmt.ago(c.ts), 13f, 400, p.mut, Modifier.padding(start = 9.dp), raw = true)
                Box(Modifier.weight(1f))
                T("Chain", 11f, 400, p.mut, Modifier.border(1.dp, p.bd, RoundedCornerShape(6.dp)).padding(8.dp, 3.dp))
            }
            val name: @Composable (Modifier) -> Unit = { m ->
                Column(m) {
                    T(x.head, 15f, 600, lh = 20f, max = 2, raw = true, modifier = Modifier.tap { Play.open(x) })
                    Row(Modifier.padding(top = 4.dp)) {
                        if (x.channel.isNotEmpty()) T("@" + x.channel, 13f, 400, p.mut, Modifier.weight(1f, false).tap { Store.channel(x.channelId, x.channel) }, max = 1, raw = true)
                        if (!big && c.sum > 0) T((if (x.channel.isNotEmpty()) " · " else "") + tr("gesamt") + " " + lbc(c.sum), 13f, 400, p.mut, max = 1, raw = true)
                    }
                    if (Posts.enabled == true) T("Diskussion", 13f, 400, p.mut, Modifier.tap(talk).padding(top = 9.dp, bottom = 3.dp))
                }
            }
            if (big) {
                Clip("c" + x.claim, x, Modifier.fillMaxWidth().aspectRatio(16 / 9f), 12, talk)
                name(Modifier.padding(top = 9.dp))
            } else Row {
                Clip("c" + x.claim, x, Modifier.width(140.dp).aspectRatio(16 / 9f), 10, talk)
                name(Modifier.weight(1f).padding(start = 12.dp))
            }
        }
    }
}

/** Platz für den Mini-Player, damit er weder das Eingabefeld noch den Plus-Knopf verdeckt. */
private val lift get() = if (Play.item != null && Play.min && Posts.play.isEmpty()) 84.dp else 0.dp

@Composable
fun PostsScreen() {
    val p = pal
    val s = rememberLazyListState()
    BackHandler {
        when {
            Posts.stack.isNotEmpty() -> Posts.back()
            Posts.query.isNotEmpty() || Posts.seek -> Posts.find("").also { Posts.seek = false }
            else -> openArea("abos")
        }
    }
    LaunchedEffect(Store.ready) { if (Store.ready) Posts.watch() }
    DisposableEffect(Unit) { onDispose { Posts.rest() } }
    LaunchedEffect(Posts.stack.size, Posts.mode) { s.scrollToItem(0) }
    val on = Posts.enabled == true
    Box(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            Top()
            if (Posts.mode == "welt" && on && Posts.stack.isEmpty()) return@Column World()
            LazyColumn(Modifier.weight(1f).fillMaxWidth(), s, contentPadding = PaddingValues(Side, 8.dp, Side, 90.dp)) {
                val top = Posts.stack.lastOrNull()
                if (top is Posts.V) return@LazyColumn detail(top)
                if (top is Posts.Th) return@LazyColumn thread(top)
                item("live") { LiveStrip() }
                if (Posts.enabled == false) item("off") { Off() }
                if (Posts.mode == "trade" && on) return@LazyColumn trade()
                if (Posts.mode != "saved" && Posts.items.isNotEmpty()) item("strip") { Strip() }
                if (Posts.fresh > 0) item("fresh") {
                    Box(Modifier.fillMaxWidth().padding(bottom = 9.dp), Alignment.Center) {
                        T("${Posts.fresh} " + tr(if (Posts.fresh == 1) "neuer Beitrag" else "neue Beiträge"), 13f, 600, Color(0xff04110f), Modifier.clip(CircleShape).background(p.ac).tap { Posts.load(true) }.padding(16.dp, 8.dp), raw = true)
                    }
                }
                // In „Entdecken“ steht nach je drei Beiträgen eine Karte aus der Blockchain, am Ende wird auf zwölf aufgefüllt
                val cards = if (Posts.mode == "all" && Posts.query.isEmpty()) Posts.cards else emptyList()
                val rows = ArrayList<Any>()
                var k = 0
                Posts.items.forEachIndexed { i, v ->
                    rows.add(v)
                    if (i % 3 == 2 && k < cards.size) rows.add(cards[k++])
                }
                val max = if (Posts.items.isEmpty()) cards.size else maxOf(12, k)
                while (k < cards.size && k < max) rows.add(cards[k++])
                items(rows, key = { if (it is Posts.V) it.post.id else "k" + (it as Posts.Card).item.claim + it.why }) { if (it is Posts.V) PostCard(it) else ChainCard(it as Posts.Card) }
                item("end") {
                    Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
                        if (Posts.mode == "all" && Posts.query.isEmpty() && cards.isEmpty() && Posts.cardMsg.isNotEmpty()) T(Posts.cardMsg, 13f, 400, p.mut, Modifier.padding(10.dp), lh = 19f, raw = true)
                        else if (Posts.loaded && rows.isEmpty() && (on || Posts.mode == "saved")) {
                            T(
                                if (Posts.mode == "saved") "Noch nichts gespeichert. Tippe bei einem Beitrag auf Teilen und dann auf „Speichern“." else if (Posts.query.isNotEmpty()) "Keine Treffer."
                                else "Noch keine Beiträge. Folge Kanälen im Tab Abos oder schreibe den ersten Beitrag.", 13.5f, 400, p.mut, Modifier.padding(4.dp, 18.dp), lh = 20f,
                            )
                            if (Posts.mode == "follow" && Posts.query.isEmpty()) T("Entdecken ansehen", 14f, 500, p.ac, Modifier.tap { Posts.open("all") }.padding(12.dp))
                        } else if (Posts.busy && rows.isEmpty()) T("lade …", 13.5f, 400, p.mut, Modifier.padding(18.dp))
                        if (Posts.more && Posts.items.isNotEmpty()) T("Ältere laden", 14f, 400, p.mut, Modifier.tap { if (!Posts.busy) Posts.load(false) }.padding(14.dp))
                    }
                }
            }
        }
        if (on && Posts.mode != "trade" && !(Posts.mode == "welt" && Posts.stack.isEmpty())) Box(
            Modifier.align(Alignment.BottomEnd).padding(bottom = lift).padding(18.dp).size(52.dp).clip(CircleShape).background(if (p.dark) Color(0xff0f1115) else Color.White).border(1.dp, p.bd, CircleShape)
                .tap { if (Posts.may()) Posts.write = Posts.Draft("post") },
            Alignment.Center,
        ) { Ic(listOf("M12 5v14M5 12h14"), 24.dp, p.fg, stroke = 2.2f) }
    }
}

@Composable
private fun Top() {
    val p = pal
    Row(Modifier.fillMaxWidth().padding(start = Side, end = 6.dp, top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (!p.kl) T("Feed", 20f, 700)
        val on = Posts.enabled == true
        Row(Modifier.weight(1f).padding(start = 9.dp), verticalAlignment = Alignment.CenterVertically) {
            if (on) {
                Box(Modifier.size(7.dp).background(if (Posts.near > 0) GREEN else p.mut, CircleShape))
                T(
                    if (Posts.near > 0) tr("Live mit") + " ${Posts.near} " + tr(if (Posts.near == 1) "Nachbar" else "Nachbarn") else tr(if (Posts.running) "Suche Nachbarn …" else "Feed startet …"),
                    12.5f, 400, if (Posts.near > 0) GREEN else p.mut, Modifier.padding(start = 6.dp), max = 1, raw = true,
                )
            }
        }
        val b = Modifier.padding(10.dp, 8.dp)
        T("i", 14f, 700, p.mut, Modifier.tap { Posts.sheet = "info" }.then(b))
        Box(Modifier.tap { Posts.sheet = "mod" }.then(b)) { Ic(listOf("M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6z"), 17.dp, p.mut) }
        Row(Modifier.tap { Air.show() }.then(b), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(10.dp).background(Color(0xffe5484d), CircleShape))
            T("Live", 14f, 400, p.mut, Modifier.padding(start = 5.dp))
        }
        Box(Modifier.tap { if (Posts.seek && Posts.query.isNotEmpty()) Posts.find("") else Posts.seek = !Posts.seek }.then(b)) { Ic(Icons.search, 18.dp, p.mut, stroke = 2f) }
    }
    if (Posts.seek) {
        var q by remember { mutableStateOf(Posts.query) }
        LaunchedEffect(Posts.query) { q = Posts.query }
        Row(Modifier.padding(Side, 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Field(q, "Suchen: #Hashtag, @Kanal oder Text", Modifier.weight(1f), search = true, done = { Posts.find(q) }) { q = it.take(60) }
            T("Beenden", 14f, 400, p.mut, Modifier.tap { Posts.find(""); Posts.seek = false }.padding(start = 12.dp, top = 12.dp, bottom = 12.dp))
        }
    }
    if (Posts.stack.isNotEmpty()) return
    if (p.kl) return Row(Modifier.padding(Side, 6.dp, Side, 8.dp)) {
        KChoice(listOf("follow" to "Folge ich", "all" to "Entdecken", "trade" to "Handel", "welt" to "Welt", "saved" to "Gespeichert"), Posts.mode, Modifier.weight(1f), wide = true) { Posts.open(it) }
    }
    Row(
        Modifier.padding(horizontal = 8.dp).padding(top = 6.dp).fillMaxWidth().drawBehind { drawRect(p.bd, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }.horizontalScroll(rememberScrollState()),
        Arrangement.SpaceBetween,
    ) {
        listOf("follow" to "Folge ich", "all" to "Entdecken", "trade" to "Handel", "welt" to "Welt", "saved" to "Gespeichert").forEach { (k, n) ->
            val on = Posts.mode == k
            T(
                n, 14.5f, 500, if (on) p.fg else p.mut,
                Modifier.tap { Posts.open(k) }.drawBehind { if (on) drawRect(p.ac, Offset(0f, size.height - 2.dp.toPx()), Size(size.width, 2.dp.toPx())) }.padding(11.dp, 11.dp),
            )
        }
    }
}

@Composable
private fun Strip() {
    val p = pal
    val now = System.currentTimeMillis() / 1000
    val l = remember(Posts.items.size, Posts.items.firstOrNull()?.post?.id) { Posts.active() to Posts.tags() }
    Column(Modifier.padding(bottom = 9.dp)) {
        if (l.first.isNotEmpty()) Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            l.first.forEach { x ->
                LaunchedEffect(x.ch) { Chans.want(x.ch, x.name) }
                Column(Modifier.width(58.dp).tap { if (x.ch.isNotEmpty()) Store.channel(x.ch, x.name) }, horizontalAlignment = Alignment.CenterHorizontally) {
                    Box(Modifier.size(48.dp).border(2.dp, if (now - x.ts < 10_800) p.ac else p.bd, CircleShape), Alignment.Center) { Avatar(x.name, 40.dp, Chans.img[x.ch]) }
                    T(x.name.take(9), 11f, 400, p.mut, Modifier.padding(top = 5.dp), max = 1, raw = true)
                }
            }
        }
        if (l.second.isNotEmpty()) Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            l.second.forEach { t ->
                val on = Posts.query.lowercase() == t
                T(t, 13f, 500, p.ac, Modifier.clip(CircleShape).background(p.ac.copy(alpha = if (on) .28f else .12f)).tap { Posts.find(if (on) "" else t) }.padding(11.dp, 5.dp), raw = true)
            }
        }
    }
}

@Composable
private fun LiveStrip() {
    if (Posts.live.isEmpty()) return
    val p = pal
    val l = Posts.live.filter { it.follow || Posts.strangers }
    val hid = Posts.live.size - l.size
    Column(Modifier.padding(bottom = 9.dp)) {
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            l.forEach { x ->
                val go = { Watch.ask(x) }
                Column(Modifier.width(66.dp).tap(go), horizontalAlignment = Alignment.CenterHorizontally) {
                    Box(Modifier.size(52.dp).border(2.dp, Color(0xffe5484d), CircleShape), Alignment.Center) {
                        Avatar(x.name, 44.dp, Chans.img[x.ch])
                        if (x.mature) T("18+", 9f, 700, Color.White, Modifier.align(Alignment.BottomEnd).background(Color(0xffe5484d), CircleShape).padding(4.dp, 1.dp))
                    }
                    T(x.name, 11f, 500, modifier = Modifier.padding(top = 5.dp), max = 1, raw = true)
                    T("Live" + if (x.watching > 0) " · ${x.watching}" else "", 11f, 400, Color(0xffe5484d), max = 1, raw = true)
                    T("⋯", 14f, 700, p.mut, Modifier.tap { Posts.block = Posts.Msg(x.ch, x.name, x.title) }.padding(10.dp, 2.dp))
                }
            }
        }
        if (hid > 0) Row(verticalAlignment = Alignment.CenterVertically) {
            T("$hid " + tr("Stream(s) von Kanälen, denen du nicht folgst, ausgeblendet"), 12.5f, 400, p.mut, Modifier.weight(1f), lh = 17f, raw = true)
            T("Anzeigen", 13f, 500, p.ac, Modifier.tap { Posts.showStrangers() }.padding(10.dp, 8.dp))
        }
    }
}

@Composable
private fun Off() {
    val p = pal
    Frame {
        Column {
            T("Der Feed ist ausgeschaltet", 15f, 700)
            T(
                "Kurze Beiträge von Kanälen, von Node zu Node, ohne zentralen Server. Zum Verbindungsaufbau nutzt iroh standardmäßig Hilfsserver von n0 (Relay und Adressverzeichnis). Sie können den Inhalt nicht lesen, sehen aber deine IP-Adresse. Nachbarn, mit denen dein Node direkt verbunden ist, sehen sie ebenfalls. Der Feed nutzt die iroh-Verbindung deines Nodes (bei Brücke oder Seeder dieselbe ID). Dein Kanal signiert jeden Beitrag.",
                13f, 400, p.mut, Modifier.padding(top = 7.dp), lh = 19.5f,
            )
            T("Feed einschalten", 14f, 600, p.ac, Modifier.tap { Posts.turnOn() }.padding(vertical = 12.dp))
        }
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.backRow() = item("back") {
    T("← " + tr("Zurück"), 14f, 400, pal.mut, Modifier.tap { Posts.back() }.padding(10.dp, 10.dp), raw = true)
}

private fun androidx.compose.foundation.lazy.LazyListScope.detail(v0: Posts.V) {
    backRow()
    items(Posts.above, key = { "a" + it.post.id }) { Box(Modifier.padding(start = 6.dp)) { PostCard(it) } }
    item("post") { PostCard(v0, open = false) }
    item("way") {
        val p = pal
        val x = v0.post
        Frame {
            Column {
                T("Weg des Beitrags", 13f, 700, modifier = Modifier.padding(bottom = 3.dp))
                listOf(
                    tr("Signatur deines Nodes geprüft: der Beitrag stammt vom Schlüssel des Kanals"), tr("Kanal im Netz bestätigt (Kanal-ID)") + ": " + x.ch.take(8) + "…",
                    tr("Inhalt unverändert: die ID passt zum Text") + ": " + x.id.take(8) + "…",
                ).forEach { T("✓ $it", 13f, 400, GREEN, Modifier.padding(top = 5.dp), lh = 18.5f, raw = true) }
                T(DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT, Fmt.loc).format(Date(x.ts * 1000)), 13f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
                if (v0.views > 0) T(if (german) "Von deinem Node an ${v0.views} Nachbarn ausgeliefert" else "Delivered by your node to ${v0.views} neighbors", 13f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
            }
        }
        T("Antworten", 14f, 500, modifier = Modifier.tap { if (Posts.may()) Posts.write = Posts.Draft("reply", v0.main.id, v0.main.name + ": " + v0.main.t.take(160)) }.padding(10.dp, 10.dp))
    }
    replies()
}

private fun androidx.compose.foundation.lazy.LazyListScope.replies(vid: Boolean = true) =
    items(Posts.replies, key = { (v, d) -> v.post.id + if (d < 0) "+" else "" }) { (v, d) ->
        if (d < 0) T("${v.replies} " + tr(if (v.replies == 1) "weitere Antwort anzeigen" else "weitere Antworten anzeigen"), 13f, 500, pal.ac, Modifier.tap { Posts.detail(v) }.padding(start = 44.dp, bottom = 12.dp), raw = true)
        else Box(Modifier.padding(start = (d * 14).dp)) { PostCard(v, vid = vid) }
    }

private fun androidx.compose.foundation.lazy.LazyListScope.thread(t: Posts.Th) {
    backRow()
    item("head") {
        val p = pal
        val key = "id:" + t.vid
        LaunchedEffect(key) { if (HEX.matches(t.vid)) Posts.clip(key) }
        val x = Posts.clips[key]
        Column {
            Row {
                thumbUrl(t.thumb.ifEmpty { x?.thumb.orEmpty() })?.let { AsyncImage(it, null, Modifier.width(120.dp).aspectRatio(16 / 9f).clip(RoundedCornerShape(10.dp)).background(p.soft), contentScale = ContentScale.Crop) }
                Column(Modifier.weight(1f).padding(start = 12.dp)) {
                    T(t.title.ifEmpty { x?.head ?: "Video" }, 15f, 700, lh = 19.5f, max = 3, raw = true)
                    t.chan.ifEmpty { x?.channel.orEmpty() }.takeIf { it.isNotEmpty() }?.let { T("@$it", 13f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1, raw = true) }
                    if (x != null) T("▶ " + tr("Ansehen"), 14f, 500, p.ac, Modifier.tap { Play.open(x) }.padding(vertical = 8.dp), raw = true)
                }
            }
            T("Dazu schreiben", 14f, 500, modifier = Modifier.tap { if (Posts.may()) Posts.write = Posts.Draft("post", ctx = "▶ " + t.title.ifEmpty { x?.head.orEmpty() }, vid = t.vid) }.padding(10.dp, 10.dp))
            Posts.vids[t.vid]?.let { n ->
                T(
                    if (n > 0) tr("Live im Thema mit") + " $n " + tr(if (n == 1) "Nachbar" else "Nachbarn") else tr("Noch keine Nachbarn im Thema. Dein Beitrag geht trotzdem an alle, die deinem Kanal folgen."),
                    13f, 400, p.mut, Modifier.padding(bottom = 6.dp), lh = 19f, raw = true,
                )
            }
            T("Dein Node tritt dem Thema dieses Videos für 30 Minuten bei. Nachbarn im Thema sehen, dass du es verfolgst.", 13f, 400, p.mut, Modifier.padding(bottom = 12.dp), lh = 19f)
            if (Posts.replies.isEmpty()) T("Noch keine Beiträge zu diesem Video.", 13f, 400, p.mut)
        }
    }
    replies(false)
}

/** In den Handel wechseln: Reiter und bei Bedarf gleich das Paar */
private fun kdf(rel: String, tab: String) {
    openArea("wallet")
    Wal.tab = "trade"
    Kd.show(tab)
    if (rel.isNotEmpty()) Kd.pick(rel)
}

private fun androidx.compose.foundation.lazy.LazyListScope.trade() {
    item("th") {
        val p = pal
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
            listOf("" to "Alle", "sell" to "Verkauf", "buy" to "Kauf").forEach { (k, n) -> Under(n, Posts.tradeKind == k) { Posts.tradeKind = k } }
            Box(Modifier.weight(1f))
            T("Order ankündigen", 14f, 400, p.mut, Modifier.tap { kdf("", "feed") }.padding(10.dp, 8.dp))
        }
        if (!Posts.tradeOn) {
            T("Ankündigungen sind ausgeschaltet.", 13f, 400, p.mut, Modifier.padding(top = 10.dp))
            T("Einschalten", 14f, 500, p.ac, Modifier.tap { Posts.tradeStart() }.padding(vertical = 12.dp))
        } else T(if (Posts.tradeNear > 0) tr("Verbunden im Markt-Thema") + ": ${Posts.tradeNear}" else tr("Suche andere Nodes im Markt-Thema …"), 13f, 400, p.mut, Modifier.padding(top = 8.dp, bottom = 10.dp), raw = true)
    }
    if (!Posts.tradeOn) return
    val all = Posts.trade ?: return
    val l = all.filter { Posts.tradeKind.isEmpty() || (Posts.tradeKind == "sell") == it.sell }.sortedWith(compareBy<Posts.Trade> { it.ok == false }.thenBy { it.age })
    if (l.isEmpty()) item("tx") { T(if (all.isEmpty()) "Gerade gibt es keine Ankündigungen. Sie verschwinden nach 6 Stunden von selbst." else "Keine Treffer.", 13f, 400, pal.mut, Modifier.padding(vertical = 10.dp), lh = 19f) }
    items(l) { x ->
        val p = pal
        val nf = { v: Double, d: Int -> java.text.NumberFormat.getInstance(Fmt.loc).apply { maximumFractionDigits = d; isGroupingUsed = false }.format(v) }
        val px = if (x.px >= 1) nf(x.px, 4) else java.math.BigDecimal(x.px).round(java.math.MathContext(4)).stripTrailingZeros().toPlainString().let { if (german) it.replace('.', ',') else it }
        Frame {
            Column {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    T(if (x.sell) "Verkauf" else "Kauf", 14f, 700, if (x.sell) Color(0xffff6b5e) else GREEN)
                    T(Fmt.ago(System.currentTimeMillis() / 1000 - x.age), 13f, 400, p.mut, Modifier.weight(1f).padding(start = 9.dp), raw = true)
                    if (x.mine) T("deine", 11f, 400, p.mut, Modifier.border(1.dp, p.bd, RoundedCornerShape(6.dp)).padding(8.dp, 3.dp))
                }
                T(nf(x.vol, 2) + " LBC " + tr("für") + " " + x.rel, 16f, 600, modifier = Modifier.padding(top = 9.dp), raw = true)
                T(tr("Preis") + ": $px ${x.rel} " + tr("je LBC"), 13f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
                Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                    T(
                        if (x.ok == true) "✓ " + tr("im Orderbuch bestätigt") else tr(if (x.ok == false) "nicht im Orderbuch gefunden" else if (Posts.tradeKdf) "nicht geprüft" else "nicht geprüft (Handel ist nicht gestartet)"),
                        13f, 400, if (x.ok == true) GREEN else p.mut, Modifier.weight(1f), lh = 18f, raw = true,
                    )
                    T("Im Handel öffnen", 14f, 400, p.mut, Modifier.tap { kdf(x.rel, "markt") }.padding(8.dp, 9.dp))
                }
            }
        }
    }
    item("tn") { T("Eine Ankündigung ist nur ein Hinweis, gehandelt wird immer über das Orderbuch. Sie hängt an keinem Kanal. Nachbarn im Netz sehen aber die Adresse deines Nodes.", 13f, 400, pal.mut, Modifier.padding(4.dp, 4.dp), lh = 19f) }
}

@Composable
private fun World() {
    Column(Modifier.fillMaxSize().padding(horizontal = Side).padding(bottom = lift)) {
        T("Alle Kanäle schreiben hier mit. Nachrichten sind mit dem Kanal signiert, es gibt höchstens eine alle paar Sekunden. Tippe auf einen Namen, um einen Kanal zu sperren.", 13f, 400, pal.mut, Modifier.padding(top = 10.dp), lh = 19f)
        RoomView(Chat, "Nachricht an alle", Modifier.weight(1f))
    }
}

/** Nachrichten eines Chatraums und das Feld zum Schreiben */
@Composable
fun RoomView(room: Room, hint: String, list: Modifier) {
    val p = pal
    val s = rememberLazyListState()
    LaunchedEffect(room.msgs.size) { if (room.msgs.isNotEmpty()) s.scrollToItem(room.msgs.size) }
    T(room.head.ifEmpty { tr("lade …") }, 13f, 400, p.mut, Modifier.padding(top = 8.dp, bottom = 6.dp), raw = true)
    LazyColumn(list.fillMaxWidth(), s, verticalArrangement = Arrangement.spacedBy(7.dp)) {
        item { }
        items(room.msgs) { m ->
            val me = Acc.chans.any { it.name == m.name }
            Box(Modifier.fillMaxWidth(), if (me) Alignment.CenterEnd else Alignment.CenterStart) {
                val r = RoundedCornerShape(12.dp)
                Column(Modifier.widthIn(max = 330.dp).clip(r).background(if (me) p.ac.copy(alpha = .10f) else p.card).border(1.dp, if (me) p.ac else p.bd, r).padding(12.dp, 8.dp)) {
                    if (!me) T("@" + Item.clean(m.name), 12.5f, 600, p.mut, Modifier.tap { Posts.block = Posts.Msg(m.ch, Item.clean(m.name), "") }.padding(bottom = 3.dp), max = 1, raw = true)
                    T(m.t, 15f, 400, lh = 21f, raw = true)
                }
            }
        }
    }
    var t by remember { mutableStateOf("") }
    val go = { room.send(t) { t = "" } }
    Row(Modifier.padding(vertical = 9.dp).fillMaxWidth().clip(CircleShape).border(1.dp, p.ac.copy(alpha = .6f), CircleShape).padding(start = 15.dp, end = 5.dp).height(46.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.weight(1f), Alignment.CenterStart) {
            if (t.isEmpty()) T(hint, 15f, 400, p.mut, max = 1)
            BasicTextField(
                t, { t = it.take(200) }, Modifier.fillMaxWidth(), textStyle = look(15f, 400, p.fg), singleLine = true, cursorBrush = SolidColor(p.ac),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send), keyboardActions = KeyboardActions(onSend = { go() }),
            )
        }
        T("Senden", 14f, 600, Color(0xff04110f), Modifier.clip(CircleShape).background(p.ac).tap(go).padding(15.dp, 9.dp))
    }
}

/** Neuer Beitrag, Antwort oder Zitat. */
@Composable
fun WriteSheet(d: Posts.Draft) {
    val p = pal
    val ctx = LocalContext.current
    var t by remember(d) { mutableStateOf("") }
    var pic by remember(d) { mutableStateOf<ByteArray?>(null) }
    var uri by remember(d) { mutableStateOf<Uri?>(null) }
    var msg by remember(d) { mutableStateOf("") }
    var busy by remember(d) { mutableStateOf(false) }
    var hash by remember(d) { mutableStateOf("") }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { u ->
        if (u != null) {
            msg = "…"
            Store.scope.launch {
                pic = Posts.shrink(ctx.applicationContext, u)
                hash = ""
                uri = u.takeIf { pic != null }
                msg = if (pic == null) "Das Bild konnte nicht gelesen werden." else ""
            }
        }
    }
    val r = RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)
    BackHandler { Posts.write = null }
    val go: () -> Unit = {
        if (t.isBlank() && pic == null) msg = "Der Text ist leer." else if (!busy) {
            busy = true
            msg = "…"
            Store.scope.launch {
                try {
                    val b = pic
                    if (b != null && hash.isEmpty()) {
                        val j = Api.bytes("/api/feed/img", "image/jpeg", b)
                        if (!j.optBoolean("ok")) {
                            msg = j.optString("error", "Fehler")
                            return@launch
                        }
                        hash = j.optString("hash")
                    }
                    val e = Posts.send(d.kind, d.ref, t.trim(), hash, d.vid)
                    if (e == null) {
                        Posts.write = null
                        if (Posts.stack.isNotEmpty()) Posts.fill() else if (Posts.mode == "all") Posts.load(true) else Posts.open("follow")
                    } else msg = if ("gesperrt" in e) "Wallet ist gesperrt. Passwort eingeben und noch einmal „Posten“." else e
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    Box(Modifier.fillMaxSize().background(Color(0x8c000000)).tap { Posts.write = null }, Alignment.BottomCenter) {
        Column(Modifier.fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.verticalScroll(rememberScrollState()).padding(14.dp, 12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                T(if (d.kind == "reply") "Antwort" else if (d.kind == "quote") "Zitat" else if (d.vid.isNotEmpty()) "Beitrag zum Video" else "Neuer Beitrag", 16f, 700, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { Posts.write = null }.padding(10.dp, 6.dp))
            }
            if (d.ctx.isNotEmpty()) T(d.ctx, 13f, 400, p.mut, Modifier.padding(top = 6.dp).fillMaxWidth().drawBehind { drawRect(p.bd, size = Size(2.dp.toPx(), size.height)) }.padding(start = 10.dp), max = 4, lh = 18f, raw = true)
            Row(Modifier.padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                T("Als", 13f, 400, p.mut, Modifier.padding(end = 9.dp))
                var me by remember { mutableStateOf(Posts.me()) }
                Choice(Acc.chans.map { it.name to it.name }, me, Modifier.weight(1f), true) { me = it; Store.put("fd_ch", it) }
            }
            val q = RoundedCornerShape(12.dp)
            BasicTextField(
                t, { t = it.take(1000) }, Modifier.fillMaxWidth().clip(q).background(p.soft).border(1.dp, p.ac.copy(alpha = .7f), q).padding(12.dp), textStyle = look(15f, 400, p.fg, lh = 22f), cursorBrush = SolidColor(p.ac),
                minLines = 5, maxLines = 10,
                decorationBox = { inner ->
                    Box {
                        if (t.isEmpty()) T("Was gibt es Neues?", 15f, 400, p.mut)
                        inner()
                    }
                },
            )
            Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                T("Bild", 14f, 400, p.mut, Modifier.tap { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }.padding(10.dp, 10.dp))
                uri?.let { u ->
                    AsyncImage(u, null, Modifier.size(54.dp).clip(RoundedCornerShape(8.dp)), contentScale = ContentScale.Crop)
                    T("×", 18f, 500, p.mut, Modifier.tap { pic = null; uri = null; hash = "" }.padding(12.dp, 6.dp))
                }
            }
            if (msg.isNotEmpty()) T(msg, 13f, 400, p.mut, Modifier.padding(4.dp), lh = 18.5f)
            Row(verticalAlignment = Alignment.CenterVertically) {
                T("${t.length} / 1000", 13f, 400, p.mut, Modifier.weight(1f), raw = true)
                T("Posten", 15f, 600, p.ac.copy(alpha = if (busy) .5f else 1f), Modifier.tap(go).padding(12.dp, 12.dp))
            }
        }
    }
}

@Composable
fun ReactsSheet(v: Posts.V) {
    val p = pal
    var tab by remember(v) { mutableStateOf("all") }
    val l by produceState<List<Posts.Re>?>(null, v) { value = Posts.reactsOf(v.main.id) ?: emptyList() }
    Sheet(tr("Interaktionen"), { Posts.reacts = null }) {
        val all = l
        if (all == null) return@Sheet T("Lade …", 13f, 400, p.mut, Modifier.padding(8.dp))
        fun of(k: String) = all.filter { k == "all" || it.k == k || k == "repost" && it.k == "quote" }
        Row(Modifier.padding(horizontal = 8.dp), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
            listOf("all" to "Alle", "reply" to "Antworten", "repost" to "Weitergaben", "like" to "Likes").forEach { (k, n) -> Under(tr(n) + of(k).size.let { if (it > 0) " $it" else "" }, tab == k, true) { tab = k } }
        }
        of(tab).forEach { x ->
            Row(Modifier.padding(8.dp, 9.dp)) {
                LaunchedEffect(x.ch) { Chans.want(x.ch, x.name) }
                Avatar(x.name, 36.dp, Chans.img[x.ch], Modifier.tap { Posts.reacts = null; Store.channel(x.ch, x.name) })
                Column(Modifier.padding(start = 10.dp)) {
                    T(x.name, 14f, 700, max = 1, raw = true)
                    T(tr(mapOf("reply" to "hat geantwortet", "repost" to "hat geteilt", "quote" to "hat zitiert", "like" to "gefällt das")[x.k].orEmpty()) + " · " + Fmt.ago(x.ts), 12.5f, 400, p.mut, Modifier.padding(top = 3.dp), raw = true)
                    if ((x.k == "reply" || x.k == "quote") && x.t.isNotEmpty()) T(x.t, 14f, 400, modifier = Modifier.padding(top = 4.dp), lh = 20f, raw = true)
                }
            }
        }
        if (of(tab).isEmpty()) T("Dein Node hat dazu noch nichts gesehen.", 13f, 400, p.mut, Modifier.padding(8.dp, 12.dp))
        T(
            (if (v.views > 0) (if (german) "Von deinem Node an ${v.views} Nachbarn ausgeliefert. " else "Delivered by your node to ${v.views} neighbors. ") else "") +
                tr("Die Liste zeigt nur, was dein Node empfangen hat. Andere Nodes sehen mehr oder weniger."), 12.5f, 400, p.mut, Modifier.padding(8.dp), lh = 18.5f, raw = true,
        )
    }
}

@Composable
private fun Mark(on: Boolean, s: String, act: () -> Unit) {
    val p = pal
    Row(Modifier.fillMaxWidth().tap(act).padding(vertical = 7.dp)) {
        Box(Modifier.size(19.dp).clip(RoundedCornerShape(5.dp)).background(if (on) p.ac else Color.Transparent).border(1.5.dp, if (on) p.ac else p.mut, RoundedCornerShape(5.dp)), Alignment.Center) { if (on) T("✓", 12f, 700, Color(0xff04110f)) }
        T(s, 13.5f, 400, modifier = Modifier.padding(start = 9.dp), lh = 19f)
    }
}

/** Einen Kanal sperren und, wenn gewünscht, melden. */
@Composable
fun BlockSheet(x: Posts.Msg) {
    val p = pal
    var why by remember(x) { mutableStateOf("") }
    var tell by remember(x) { mutableStateOf(false) }
    var mod by remember(x) { mutableStateOf(false) }
    var msg by remember(x) { mutableStateOf("") }
    Sheet("@" + x.name + if (x.t.isNotEmpty()) ": " + x.t else "", { Posts.block = null }) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            Field(why, "Grund (kurz)", Modifier.fillMaxWidth()) { why = it.take(150) }
            Box(Modifier.height(6.dp))
            Mark(tell, "Auch meinen Followern melden (Beitrag im Feed)") { tell = !tell }
            Mark(mod, "Für meine Abonnenten sperren (als Moderator, Beitrag im Feed)") { mod = !mod }
            T("Kanal sperren", 14f, 600, Color(0xffff6b5e), Modifier.tap {
                msg = "…"
                Store.scope.launch {
                    try {
                        val r = why.trim()
                        val j = Api.post("/api/mod/block", JSONObject().put("ch", x.ch).put("name", "@" + x.name).put("reason", r).toString())
                        if (!j.optBoolean("ok")) {
                            msg = j.optString("error", "Fehler")
                            return@launch
                        }
                        var note = tr("Kanal gesperrt.")
                        if (tell) note += " " + tr(if (Posts.send("post", text = tr("Meldung") + ": @${x.name} (${x.ch})" + (if (x.t.isNotEmpty()) " – ${x.t}" else "") + if (r.isNotEmpty()) " – $r" else "") == null) "Meldung gepostet." else "Meldung nicht gepostet.")
                        if (mod) note += " " + tr(if (Posts.send("post", text = "#sperre ${x.ch}" + if (r.isNotEmpty()) " $r" else "") == null) "Sperre für Abonnenten gepostet." else "Sperre nicht gepostet.")
                        Posts.block = null
                        Store.say(note)
                        Posts.load(true)
                    } catch (e: Exception) {
                        msg = "nicht erreichbar"
                    }
                }
            }.padding(vertical = 12.dp))
            if (msg.isNotEmpty()) T(msg, 13f, 400, p.mut)
            T(
                "Eine Sperre wirkt nur bei dir: Der Kanal verschwindet aus Feed und Live-Liste, und dein Node holt nichts mehr von ihm. Im Netz selbst löscht oder blockiert dein Node nichts. Illegale Inhalte (zum Beispiel Missbrauchsdarstellungen oder Terror) meldest du zusätzlich bei den Behörden oder Meldestellen, in Deutschland zum Beispiel bei jugendschutz.net oder der Internet-Beschwerdestelle (internet-beschwerdestelle.de).",
                12.5f, 400, p.mut, Modifier.padding(top = 6.dp, bottom = 6.dp), lh = 18.5f,
            )
        }
    }
}
