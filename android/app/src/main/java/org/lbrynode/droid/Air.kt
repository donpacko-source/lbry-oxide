package org.lbrynode.droid

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.graphics.SurfaceTexture
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.media.MediaRecorder
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionConfig
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.util.DisplayMetrics
import android.view.Surface
import android.view.TextureView
import android.view.WindowManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import kotlin.concurrent.thread
import kotlin.math.max
import kotlin.math.min

/** Nimmt Bild und Ton auf und macht daraus einen WebM-Strom (VP8, Opus), wie ihn auch Browser senden. */
class Caster(private val c: Context, private val kind: String, private val mic: Boolean, private val rate: Int, private val bad: (String) -> Unit) {
    private var codec: MediaCodec? = null
    private var ear: AudioRecord? = null
    private var voice: MediaCodec? = null
    var scene: Scene? = null
        private set
    private var show: VirtualDisplay? = null
    private var threads = ArrayList<Thread>()
    lateinit var web: Webm
        private set
    var w = 0
        private set
    var h = 0
        private set

    @Volatile
    private var on = false

    /** Ton geht erst ab Android 10, vorher kann Android kein Opus erzeugen */
    val sound get() = mic && Build.VERSION.SDK_INT >= 29

    fun open(proj: MediaProjection?) {
        val d = DisplayMetrics()
        @Suppress("DEPRECATION")
        (c.getSystemService(Context.WINDOW_SERVICE) as WindowManager).defaultDisplay.getRealMetrics(d)
        val withScreen = kind == "screen" || kind == "both"
        val cam = if (kind == "screen") null else Cam(c, kind != "back", if (kind == "both") 360 else 720)
        var last: Exception? = null
        // 720 Zeilen, und wenn das der Encoder dieses Handys nicht kann, weniger
        for (short in listOf(720, 540, 360)) {
            if (withScreen) {
                val k = min(1f, short.toFloat() / min(d.widthPixels, d.heightPixels))
                w = max(16, (d.widthPixels * k).toInt() / 16 * 16)
                h = max(16, (d.heightPixels * k).toInt() / 16 * 16)
            } else {
                val side = cam!!.w > cam.h != (Turn.now(c) % 180 != 0)
                val long = short * 16 / 9 / 16 * 16
                w = if (side) long else short / 16 * 16
                h = if (side) short / 16 * 16 else long
            }
            val m = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_VIDEO_VP8)
            try {
                m.configure(
                    MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_VP8, w, h).apply {
                        setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface)
                        setInteger(MediaFormat.KEY_BIT_RATE, rate)
                        setInteger(MediaFormat.KEY_FRAME_RATE, 30)
                        setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 2)
                    },
                    null, null, MediaCodec.CONFIGURE_FLAG_ENCODE,
                )
                codec = m
                break
            } catch (e: Exception) {
                last = e
                m.release()
            }
        }
        val m = codec ?: throw last ?: CutError("Dieses Handy kann kein VP8 erzeugen.")
        val face = m.createInputSurface()
        val s = Scene(c, w, h, face, 30, bad)
        scene = s
        val to = s.open(withScreen, cam)
        m.start()
        if (withScreen) {
            val p = proj ?: throw CutError("Nicht freigegeben.")
            show = p.createVirtualDisplay("lbrynode", w, h, d.densityDpi, DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, to, null, null)
        }
        web = Webm(w, h, if (sound) Webm.OPUS else null)
        on = true
        val t0 = System.nanoTime()
        if (sound) hear(t0)
        s.start(t0)
        threads.add(thread(name = "bild") {
            val i = MediaCodec.BufferInfo()
            drain(m, i) { b, k -> web.video(i.presentationTimeUs, k and MediaCodec.BUFFER_FLAG_KEY_FRAME != 0, b) }
        })
    }

    private fun drain(m: MediaCodec, i: MediaCodec.BufferInfo, f: (ByteArray, Int) -> Unit) {
        try {
            while (on) take(m, i, 50_000, f)
        } catch (e: Exception) {
            if (on) bad("Die Aufnahme antwortet nicht.")
        }
    }

    private fun take(m: MediaCodec, i: MediaCodec.BufferInfo, us: Long, f: (ByteArray, Int) -> Unit): Boolean {
        val k = m.dequeueOutputBuffer(i, us)
        if (k < 0) return false
        val b = m.getOutputBuffer(k)
        if (b != null && i.size > 0 && i.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG == 0) {
            val d = ByteArray(i.size)
            b.position(i.offset)
            b.get(d)
            f(d, i.flags)
        }
        m.releaseOutputBuffer(k, false)
        return true
    }

    @SuppressLint("MissingPermission")
    private fun hear(t0: Long) {
        val step = 960 * 2
        val r = AudioRecord(
            MediaRecorder.AudioSource.MIC, 48_000, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT,
            max(step * 8, AudioRecord.getMinBufferSize(48_000, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT)),
        )
        if (r.state != AudioRecord.STATE_INITIALIZED) throw CutError("Das Mikrofon antwortet nicht.")
        ear = r
        val m = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_AUDIO_OPUS)
        voice = m
        m.configure(
            MediaFormat.createAudioFormat(MediaFormat.MIMETYPE_AUDIO_OPUS, 48_000, 1).apply {
                setInteger(MediaFormat.KEY_BIT_RATE, 64_000)
                setInteger(MediaFormat.KEY_MAX_INPUT_SIZE, step)
            },
            null, null, MediaCodec.CONFIGURE_FLAG_ENCODE,
        )
        m.start()
        r.startRecording()
        threads.add(thread(name = "ton") {
            val buf = ByteArray(step)
            val i = MediaCodec.BufferInfo()
            // Die Uhr läuft über die gezählten Töne. Nur wenn das Mikrofon spürbar aussetzt, wird sie nachgestellt.
            var us = max(0, (System.nanoTime() - t0) / 1000)
            try {
                while (on) {
                    var n = 0
                    while (n < step && on) {
                        val k = r.read(buf, n, step - n)
                        if (k < 0) throw CutError("Das Mikrofon antwortet nicht.")
                        n += k
                    }
                    if (n < step) break
                    val real = (System.nanoTime() - t0) / 1000 - 20_000
                    if (real - us > 300_000) us = real
                    val q = m.dequeueInputBuffer(20_000)
                    if (q >= 0) {
                        m.getInputBuffer(q)!!.apply {
                            clear()
                            put(buf, 0, step)
                        }
                        m.queueInputBuffer(q, 0, step, us, 0)
                    }
                    us += 20_000
                    while (take(m, i, 0) { b, _ -> web.audio(i.presentationTimeUs, b) }) {
                    }
                }
            } catch (e: Exception) {
                if (on) bad("Das Mikrofon antwortet nicht.")
            }
        })
    }

    fun close() {
        val was = on
        on = false
        show?.release()
        scene?.close()
        threads.forEach { it.join(1_500) }
        listOfNotNull(codec, voice).forEach {
            try {
                it.stop()
            } catch (e: Exception) {
            }
            it.release()
        }
        ear?.let {
            try {
                it.stop()
            } catch (e: Exception) {
            }
            it.release()
        }
        codec = null
        voice = null
        ear = null
        show = null
        if (was) web.end()
    }
}

object Turn {
    /** Drehung des Bildschirms in Grad */
    fun now(c: Context): Int = when ((c.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager).getDisplay(android.view.Display.DEFAULT_DISPLAY)?.rotation) {
        Surface.ROTATION_90 -> 90
        Surface.ROTATION_180 -> 180
        Surface.ROTATION_270 -> 270
        else -> 0
    }
}

/** Selbst live senden */
object Air {
    var open by mutableStateOf(false)

    /** Eingaben, sie bleiben beim Schließen des Blatts stehen */
    var ch by mutableStateOf("")
    var title by mutableStateOf("")
    var kind by mutableStateOf("cam")
    var mic by mutableStateOf(true)
    var rate by mutableStateOf("900000")
    var adult by mutableStateOf(false)
    var keep by mutableStateOf(false)
    var msg by mutableStateOf("")
    var busy by mutableStateOf(false)

    /** Läuft gerade: Kennung der Sitzung */
    var sess by mutableStateOf("")
        private set
    var bytes by mutableStateOf<Long?>(null)
        private set
    var full by mutableStateOf(false)
        private set
    var ratio by mutableFloatStateOf(9 / 16f)
        private set
    val room = Room(2_000, "Zuschauer")

    /** Fertige Aufnahme: Name und Größe */
    var rec by mutableStateOf<Pair<String, Long>?>(null)
    private var cast: Caster? = null
    private var job: Job? = null
    private var face: Surface? = null
    private var ending = false

    fun show() {
        if (Acc.chans.isEmpty()) return Store.say("Zum Mitmachen brauchst du einen Kanal (Tab Kanal).")
        if (sess.isEmpty()) {
            msg = ""
            if (Acc.chans.none { it.name == ch }) ch = (Acc.channel ?: Acc.chans.first()).name
        }
        open = true
    }

    fun face(s: Surface?) {
        face = s
        cast?.scene?.preview(s)
    }

    /** Vom Dienst aufgerufen, sobald Android die Kamera und den Bildschirm freigibt */
    suspend fun begin(c: Context, proj: MediaProjection?): Boolean {
        val k = Caster(c, kind, mic, rate.toInt()) { e -> Store.scope.launch { if (sess.isNotEmpty()) stop(e) } }
        cast = k
        try {
            withContext(Dispatchers.IO) { k.open(proj) }
            ratio = k.w.toFloat() / k.h
            val j = Api.post("/api/plive/start", JSONObject().put("channel", ch).put("title", title.trim()).put("mime", if (k.sound) "video/webm;codecs=vp8,opus" else "video/webm;codecs=vp8").put("record", keep).put("mature", adult).toString())
            if (!j.optBoolean("ok")) {
                val e = j.optString("error").ifEmpty { "Fehler" }
                if ("gesperrt" in e) {
                    msg = "Wallet ist gesperrt. Passwort eingeben und noch einmal „Live gehen“."
                    Acc.login = true
                } else msg = e
                drop()
                return false
            }
            sess = j.optString("sess")
        } catch (e: CancellationException) {
            drop()
            throw e
        } catch (e: Exception) {
            msg = tr("Aufnahme nicht möglich") + ": " + tr((e.message ?: e.javaClass.simpleName).take(160))
            drop()
            return false
        }
        msg = if (mic && !k.sound) "Ton geht erst ab Android 10, es läuft nur das Bild." else ""
        rec = null
        bytes = if (keep) 0 else null
        full = false
        ending = false
        k.scene?.preview(face)
        room.start(sess, ch)
        job = Store.scope.launch {
            var n = 0
            while (isActive) {
                delay(500)
                if (!push(k)) return@launch
                if (n++ % 10 == 4) Posts.lives()
            }
        }
        return true
    }

    private suspend fun push(k: Caster): Boolean {
        val d = withContext(Dispatchers.Default) { k.web.take() }
        if (d.isEmpty()) return true
        val e = try {
            val j = Api.bytes("/api/plive/chunk?sess=$sess", "application/octet-stream", d)
            if (j.has("rec")) {
                bytes = j.optLong("rec")
                full = j.optBoolean("full")
            }
            if (j.optBoolean("ok")) return true
            j.optString("error").ifEmpty { "Fehler" }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            "nicht erreichbar"
        }
        // Nicht aus der eigenen Schleife heraus beenden, die würde sich dabei selbst abbrechen
        if (!ending) Store.scope.launch { stop(e) }
        return false
    }

    private suspend fun drop() {
        val k = cast
        cast = null
        withContext(Dispatchers.IO) { k?.close() }
    }

    suspend fun stop(why: String = "") {
        if (ending || sess.isEmpty()) return
        ending = true
        val s = sess
        job?.cancel()
        room.stop()
        val k = cast
        drop()
        if (k != null) push(k)
        var file = ""
        var size = 0L
        try {
            val j = Api.post("/api/plive/stop?sess=$s", "{}")
            file = j.optString("file")
            size = j.optLong("size")
        } catch (e: Exception) {
        }
        sess = ""
        bytes = null
        msg = why
        if (file.isNotEmpty()) {
            size = withContext(Dispatchers.IO) { whole(File(Studio.dir, file)) } ?: size
            rec = file to size
            open = true
        }
        OnAir.end()
        Posts.lives()
    }

    /** Die Aufnahme mit Länge und Verzeichnis neu schreiben, damit man darin spulen kann. Klappt das nicht, bleibt sie, wie sie ist. */
    private fun whole(f: File): Long? {
        val t = File(f.path + ".neu")
        return try {
            if (Finish.run(f, t) && t.renameTo(f)) f.length() else null
        } catch (e: Exception) {
            null
        } finally {
            t.delete()
        }
    }

    fun publish() {
        val (f, size) = rec ?: return
        busy = true
        msg = "bereite vor …"
        Store.scope.launch {
            try {
                val sd = Box1.prepare(f, true) { p, _ -> msg = tr("bereite vor …") + " ${(p * 100).toInt()} %" }
                msg = ""
                rec = null
                open = false
                openArea("upload")
                Make.go("ve")
                Pub.open(Box1.mine.firstOrNull { it.optString("sd_hash") == sd } ?: JSONObject().put("sd_hash", sd).put("name", f).put("size", size))
                if (title.isNotBlank()) Pub.title(title.trim())
                if (Acc.chans.any { it.name == ch }) Pub.channel = ch
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }

    fun discard() {
        val f = rec?.first ?: return
        Ask.open(tr("Aufnahme löschen?"), "Löschen") {
            work {
                Api.post("/api/upload/del?name=" + Api.enc(f))
                rec = null
                msg = ""
            }
        }
    }
}

/** Dienst mit Mitteilung: So läuft der Stream weiter, während man andere Apps benutzt. */
class OnAir : Service() {
    private var proj: MediaProjection? = null
    private var wake: PowerManager.WakeLock? = null

    override fun onBind(i: Intent?): IBinder? = null

    override fun onStartCommand(i: Intent?, flags: Int, id: Int): Int {
        me = this
        if (i == null || i.action == "stop") {
            if (Air.sess.isEmpty()) leave() else Store.scope.launch { Air.stop() }
            return START_NOT_STICKY
        }
        val kind = i.getStringExtra("kind") ?: "cam"
        val mic = i.getBooleanExtra("mic", false)
        try {
            val m = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
            if (Build.VERSION.SDK_INT >= 26) m.createNotificationChannel(NotificationChannel("live", tr("Live-Stream"), NotificationManager.IMPORTANCE_LOW))
            val end = PendingIntent.getService(this, 8, Intent(this, OnAir::class.java).setAction("stop"), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            val go = PendingIntent.getActivity(this, 9, Intent(this, MainActivity::class.java).putExtra("area", "feed"), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            val n = NotificationCompat.Builder(this, "live").setSmallIcon(R.drawable.ic_stat).setContentTitle(tr("Du bist live")).setContentText(i.getStringExtra("title"))
                .setOngoing(true).setUsesChronometer(true).setContentIntent(go).addAction(0, tr("Stream beenden"), end).build()
            var t = 0
            if (Build.VERSION.SDK_INT >= 29 && (kind == "screen" || kind == "both")) t = t or ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION
            if (Build.VERSION.SDK_INT >= 30 && kind != "screen") t = t or ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA
            if (Build.VERSION.SDK_INT >= 30 && mic) t = t or ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
            ServiceCompat.startForeground(this, 8, n, t)
            val data = if (Build.VERSION.SDK_INT >= 33) i.getParcelableExtra("data", Intent::class.java) else @Suppress("DEPRECATION") i.getParcelableExtra("data")
            if (data != null) proj = (getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager).getMediaProjection(i.getIntExtra("code", Activity.RESULT_OK), data).also {
                it.registerCallback(object : MediaProjection.Callback() {
                    override fun onStop() {
                        Store.scope.launch { Air.stop() }
                    }
                }, Handler(Looper.getMainLooper()))
            }
            wake = (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "lbrynode:live").apply { acquire(12 * 3_600_000L) }
            Store.scope.launch {
                Air.busy = true
                try {
                    if (!Air.begin(this@OnAir, proj)) leave()
                } finally {
                    Air.busy = false
                }
            }
        } catch (e: Exception) {
            Air.msg = tr("Aufnahme nicht möglich") + ": " + (e.message ?: e.javaClass.simpleName).take(160)
            leave()
        }
        return START_NOT_STICKY
    }

    private fun leave() {
        wake?.let { if (it.isHeld) it.release() }
        wake = null
        proj?.stop()
        proj = null
        me = null
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        if (me === this) me = null
        super.onDestroy()
    }

    companion object {
        private var me: OnAir? = null
        fun end() = me?.leave()
        fun start(c: Context, code: Int, data: Intent?) = ContextCompat.startForegroundService(
            c, Intent(c, OnAir::class.java).putExtra("kind", Air.kind).putExtra("mic", Air.mic).putExtra("title", Air.title).putExtra("code", code).putExtra("data", data),
        )
    }
}

private fun has(c: Context, p: String) = ContextCompat.checkSelfPermission(c, p) == PackageManager.PERMISSION_GRANTED

@Composable
fun AirSheet() = key(Air.sess.isNotEmpty()) {
    Sheet(if (Air.sess.isNotEmpty()) Air.title else tr("Live gehen"), { Air.open = false }) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            val r = Air.rec
            if (Air.sess.isNotEmpty()) Sending() else if (r != null) {
                T(tr("Aufnahme gespeichert") + ": ${r.first} (${Math.round(r.second / 1048576.0)} MB)", 14f, 400, lh = 20f, raw = true)
                Row {
                    Btn("Jetzt veröffentlichen", c = pal.fg, live = !Air.busy) { Air.publish() }
                    Btn("Verwerfen", live = !Air.busy) { Air.discard() }
                }
            } else Setup()
            if (Air.msg.isNotEmpty()) Hint(Air.msg, Modifier.padding(top = 4.dp, bottom = 6.dp))
        }
    }
}

@Composable
private fun Setup() {
    val c = LocalContext.current
    val p = pal
    val share = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val d = r.data
        if (r.resultCode == Activity.RESULT_OK && d != null) OnAir.start(c, r.resultCode, d) else Air.msg = "Kamera oder Bildschirm nicht freigegeben."
    }
    val go = {
        if (Air.kind == "screen" || Air.kind == "both") {
            val m = c.getSystemService(Context.MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
            share.launch(if (Build.VERSION.SDK_INT >= 34) m.createScreenCaptureIntent(MediaProjectionConfig.createConfigForDefaultDisplay()) else m.createScreenCaptureIntent())
        } else OnAir.start(c, Activity.RESULT_OK, null)
    }
    val perm = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
        if (Air.kind != "screen" && !has(c, Manifest.permission.CAMERA)) Air.msg = "Kamera oder Bildschirm nicht freigegeben." else {
            if (Air.mic && !has(c, Manifest.permission.RECORD_AUDIO)) Air.mic = false
            go()
        }
    }
    var hint by remember { mutableStateOf("" to false) }
    var direct by remember { mutableStateOf("5") }
    LaunchedEffect(Unit) {
        try {
            Mod.pull()
            direct = Mod.set["live_direct"]?.ifEmpty { "5" } ?: "5"
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    LaunchedEffect(Air.rate, Mod.line, Mod.set) { hint = room(direct.toIntOrNull() ?: 5) }
    Lab("Als") { Select(Acc.chans.map { it.name to it.name }, Air.ch, raw = true) { Air.ch = it } }
    Field(Air.title, "Titel des Streams", Modifier.padding(top = 12.dp).fillMaxWidth()) { Air.title = it.take(80) }
    Lab("Quelle") { Select(listOf("cam" to "Kamera", "back" to "Rückkamera (Handy)", "screen" to "Bildschirm", "both" to "Bildschirm mit Kamera in der Ecke"), Air.kind) { Air.kind = it } }
    Tick(Air.mic, "Mikrofon") { Air.mic = it }
    Lab("Qualität") {
        Select(listOf("500000" to "Sparsam (0,5 Mbit/s, trägt die meisten Zuschauer)", "900000" to "Normal (1 Mbit/s)", "2000000" to "Hoch (2 Mbit/s, weniger Zuschauer)"), Air.rate) { Air.rate = it }
    }
    if (hint.first.isNotEmpty()) T(hint.first, 13f, 400, if (hint.second) Color(0xffff6b5e) else p.mut, Modifier.padding(top = 6.dp), lh = 18.5f, raw = true)
    Lab("Direkte Zuschauer (1 bis 100)") {
        Field(direct, "", Modifier.fillMaxWidth(), number = true) {
            direct = it.filter { x -> x.isDigit() }.take(3)
            direct.toIntOrNull()?.let { n -> Mod.put("live_direct", n.coerceIn(1, 100).toString()) }
        }
    }
    Hint("Wie viele Zuschauer sich direkt bei dir bedienen. Jeder weitere kommt über andere Zuschauer. Wähle nach deiner Leitung; die Zahl gilt auch in „Sperren und Melden“. Ist dort die Automatik an, bestimmt stattdessen die Messung die Zahl.", Modifier.padding(top = 5.dp))
    Hint(
        "Zuschauer holen den Stream direkt von deinem Node und sehen deine IP-Adresse. Direkte Zuschauer brauchen je etwa 1 Mbit/s von deinem Upload (bei Mobilfunk an dein Datenvolumen denken). Zuschauer mit eingeschalteter Weitergabe geben den Stream an weitere weiter, so kommen mehr Zuschauer zusammen, als du direkt bedienst. Die Verzögerung beträgt etwa 5 bis 10 Sekunden. Ohne Aufzeichnung wird nichts gespeichert.",
        Modifier.padding(top = 8.dp),
    )
    Tick(Air.adult, "Nur für Erwachsene (ab 18 markieren)") { Air.adult = it }
    Tick(Air.keep, "Aufzeichnen (zum späteren Veröffentlichen)") { Air.keep = it }
    Hint("Die Aufnahme wird auf diesem Gerät gespeichert, etwa 450 MB pro Stunde. Zuschauer merken nichts davon.")
    Btn("Live gehen", main = true, live = !Air.busy) {
        if (Air.title.isBlank()) Air.msg = "Bitte einen Titel eingeben" else {
            Air.msg = ""
            val need = listOfNotNull(if (Air.kind != "screen") Manifest.permission.CAMERA else null, if (Air.mic) Manifest.permission.RECORD_AUDIO else null).filter { !has(c, it) }
            if (need.isEmpty()) go() else perm.launch(need.toTypedArray())
        }
    }
}

/** Was die eigene Leitung bei dieser Qualität trägt. Zweiter Wert: zu wenig. */
private fun room(set: Int): Pair<String, Boolean> {
    val c = Mod.line
    if (c.length() == 0) return "" to false
    val src = c.optString("source")
    if (src.isEmpty() || src == "unknown") return tr("Deine Leitung ist noch nicht gemessen (Sperren und Melden, „Meine Leitung“).") to false
    val n = (c.optDouble("usable", 0.0) / (Air.rate.toInt() / 1e6)).toInt()
    if (n < 1) return tr("Achtung: Deine Leitung reicht für diese Qualität nicht einmal für einen Zuschauer. Wähle „Sparsam“.") to true
    val k = if (!c.optBoolean("auto") && set < n) set else n
    return (
        tr("Direkt") + ": " + tr("etwa") + " $k. " + tr("Mit Weitergabe durch Zuschauer") + ": " + tr("grob") + " ${k * 2} " + tr("bis") + " ${k * 4} (" + tr("Schätzung, hängt von deren Leitungen ab") + "). " + Mod.mbit(c.optDouble("up", 0.0)) + " Mbit/s." +
            if (k < n) " " + tr("Deine Leitung würde mehr tragen, eingestellt sind aber nur") + " $k " + tr("direkte Plätze (Feld darunter).") else ""
        ) to (k < 3)
}

@Composable
private fun Sending() {
    DisposableEffect(Unit) { onDispose { Air.face(null) } }
    Box(Modifier.fillMaxWidth(), Alignment.Center) {
        Box(Modifier.heightIn(max = 280.dp).clip(RoundedCornerShape(12.dp)).background(Color.Black).aspectRatio(Air.ratio, Air.ratio < 1f)) {
            AndroidView({
                TextureView(it).apply {
                    keepScreenOn = true
                    surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                        override fun onSurfaceTextureAvailable(s: SurfaceTexture, w: Int, h: Int) = Air.face(Surface(s))
                        override fun onSurfaceTextureSizeChanged(s: SurfaceTexture, w: Int, h: Int) {}
                        override fun onSurfaceTextureDestroyed(s: SurfaceTexture): Boolean {
                            Air.face(null)
                            return true
                        }

                        override fun onSurfaceTextureUpdated(s: SurfaceTexture) {}
                    }
                }
            }, Modifier.fillMaxSize())
        }
    }
    val m = Posts.mine?.takeIf { it.optString("sess") == Air.sess }
    val n = m?.let { max(it.optInt("viewers"), it.optInt("watching")) } ?: 0
    T(
        tr("Du bist live") + " · " + tr("Zuschauer") + " (ca.): $n" + (
            Air.bytes?.let {
                " · " + tr("Aufnahme") + ": ${Math.round(it / 1048576.0)} MB" + if (Air.full) " (" + tr("Grenze erreicht, die Aufnahme ist abgeschnitten") + ")" else if (it > 2147483648L) " (" + tr("Achtung: Speicher") + ")" else ""
            } ?: ""
            ),
        14f, 500, modifier = Modifier.padding(top = 8.dp), lh = 19f, raw = true,
    )
    RoomView(Air.room, "Nachricht an alle im Stream", Modifier.height(170.dp))
    T("Stream beenden", 15f, 600, Color(0xffff6b5e), Modifier.tap { Store.scope.launch { Air.stop() } }.padding(vertical = 12.dp))
}
