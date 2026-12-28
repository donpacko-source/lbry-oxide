package org.lbrynode.droid

import androidx.compose.foundation.layout.width
import android.view.ViewGroup
import androidx.annotation.OptIn
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.util.UnstableApi
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView

@OptIn(UnstableApi::class)
@Composable
fun Video(modifier: Modifier, controls: Boolean) {
    AndroidView(
        factory = {
            PlayerView(it).apply {
                layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
                setShowNextButton(false)
                setShowPreviousButton(false)
                setShowBuffering(PlayerView.SHOW_BUFFERING_WHEN_PLAYING)
                resizeMode = AspectRatioFrameLayout.RESIZE_MODE_FIT
                setKeepContentOnPlayerReset(true)
                if (controls) setFullscreenButtonClickListener { Play.full = !Play.full }
            }
        },
        modifier = modifier,
        onRelease = { it.player = null },
        update = {
            it.useController = controls
            it.player = Play.exo
        },
    )
}

@Composable
private fun RoundButton(d: List<String>, on: () -> Unit) {
    Box(Modifier.size(34.dp).background(Color(0xb3141414), CircleShape).tap(on), Alignment.Center) { Ic(d, 17.dp, Color.White, stroke = 2f) }
}

/** Das geöffnete Video: Bild oben, darunter Titel, Knöpfe, Kanal, Kommentare und die nächsten Videos. */
@Composable
fun PlayerScreen() {
    val x = Play.item ?: return
    val p = pal
    val ctx = LocalContext.current
    val conf = LocalConfiguration.current
    var side by remember { mutableStateOf("c") }
    Column(Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxWidth().background(Color.Black), Alignment.Center) {
            val h = minOf(conf.screenWidthDp / Play.ratio.coerceIn(.4f, 3f), conf.screenHeightDp * .56f)
            Video(Modifier.fillMaxWidth().height(h.dp), true)
            Row(Modifier.align(Alignment.TopEnd).padding(6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                RoundButton(Icons.down) { Play.min = true }
                RoundButton(Icons.close) { Play.close() }
            }
        }
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(Side, 10.dp, Side, 24.dp)) {
            item {
                T(x.head, 15f, 600, lh = 20f, raw = true)
                Row(Modifier.fillMaxWidth().padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                    T(speedText(), 12.5f, 600, p.mut, Modifier.tap { Play.faster() }.padding(10.dp, 8.dp))
                    PinButton(x)
                    Box(Modifier.size(40.dp, 36.dp).tap { share(ctx, x) }, Alignment.Center) { Ic(Icons.share, 18.dp, p.mut, stroke = 1.8f) }
                    Box(Modifier.size(40.dp, 36.dp).tap { Tip.open(x.name, x.claim, x.head) }, Alignment.Center) {
                        Mark(Modifier.size(18.dp))
                    }
                    Box(Modifier.size(40.dp, 36.dp).tap { Store.more = x }, Alignment.Center) { Ic(Icons.more, 19.dp, p.mut, fill = true) }
                }
                PinCard(x)
                T(Play.line, 11f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 15f)
                Play.soon?.let { (n, s) ->
                    Row(Modifier.fillMaxWidth().padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                        T(tr("Nächstes Video in") + " $s s: " + n.head, 13f, 500, modifier = Modifier.weight(1f), max = 2, lh = 17f, raw = true)
                        Btn("Jetzt", c = p.ac) { Play.jump() }
                        Btn("Abbrechen") { Play.stay() }
                    }
                }
                Chapters(x)
                Row(Modifier.fillMaxWidth().padding(top = 10.dp).tap { Store.channel(x.channelId, x.channel) }, verticalAlignment = Alignment.CenterVertically) {
                    LaunchedEffect(x.channelId) { Chans.want(x.channelId, x.channel) }
                    Avatar(x.channel, 36.dp, Chans.img[x.channelId])
                    Column(Modifier.padding(start = 10.dp)) {
                        T(x.channel, 15f, 700, max = 1, raw = true)
                        T("Zum Kanal des Anbieters", 12f, 400, p.mut, Modifier.padding(top = 3.dp))
                    }
                }
                Seen(x)
                Row(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 14.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    val names = listOf("c" to ("💬 " + tr("Kommentare") + (Play.talk?.total ?: 0).let { if (it > 0) " $it" else "" }), "n" to "Nächste", "i" to "Info").filter { it.first != "i" || x.desc.isNotBlank() }
                    if (p.kl) KChoice(names, side) { side = it } else names.forEach { (k, n) ->
                        val on = side == k
                        T(
                            n, 14f, 500, if (on) p.fg else p.mut,
                            Modifier.weight(1f).tap { side = k }.drawBehind {
                                if (on) drawRect(p.ac, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx()))
                            }.padding(vertical = 8.dp),
                            align = TextAlign.Center, max = 1,
                        )
                    }
                }
                when (side) {
                    "n" -> T("Als Nächstes", 15f, 700, modifier = Modifier.padding(bottom = 10.dp))
                    "i" -> T(x.desc, 14f, 400, p.mut, lh = 20f, raw = true)
                }
            }
            if (side == "n") {
                items(Play.next, key = { it.claim }) {
                    Column {
                        VideoRow(it, 128.dp, true)
                        Box(Modifier.padding(vertical = 10.dp).fillMaxWidth().height(1.dp).background(p.bd))
                    }
                }
            } else if (side == "c") {
                Play.talk?.let { talk(it) }
            }
        }
    }
}

private fun speedText(): String {
    val s = Play.speed
    return (if (s == s.toInt().toFloat()) s.toInt().toString() else s.toString().replace('.', ',')) + "×"
}

/** Verkleinerter Player über der unteren Leiste. */
@Composable
fun MiniPlayer(modifier: Modifier = Modifier) {
    val x = Play.item ?: return
    val p = pal
    Row(
        modifier.fillMaxWidth().padding(8.dp).clip(RoundedCornerShape(14.dp)).background(p.card).border(1.dp, p.bd, RoundedCornerShape(14.dp)).tap { Play.min = false },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Video(when (Prefs.get("mp_size")) { "klein" -> Modifier.size(90.dp, 51.dp); "gross" -> Modifier.size(152.dp, 86.dp); else -> Modifier.size(112.dp, 63.dp) }, false)
        Column(Modifier.weight(1f).padding(horizontal = 10.dp)) {
            T(x.head, 13f, 600, max = 1, raw = true)
            T(x.channel, 11.5f, 400, p.mut, Modifier.padding(top = 3.dp), max = 1, raw = true)
        }
        T(if (Play.playing) "❚❚" else "▶", 15f, 600, p.fg, Modifier.tap { Play.toggle() }.padding(10.dp))
        Box(Modifier.size(40.dp).tap { Play.close() }, Alignment.Center) { Ic(Icons.close, 17.dp, p.mut, stroke = 2f) }
    }
}

/** Aufrufe unter dem Video, nur wenn der Betreiber sie freigegeben hat */
@Composable
private fun Seen(x: Item) {
    var n by remember(x.sd) { mutableStateOf(-1L) }
    LaunchedEffect(x.sd) {
        if (x.sd.isNotEmpty()) try {
            val j = Api.get("/api/views/public?sd=" + x.sd)
            if (j.optBoolean("ok") && j.optBoolean("public")) n = j.optLong("views")
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    if (n >= 0) T(nf(n) + " " + tr("Aufrufe"), 13f, 500, pal.mut, Modifier.padding(top = 8.dp), raw = true)
}

/** Kapitel aus der Beschreibung: Leiste mit Fortschritt und eine Liste zum Springen */
@Composable
private fun Chapters(x: Item) {
    val l = remember(x.desc) { Chap.of(x.desc) }
    if (l.isEmpty()) return
    val p = pal
    var t by remember(x.sd) { mutableStateOf(0L) }
    var all by remember(x.sd) { mutableStateOf(0L) }
    var open by remember(x.sd) { mutableStateOf(false) }
    LaunchedEffect(x.sd) {
        while (true) {
            Play.exo?.let {
                t = it.currentPosition
                all = it.duration
            }
            kotlinx.coroutines.delay(500)
        }
    }
    if (all <= 0 || l.last().t * 1000L >= all) return
    val at = l.indexOfLast { it.t * 1000L <= t + 50 }.coerceAtLeast(0)
    val end = { i: Int -> if (i + 1 < l.size) l[i + 1].t * 1000L else all }
    val go = { c: Chap.C ->
        Play.exo?.let {
            it.seekTo(c.t * 1000L)
            it.play()
        }
        Unit
    }
    Row(Modifier.fillMaxWidth().padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(3.dp)) {
        l.forEachIndexed { i, c ->
            val a = c.t * 1000L
            val z = end(i)
            Box(Modifier.weight((z - a).toFloat().coerceAtLeast(1f)).tap { go(c) }.padding(vertical = 5.dp)) { Bar(((t - a).toFloat() / (z - a)).coerceIn(0f, 1f)) }
        }
    }
    Row(Modifier.fillMaxWidth().tap { open = !open }.padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        T(l[at].n, 13f, 400, modifier = Modifier.weight(1f), max = 1, raw = true)
        T(if (open) "▴" else "▾", 13f, 400, p.mut, raw = true)
    }
    if (open) l.forEachIndexed { i, c ->
        Line()
        Row(Modifier.fillMaxWidth().tap { go(c) }.padding(vertical = 9.dp)) {
            T(Chap.clock(c.t), 13f, 400, p.mut, Modifier.width(64.dp), raw = true)
            T(c.n, 13f, if (i == at) 600 else 400, if (i == at) p.ac else p.fg, raw = true)
        }
    }
}
