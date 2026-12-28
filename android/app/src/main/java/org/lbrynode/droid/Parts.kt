package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import coil.compose.AsyncImagePainter
import kotlinx.coroutines.launch

/** Eingabefeld wie auf der Webseite. */
@Composable
fun Field(v: String, hint: String, modifier: Modifier = Modifier, search: Boolean = false, number: Boolean = false, single: Boolean = true, done: () -> Unit = {}, on: (String) -> Unit) {
    val p = pal
    val r = RoundedCornerShape(12.dp)
    val f = LocalFocusManager.current
    BasicTextField(
        v, on, modifier.clip(r).background(p.soft).border(1.dp, p.bd, r).padding(13.dp, 12.dp), textStyle = look(15f, 400, p.fg), singleLine = single, cursorBrush = SolidColor(p.ac),
        keyboardOptions = KeyboardOptions(
            imeAction = if (!single) ImeAction.Default else if (search) ImeAction.Search else ImeAction.Done, keyboardType = if (number) KeyboardType.Decimal else KeyboardType.Text,
        ),
        keyboardActions = KeyboardActions(onSearch = { f.clearFocus(); done() }, onDone = { f.clearFocus(); done() }),
        decorationBox = { inner ->
            Box {
                if (v.isEmpty()) T(hint, 15f, 400, p.mut, max = if (single) 1 else 3, coin = false)
                inner()
            }
        },
    )
}

/** Kleines Menü an einem Knopf. Es gibt immer nur eins. */
object Pop {
    class I(val name: String, val danger: Boolean = false, val raw: Boolean = false, val on: Boolean = false, val act: () -> Unit)

    var at by mutableStateOf(Rect.Zero)
        private set
    var items by mutableStateOf<List<I>>(emptyList())
        private set

    fun open(r: Rect, l: List<I>) {
        at = r
        items = l
    }

    fun close() {
        items = emptyList()
    }
}

@Composable
fun PopLayer() {
    if (Pop.items.isEmpty()) return
    val p = pal
    val r = RoundedCornerShape(if (p.kl) 10.dp else 14.dp)
    var top by remember { mutableStateOf(Offset.Zero) }
    BackHandler { Pop.close() }
    Box(Modifier.fillMaxSize().onGloballyPositioned { top = it.positionInRoot() }.tap { Pop.close() }) {
        Column(
            Modifier.layout { m, c ->
                val e = 8.dp.roundToPx()
                val b = m.measure(c.copy(minWidth = 0, minHeight = 0, maxWidth = c.maxWidth - 2 * e))
                layout(c.maxWidth, c.maxHeight) {
                    val x = (Pop.at.right - top.x).toInt() - b.width
                    val y = (Pop.at.bottom - top.y).toInt() + 4.dp.roundToPx()
                    b.place(x.coerceIn(e, maxOf(e, c.maxWidth - b.width - e)), y.coerceIn(e, maxOf(e, c.maxHeight - b.height - 64.dp.roundToPx())))
                }
            }.widthIn(170.dp, 260.dp).clip(r).background(if (p.kl) p.card else if (p.dark) Color(0xff0f1a23) else Color.White).border(1.dp, if (p.kl) p.rim else p.bd, r).tap { }.padding(6.dp),
        ) {
            Pop.items.forEach { i ->
                Row(Modifier.tap { Pop.close(); i.act() }.padding(12.dp, 11.dp), verticalAlignment = Alignment.CenterVertically) {
                    T(i.name, if (p.kl) 15f else 14f, if (p.kl) 400 else 500, if (i.danger) Color(0xffff6b5e) else p.fg, lh = 19f, raw = i.raw)
                    if (i.on) T("  ✓", 14f, 600, p.ac)
                }
            }
        }
    }
}

/** Die drei Punkte. */
@Composable
fun MenuButton(small: Boolean = false, items: () -> List<Pop.I>) {
    var at by remember { mutableStateOf(Rect.Zero) }
    Box(Modifier.size(if (small) 32.dp else 34.dp, if (small) 28.dp else 40.dp).onGloballyPositioned { at = it.boundsInRoot() }.tap { Pop.open(at, items()) }, Alignment.Center) {
        Ic(Icons.more, if (small) 20.dp else 18.dp, pal.mut, fill = true)
    }
}

/** Auswahlfeld. */
@Composable
fun Choice(l: List<Pair<String, String>>, on: String, modifier: Modifier = Modifier, raw: Boolean = false, pick: (String) -> Unit) {
    val p = pal
    val r = RoundedCornerShape(10.dp)
    var at by remember { mutableStateOf(Rect.Zero) }
    Row(
        modifier.clip(r).background(if (p.kl) p.card else p.soft).border(1.dp, if (p.kl) p.rim else Color.Transparent, r).onGloballyPositioned { at = it.boundsInRoot() }
            .tap { Pop.open(at, l.map { (k, n) -> Pop.I(n, raw = raw, on = k == on) { pick(k) } }) }.padding(12.dp, 9.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        T(l.firstOrNull { it.first == on }?.second ?: on, 14f, 400, max = 1, raw = raw)
        Ic(Icons.down, 14.dp, p.mut, Modifier.padding(start = 0.dp), stroke = 2f)
    }
}

/** Rückfrage vor Schritten, die sich nicht zurücknehmen lassen. */
object Ask {
    var text by mutableStateOf("")
        private set
    var yes = ""
        private set
    private var act: () -> Unit = {}
    var field by mutableStateOf<String?>(null)
        private set
    private var max = 80
    private var put: (String) -> Unit = {}

    /** Frage mit Eingabefeld */
    fun input(t: String, init: String, y: String, limit: Int, a: (String) -> Unit) {
        yes = y
        max = limit
        put = a
        act = {}
        field = init
        text = t
    }

    fun type(s: String) {
        field = s.take(max)
    }

    fun open(t: String, y: String, a: () -> Unit) {
        yes = y
        act = a
        field = null
        text = t
    }

    fun close(ok: Boolean) {
        text = ""
        if (!ok) return
        val f = field
        if (f == null) act() else if (f.isNotBlank()) put(f.trim())
    }
}

@Composable
fun AskLayer() {
    if (Ask.text.isEmpty()) return
    val p = pal
    val r = RoundedCornerShape(16.dp)
    BackHandler { Ask.close(false) }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { Ask.close(false) }, Alignment.Center) {
        Column(Modifier.padding(26.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.padding(18.dp, 18.dp, 18.dp, 8.dp)) {
            T(Ask.text, 15f, 400, lh = 22f)
            Ask.field?.let { v -> Field(v, "", Modifier.padding(top = 12.dp).fillMaxWidth(), done = { Ask.close(true) }) { Ask.type(it) } }
            Row(Modifier.fillMaxWidth().padding(top = 12.dp)) {
                Box(Modifier.weight(1f))
                T("Abbrechen", 14f, 500, p.mut, Modifier.tap { Ask.close(false) }.padding(14.dp, 12.dp))
                T(Ask.yes, 14f, 600, if (Ask.field == null) Color(0xffff6b5e) else p.ac, Modifier.tap { Ask.close(true) }.padding(14.dp, 12.dp))
            }
        }
    }
}

/** Bilder im Vollbild: wischen, mit zwei Fingern vergrößern, doppelt tippen. */
object Pics {
    class P(val url: String, val title: String, val item: Item? = null)

    var list by mutableStateOf<List<P>>(emptyList())
        private set
    var at = 0
        private set

    fun open(l: List<P>, i: Int) {
        at = maxOf(0, i)
        list = l
    }

    fun close() {
        list = emptyList()
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun PicsLayer() {
    val l = Pics.list
    if (l.isEmpty()) return
    val page = rememberPagerState(Pics.at) { l.size }
    var big by remember { mutableStateOf(false) }
    BackHandler { Pics.close() }
    Box(Modifier.fillMaxSize().background(Color.Black)) {
        HorizontalPager(page, Modifier.fillMaxSize(), userScrollEnabled = !big, key = { l[it].url }) { i ->
            val x = l[i].item
            val here = page.currentPage == i
            // Liegt das Bild noch nicht auf dem Node, muss er es erst aus dem Netz holen, sonst wartet /file/ ins Leere
            var ready by remember(l[i].url) { mutableStateOf(x == null || x.local) }
            var note by remember(l[i].url) { mutableStateOf("lädt …") }
            LaunchedEffect(here, l[i].url) {
                if (!here || ready || x == null) return@LaunchedEffect
                try {
                    Files.prep(x)
                    Lib.know(x)
                    val j = Api.post("/api/get/" + x.sd + "?watch=1")
                    if (j.optBoolean("ok")) ready = true else note = j.optString("error", "Fehler")
                } catch (e: kotlinx.coroutines.CancellationException) {
                    throw e
                } catch (e: Exception) {
                    note = "Node nicht erreichbar"
                }
            }
            Box(Modifier.fillMaxSize(), Alignment.Center) {
                if (note.isNotEmpty()) T(note, 14f, 400, Color(0xb3ffffff))
                if (ready) Zoom(l[i].url, here, { note = if (it) "" else "Bild konnte nicht geladen werden" }) { big = it }
            }
        }
        Row(Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.safeDrawing).padding(6.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(44.dp).clip(CircleShape).background(Color(0x80000000)).tap { Pics.close() }, Alignment.Center) { Ic(Icons.close, 20.dp, Color.White, stroke = 2f) }
            T(l[page.currentPage].title, 14f, 500, Color.White, Modifier.weight(1f).padding(horizontal = 12.dp), max = 1, raw = true)
            if (l.size > 1) T("${page.currentPage + 1} / ${l.size}", 13f, 400, Color(0xb3ffffff), Modifier.padding(end = 10.dp))
        }
        l[page.currentPage].item?.let { x ->
            val ctx = LocalContext.current
            Row(
                Modifier.align(Alignment.BottomCenter).fillMaxWidth().windowInsetsPadding(WindowInsets.safeDrawing).background(Color(0x80000000)).padding(8.dp, 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val b = Modifier.padding(10.dp, 11.dp)
                val c = Color(0xffececee)
                if (x.channel.isNotEmpty()) T(x.channel + " ›", 14f, 600, c, Modifier.weight(1f, false).tap { if (x.channelId.isNotEmpty()) { Pics.close(); Store.channel(x.channelId, x.channel) } }.then(b), max = 1, raw = true)
                if (x.claim.isNotEmpty() && x.name.isNotEmpty()) T("Tip", 14f, 400, c, Modifier.tap { Pics.close(); Tip.open(x.name, x.claim, x.head) }.then(b))
                if (x.url.isNotEmpty()) T("Teilen", 14f, 400, c, Modifier.tap { share(ctx, x) }.then(b))
                T("Speichern", 14f, 400, c, Modifier.tap {
                    Store.scope.launch {
                        try {
                            FileSheet.save(ctx.applicationContext, x) { Store.say(it) }
                        } catch (e: Exception) {
                            Store.say("Laden fehlgeschlagen.")
                        }
                    }
                }.then(b))
            }
        }
    }
}

private var last = 0L

/** Ein Bild, das sich mit zwei Fingern oder doppeltem Tippen vergrößern lässt. big meldet, ob es gerade vergrößert ist (dann blättert Wischen nicht). */
@Composable
fun Zoom(model: Any, on: Boolean, done: (Boolean) -> Unit = {}, big: (Boolean) -> Unit) {
    var z by remember(model) { mutableFloatStateOf(1f) }
    var o by remember(model) { mutableStateOf(Offset.Zero) }
    if (on) LaunchedEffect(z) { big(z > 1.01f) }
    LaunchedEffect(on) {
        if (!on) {
            z = 1f
            o = Offset.Zero
        }
    }
    Box(
        Modifier.fillMaxSize().pointerInput(model) {
            awaitEachGesture {
                val d = awaitFirstDown(false)
                val quick = d.uptimeMillis - last < 280
                last = d.uptimeMillis
                if (quick) {
                    z = if (z > 1.01f) 1f else 2.5f
                    o = Offset.Zero
                    last = 0
                }
                do {
                    val e = awaitPointerEvent()
                    if (e.changes.size > 1 || z > 1.01f) {
                        z = (z * e.calculateZoom()).coerceIn(1f, 6f)
                        val lim = Offset(size.width * (z - 1) / 2, size.height * (z - 1) / 2)
                        val n = o + e.calculatePan()
                        o = Offset(n.x.coerceIn(-lim.x, lim.x), n.y.coerceIn(-lim.y, lim.y))
                        e.changes.forEach { if (it.positionChanged()) it.consume() }
                    }
                } while (e.changes.any { it.pressed })
            }
        },
    ) {
        AsyncImage(
            model, null, Modifier.fillMaxSize().graphicsLayer {
                scaleX = z
                scaleY = z
                translationX = o.x
                translationY = o.y
            },
            contentScale = ContentScale.Fit,
            onState = { if (it is AsyncImagePainter.State.Success) done(true) else if (it is AsyncImagePainter.State.Error) done(false) },
        )
    }
}
