package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.net.Uri
import android.os.PowerManager
import android.provider.OpenableColumns
import androidx.annotation.OptIn
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.util.UnstableApi
import androidx.media3.effect.OverlayEffect
import androidx.media3.effect.Presentation
import androidx.media3.effect.TextureOverlay
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.SeekParameters
import androidx.media3.transformer.Composition
import androidx.media3.transformer.DefaultEncoderFactory
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.EditedMediaItemSequence
import androidx.media3.transformer.Effects
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import androidx.media3.transformer.VideoEncoderSettings
import com.google.common.collect.ImmutableList
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** Eine Datei im Ordner „Hochladen“ des Nodes. */
class UpFile(val name: String, val size: Long, val time: Long, val busy: Boolean, val done: Boolean)

/** Ein Teil des neuen Videos. */
class Clip(val name: String, val file: File, val meta: Meta, a: Double, b: Double) {
    var a by mutableDoubleStateOf(a)
    var b by mutableDoubleStateOf(b)
}

/** Studio: schneiden, teilen, verbinden und gestalten. Gerechnet wird hier auf dem Handy, das Original bleibt unverändert. */
@OptIn(UnstableApi::class)
object Studio {
    private val MEDIA = Regex(".*\\.(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|ts|3gp|mp3|m4a|ogg|opus|wav|flac)$", RegexOption.IGNORE_CASE)
    private lateinit var app: Context
    lateinit var dir: File
        private set

    var open by mutableStateOf(false)
        private set
    var files by mutableStateOf<List<UpFile>?>(null)
    var others by mutableIntStateOf(0)
    var msg by mutableStateOf("")

    val clips = mutableStateListOf<Clip>()
    var cur by mutableIntStateOf(-1)
    var pos by mutableDoubleStateOf(0.0)
    var playing by mutableStateOf(false)
    var exo by mutableStateOf<ExoPlayer?>(null)
        private set
    private var all = false
    private var shown = ""

    var exact by mutableStateOf(false)
    var height by mutableIntStateOf(0)
    var vertical by mutableStateOf(false)
    var loud by mutableStateOf(false)
    var look by mutableStateOf("")
    var fade by mutableFloatStateOf(0f)
    var art by mutableStateOf(ArtSpec())
    var title by mutableStateOf("")

    /** Das aktuelle Bild, verkleinert, für die Vorschau. */
    var still by mutableStateOf<Bitmap?>(null)
    var keyNote by mutableStateOf("")

    var busy by mutableStateOf(false)
    var pct by mutableFloatStateOf(0f)
    var left by mutableStateOf("")
    var made by mutableStateOf<UpFile?>(null)
    var madeSecs by mutableDoubleStateOf(0.0)
    var bad by mutableStateOf("")

    private var ticker: Job? = null
    private var lister: Job? = null
    private var keyJob: Job? = null
    private var work: Job? = null
    private var tf: Transformer? = null

    @Volatile
    private var stop = false

    fun init(c: Context) {
        app = c.applicationContext
        dir = File(app.filesDir, "node/uploads")
        Art.init(app)
        try {
            BitmapFactory.decodeFile(logoFile.path)?.let { art = art.copy(logo = it) }
        } catch (e: Exception) {
        }
    }

    private val logoFile get() = File(app.filesDir, "studio_logo.png")
    val current: Clip? get() = clips.getOrNull(cur)
    val total: Double get() = clips.sumOf { it.b - it.a }

    fun enter() {
        Play.pause()
        open = true
        dir.mkdirs()
        rescue()
        if (clips.isNotEmpty()) go(cur.coerceIn(0, clips.size - 1))
        lister?.cancel()
        lister = Store.scope.launch {
            while (isActive) {
                if (Store.visible) list()
                delay(5_000)
            }
        }
    }

    /** Verlassen: Player und Vorschau freigeben. Ein laufender Auftrag rechnet weiter. */
    fun leave() {
        open = false
        lister?.cancel()
        ticker?.cancel()
        exo?.release()
        exo = null
        shown = ""
        still = null
        playing = false
    }

    /** Von außen geöffnet, auf Wunsch gleich mit einer Datei. */
    fun enterWith(name: String, ex: Boolean?) {
        enter()
        if (name.isEmpty()) return
        clips.clear()
        cur = -1
        if (ex != null) {
            exact = ex
            height = if (ex) 1080 else 0
        }
        add(name)
    }

    suspend fun list() {
        try {
            take(Api.get("/api/upload", 8_000))
        } catch (e: Exception) {
        }
    }

    private fun take(j: org.json.JSONObject) {
        val run = HashSet<String>()
        val done = HashSet<String>()
        j.optJSONArray("jobs")?.let { a -> for (i in 0 until a.length()) a.optJSONObject(i)?.let { if (it.optString("state") == "läuft") run.add(it.optString("name")) } }
        j.optJSONArray("mine")?.let { a -> for (i in 0 until a.length()) a.optJSONObject(i)?.let { done.add(it.optString("name")) } }
        val a = j.optJSONArray("files") ?: return
        val l = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.map {
            val n = it.optString("name")
            UpFile(n, it.optLong("size"), it.optLong("time"), n in run, n in done)
        }
        files = l.filter { MEDIA.matches(it.name) }.sortedWith(compareByDescending<UpFile> { it.time }.thenBy { it.name })
        others = l.size - (files?.size ?: 0)
    }

    fun delete(n: String) {
        Store.scope.launch {
            try {
                val j = Api.post("/api/upload/del?name=" + Api.enc(n))
                if (!j.optBoolean("ok")) {
                    msg = j.optString("error", "Fehler")
                    return@launch
                }
                if (clips.any { it.name == n }) {
                    clips.removeAll { it.name == n }
                    go(min(cur, clips.size - 1))
                }
                take(j)
            } catch (e: Exception) {
                msg = "nicht erreichbar"
            }
        }
    }

    // ---- Dateien holen ----

    fun clean(raw: String): String = raw.substringAfterLast('/').substringAfterLast('\\').filter { !it.isISOControl() && it !in "<>:\"|?*" }
        .trim().trimStart('.').trim().take(150)

    /** Freien Namen finden, damit nichts überschrieben wird. */
    fun free(name: String): String {
        if (!File(dir, name).exists() && !File(dir, "$name.part").exists()) return name
        val i = name.lastIndexOf('.')
        val s = if (i > 0) name.substring(0, i) else name
        val e = if (i > 0) name.substring(i) else ""
        return (2..999).map { "$s-$it$e" }.first { !File(dir, it).exists() && !File(dir, "$it.part").exists() }
    }

    fun stamp(): String = "aufnahme-" + SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(Date())

    /** Ein Video vom Handy in den Ordner des Nodes kopieren und öffnen. */
    fun bring(u: Uri) {
        Store.scope.launch {
            var tmp: File? = null
            try {
                val n = withContext(Dispatchers.IO) {
                    var name = "video.mp4"
                    var size = -1L
                    app.contentResolver.query(u, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use {
                        if (it.moveToFirst()) {
                            it.getString(0)?.let { x -> name = x }
                            if (!it.isNull(1)) size = it.getLong(1)
                        }
                    }
                    name = clean(name).ifEmpty { "video.mp4" }
                    if (!MEDIA.matches(name)) name += if (app.contentResolver.getType(u)?.startsWith("audio/") == true) ".m4a" else ".mp4"
                    if (size > 0 && dir.usableSpace < size + (100L shl 20)) throw CutError("Auf dem Handy ist nicht genug Platz.")
                    val fin = free(name)
                    val t = File(dir, "$fin.part")
                    tmp = t
                    val i = app.contentResolver.openInputStream(u) ?: throw CutError("Diese Datei lässt sich nicht lesen.")
                    i.use { s ->
                        t.outputStream().use { o ->
                            val b = ByteArray(1 shl 18)
                            var at = 0L
                            var said = -1
                            while (true) {
                                val k = s.read(b)
                                if (k < 0) break
                                o.write(b, 0, k)
                                at += k
                                val q = if (size > 0) (100 * at / size).toInt() else -1
                                if (q != said) {
                                    said = q
                                    withContext(Dispatchers.Main) { msg = tr("Video wird geholt") + " … $q %" }
                                }
                            }
                        }
                    }
                    if (!t.renameTo(File(dir, fin))) throw CutError("Die Datei ließ sich nicht ablegen.")
                    fin
                }
                msg = ""
                list()
                add(n)
            } catch (e: Exception) {
                tmp?.delete()
                msg = tell(e)
            }
        }
    }

    /** Aufnahmen liegen versteckt im Ordner, bis sie fertig sind. Bleibt eine liegen, weil die App dabei beendet wurde, erscheint sie hier. */
    private fun rescue() {
        if (Rec.on || held > 0) return
        dir.listFiles { f -> f.name.startsWith(".aufnahme-") }?.forEach { keep(it) }
    }

    private var held = 0

    /** Aufnahme fertig machen (Inhaltsverzeichnis nach vorn, damit sie auch ungeschnitten sofort startet) und öffnen. */
    fun recorded(f: File) {
        held++
        msg = "Aufnahme wird fertig gemacht"
        Store.scope.launch {
            withContext(Dispatchers.IO) {
                try {
                    Cut.front(f)
                } catch (e: Exception) {
                }
            }
            held--
            val n = keep(f)
            if (n == null) msg = "Es wurde nichts aufgenommen." else {
                msg = ""
                list()
                if (busy) return@launch
                add(n)
            }
        }
    }

    /** Fertige Aufnahme sichtbar machen. Liefert den Namen oder null, wenn nichts darin ist. */
    fun keep(f: File): String? {
        if (f.length() < 1000) {
            f.delete()
            return null
        }
        val n = free(f.name.trimStart('.'))
        return if (f.renameTo(File(dir, n))) n else null
    }

    // ---- Schnitt ----

    fun add(n: String) {
        if (busy) return
        msg = "lese Datei …"
        Store.scope.launch {
            try {
                val f = File(dir, n)
                val m = withContext(Dispatchers.IO) { Cut.meta(f) }
                if (clips.isNotEmpty() && clips[0].meta.video != m.video) throw CutError("Ton allein lässt sich nicht mit Videos verbinden.")
                msg = ""
                bad = ""
                clips.add(Clip(n, f, m, 0.0, m.dur))
                go(clips.size - 1)
            } catch (e: Exception) {
                msg = tell(e)
            }
        }
    }

    private fun tell(e: Throwable): String = when (e) {
        is CutError -> e.message ?: "Fehler"
        is SecurityException -> "Kein Zugriff auf diese Datei."
        else -> tr("Fehler") + ": " + (e.message ?: e.javaClass.simpleName).take(200)
    }

    private fun player(): ExoPlayer = exo ?: ExoPlayer.Builder(app).build().also { p ->
        p.setSeekParameters(SeekParameters.EXACT)
        p.addListener(object : Player.Listener {
            override fun onIsPlayingChanged(isPlaying: Boolean) {
                playing = isPlaying
            }

            override fun onPlayerError(error: PlaybackException) {
                msg = "Die Vorschau kann dieses Format nicht zeigen. Schneiden geht trotzdem, trage die Zeiten von Hand ein."
            }
        })
        exo = p
        ticker?.cancel()
        ticker = Store.scope.launch {
            while (isActive) {
                tick()
                delay(if (p.isPlaying) 60 else 250)
            }
        }
    }

    private fun tick() {
        val p = exo ?: return
        val k = current ?: return
        pos = p.currentPosition / 1000.0
        if (p.playWhenReady && pos >= k.b - .03) {
            if (all && cur + 1 < clips.size) go(cur + 1, true) else {
                all = false
                p.pause()
            }
        }
    }

    fun go(i: Int, play: Boolean = false) {
        cur = i
        val k = current
        if (k == null) {
            exo?.stop()
            exo?.clearMediaItems()
            shown = ""
            still = null
            return
        }
        val p = player()
        if (shown != k.name) {
            shown = k.name
            p.setMediaItem(MediaItem.fromUri(Uri.fromFile(k.file)), (k.a * 1000).toLong())
            p.prepare()
        } else p.seekTo((k.a * 1000).toLong())
        pos = k.a
        if (play) p.play()
        key()
    }

    fun toggle() {
        val p = exo ?: return
        val k = current ?: return
        if (p.playWhenReady) return p.pause()
        all = false
        if (pos < k.a - .05 || pos >= k.b - .05) p.seekTo((k.a * 1000).toLong())
        p.play()
    }

    fun playAll() {
        if (clips.isEmpty()) return
        all = true
        go(0, true)
    }

    fun seek(t: Double) {
        val k = current ?: return
        pos = t.coerceIn(0.0, k.meta.dur)
        exo?.seekTo((pos * 1000).toLong())
    }

    fun start(t: Double) {
        val k = current ?: return
        k.a = t.coerceIn(0.0, max(0.0, k.b - .2))
        key()
    }

    fun end(t: Double) {
        val k = current ?: return
        k.b = t.coerceIn(min(k.a + .2, k.meta.dur), k.meta.dur)
    }

    fun split() {
        val k = current ?: return
        val t = pos
        if (t < k.a + .2 || t > k.b - .2) {
            msg = "Stelle die Zeit in die Mitte des Teils, dann lässt er sich teilen."
            return
        }
        msg = ""
        clips.add(cur + 1, Clip(k.name, k.file, k.meta, t, k.b))
        k.b = t
        go(cur + 1)
    }

    fun move(i: Int, d: Int) {
        if (i + d !in clips.indices) return
        clips.add(i + d, clips.removeAt(i))
        go(i + d)
    }

    fun drop(i: Int) {
        clips.removeAt(i)
        go(min(i, clips.size - 1))
    }

    /** Beim schnellen Weg zeigen, wo der Teil wirklich beginnt. */
    fun key() {
        keyJob?.cancel()
        keyNote = ""
        val k = current ?: return
        if (exact || !k.meta.video || k.a < .05) return
        keyJob = Store.scope.launch {
            delay(300)
            val a = k.a
            try {
                val t = withContext(Dispatchers.IO) { Cut.key(k.file, a) }
                if (current === k && !exact) keyNote = if (a - t < .06) "Der Anfang passt genau." else tr("Schnell beginnt dieser Teil bei") + " " + clock(t) + "."
            } catch (e: Exception) {
            }
        }
    }

    /** Zeit im fertigen Video. */
    val outTime: Double
        get() {
            val k = current ?: return 0.0
            return clips.take(cur).sumOf { it.b - it.a } + (pos - k.a).coerceIn(0.0, k.b - k.a)
        }

    fun clock(t0: Double): String {
        val t = max(0L, (t0 * 10).roundToInt().toLong())
        val h = t / 36000
        val m = t / 600 % 60
        val s = String.format(Locale.US, "%04.1f", t % 600 / 10.0)
        return if (h > 0) String.format(Locale.US, "%d:%02d:%s", h, m, s) else "$m:$s"
    }

    fun parse(x: String): Double? {
        val p = x.trim().replace(',', '.').split(':').map { it.toDoubleOrNull() ?: return null }
        if (p.size !in 1..3 || p.any { it < 0 || it.isNaN() || it > 1e7 }) return null
        return p.fold(0.0) { a, b -> a * 60 + b }
    }

    // ---- Gestaltung ----

    /** Zielgröße des Bildes, dieselben Regeln wie im Studio des Nodes: Die Höhe meint die kurze Seite, nie größer als das Original. */
    fun target(): Pair<Int, Int> {
        val m = clips.firstOrNull { it.meta.video }?.meta ?: return 1280 to 720
        val w = max(2, m.w).toDouble()
        val h = max(2, m.h).toDouble()
        fun even(x: Double) = max(2, (x / 2).roundToInt() * 2)
        if (vertical) {
            val s = if (height == 0) min(min(w, h), 1080.0) else min(height, 1080).toDouble()
            return even(s) to even(s * 16 / 9)
        }
        val k = if (height == 0) 1.0 else min(1.0, height / min(w, h))
        return even(w * k) to even(h * k)
    }

    /** Bild aus dem Player in das Format des Ergebnisses bringen. */
    fun fit(src: Bitmap, long: Int): Bitmap {
        val (tw, th) = target()
        val f = long.toFloat() / max(tw, th)
        val w = max(1, (tw * f).roundToInt())
        val h = max(1, (th * f).roundToInt())
        val o = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        val c = Canvas(o)
        c.drawColor(android.graphics.Color.BLACK)
        val fx = w.toFloat() / src.width
        val fy = h.toFloat() / src.height
        val k = if (vertical) max(fx, fy) else min(fx, fy)
        val a = src.width * k
        val b = src.height * k
        c.drawBitmap(src, null, RectF((w - a) / 2, (h - b) / 2, (w + a) / 2, (h + b) / 2), Paint(Paint.FILTER_BITMAP_FLAG))
        return o
    }

    fun logo(u: Uri?) {
        Store.scope.launch {
            try {
                if (u == null) {
                    logoFile.delete()
                    art = art.copy(logo = null)
                    return@launch
                }
                val b = withContext(Dispatchers.IO) {
                    val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                    app.contentResolver.openInputStream(u)?.use { BitmapFactory.decodeStream(it, null, o) }
                    val r = BitmapFactory.Options().apply { inSampleSize = max(1, max(o.outWidth, o.outHeight) / 1000) }
                    val i = app.contentResolver.openInputStream(u)?.use { BitmapFactory.decodeStream(it, null, r) } ?: throw CutError("Das Bild lässt sich nicht lesen")
                    val f = min(1f, 500f / max(i.width, i.height))
                    val s = Bitmap.createScaledBitmap(i, max(1, (i.width * f).roundToInt()), max(1, (i.height * f).roundToInt()), true)
                    logoFile.outputStream().use { s.compress(Bitmap.CompressFormat.PNG, 100, it) }
                    s
                }
                art = art.copy(logo = b)
            } catch (e: Exception) {
                msg = "Das Bild lässt sich nicht lesen"
            }
        }
    }

    fun subs(l: List<Sub>) {
        val s = l.sortedBy { it.a }
        art = art.copy(subs = s.mapIndexed { i, x -> s.getOrNull(i + 1)?.let { n -> if (x.b > n.a) x.copy(b = max(x.a + .1, n.a)) else x } ?: x })
    }

    fun subHere(t: String): Boolean {
        if (t.isBlank() || clips.isEmpty()) return false
        val a = outTime
        if (art.subs.size >= 400) msg = "Höchstens 400 Untertitel pro Video"
        else if (art.subs.any { abs(it.a - a) < .1 }) msg = "An dieser Stelle steht schon ein Untertitel."
        else {
            msg = ""
            subs(art.subs + Sub(a, a + min(7.0, max(2.0, t.trim().length / 14.0)), t.trim()))
            return true
        }
        return false
    }

    fun srt(u: Uri) {
        Store.scope.launch {
            try {
                val l = withContext(Dispatchers.IO) {
                    app.contentResolver.openInputStream(u)?.use { s ->
                        val b = ByteArray(2 shl 20)
                        var n = 0
                        while (n < b.size) {
                            val k = s.read(b, n, b.size - n)
                            if (k < 0) break
                            n += k
                        }
                        Art.srt(String(b, 0, n, Charsets.UTF_8))
                    } ?: emptyList()
                }
                if (l.isEmpty()) msg = "In dieser Datei stehen keine Untertitel." else {
                    msg = ""
                    subs(l)
                }
            } catch (e: Exception) {
                msg = tell(e)
            }
        }
    }

    // ---- Ergebnis ----

    fun cancel() {
        stop = true
        tf?.cancel()
        work?.cancel()
    }

    fun make() {
        if (busy || clips.isEmpty()) return
        exo?.pause()
        busy = true
        stop = false
        pct = 0f
        left = ""
        bad = ""
        msg = ""
        made = null
        val parts = clips.map { Part(it.file, it.a, it.b) }
        val metas = clips.map { it.meta }
        val secs = total
        val first = clips[0].name
        val t0 = System.currentTimeMillis()
        // Der Prozessor bleibt wach, auch wenn der Bildschirm ausgeht
        val lock = (app.getSystemService(Context.POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "lbrynode:studio")
        lock.acquire(4 * 3600_000L)
        val tmp = File(dir, ".studio-${t0}.part")
        val step = { f: Float ->
            pct = f
            val s = (System.currentTimeMillis() - t0) / 1000.0
            left = if (f > .03f && s > 5) clock(s / f * (1 - f)).substringBeforeLast('.') else ""
        }
        work = Store.scope.launch {
            try {
                dir.listFiles { f -> f.name.startsWith(".studio-") }?.forEach { it.delete() }
                val ext: String
                if (exact) {
                    val gains = if (loud) withContext(Dispatchers.IO) { parts.map { Cut.gain(it) { stop } } } else parts.map { 1f }
                    if (stop) throw CutError("abgebrochen")
                    exact(parts, metas, gains, secs, tmp, step)
                    ext = if (metas.any { it.video }) "mp4" else "m4a"
                } else {
                    ext = withContext(Dispatchers.IO) {
                        Cut.fast(parts, tmp, { f -> Store.scope.launch { if (busy) step(f) } }) { stop }
                        Cut.ext(parts[0].file)
                    }
                }
                val fin = withContext(Dispatchers.IO) {
                    if (ext != "webm") Cut.front(tmp)
                    // Gegenprobe: Das Ergebnis muss lesbar sein und ungefähr die erwartete Länge haben
                    val m = Cut.meta(tmp)
                    if (abs(m.dur - secs) > 12 + secs * .03 || exact && abs(m.dur - secs) > 2 + secs * .03) throw CutError("Das Ergebnis hat eine falsche Länge.")
                    val t = clean(title).removeSuffix(".$ext").trim()
                    val n = free((t.ifEmpty { first.substringBeforeLast('.') + "-schnitt" }).take(120) + "." + ext)
                    if (!tmp.renameTo(File(dir, n))) throw CutError("Die Datei ließ sich nicht ablegen.")
                    madeSecs = m.dur
                    n
                }
                val f = File(dir, fin)
                made = UpFile(fin, f.length(), System.currentTimeMillis() / 1000, false, false)
                list()
            } catch (e: Throwable) {
                bad = if (stop || e is kotlinx.coroutines.CancellationException) "Abgebrochen" else tell(e)
            } finally {
                tf = null
                busy = false
                tmp.delete()
                if (lock.isHeld) lock.release()
            }
        }
    }

    private suspend fun exact(parts: List<Part>, metas: List<Meta>, gains: List<Float>, secs: Double, out: File, step: (Float) -> Unit) {
        val video = metas.any { it.video }
        val sound = metas.any { it.audio }
        val (w, h) = target()
        val fadeUs = (fade * 1e6).toLong().let { min(it, (secs * 1e6 / 3).toLong()) }
        val totalUs = (secs * 1e6).toLong()
        val spec = art
        var at = 0L
        val items = parts.mapIndexed { i, p ->
            val len = ((p.b - p.a) * 1e6).toLong()
            val fx = ArrayList<Effect>()
            if (video) {
                val c = Clock(at)
                fx.add(Presentation.createForWidthAndHeight(w, h, if (vertical) Presentation.LAYOUT_SCALE_TO_FIT_WITH_CROP else Presentation.LAYOUT_SCALE_TO_FIT))
                if (look.isNotEmpty()) fx.add(LookFx(Art.look(look), c, 0, totalUs))
                if (!spec.empty) fx.add(OverlayEffect(ImmutableList.of<TextureOverlay>(ArtOverlay(spec, c))))
                // Das Ausblenden kommt zuletzt, damit auch Rahmen und Text mit abdunkeln
                if (fadeUs > 0) fx.add(LookFx(Art.look(""), c, fadeUs, totalUs))
            }
            val fadeIn = if (i == 0) fadeUs else 0
            val fadeOut = if (i == parts.size - 1) fadeUs else 0
            val au = if (gains[i] != 1f || fadeIn > 0 || fadeOut > 0) listOf<AudioProcessor>(VolumeFx(gains[i], fadeIn, fadeOut, len)) else emptyList()
            at += len
            EditedMediaItem.Builder(
                MediaItem.Builder().setUri(Uri.fromFile(p.file)).setClippingConfiguration(
                    MediaItem.ClippingConfiguration.Builder().setStartPositionMs((p.a * 1000).toLong()).setEndPositionMs((p.b * 1000).toLong()).build(),
                ).build(),
            ).setEffects(Effects(au, fx)).build()
        }
        val fps = metas.maxOf { it.fps }.let { if (it < 10f || it > 120f) 30f else it }
        val rate = (w.toDouble() * h * min(fps, 60f) * .1).coerceIn(400_000.0, 24_000_000.0).toInt()
        val done = CompletableDeferred<Unit>()
        val t = Transformer.Builder(app).setVideoMimeType(MimeTypes.VIDEO_H264).setAudioMimeType(MimeTypes.AUDIO_AAC)
            .setEncoderFactory(DefaultEncoderFactory.Builder(app).setRequestedVideoEncoderSettings(VideoEncoderSettings.Builder().setBitrate(rate).build()).build())
            .addListener(object : Transformer.Listener {
                override fun onCompleted(composition: Composition, exportResult: ExportResult) {
                    done.complete(Unit)
                }

                override fun onError(composition: Composition, exportResult: ExportResult, exportException: ExportException) {
                    done.completeExceptionally(CutError(why(exportException)))
                }
            }).build()
        tf = t
        val c = Composition.Builder(listOf(EditedMediaItemSequence(items)))
        if (sound) c.experimentalSetForceAudioTrack(true)
        if (video) c.setHdrMode(Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL)
        t.start(c.build(), out.path)
        val hold = ProgressHolder()
        while (!done.isCompleted) {
            if (stop) {
                t.cancel()
                throw CutError("abgebrochen")
            }
            if (t.getProgress(hold) == Transformer.PROGRESS_STATE_AVAILABLE) step(hold.progress / 100f)
            delay(400)
        }
        done.await()
    }

    private fun why(e: ExportException): String {
        val s = when (e.errorCode) {
            ExportException.ERROR_CODE_DECODER_INIT_FAILED, ExportException.ERROR_CODE_DECODING_FORMAT_UNSUPPORTED, ExportException.ERROR_CODE_DECODING_FAILED -> "Dieses Handy kann das Format der Datei nicht lesen."
            ExportException.ERROR_CODE_ENCODER_INIT_FAILED, ExportException.ERROR_CODE_ENCODING_FORMAT_UNSUPPORTED, ExportException.ERROR_CODE_ENCODING_FAILED -> "Dieses Handy kann in dieser Größe nicht rechnen. Wähle eine kleinere Größe."
            else -> "Fehler"
        }
        return tr(s) + " (" + e.errorCodeName.removePrefix("ERROR_CODE_").lowercase() + (e.cause?.message?.let { ": " + it.take(120) } ?: "") + ")"
    }

    /** Ergebnis in Blobs zerlegen lassen, dann weiter zum Veröffentlichen. */
    fun publish(n: String) {
        Store.scope.launch {
            try {
                val r = Api.post("/api/upload/prepare?name=" + Api.enc(n) + "&del=0")
                if (!r.optBoolean("ok")) {
                    msg = r.optString("error", "Fehler")
                    return@launch
                }
                while (true) {
                    val a = Api.get("/api/upload", 8_000).optJSONArray("jobs")
                    val x = if (a == null) null else (0 until a.length()).mapNotNull { a.optJSONObject(it) }.firstOrNull { it.optString("name") == n }
                    val s = x?.optString("state") ?: ""
                    if (s == "fertig") break
                    if (x != null && s != "läuft") {
                        msg = tr("Fehler") + ": " + x.optString("error")
                        return@launch
                    }
                    val all = x?.optLong("total") ?: 0
                    msg = tr("Wird in Blobs zerlegt") + " … " + (if (all > 0) 100 * (x?.optLong("done") ?: 0) / all else 0) + " %"
                    delay(800)
                }
                msg = ""
                if (open) {
                    leave()
                    Make.go("ve")
                }
            } catch (e: Exception) {
                msg = "nicht erreichbar"
            }
        }
    }
}
