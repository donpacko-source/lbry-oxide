package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import coil.compose.AsyncImagePainter
import kotlinx.coroutines.delay

/** Name der App aus den Einstellungen */
val appName: String get() = Cfg["app_name"].ifEmpty { "LBRY Oxide" }

/** Kopf der Seite: Logo, Gruß, Name, Zustand, Glocke und Ring. */
@Composable
fun Head() {
    val p = pal
    if (p.kl) return KHead()
    var hello by remember { mutableStateOf(Fmt.greet()) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(20_000)
            hello = Fmt.greet()
        }
    }
    Row(Modifier.fillMaxWidth().padding(Side, 10.dp, Side, 0.dp).height(74.dp), verticalAlignment = Alignment.CenterVertically) {
        Logo(42.dp, Modifier.hold({ Store.side = true }) { openArea("abos") })
        Column(Modifier.weight(1f).padding(start = 10.dp)) {
            Row {
                T(hello.first + " ", 12f, 400, p.ac)
                T(hello.second, 12f, 400, p.mut)
            }
            Row(Modifier.padding(top = 2.dp).tap { Acc.menu = !Acc.menu }, verticalAlignment = Alignment.CenterVertically) {
                T(Acc.title ?: appName, 23f, 600, ls = -.02f, max = 1, raw = true, modifier = Modifier.weight(1f, false))
                T(" ▾", 17f, 400, p.mut)
            }
            Row(Modifier.padding(top = 3.dp).height(24.dp).tap { openArea("node") }, verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(7.dp).background(Store.dot, CircleShape))
                T("LBRY OXIDE", 9.5f, 700, p.mut, Modifier.padding(start = 7.dp), ls = .3f)
                Box(
                    Modifier.padding(start = 10.dp).size(32.dp, 24.dp).clip(CircleShape).background(p.card).border(1.dp, p.bd, CircleShape)
                        .tap { if (Bell.show) Bell.show = false else Bell.open() },
                    Alignment.Center,
                ) { Ic(Icons.bell, 14.dp, p.ac, stroke = 2f) }
                Bell.unread.let { if (it > 0) T(if (it > 99) "99+" else "$it", 9.5f, 700, Color.White, Modifier.offset((-9).dp, (-7).dp).background(Color(0xffe5484d), CircleShape).padding(5.dp, 2.dp), raw = true) }
            }
        }
        SkyMini(Modifier.size(64.dp).tap { Sky.open = true })
    }
}

/** Reiter mit Unterstrich, wie "Meine Abos · Entdecken · Weiterschauen". */
@Composable
fun Tabs(names: List<Pair<String, String>>, on: String, modifier: Modifier = Modifier, pick: (String) -> Unit) {
    val p = pal
    if (p.kl) return Row(modifier) { KChoice(names, on, pick = pick) }
    Row(modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
        names.forEach { (k, n) ->
            val sel = k == on
            T(
                n, 14f, 500, if (sel) p.fg else p.mut,
                Modifier.tap { pick(k) }.drawBehind {
                    if (sel) drawRect(p.ac, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx()))
                }.padding(vertical = 8.dp),
            )
        }
    }
}

@Composable
fun ViewSwitch() {
    val p = pal
    Row(Modifier.clip(RoundedCornerShape(10.dp)).border(1.dp, p.bd, RoundedCornerShape(10.dp))) {
        listOf("cards" to Icons.cards, "grid" to Icons.grid, "list" to Icons.list).forEach { (k, d) ->
            val on = Feed.view == k
            Box(Modifier.size(34.dp, 32.dp).background(if (on) p.soft else Color.Transparent).tap { Feed.setView2(k) }, Alignment.Center) {
                Ic(d, 16.dp, if (on) p.ac else p.mut)
            }
        }
    }
}

@Composable
private fun SearchBar() {
    val p = pal
    val focus = LocalFocusManager.current
    var q by remember { mutableStateOf(Feed.query) }
    val go = {
        focus.clearFocus()
        Feed.search(q)
    }
    Row(
        Modifier.fillMaxWidth().height(44.dp).clip(RoundedCornerShape(12.dp)).background(p.soft).padding(start = 14.dp, end = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Ic(Icons.search, 17.dp, p.mut, stroke = 2f)
        Box(Modifier.weight(1f).padding(horizontal = 10.dp), Alignment.CenterStart) {
            if (q.isEmpty()) T("Videos und Kanäle suchen", 15f, 400, p.mut, max = 1)
            BasicTextField(
                q, { q = it }, Modifier.fillMaxWidth(), textStyle = look(15f, 400, p.fg), singleLine = true,
                cursorBrush = SolidColor(p.ac), keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { go() }),
            )
        }
        if (Feed.query.isNotEmpty()) {
            Box(Modifier.size(34.dp).tap { q = ""; focus.clearFocus(); Feed.search("") }, Alignment.Center) { Ic(Icons.close, 15.dp, p.mut, stroke = 2f) }
        }
        Box(Modifier.padding(end = 8.dp).size(34.dp).clip(CircleShape).tap { focus.clearFocus(); Feed.sheet = true }, Alignment.Center) {
            Ic(Icons.gear, 17.dp, if (Feed.filters > 0) p.ac else p.fg, stroke = 1.6f)
        }
        Box(
            Modifier.size(34.dp).clip(CircleShape).background(Brush.linearGradient(listOf(p.g1, p.g2))).tap { go() },
            Alignment.Center,
        ) { Ic(Icons.go, 16.dp, Color(0xff041014), stroke = 2.4f) }
    }
}

@Composable
private fun Topics() {
    val p = pal
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Feed.TOPICS.forEach { t ->
            val on = t in Feed.tags
            T(
                t.replaceFirstChar { it.uppercase() }, 13f, 600, if (on) p.ac else p.mut,
                Modifier.clip(CircleShape).background(if (on) p.glow else p.card).border(1.dp, if (on) p.ac else p.bd, CircleShape).tap { Feed.toggle(t) }
                    .padding(13.dp, 7.dp),
            )
        }
    }
}

@Composable
fun StartScreen(grid: LazyGridState) {
    val p = pal
    val wide = androidx.compose.ui.platform.LocalConfiguration.current.screenWidthDp
    val cols = if (Feed.view == "grid") when (Prefs.get("lay_tw")) { "190" -> maxOf(3, wide / 140); "340" -> maxOf(1, wide / 340); else -> maxOf(2, wide / 200) } else maxOf(1, wide / 600)
    val end by remember {
        derivedStateOf {
            val i = grid.layoutInfo
            i.totalItemsCount > 0 && (i.visibleItemsInfo.lastOrNull()?.index ?: 0) >= i.totalItemsCount - 4
        }
    }
    LaunchedEffect(end, Feed.items.size, Feed.busy) { if (end) Feed.loadMore() }
    LazyVerticalGrid(
        GridCells.Fixed(cols), Modifier.fillMaxSize(), grid, contentPadding = PaddingValues(Side, 0.dp, Side, 24.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item(span = { GridItemSpan(maxLineSpan) }, key = "head", contentType = "head") {
            Column {
                ShareAsk(Modifier.padding(top = 14.dp))
                First()
                if (p.kl) KStart() else {
                Tabs(listOf("abos" to "Meine Abos", "disc" to "Entdecken", "resume" to "Weiterschauen"), Feed.mode, Modifier.padding(top = 10.dp)) { Feed.setMode2(it) }
                Row(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (Feed.mode == "disc" && Feed.query.isEmpty()) {
                        Tabs(listOf("trend" to "Trends", "new" to "Neu", "top" to "Beliebt", "mix" to "Zufall"), Feed.order, Modifier.weight(1f)) { Feed.setOrder2(it) }
                    } else {
                        T(if (Feed.query.isEmpty()) "" else if (german) "Ergebnisse für „${Feed.query}“" else "Results for “${Feed.query}”", 14f, 500, p.fg, Modifier.weight(1f), max = 1)
                    }
                    ViewSwitch()
                }
                SearchBar()
                if (Feed.mode == "disc") Topics()
                }
                if (!Store.ready && (Feed.items.isEmpty() || Store.waited > 40)) {
                    T(
                        if (Store.waited > 360) "Der Node antwortet nicht. Bitte die App beenden und neu öffnen." else "Der Node startet …",
                        13.5f, 400, p.mut, Modifier.padding(top = 16.dp),
                    )
                } else if (Feed.msg.isNotEmpty()) T(Feed.msg, 13.5f, 400, p.mut, Modifier.padding(top = 16.dp), lh = 20f)
            }
        }
        items(Feed.items, key = { it.claim + it.sd }, contentType = { Feed.view }) { x ->
            Box(Modifier.padding(top = 12.dp, bottom = if (Feed.view == "cards") 10.dp else 2.dp)) {
                when {
                    x.kind == "channel" -> ChannelRow(x)
                    Feed.view == "list" -> VideoRow(x, 152.dp)
                    else -> VideoCard(x, Feed.view == "grid")
                }
            }
        }
        if (Feed.busy) items(if (Feed.items.isEmpty()) 3 else 1, contentType = { "skel" }) { Skeleton() }
    }
}

/** „Erste Schritte“: bleibt stehen, bis alles erledigt oder die Karte ausgeblendet ist. */
@Composable
private fun First() {
    val p = pal
    var gone by remember { mutableStateOf(Store.get("wizHide") == "1") }
    var pub by remember { mutableStateOf<Boolean?>(null) }
    if (gone) return
    Poll(60_000) {
        if (!Subs.loaded) Subs.pull()
        pub = Api.get("/api/publish/list").list("published").isNotEmpty()
    }
    // Solange der Node noch startet, gilt der Stand vom letzten Mal. Sonst schiebt die Karte eine Sekunde später alles nach unten
    val now = Acc.exists?.let { w -> pub?.let { listOf(w, Acc.chans.isNotEmpty(), it, Subs.all.isNotEmpty()) } }
    LaunchedEffect(now) { if (now != null) Store.put("wizDone", now.joinToString("") { if (it) "1" else "0" }) }
    val done = now ?: Store.get("wizDone").map { it == '1' }
    if (done.size < 4 || done.all { it }) return
    val r = RoundedCornerShape(12.dp)
    Card(Modifier.padding(top = 10.dp)) {
        Row(Modifier.padding(bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            T("Erste Schritte", 17f, 700, modifier = Modifier.weight(1f))
            T("Ausblenden", 12.5f, 400, p.mut, Modifier.tap {
                Store.put("wizHide", "1")
                gone = true
            }.padding(8.dp, 5.dp))
        }
        listOf(
            Triple("Wallet anlegen", "12 Wörter und Passwort, damit du senden und veröffentlichen kannst", "wallet"), Triple("Kanal anlegen", "Dein Name im Netz, unter dem alles erscheint", "kanal"),
            Triple("Erstes Video veröffentlichen", "Datei hochladen, vorbereiten, veröffentlichen", "upload"), Triple("Einen Kanal abonnieren", "Neue Videos automatisch laden", "subs"),
        ).forEachIndexed { i, (h, t, k) ->
            val ok = done[i]
            Row(
                Modifier.padding(top = if (i > 0) 8.dp else 0.dp).fillMaxWidth().clip(r).background(p.soft).border(1.dp, p.bd, r).padding(12.dp, 10.dp).alpha(if (ok) .65f else 1f),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.size(26.dp).clip(CircleShape).background(if (ok) p.ac else Color.Transparent).border(1.dp, if (ok) p.ac else p.bd, CircleShape), Alignment.Center) {
                    T(if (ok) "✓" else "${i + 1}", 13f, 800, if (ok) p.ink else p.fg, raw = true)
                }
                Column(Modifier.weight(1f).padding(horizontal = 10.dp)) {
                    T(h, 14f, 700)
                    T(t, 12f, 400, p.mut, lh = 16.5f)
                }
                if (!ok) T("Los", 14f, 500, p.ac, Modifier.tap { openArea(k) }.padding(8.dp, 6.dp))
            }
        }
    }
}

@Composable
private fun Skeleton() {
    val p = pal
    Column(Modifier.padding(top = 12.dp, bottom = 10.dp)) {
        Box(Modifier.fillMaxWidth().aspectRatio(16 / 9f).clip(RoundedCornerShape(12.dp)).background(p.soft.copy(alpha = .55f)))
        Box(Modifier.padding(top = 9.dp).fillMaxWidth().height(14.dp).clip(RoundedCornerShape(12.dp)).background(p.soft.copy(alpha = .55f)))
        Box(Modifier.padding(top = 9.dp).fillMaxWidth(.6f).height(14.dp).clip(RoundedCornerShape(12.dp)).background(p.soft.copy(alpha = .55f)))
    }
}

@Composable
fun Thumb(x: Item, modifier: Modifier, radius: Dp, small: Boolean, mark: Boolean = false) {
    val p = pal
    var got by remember(x.thumb) { mutableStateOf(false) }
    Box(
        modifier.aspectRatio(16 / 9f).clip(RoundedCornerShape(radius))
            .background(Brush.linearGradient(listOf(Color(0xff0f2a35), Color(0xff14213d)))).early(x).tap { Play.open(x) },
    ) {
        if (!got) T(Fmt.first(x.head.trim()), if (small) 26f else 34f, 700, Color(0x8cffffff), Modifier.align(Alignment.Center))
        thumbUrl(x.thumb)?.let {
            AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop, onState = { s -> got = s is AsyncImagePainter.State.Success })
        }
        if (x.duration > 0) {
            T(
                Fmt.dur(x.duration), 12f, 700, Color.White,
                Modifier.align(Alignment.BottomStart).padding(8.dp).background(Color(0xb8000000), RoundedCornerShape(6.dp)).padding(7.dp, 3.dp), ls = .02f,
            )
        }
        // Ein Dreieck nur, wo es etwas abzuspielen gibt. Artikel tragen stattdessen Textzeilen
        val plays = x.media.isEmpty() || x.media.startsWith("video/") || x.media.startsWith("audio/")
        if (!small && (plays || x.isText)) {
            Box(Modifier.align(Alignment.BottomEnd).padding(10.dp).size(38.dp).background(Color(0xb3041014), CircleShape), Alignment.Center) {
                if (plays) Ic(Icons.play, 16.dp, Color.White, Modifier.padding(start = 2.dp), fill = true) else Ic(Icons.lines, 18.dp, Color.White)
            }
        }
        if (x.fee) {
            T("kostet LBC", 11f, 700, Color.White, Modifier.align(Alignment.TopEnd).padding(8.dp).background(Color(0xc7041014), CircleShape).padding(8.dp, 4.dp))
        }
        // Rasteransicht: Dort ist kein Platz für den Knopf
        val load = if (mark) Loads.of[x.sd] else null
        if (load != null && !load.bad) {
            T(
                if (load.end) "✓" else (if (load.hold) "‖ " else "") + "${load.pct} %", 11f, 700, Color.White,
                Modifier.align(Alignment.TopStart).padding(8.dp).background(Color(0xc7041014), CircleShape).padding(8.dp, 4.dp), raw = true,
            )
        }
        val part = Resume.part(x.sd)
        if (part > 0f) {
            Box(Modifier.align(Alignment.BottomStart).fillMaxWidth(part.coerceIn(0f, 1f)).height(3.dp).background(p.ac))
        }
    }
}

@Composable
private fun Chip(x: Item, small: Boolean) {
    val p = pal
    if (p.kl) return T(x.channel, if (small) 12.5f else 14f, 400, p.ac, Modifier.tap { Store.channel(x.channelId, x.channel) }.padding(top = 3.dp), max = 1, raw = true)
    Row(
        Modifier.padding(top = 4.dp).clip(CircleShape).border(1.dp, p.bd, CircleShape).tap { Store.channel(x.channelId, x.channel) }
            .padding(if (small) 9.dp else 11.dp, 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        T(x.channel, if (small) 11.5f else 12.5f, 600, max = 1, raw = true, modifier = Modifier.weight(1f, false))
        T(" ›", if (small) 11.5f else 12.5f, 600, p.mut)
    }
}

@Composable
private fun Act(s: String, icon: List<String>?, c: Color, small: Boolean, on: () -> Unit) {
    val p = pal
    val r = RoundedCornerShape(8.dp)
    Row(Modifier.padding(top = if (p.kl) 4.dp else 0.dp).clip(r).let { if (p.kl) it.border(1.dp, p.rim, r) else it }.tap(on).padding(if (small) 9.dp else 11.dp, 6.dp), verticalAlignment = Alignment.CenterVertically) {
        if (icon != null) Ic(icon, 14.dp, c, Modifier.padding(end = 1.dp), stroke = 2f)
        T(s, if (small) 12f else 12.5f, 400, c, Modifier.padding(start = if (icon != null) 5.dp else 0.dp))
    }
}

/** „Laden“, dann ein Ring mit Prozent, am Ende „Fertig“. Antippen hält an und macht weiter. */
@Composable
private fun LoadAct(x: Item, small: Boolean) {
    val p = pal
    val s = Loads.of[x.sd]
    if (s == null) {
        if (!x.local) Act("Laden", Icons.load, p.ac, small) { Store.load(x) }
    } else if (s.bad) Act("Nochmal", Icons.again, p.ac, small) { Loads.go(x) }
    else Row(
        Modifier.clip(RoundedCornerShape(8.dp)).then(if (s.end) Modifier else Modifier.tap { if (s.hold) Loads.go(x) else Loads.pause(x.sd) }).padding(if (small) 9.dp else 11.dp, 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (s.end) Ic(Icons.ok, 14.dp, p.ac, stroke = 2f) else LoadRing(s.pct, 16.dp, p.ac, hold = s.hold)
        T(if (s.end) "Fertig" else if (s.hold) Loads.on else "${s.pct} %", if (small) 12f else 12.5f, 400, p.ac, Modifier.padding(start = 6.dp).widthIn(min = 30.dp), raw = !s.end)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Acts(x: Item, small: Boolean) {
    val p = pal
    val ctx = LocalContext.current
    FlowRow(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        if (x.sd.isNotEmpty()) LoadAct(x, small)
        Act("Tip", null, p.mut, small) { Tip.open(x.name, x.claim, x.head) }
        Act("Teilen", null, p.mut, small) { share(ctx, x) }
        Act("Repost", Icons.repost, p.mut, small) { Store.more = x }
    }
}

private fun sub(x: Item) = listOf(Fmt.ago(x.release), Fmt.size(x.size)).filter { it.isNotEmpty() }.joinToString(" · ")

@Composable
fun VideoCard(x: Item, small: Boolean) {
    val p = pal
    val r = RoundedCornerShape(12.dp)
    Column(if (p.kl) Modifier.clip(r).background(p.card).border(1.dp, p.bd, r) else Modifier) {
        Thumb(x, Modifier.fillMaxWidth(), if (p.kl) 0.dp else 14.dp, small, mark = small)
        Row(if (p.kl) Modifier.padding(12.dp, 11.dp, if (small) 12.dp else 4.dp, 12.dp) else Modifier.padding(top = 9.dp)) {
            if (!small) {
                LaunchedEffect(x.channelId) { Chans.want(x.channelId, x.channel) }
                Avatar(x.channel, 36.dp, Chans.img[x.channelId], Modifier.padding(end = 10.dp).tap { Store.channel(x.channelId, x.channel) })
            }
            Column(Modifier.weight(1f)) {
                T(x.head, if (small) 14f else 16f, 500, ls = -.01f, lh = if (small) 17.5f else 20f, max = 2, raw = true, modifier = Modifier.tap { Play.open(x) })
                if (x.channel.isNotEmpty()) Chip(x, small)
                T(sub(x), if (small) 11.5f else 12.5f, 400, p.mut, Modifier.padding(top = 5.dp), max = 1)
                if (!small) Acts(x, false)
            }
            if (!small) Box(Modifier.size(32.dp, 28.dp).tap { Store.more = x }, Alignment.Center) { Ic(Icons.more, 20.dp, p.mut, fill = true) }
        }
    }
}

/** Zeile mit kleinem Bild: Listenansicht und "Als Nächstes". */
@Composable
fun VideoRow(x: Item, w: Dp, acts: Boolean = false) {
    val p = pal
    Row {
        Thumb(x, Modifier.width(w), 9.dp, true)
        Column(Modifier.weight(1f).padding(start = 10.dp)) {
            T(x.head, 14f, 500, ls = -.01f, lh = 17.5f, max = 2, raw = true, modifier = Modifier.tap { Play.open(x) })
            if (x.channel.isNotEmpty()) Chip(x, true)
            T(sub(x), 11.5f, 400, p.mut, Modifier.padding(top = 5.dp), max = 1)
            if (acts) Acts(x, true)
        }
    }
}

@Composable
private fun ChannelRow(x: Item) {
    val p = pal
    Row(Modifier.fillMaxWidth().tap { Store.channel(x.claim, Item.clean(x.name)) }, verticalAlignment = Alignment.CenterVertically) {
        Avatar(x.name, 52.dp, thumbUrl(x.thumb))
        Column(Modifier.weight(1f).padding(start = 12.dp)) {
            T(x.head, 16f, 500, max = 1, raw = true)
            T(x.name + if (x.videos > 0) " · ${x.videos} " + tr("Beiträge") else "", 12.5f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1)
        }
    }
}

/** Untere Leiste, je nach Einstellung mit Text, nur mit Zeichen oder gar nicht. */
@Composable
fun BottomBar(modifier: Modifier = Modifier) {
    val p = pal
    if (p.kl) return KFoot()
    val mode = Prefs.get("lay_tb", "on")
    if (mode == "off") return
    val text = mode != "nolbl"
    val h = if (text) 60.dp else 48.dp
    Column(modifier.background(p.bg.copy(alpha = .97f))) {
        Box(Modifier.fillMaxWidth().height(1.dp).background(p.bd))
        Row(Modifier.fillMaxWidth().height(h).padding(horizontal = 8.dp)) {
            listOf(
                Triple("abos", "Start", Icons.start), Triple("shorts", "Shorts", Icons.shorts), Triple("videos", "LBRY", Icons.lbry),
                Triple("medien", "Medien", Icons.media), Triple("feed", "Feed", Icons.feed),
            ).forEach { (k, n, d) ->
                val on = k == (if (Shorts.open) "shorts" else if (Studio.open) "" else Store.area.ifEmpty { "abos" })
                val c = if (on) p.ac else p.mut
                Column(
                    Modifier.weight(1f).height(h).tap { openArea(k) }.drawBehind {
                        if (on) drawRect(p.ac, Offset(0f, 5.dp.toPx()), Size(size.width, 2.dp.toPx()))
                    }.padding(top = 12.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Ic(d, 22.dp, c)
                    if (text) T(n, 10.5f, 500, c, Modifier.padding(top = 4.dp), align = TextAlign.Center)
                }
            }
        }
    }
}

@Composable
fun Note(modifier: Modifier = Modifier) {
    if (Store.note.isEmpty()) return
    val p = pal
    T(
        Store.note, 14f, 400, p.fg,
        modifier.padding(16.dp).heightIn(min = 20.dp).clip(RoundedCornerShape(14.dp)).background(if (p.kl) p.card else if (p.dark) Color(0xff0e1a22) else Color.White)
            .border(1.dp, p.bd, RoundedCornerShape(14.dp)).padding(16.dp, 12.dp),
        lh = 20f,
    )
}

@Composable
fun Gap(h: Dp) = Spacer(Modifier.height(h))
