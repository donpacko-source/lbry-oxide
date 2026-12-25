package org.lbrynode.droid

import android.content.Context
import android.net.Uri
import android.os.SystemClock
import android.view.ViewGroup
import androidx.annotation.OptIn
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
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
import androidx.media3.datasource.BaseDataSource
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DataSpec
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.hls.HlsMediaSource
import androidx.media3.exoplayer.source.ProgressiveMediaSource
import androidx.media3.extractor.ExtractorsFactory
import androidx.media3.extractor.mkv.MatroskaExtractor
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView
import coil.compose.AsyncImage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/** Der Stream ist vorbei oder nicht mehr zu bekommen */
private class Over(m: String) : IOException(m)

/** Zu weit zurückgefallen: neu einsteigen */
private class Late : IOException("spät")

/**
 * Holt die Stücke eines Live-Streams beim eigenen Node und reicht sie dem Player als eine endlose Datei.
 * Einstieg ist der Anfang eines Clusters, davor kommt der Kopf (Stück 0).
 */
@OptIn(UnstableApi::class)
private class Pieces(private val sess: String) : BaseDataSource(true) {
    private var next = 0L
    private var data = ByteArray(0)
    private var at = 0
    private var base = Rebase()

    @Volatile
    private var shut = false
    private var open = false

    override fun open(s: DataSpec): Long {
        transferInitializing(s)
        shut = false
        base = Rebase()
        data = ByteArray(0)
        at = 0
        var i = JSONObject()
        for (n in 0 until 8) {
            i = info()
            if (i.optBoolean("ok") && i.optBoolean("init")) break
            val e = i.optString("error")
            if (!i.optBoolean("ok") && "Voll" in e) throw Over(e)
            Watch.tell(e.ifEmpty { "Warte auf den Sender …" })
            nap(2_000)
        }
        if (!i.optBoolean("ok")) throw Over(i.optString("error").ifEmpty { "Der Stream ist beendet." })
        var h: ByteArray? = null
        for (n in 0 until 10) {
            h = part(0)
            if (h != null) break
            nap(1_000)
        }
        data = base.feed(h ?: throw Over("Der Stream ist beendet."))
        next = i.optLong("join").takeIf { it > 0 } ?: maxOf(1, i.optLong("latest") - 1)
        Watch.tell("Verbinde …")
        open = true
        transferStarted(s)
        return C.LENGTH_UNSET.toLong()
    }

    override fun read(b: ByteArray, off: Int, len: Int): Int {
        if (len == 0) return 0
        var idle = 0
        while (at >= data.size) {
            val d = part(next)
            if (d != null) {
                next++
                idle = 0
                data = base.feed(d)
                at = 0
                continue
            }
            nap(250)
            if (++idle > 40) {
                val i = info()
                if (!i.optBoolean("ok")) throw Over("Der Stream ist beendet.")
                if (i.optLong("latest") > next + 8) throw Late()
                idle = 0
            }
        }
        val n = minOf(len, data.size - at)
        System.arraycopy(data, at, b, off, n)
        at += n
        bytesTransferred(n)
        return n
    }

    override fun getUri(): Uri = Uri.parse("live:$sess")

    override fun close() {
        shut = true
        data = ByteArray(0)
        if (open) {
            open = false
            transferEnded()
        }
    }

    private fun nap(ms: Long) {
        if (shut) throw IOException("zu")
        try {
            Thread.sleep(ms)
        } catch (e: InterruptedException) {
            Thread.currentThread().interrupt()
            throw java.io.InterruptedIOException()
        }
    }

    private fun call(path: String): Pair<Int, ByteArray> {
        val c = URL(Api.BASE + path).openConnection() as HttpURLConnection
        try {
            c.connectTimeout = 4_000
            c.readTimeout = 20_000
            val k = c.responseCode
            return k to ((if (k < 400) c.inputStream else c.errorStream)?.use { it.readBytes() } ?: ByteArray(0))
        } finally {
            c.disconnect()
        }
    }

    private fun info(): JSONObject = try {
        JSONObject(String(call("/api/plive/info?sess=$sess").second))
    } catch (e: org.json.JSONException) {
        JSONObject()
    }

    /** Ein Stück, oder null, wenn es noch nicht da ist */
    private fun part(n: Long): ByteArray? {
        val (k, d) = call("/api/plive/seg?sess=$sess&seq=$n")
        if (k == 200) return d
        if (k == 404) return null
        val e = try {
            JSONObject(String(d)).optString("error")
        } catch (x: org.json.JSONException) {
            ""
        }
        if (Regex("Voll|beendet|unbekannt").containsMatchIn(e)) throw Over(e)
        Watch.tell(e.ifEmpty { "Fehler" })
        nap(2_000)
        return null
    }
}

/** Einen Live-Stream ansehen */
@OptIn(UnstableApi::class)
object Watch {
    var cur by mutableStateOf<Posts.Live?>(null)
        private set
    var line by mutableStateOf("")
        private set
    var from by mutableStateOf("")
        private set
    var exo by mutableStateOf<ExoPlayer?>(null)
        private set
    var ratio by mutableFloatStateOf(16 / 9f)
        private set
    var low by mutableStateOf(false)
    val room = Room(2_000, "Zuschauer")
    private var job: Job? = null

    /** Aus dem Ladefaden heraus */
    internal fun tell(s: String) {
        Store.scope.launch { line = s }
    }

    fun ask(x: Posts.Live) = if (x.mature) Ask.open(tr("Dieser Stream ist ab 18 markiert. Trotzdem ansehen?"), "Ansehen") { open(x) } else open(x)

    private fun open(x: Posts.Live) {
        close()
        Play.pause()
        cur = x
        line = "…"
        from = ""
        low = Prefs.get("lvlow") == "1"
        room.start(x.sess)
        run(x)
        job = Store.scope.launch {
            var n = 0
            while (isActive) {
                delay(1_000)
                val p = exo ?: continue
                // Wie weit hinterher? Statt zu springen läuft das Bild etwas schneller, bis es aufgeholt hat.
                val ahead = p.bufferedPosition - p.currentPosition
                val s = p.playbackParameters.speed
                if (s == 1f && ahead > (if (low) 2_000 else 4_000)) p.setPlaybackSpeed(if (ahead > 8_000) 1.5f else 1.25f)
                if (s > 1f && ahead < (if (low) 800 else 1_500)) p.setPlaybackSpeed(1f)
                if (n++ % 10 == 0) try {
                    val i = Api.get("/api/plive/info?sess=" + x.sess, 8_000)
                    if (i.optBoolean("ok")) from = tr("Quelle") + ": " + if (i.optString("via") == "weitergeber") tr("Weitergeber") + " (" + tr("Ebene") + " ${i.optInt("depth")})" else tr("Sender") + " (" + tr("direkt") + ")"
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                }
            }
        }
    }

    private fun run(x: Posts.Live) {
        exo?.release()
        val p = ExoPlayer.Builder(Play.app)
            .setLoadControl(DefaultLoadControl.Builder().setBufferDurationsMs(10_000, 20_000, if (low) 500 else 1_500, if (low) 800 else 2_000).setTargetBufferBytes(8 * 1024 * 1024).build())
            .setAudioAttributes(AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MOVIE).build(), true)
            .setHandleAudioBecomingNoisy(true).build()
        p.addListener(object : Player.Listener {
            override fun onPlaybackStateChanged(s: Int) {
                if (s == Player.STATE_READY) line = "Live"
                if (s == Player.STATE_ENDED) line = "Der Stream ist beendet."
            }

            override fun onVideoSizeChanged(v: VideoSize) {
                if (v.width > 0 && v.height > 0) ratio = v.width * v.pixelWidthHeightRatio / v.height
            }

            override fun onPlayerError(e: PlaybackException) {
                var c: Throwable? = e
                while (c != null && c !is Over && c !is Late) c = c.cause
                when (c) {
                    is Late -> if (cur?.sess == x.sess) run(x)
                    is Over -> line = c.message.orEmpty()
                    else -> line = "Wiedergabe abgebrochen. Erneut öffnen."
                }
            }
        })
        p.setMediaSource(ProgressiveMediaSource.Factory(DataSource.Factory { Pieces(x.sess) }, ExtractorsFactory { arrayOf(MatroskaExtractor()) }).createMediaSource(MediaItem.fromUri("live:" + x.sess)))
        p.prepare()
        p.play()
        exo = p
    }

    fun close() {
        job?.cancel()
        room.stop()
        exo?.release()
        exo = null
        cur = null
    }
}

/** Bild eines Live-Players */
@OptIn(UnstableApi::class)
@Composable
fun LiveView(p: ExoPlayer?, modifier: Modifier) = AndroidView(
    factory = {
        PlayerView(it).apply {
            layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
            setShowNextButton(false)
            setShowPreviousButton(false)
            setShowRewindButton(false)
            setShowFastForwardButton(false)
            setShowBuffering(PlayerView.SHOW_BUFFERING_WHEN_PLAYING)
            resizeMode = AspectRatioFrameLayout.RESIZE_MODE_FIT
            keepScreenOn = true
        }
    },
    modifier = modifier,
    onRelease = { it.player = null },
    update = { it.player = p },
)

@Composable
fun WatchSheet(x: Posts.Live) {
    val p = pal
    Sheet("@" + x.name + ": " + x.title, { Watch.close() }) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            Box(Modifier.fillMaxWidth().heightIn(max = 300.dp).clip(RoundedCornerShape(12.dp)).background(Color.Black).aspectRatio(Watch.ratio.coerceIn(.5f, 2.4f), Watch.ratio < 1f)) { LiveView(Watch.exo, Modifier.fillMaxSize()) }
            Tick(Watch.low, "Niedrige Verzögerung (kann bei schlechtem Netz ruckeln)") {
                Watch.low = it
                Prefs.set("lvlow", if (it) "1" else "0")
            }
            Hint(Watch.line)
            if (Watch.from.isNotEmpty()) Hint(Watch.from, raw = true)
            RoomView(Watch.room, "Nachricht an alle im Stream", Modifier.height(190.dp))
            Btn("Melden / Sperren") { Posts.block = Posts.Msg(x.ch, x.name, x.title) }
            Hint("Du holst den Stream vom Sender oder von einem anderen Zuschauer. Wer dir die Stücke gibt, sieht deine IP-Adresse; dein Node kann sie an andere weitergeben (Einstellung im Moderations-Fenster).", c = p.mut)
        }
    }
}

// ---- Livestream von Odysee, aus, bis man ihn je Kanal einschaltet ----

@OptIn(UnstableApi::class)
object OdLive {
    class L(val url: String, val thumb: String, val claim: String, val viewers: Int?, var title: String)

    var ch by mutableStateOf("")
        private set
    var now by mutableStateOf<L?>(null)
        private set
    var err by mutableStateOf("")
        private set

    /** Hier zuletzt nicht abspielbar, zehn Minuten gemerkt */
    val bad = mutableStateMapOf<String, Long>()
    var show by mutableStateOf<L?>(null)
        private set
    var name = ""
        private set
    var exo by mutableStateOf<ExoPlayer?>(null)
        private set
    var ratio by mutableFloatStateOf(16 / 9f)
        private set
    var say by mutableStateOf("")
        private set

    fun on(id: String) = Prefs.get("live:$id") == "1"
    fun set(id: String, v: Boolean) {
        Prefs.set("live:$id", if (v) "1" else "0")
        if (!v && ch == id) now = null
    }

    fun isBad(id: String) = (bad[id] ?: 0) > SystemClock.elapsedRealtime() - 600_000

    suspend fun check(id: String) {
        if (ch != id) {
            ch = id
            now = null
            err = ""
        }
        if (!on(id)) return
        val j = try {
            Api.get("/api/live?id=$id", 20_000)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            JSONObject()
        }
        if (ch != id) return
        if (!j.optBoolean("ok")) {
            now = null
            err = tr("Live-Abfrage nicht möglich: ") + tr(j.optString("error").ifEmpty { "nicht erreichbar" })
            return
        }
        err = ""
        if (!j.optBoolean("live")) {
            now = null
            return
        }
        val c = j.optString("claim")
        val l = L(j.optString("url"), j.optString("thumb"), c, if (j.isNull("viewers")) null else j.optInt("viewers"), now?.title.orEmpty())
        if (l.title.isEmpty() && c.length == 40) try {
            l.title = Api.get("/api/claims?ids=$c", 20_000).list("items").firstOrNull()?.let { it.optString("title").ifEmpty { it.optString("name") } }.orEmpty()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        if (ch == id) now = l
    }

    fun play(l: L, id: String, n: String) {
        close()
        Play.pause()
        name = n
        say = ""
        show = l
        val p = ExoPlayer.Builder(Play.app).setAudioAttributes(AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MOVIE).build(), true).setHandleAudioBecomingNoisy(true).build()
        p.addListener(object : Player.Listener {
            override fun onIsPlayingChanged(on: Boolean) {
                if (on) {
                    say = ""
                    bad.remove(id)
                }
            }

            override fun onVideoSizeChanged(v: VideoSize) {
                if (v.width > 0 && v.height > 0) ratio = v.width * v.pixelWidthHeightRatio / v.height
            }

            override fun onPlayerError(e: PlaybackException) {
                bad[id] = SystemClock.elapsedRealtime()
                say = tr("Abspielen nicht möglich: ") + e.errorCodeName + tr(". Mögliche Ursache: Odysee gibt den Stream nur auf odysee.com frei. Nutze dann den Link unten.")
            }
        })
        val h = DefaultHttpDataSource.Factory().setConnectTimeoutMs(8_000).setReadTimeoutMs(30_000)
        p.setMediaSource(HlsMediaSource.Factory(h).createMediaSource(MediaItem.fromUri(Api.BASE + "/api/livehls?u=" + Api.enc(l.url))))
        p.prepare()
        exo = p
    }

    fun close() {
        exo?.release()
        exo = null
        show = null
    }
}

/** Zeile über den Reitern des Kanals, wenn er gerade auf Odysee sendet */
@Composable
fun OdBar(id: String, name: String) {
    val p = pal
    if (!OdLive.on(id)) return
    Poll(90_000, id) { OdLive.check(id) }
    if (OdLive.ch != id) return
    if (OdLive.err.isNotEmpty()) return T(OdLive.err, 12f, 400, p.mut, Modifier.padding(vertical = 8.dp), lh = 17f, raw = true)
    val l = OdLive.now ?: return
    val bad = OdLive.isBad(id)
    val c = if (bad) Color(0xff788ca0) else Color(0xffe5253a)
    val r = RoundedCornerShape(12.dp)
    Row(Modifier.padding(vertical = 10.dp).fillMaxWidth().clip(r).background(c.copy(alpha = .11f)).padding(10.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(96.dp, 54.dp).clip(RoundedCornerShape(8.dp)).background(Color(0xff0b1220))) {
            thumbUrl(l.thumb)?.let { AsyncImage(it, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) }
            T("LIVE", 10f, 800, Color.White, Modifier.padding(5.dp).background(Color(0xffe5253a), CircleShape).padding(7.dp, 2.dp), raw = true)
        }
        Column(Modifier.weight(1f).padding(horizontal = 10.dp)) {
            T(l.title.ifEmpty { tr("Livestream") }, 14.5f, 700, max = 1, raw = true)
            T(l.viewers?.let { nf(it.toLong()) + " " + tr("Zuschauer") } ?: tr("läuft gerade"), 13f, 400, p.mut, raw = true)
            if (bad) T("Abspielen hier nicht möglich. Das geht nur, wenn dein Node den Stream von Odysee holen kann: auf dem VPS oder an einem Heimanschluss mit Internet.", 12f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 16.5f)
        }
        Btn("Ansehen", c = p.fg) { OdLive.play(l, id, name) }
    }
}

/** Schalter in der Kanalinfo */
@Composable
fun OdSwitch(id: String) {
    var i by remember { mutableStateOf(false) }
    Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        Tick(OdLive.on(id), "Live von Odysee") { OdLive.set(id, it) }
        T("i", 14f, 700, pal.mut, Modifier.tap { i = !i }.padding(14.dp, 8.dp))
    }
    if (i) Hint("Dein Node fragt alle 90 Sekunden bei Odysee, ob der Kanal live ist. Zum Ansehen holt er den Stream und reicht ihn an dich weiter, Odysee sieht die IP deines Servers. Das geht nur, wenn dein Node Odysee erreicht: auf dem VPS oder an einem Heimanschluss mit Internet. Der Schalter steuert nur die Anzeige im Kanal. Ein geöffnetes Video läuft weiter, bis du es schließt.")
}

@Composable
fun OdSheet(l: OdLive.L) {
    val p = pal
    val c: Context = LocalContext.current
    val id = OdLive.ch
    Sheet("LIVE · " + Item.clean(OdLive.name), { OdLive.close() }) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            Box(Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(Color.Black).aspectRatio(OdLive.ratio.coerceIn(.6f, 2.4f))) { LiveView(OdLive.exo, Modifier.fillMaxSize()) }
            OdChat(l.claim)
            if (OdLive.say.isNotEmpty()) T(OdLive.say, 13f, 400, Color(0xffff6b5e), Modifier.padding(top = 8.dp), lh = 18.5f, raw = true)
            Hint("Der Stream läuft über deinen Node: Er holt ihn von Odysee und reicht ihn an dich weiter. Zum Starten auf Play tippen.", Modifier.padding(top = 8.dp))
            T("In Odysee öffnen", 14f, 500, p.ac, Modifier.tap { link(c, "https://odysee.com/" + Api.enc(OdLive.name) + ":" + id.take(1)) }.padding(vertical = 10.dp))
        }
    }
}

@Composable
private fun OdChat(claim: String) {
    val p = pal
    var open by remember { mutableStateOf(true) }
    var l by remember(claim) { mutableStateOf<List<Triple<String, String, String>>>(emptyList()) }
    var st by remember(claim) { mutableStateOf("") }
    val s = androidx.compose.foundation.lazy.rememberLazyListState()
    if (open && claim.isNotEmpty()) Poll(6_000, claim) {
        val j = Api.get("/api/comments?claim_id=$claim&page=1", 20_000)
        if (!j.optBoolean("ok")) st = j.optString("error").ifEmpty { "Chat nicht erreichbar" } else {
            st = ""
            l = j.list("items").reversed().map { Triple(it.optString("channel_name"), it.optString("text"), it.optString("channel_id")) }
        }
    }
    LaunchedEffect(l) { if (l.isNotEmpty()) s.scrollToItem(l.size - 1) }
    Card(Modifier.padding(top = 10.dp), 10.dp) {
        Row(Modifier.fillMaxWidth().tap { open = !open }, verticalAlignment = Alignment.CenterVertically) {
            T("Chat", 14f, 700)
            T(if (!open) l.lastOrNull()?.let { it.first + " " + it.second }.orEmpty() else tr(st), 12f, 400, p.mut, Modifier.weight(1f).padding(horizontal = 8.dp), max = 1, raw = true)
            T(if (open) "▼" else "▲", 12f, 400, p.mut, raw = true)
        }
        if (open) {
            if (claim.isEmpty()) Hint("Kein Chat: Odysee nennt keine Stream-ID.", Modifier.padding(top = 6.dp))
            else if (l.isEmpty() && st.isEmpty()) Hint("Noch keine Nachrichten.", Modifier.padding(top = 6.dp))
            androidx.compose.foundation.lazy.LazyColumn(Modifier.fillMaxWidth().height(150.dp), s) {
                items(l.size) { i ->
                    val (n, t, c) = l[i]
                    Row(Modifier.padding(vertical = 3.dp)) {
                        T(n.ifEmpty { tr("anonym") } + " ", 13f, 700, p.ac, if (c.length == 40) Modifier.tap { OdLive.close(); Chan.open(c, n) } else Modifier, max = 1, raw = true)
                        T(t, 13f, 400, modifier = Modifier.weight(1f), lh = 18f, raw = true)
                    }
                }
            }
            Hint("Nur Lesen · aktualisiert alle 6 s", Modifier.padding(top = 4.dp))
        }
    }
}
