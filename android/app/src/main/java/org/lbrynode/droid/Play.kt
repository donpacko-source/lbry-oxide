package org.lbrynode.droid

import android.content.Context
import android.content.Intent
import androidx.annotation.OptIn
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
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
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/** Der Player. Es gibt genau einen, er wird erst beim ersten Video angelegt und beim Schließen wieder freigegeben. */
@OptIn(UnstableApi::class)
object Play {
    lateinit var app: Context
        private set
    var item by mutableStateOf<Item?>(null)
        private set
    var exo by mutableStateOf<ExoPlayer?>(null)
        private set

    private var tiny by mutableStateOf(false)

    /** In diesem Bereich stand der große Player, als man woanders hinging */
    private var big = ""

    /** Verkleinert unten, die Liste ist wieder frei. */
    var min: Boolean
        get() = tiny
        set(v) {
            if (v != tiny) big = ""
            tiny = v
        }

    /** In einen anderen Bereich: Das Video läuft klein weiter. Kommt man dorthin zurück, wo es groß war, ist es wieder groß. */
    fun move(from: String, to: String) {
        if (item != null && min && from != to && big == to) {
            min = false
            return
        }
        val was = !min
        min = true
        if (was && item != null && from != to) big = from
    }
    var full by mutableStateOf(false)
    var ratio by mutableFloatStateOf(16 / 9f)
    var line by mutableStateOf("")
    var playing by mutableStateOf(false)
    var speed by mutableFloatStateOf(1f)
    val next = mutableStateListOf<Item>()

    /** Es lädt gerade. Das Logo zeigt es an, auf Wunsch vibriert das Handy. */
    var busy by mutableStateOf(false)
        private set

    /** Bild-in-Bild: Die App ist nur noch das kleine Fenster mit dem Video */
    var pip by mutableStateOf(false)

    /** Zuletzt hat die App selbst ein anderes Fenster geöffnet, zum Beispiel „Teilen“. Dann kein Bild-in-Bild. */
    var left = 0L

    /** Das nächste Video und in wie vielen Sekunden es startet */
    var soon by mutableStateOf<Pair<Item, Int>?>(null)
        private set
    private var count: Job? = null

    private fun busy(b: Boolean) {
        if (b != busy) busy = b
        Buzz.loading(app, b)
    }
    var talk by mutableStateOf<Talk?>(null)
    private var tick: Job? = null
    private var t0 = 0L
    private var fails = 0

    fun init(c: Context) {
        app = c.applicationContext
    }

    fun open(x: Item, sure: Boolean = false) {
        if (x.sd.isEmpty()) return
        if (!Store.ready) return Store.soon { open(x, sure) }
        if (Pay.gate(x) { open(x.copy(fee = false), sure) }) return
        if (other(x)) return
        stay()
        if (item?.sd == x.sd) {
            min = false
            exo?.play()
            return
        }
        if (!sure && LoadAsk.watch(x) { open(x, true) }) return
        keep()
        item = x
        min = false
        busy(true)
        Lib.know(x)
        ratio = 16 / 9f
        fails = 0
        t0 = System.currentTimeMillis()
        line = "Start: lädt …"
        Store.scope.launch {
            // Erst dem Node sagen, dass er das Video holen soll, sonst wartet /file/ ins Leere. Nur zum Ansehen: Es darf später wieder weg
            if (!x.local) try {
                val j = Api.post("/api/get/" + x.sd + "?watch=1")
                if (!j.optBoolean("ok")) {
                    val e = j.optString("error", "Fehler")
                    Store.say(e)
                    if (item?.sd == x.sd) {
                        line = e
                        busy(false)
                    }
                    return@launch
                }
            } catch (e: Exception) {
                Store.say("Node nicht erreichbar")
            }
            if (item?.sd == x.sd) load(x, Resume.pos(x.sd), Prefs.on("autoplay"))
        }
        Store.scope.launch { info(x) }
    }

    /** Texte, Bücher, Bilder und Programme gehören nicht in den Player. */
    fun other(x: Item): Boolean {
        val k = Kind.of(x.file).takeIf { Kind.ext(x.file).isNotEmpty() }
        val m = x.media
        when {
            Reader.kindOf(x).isNotEmpty() -> Reader.open(app, x)
            k == "image" || k == null && m.startsWith("image/") -> Pics.open(listOf(Pics.P(Files.url(x), x.head, x)), 0)
            k == "video" || k == "audio" || k == null && (m.isEmpty() || m.startsWith("video/") || m.startsWith("audio/")) -> return false
            else -> FileSheet.open(x)
        }
        return true
    }

    /** Ein Video, das schon auf dem Handy liegt, nur anhand seiner Kennung öffnen (von außen, zum Beispiel aus einer Mitteilung). */
    fun openLocal(sd: String, title: String) {
        if (sd.length != 96 || sd.any { it !in "0123456789abcdef" }) return
        open(Item("", title, "stream", title, "", "", sd, 0, "video/mp4", "", 0, 0, "", true, "", "", false, 0))
    }

    private fun load(x: Item, pos: Long, start: Boolean = true) {
        val p = exo ?: ExoPlayer.Builder(app)
            .setMediaSourceFactory(DefaultMediaSourceFactory(Api.source(8_000, 120_000)))
            // Weniger im Arbeitsspeicher puffern: Das Video liegt ohnehin schon beim Node auf dem Handy
            .setLoadControl(DefaultLoadControl.Builder().setBufferDurationsMs(12_000, 30_000, 700, 1_500).setTargetBufferBytes(16 * 1024 * 1024).build())
            .setAudioAttributes(AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MOVIE).build(), true)
            .setHandleAudioBecomingNoisy(true)
            .build().also {
                it.addListener(Ear)
                exo = it
            }
        val u = Api.BASE + "/file/" + x.sd + if (x.local) "" else "?live=1" + if (x.size > 0) "&size=" + x.size else ""
        p.setMediaItem(MediaItem.fromUri(u), pos)
        p.setPlaybackSpeed(speed)
        p.prepare()
        if (start) p.play() else {
            p.pause()
            line = ""
        }
        tick?.cancel()
        tick = Store.scope.launch {
            while (isActive) {
                delay(5_000)
                keep()
            }
        }
    }

    private object Ear : Player.Listener {
        override fun onIsPlayingChanged(isPlaying: Boolean) {
            playing = isPlaying
            if (isPlaying && line.endsWith("…")) line = (if (german) "Start: läuft " else "Start: playing ") + String.format(java.util.Locale.US, "%.1f", (System.currentTimeMillis() - t0) / 1000.0) + " s"
        }

        override fun onVideoSizeChanged(v: VideoSize) {
            if (v.width > 0 && v.height > 0) ratio = v.width * v.pixelWidthHeightRatio / v.height
        }

        override fun onPlaybackStateChanged(state: Int) {
            busy(state == Player.STATE_BUFFERING && exo?.playWhenReady == true)
            if (state == Player.STATE_ENDED) {
                keep(true)
                follow()
            }
        }

        override fun onPlayerError(error: PlaybackException) {
            val x = item ?: return
            fails++
            if (fails > 8) {
                busy(false)
                line = (if (german) "Läuft nicht: Peers fehlen oder das Format wird nicht unterstützt (" else "Not playing: no peers, or the format is not supported (") + error.errorCodeName + ")"
                return
            }
            line = "Läuft noch nicht, es wird weiter geladen …"
            val at = exo?.currentPosition ?: 0
            Store.scope.launch {
                delay(1_500L * fails)
                if (item?.sd == x.sd) load(x, at)
            }
        }
    }

    /** Ist ein Video zu Ende, startet nach fünf Sekunden das nächste aus der Liste. Lässt sich abbrechen und abstellen. */
    private fun follow() {
        val x = next.firstOrNull { it.claim != item?.claim } ?: return
        if (!Prefs.on("autonext")) return
        count?.cancel()
        count = Store.scope.launch {
            for (n in 5 downTo 1) {
                soon = x to n
                delay(1_000)
            }
            jump()
        }
    }

    fun jump() {
        val x = soon?.first ?: return
        val small = min
        val at = big
        open(x, true)
        min = small
        if (small) big = at
    }

    fun stay() {
        count?.cancel()
        soon = null
    }

    private fun keep(end: Boolean = false) {
        val x = item ?: return
        val p = exo ?: return
        if (p.duration > 0) Resume.set(x, if (end) p.duration else p.currentPosition, p.duration)
    }

    fun toggle() {
        exo?.let { if (it.isPlaying) it.pause() else it.play() }
    }

    fun pause() {
        keep()
        stay()
        busy(false)
        exo?.pause()
    }

    fun faster() {
        speed = when (speed) {
            1f -> 1.25f
            1.25f -> 1.5f
            1.5f -> 2f
            2f -> .75f
            else -> 1f
        }
        exo?.setPlaybackSpeed(speed)
    }

    fun close() {
        keep()
        stay()
        busy(false)
        tick?.cancel()
        full = false
        big = ""
        item = null
        exo?.release()
        exo = null
        next.clear()
        talk = null
        line = ""
    }

    private suspend fun info(x: Item) {
        next.clear()
        talk = if (x.claim.isEmpty()) null else Talk(x.claim, x.channelId).also { it.load() }
        val near = Feed.items.toList()
        try {
            if (x.channelId.isNotEmpty()) {
                val j = Api.get("/api/channel?id=" + x.channelId + "&offset=0&order=new")
                val l = Item.list(j.optJSONArray("items"), x.channel, x.channelId)
                if (item?.sd != x.sd) return
                next.addAll((l + near).filter { it.kind != "channel" && it.sd.isNotEmpty() && it.claim != x.claim }.distinctBy { it.claim }.take(8))
            }
        } catch (e: Exception) {
        }
        if (item?.sd != x.sd) return
        if (next.isEmpty()) next.addAll(near.filter { it.claim != x.claim && it.sd.isNotEmpty() }.take(8))
    }
}

fun share(c: Context, x: Item) {
    val t = x.head + "\n" + x.url
    Play.left = System.currentTimeMillis()
    try {
        c.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, t), null))
    } catch (e: Exception) {
    }
}
