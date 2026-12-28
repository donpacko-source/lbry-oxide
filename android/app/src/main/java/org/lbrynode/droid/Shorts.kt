package org.lbrynode.droid

import android.annotation.SuppressLint
import android.content.Context
import android.os.Build
import android.view.TextureView
import androidx.activity.compose.BackHandler
import androidx.annotation.OptIn
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.VerticalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.VideoSize
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import coil.compose.AsyncImage
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Shorts: gleiche Auswahl, gleiche Reihenfolge und gleiches Vorladen wie auf der Webseite. */
@OptIn(UnstableApi::class)
object Shorts {
    private lateinit var app: Context
    var open by mutableStateOf(false)
    var mode by mutableStateOf("disc")
    val items = mutableStateListOf<Item>()
    var msg by mutableStateOf("")
    var muted by mutableStateOf(true)
    var cur by mutableIntStateOf(0)
    var talk by mutableStateOf<Talk?>(null)
    private val seen = HashSet<String>()
    private var off = 0
    private var step = 0
    private var empty = 0
    private var end = false
    private var busy = false

    /** Steigt bei jedem Neuladen: Alte Antworten zählen dann nicht mehr, und die Liste beginnt wieder oben. */
    var gen by mutableIntStateOf(0)
        private set

    private val warm = HashSet<String>()
    private val queue = ArrayDeque<Item>()
    private var pumps = 0
    private val got = HashSet<String>()

    fun init(c: Context, m: String) {
        app = c.applicationContext
        mode = m
        // Wie bisher: kurz nach dem Start und dann jede Stunde (bei „live“ alle 10 Minuten) die nächsten Shorts bereitlegen
        Store.scope.launch {
            delay(5_000)
            while (isActive) {
                if (Store.ready && Acc.shPre != "aus" && !open) {
                    if (items.isNotEmpty()) reset(mode, false)
                    fill()
                }
                delay(if (Acc.shPre == "live") 600_000L else 3_600_000L)
            }
        }
    }

    fun enter() {
        Play.pause()
        Play.min = true
        open = true
        if (items.isEmpty()) Store.scope.launch { more() }
    }

    fun leave() {
        open = false
        talk = null
        Tubes.drop()
    }

    fun pick(m: String) {
        if (m == mode) return
        Store.put("shmode", m)
        reset(m, true)
    }

    private fun reset(m: String, load: Boolean) {
        gen++
        mode = m
        items.clear()
        seen.clear()
        warm.clear()
        queue.clear()
        off = 0
        step = 0
        empty = 0
        end = false
        busy = false
        cur = 0
        msg = ""
        Tubes.drop()
        if (load) Store.scope.launch { more() }
    }

    private fun short(x: Item): Boolean {
        if (x.kind == "channel" || x.sd.isEmpty() || x.claim.isEmpty() || x.fee || Acc.hidden(x)) return false
        return x.tags.any { it.equals("short", true) || it.equals("shorts", true) } || x.duration in 1..90
    }

    private fun add(l: List<Item>): Int {
        val n = l.filter { short(it) && seen.add(it.claim) }
        items.addAll(n)
        return n.size
    }

    suspend fun more() {
        if (busy || end) return
        busy = true
        val g = gen
        try {
            if (mode == "abos") {
                msg = "lade Abos …"
                val l = Feed.fromSubs()
                if (g != gen) return
                end = true
                msg = ""
                if (l == null) msg = "Noch keine Abos. Wechsle zu „Entdecken“ oder abonniere einen Kanal."
                else if (add(l) == 0) msg = "Keine Shorts in deinen Abos. Probiere „Entdecken“."
            } else {
                // Erst filtert der Suchserver nach Länge, dann helfen die Schlagworte „shorts“ und „short“
                while (!end) {
                    val tag = listOf("", "shorts", "short")[step]
                    val j = Api.get("/api/discover?" + (if (step == 0) "kind=short&" else "") + "order=trend&days=30&lang=" + Feed.lang() + "&tags=$tag&offset=$off")
                    if (g != gen) return
                    off += 12
                    val a = Item.list(j.optJSONArray("items"))
                    val n = add(a)
                    empty = if (n > 0) 0 else empty + 1
                    if (!j.optBoolean("ok") || a.isEmpty() || empty >= 4) {
                        empty = 0
                        off = 0
                        if (step < 2) step++ else end = true
                    }
                    if (n > 0) break
                }
                msg = if (items.isEmpty() && end) "Keine Shorts gefunden." else ""
            }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            if (g == gen) msg = "nicht erreichbar"
        } finally {
            if (g == gen) busy = false
        }
    }

    private suspend fun fill() {
        if (Store.hold()) return
        var n = 0
        while (items.size < 20 && !end && n++ < 8) more()
        items.drop(if (cur > 0) cur + 1 else 0).take(20).forEach { warmUp(it) }
    }

    /** Dem Node sagen, dass er das Video holen soll. Ohne diesen Auftrag wartet /file/ ins Leere. */
    fun get(x: Item) {
        if (x.local || !got.add(x.sd)) return
        Lib.know(x)
        Store.scope.launch {
            try {
                val j = Api.post("/api/get/" + x.sd + "?watch=pre")
                if (!j.optBoolean("ok")) {
                    got.remove(x.sd)
                    if (items.getOrNull(cur)?.sd == x.sd && open) Store.say(j.optString("error", "Fehler"))
                }
            } catch (e: Exception) {
                got.remove(x.sd)
            }
        }
    }

    /** Jetzt wird es wirklich angesehen, bis dahin war es nur vorgeladen. */
    private fun seen(x: Item) {
        if (!x.local) Store.scope.launch {
            try {
                Api.post("/api/get/" + x.sd + "?watch=1")
            } catch (e: Exception) {
            }
        }
    }

    fun url(x: Item) = Api.BASE + "/file/" + x.sd + "?live=1" + if (x.size > 0) "&size=" + x.size else ""

    fun near(i: Int) {
        cur = i
        for (k in 2..20) items.getOrNull(i + k)?.let { warmUp(it) }
        if (i >= items.size - 3) Store.scope.launch { more() }
    }

    /** Im Mobilnetz (außer Stufe Performance) lädt nur das Short, das man gerade ansieht. */
    private fun warmUp(x: Item) {
        if (Store.hold() || !warm.add(x.sd)) return
        queue.add(x)
        pump()
    }

    private fun pump() {
        if (Store.hold()) {
            queue.forEach { warm.remove(it.sd) }
            queue.clear()
            return
        }
        while (pumps < 2 && queue.isNotEmpty()) {
            val x = queue.removeFirst()
            pumps++
            get(x)
            Store.scope.launch {
                withContext(Dispatchers.IO) {
                    try {
                        val c = Api.open(url(x))
                        try {
                            c.connectTimeout = 4_000
                            c.readTimeout = 25_000
                            c.setRequestProperty("Range", "bytes=0-262143")
                            if (c.responseCode < 400) c.inputStream.read()
                        } finally {
                            c.disconnect()
                        }
                    } catch (e: Exception) {
                    }
                }
                pumps--
                pump()
            }
        }
    }

    /** Zwei Player im Wechsel: einer zeigt das aktuelle Short, der andere hält das nächste bereit. */
    object Tubes {
        class Tube(val exo: ExoPlayer) {
            var x by mutableStateOf<Item?>(null)
            var ratio by mutableFloatStateOf(9 / 16f)
            var wait by mutableStateOf(true)
            var bad by mutableStateOf(false)
            var fails = 0
        }

        val two = mutableStateListOf<Tube>()

        private fun make(): Tube {
            val e = ExoPlayer.Builder(app)
                .setMediaSourceFactory(DefaultMediaSourceFactory(Api.source(8_000, 60_000)))
                .setLoadControl(DefaultLoadControl.Builder().setBufferDurationsMs(3_000, 12_000, 500, 1_000).setTargetBufferBytes(6 * 1024 * 1024).build())
                .setAudioAttributes(AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MOVIE).build(), false)
                .build()
            e.repeatMode = Player.REPEAT_MODE_ONE
            val t = Tube(e)
            e.addListener(object : Player.Listener {
                override fun onVideoSizeChanged(v: VideoSize) {
                    if (v.width > 0 && v.height > 0) t.ratio = v.width * v.pixelWidthHeightRatio / v.height
                }

                override fun onPlaybackStateChanged(state: Int) {
                    t.wait = state == Player.STATE_BUFFERING || state == Player.STATE_IDLE
                    if (state == Player.STATE_READY) {
                        t.fails = 0
                        t.bad = false
                    }
                }

                override fun onPlayerError(error: PlaybackException) {
                    val x = t.x ?: return
                    // Ein Blob kann noch unterwegs sein: erst nach mehreren Versuchen aufgeben
                    if (++t.fails > 8) {
                        t.bad = true
                        t.wait = false
                        return
                    }
                    Store.scope.launch {
                        delay(1_200L * t.fails)
                        if (t.x?.sd == x.sd) e.prepare()
                    }
                }
            })
            two.add(t)
            return t
        }

        private fun put(t: Tube, x: Item) {
            if (t.x?.sd == x.sd) return
            t.x = x
            t.bad = false
            t.wait = true
            t.fails = 0
            get(x)
            t.exo.setMediaItem(MediaItem.fromUri(url(x)))
            t.exo.prepare()
        }

        fun show(i: Int) {
            val x = items.getOrNull(i) ?: return
            val t = two.firstOrNull { it.x?.sd == x.sd } ?: two.firstOrNull { it.x == null } ?: if (two.size < 2) make() else two.first { it.x?.sd != items.getOrNull(i + 1)?.sd }
            put(t, x)
            two.filter { it !== t }.forEach { it.exo.pause() }
            t.exo.volume = if (muted) 0f else 1f
            t.exo.play()
            seen(x)
            val n = items.getOrNull(i + 1) ?: return
            if (Store.hold() && !n.local && n.sd !in got) return
            val o = two.firstOrNull { it !== t } ?: make()
            o.exo.playWhenReady = false
            put(o, n)
        }

        fun of(x: Item) = two.firstOrNull { it.x?.sd == x.sd }

        fun sound() = two.forEach { it.exo.volume = if (muted) 0f else 1f }

        fun pause() = two.forEach { it.exo.pause() }

        fun drop() {
            two.forEach { it.exo.release() }
            two.clear()
        }
    }
}

@Composable
fun ShortsScreen() = key(Shorts.gen) { ShortsList() }

@Composable
private fun ShortsList() {
    val s = rememberPagerState(Shorts.cur) { Shorts.items.size }
    BackHandler(Shorts.talk == null) { Shorts.leave() }
    LaunchedEffect(s.settledPage, Shorts.items.size > s.settledPage, Shorts.items.size > s.settledPage + 1) {
        if (Shorts.items.size > s.settledPage) {
            Shorts.near(s.settledPage)
            Shorts.Tubes.show(s.settledPage)
        }
    }
    DisposableEffect(Unit) { onDispose { Shorts.Tubes.drop() } }
    Box(Modifier.fillMaxSize().background(Color.Black)) {
        if (Shorts.items.isNotEmpty()) VerticalPager(s, Modifier.fillMaxSize(), key = { Shorts.items.getOrNull(it)?.claim ?: it }) { i -> Shorts.items.getOrNull(i)?.let { Page(it, i, s) } }
        if (Shorts.msg.isNotEmpty() || Shorts.items.isEmpty()) {
            T(Shorts.msg.ifEmpty { "lade …" }, 14f, 400, Color(0xffbbbbbb), Modifier.align(Alignment.Center).padding(30.dp), lh = 20f, align = androidx.compose.ui.text.style.TextAlign.Center)
        }
        Row(
            Modifier.fillMaxWidth().background(Brush.verticalGradient(listOf(Color(0x8c000000), Color.Transparent))).padding(top = 10.dp, bottom = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(22.dp, Alignment.CenterHorizontally),
        ) {
            if (pal.kl) KChoice(listOf("disc" to "Entdecken", "abos" to "Abos"), Shorts.mode) { Shorts.pick(it) } else listOf("abos" to "Abos", "disc" to "Entdecken").forEach { (k, n) ->
                val on = Shorts.mode == k
                T(
                    n, 16f, 700, if (on) Color.White else Color(0xa6ffffff),
                    Modifier.tap { Shorts.pick(k) }.drawBehind { if (on) drawRect(Color.White, Offset(0f, size.height - 2.dp.toPx()), Size(size.width, 2.dp.toPx())) }.padding(6.dp, 5.dp),
                )
            }
        }
        Shorts.talk?.let { TalkSheet(it) }
    }
}

@SuppressLint("ClickableViewAccessibility")
@Composable
private fun Page(x: Item, i: Int, s: PagerState) {
    val ctx = LocalContext.current
    val t = Shorts.Tubes.of(x)
    val here = s.settledPage == i
    var paused by remember(x.claim) { mutableStateOf(false) }
    var part by remember(x.claim) { mutableFloatStateOf(0f) }
    var hint by remember { mutableStateOf(false) }
    LaunchedEffect(here, t) {
        if (!here) paused = false
        while (here && t != null) {
            val d = t.exo.duration
            part = if (d > 0) t.exo.currentPosition.toFloat() / d else 0f
            delay(200)
        }
    }
    LaunchedEffect(hint) {
        if (hint) {
            delay(3_200)
            hint = false
        }
    }
    Box(
        Modifier.fillMaxSize().background(Color.Black).clipToBounds().pointerInput(x.claim, t) {
            detectTapGestures(onDoubleTap = {}, onTap = {
                t?.exo?.let { e ->
                    if (e.playWhenReady) e.pause() else e.play()
                    paused = !e.playWhenReady
                }
            })
        },
    ) {
        thumbUrl(x.thumb)?.let {
            AsyncImage(it, null, (if (Build.VERSION.SDK_INT >= 31) Modifier.blur(18.dp) else Modifier).fillMaxSize(), contentScale = ContentScale.Crop)
            Box(Modifier.fillMaxSize().background(Color(0x80000000)))
        }
        if (t != null) {
            BoxWithConstraints(Modifier.fillMaxSize(), Alignment.Center) {
                val r = t.ratio
                // Hochkant füllt den ganzen Schirm, Querformat wird ganz gezeigt
                val wide = maxWidth / maxHeight
                val fill = r < 1f
                val byH = if (fill) r > wide else r < wide
                val w = if (byH) maxHeight * r else maxWidth
                val h = if (byH) maxHeight else maxWidth / r
                AndroidView({ TextureView(it) }, Modifier.requiredSize(w, h), onRelease = { v -> t.exo.clearVideoTextureView(v) }, update = { v -> t.exo.setVideoTextureView(v) })
            }
        }
        Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().fillMaxHeight(.46f).background(Brush.verticalGradient(listOf(Color.Transparent, Color(0xb8000000)))))
        if (here && (t == null || t.wait) && !paused) Spinner(Modifier.align(Alignment.Center))
        if (paused) {
            Box(Modifier.align(Alignment.Center).size(70.dp).background(Color(0x73000000), CircleShape), Alignment.Center) { Ic(Icons.play, 34.dp, Color.White, Modifier.padding(start = 4.dp), fill = true) }
        }
        Column(Modifier.align(Alignment.BottomStart).padding(start = 14.dp, end = 84.dp, bottom = 20.dp)) {
            LaunchedEffect(x.channelId) { Chans.want(x.channelId, x.channel) }
            Row(Modifier.tap { Chan.open(x.channelId, x.channel) }, verticalAlignment = Alignment.CenterVertically) {
                Avatar(x.channel, 32.dp, Chans.img[x.channelId])
                T(x.channel, 15f, 700, Color.White, Modifier.padding(start = 8.dp), max = 1, raw = true)
            }
            T(x.head, 14f, 400, Color.White, Modifier.padding(top = 6.dp), lh = 19f, max = 2, raw = true)
            T(if (t?.bad == true) tr("lädt nicht – wische weiter") else listOf(Fmt.dur(x.duration), Fmt.ago(x.release)).filter { it.isNotEmpty() }.joinToString(" · "), 12f, 400, Color(0xbfffffff), Modifier.padding(top = 4.dp), raw = true)
        }
        Column(Modifier.align(Alignment.BottomEnd).padding(end = 10.dp, bottom = 24.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            LaunchedEffect(Unit) { if (Lists.picks.isEmpty()) Lists.load() }
            Round(Icons.repost, x.claim in Lists.picks) { Lists.pick(x) }
            Box(contentAlignment = Alignment.BottomCenter) {
                Round(Icons.heart, false, .5f) { hint = true }
                T("bald", 8f, 400, Color.White, Modifier.background(Color(0xa6000000), RoundedCornerShape(8.dp)).padding(5.dp, 1.dp))
            }
            Round(Icons.msg) { Shorts.talk = Talk(x.claim, x.channelId).also { it.load() } }
            Round(Icons.more, fill = true) { Store.more = x }
            Round(Icons.out) { share(ctx, x) }
            Box(Modifier.size(48.dp).background(Color(0x24ffffff), CircleShape).tap { Tip.open(x.name, x.claim, x.head) }, Alignment.Center) {
                Mark(Modifier.size(26.dp))
            }
            Round(if (Shorts.muted) Icons.mute else Icons.snd) {
                Shorts.muted = !Shorts.muted
                Shorts.Tubes.sound()
            }
        }
        if (hint) {
            T(
                "Bald: Health-Status. Zeigt, wie gesund dieses Video im Netzwerk ist, also wie viele Peers es über das DHT anbieten.", 13f, 400, Color.White,
                Modifier.align(Alignment.BottomStart).padding(start = 12.dp, end = 70.dp, bottom = 90.dp).background(Color(0xc7000000), RoundedCornerShape(12.dp)).padding(12.dp, 10.dp), lh = 18f,
            )
        }
        Box(Modifier.align(Alignment.BottomStart).fillMaxWidth().height(3.dp).background(Color(0x33ffffff)))
        Box(Modifier.align(Alignment.BottomStart).fillMaxWidth(part.coerceIn(0f, 1f)).height(3.dp).background(Color.White))
    }
}

@Composable
private fun Round(d: List<String>, on: Boolean = false, alpha: Float = 1f, fill: Boolean = false, act: () -> Unit) {
    val c = (if (on) Color(0xff19c9b8) else Color.White).copy(alpha = alpha)
    Box(Modifier.size(48.dp).background(Color(0x24ffffff), CircleShape).tap(act), Alignment.Center) { Ic(d, 24.dp, c, stroke = if (on) 2.6f else 1.9f, fill = fill) }
}

/** Ladekreis. Dreht sich in Schritten, das kostet weniger als eine laufende Animation. */
@Composable
fun Spinner(modifier: Modifier = Modifier) {
    var a by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(50)
            a = (a + 22.5f) % 360f
        }
    }
    Canvas(modifier.size(34.dp)) {
        val w = 3.dp.toPx()
        drawCircle(Color(0x40ffffff), size.width / 2 - w / 2, style = Stroke(w))
        drawArc(Color.White, a, 90f, false, Offset(w / 2, w / 2), Size(size.width - w, size.height - w), style = Stroke(w))
    }
}

@Composable
private fun TalkSheet(t: Talk) {
    val p = pal
    val r = RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)
    BackHandler { Shorts.talk = null }
    Box(Modifier.fillMaxSize().tap { Shorts.talk = null }, Alignment.BottomCenter) {
        Column(Modifier.fillMaxWidth().fillMaxHeight(.68f).clip(r).background(p.card).tap { }) {
            Row(Modifier.fillMaxWidth().padding(16.dp, 6.dp), verticalAlignment = Alignment.CenterVertically) {
                T("Kommentare", 16f, 700, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { Shorts.talk = null }.padding(8.dp))
            }
            Box(Modifier.fillMaxWidth().height(1.dp).background(p.bd))
            LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(14.dp, 12.dp)) { talk(t) }
        }
    }
}
