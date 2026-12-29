package org.lbrynode.droid

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.ContentValues
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.Calendar
import kotlin.math.max
import kotlin.math.min

/** Zeitmarken in der Beschreibung: „2:30 Thema“. Ab zwei aufsteigenden Zeilen, die erste bei 0:00. */
object Chap {
    class C(val t: Int, val n: String)

    private val LINE = Regex("^\\s*(?:[-*•]\\s*)?[(\\[]?((?:\\d{1,2}:)?\\d{1,2}:\\d{2})[)\\]]?\\s*(?:[-–—:|]\\s*)?(\\S.*)$")

    fun lines(d: String): List<C> = d.split("\n").mapNotNull { l ->
        val m = LINE.find(l) ?: return@mapNotNull null
        val q = m.groupValues[1].split(":").map { it.toInt() }
        if (q.last() > 59 || q.size == 3 && q[1] > 59) null
        else C(if (q.size == 3) q[0] * 3600 + q[1] * 60 + q[2] else q[0] * 60 + q[1], m.groupValues[2].trim().take(100))
    }

    fun check(a: List<C>, dur: Long): String {
        if (a.size < 2) return if (a.isEmpty()) "" else "Mindestens zwei Kapitel sind nötig."
        if (a[0].t != 0) return "Das erste Kapitel muss bei 0:00 beginnen."
        for (i in 1 until a.size) if (a[i].t <= a[i - 1].t) return "Die Zeiten müssen aufsteigend sein."
        return if (dur > 0 && a.last().t >= dur) "Ein Kapitel liegt hinter dem Ende des Videos." else ""
    }

    fun of(d: String): List<C> = lines(d).let { if (it.size >= 2 && check(it, 0).isEmpty()) it else emptyList() }
    fun clock(s: Int): String = if (s >= 3600) String.format(java.util.Locale.US, "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60) else String.format(java.util.Locale.US, "%d:%02d", s / 60, s % 60)
}

/** Breite, Höhe und Länge eines Videos, so wie man es sieht: Hochkant gefilmte Aufnahmen sind höher als breit. */
class Dim(val w: Int, val h: Int, val dur: Long)

/** null: Dieses Handy kann die Datei nicht lesen */
suspend fun dim(open: (MediaMetadataRetriever) -> Unit): Dim? = withContext(Dispatchers.IO) {
    val r = MediaMetadataRetriever()
    try {
        open(r)
        fun g(k: Int) = r.extractMetadata(k)?.toLongOrNull() ?: 0
        val a = g(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH).toInt()
        val b = g(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT).toInt()
        val turn = g(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION) % 180 != 0L
        Dim(if (turn) b else a, if (turn) a else b, Math.round(g(MediaMetadataRetriever.METADATA_KEY_DURATION) / 1000.0))
    } catch (e: Exception) {
        null
    } finally {
        try {
            r.release()
        } catch (e: Exception) {
        }
    }
}

/** Bilder für andere sichtbar ablegen: Der Node speichert sie, die Adresse ist die öffentliche des Nodes. */
object PicHost {
    private var https: String? = null

    /** Adresse und ob sie verschlüsselt ist. Leer: Der Node kennt keine öffentliche Adresse. */
    private suspend fun base(): Pair<String, Boolean> {
        val g = Api.get("/api/guest", 8_000)
        val ip = g.optString("ip")
        if (ip.isEmpty()) return "" to false
        val s = https ?: withContext(Dispatchers.IO) {
            val u = "https://" + ip.replace('.', '-') + ".sslip.io"
            try {
                val c = URL("$u/").openConnection() as HttpURLConnection
                c.connectTimeout = 4_000
                c.readTimeout = 4_000
                c.responseCode
                c.disconnect()
                u
            } catch (e: Exception) {
                ""
            }
        }.also { https = it }
        return if (s.isNotEmpty()) s to true else "http://$ip:${g.optInt("port")}" to false
    }

    /** Nur die Adresse, leer, wenn der Node keine kennt */
    suspend fun address(): String = try {
        base().first
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        ""
    }

    fun jpeg(b: Bitmap): ByteArray {
        for (q in listOf(86, 72, 58, 44)) {
            val o = ByteArrayOutputStream()
            b.compress(Bitmap.CompressFormat.JPEG, q, o)
            if (o.size() <= 1_400_000) return o.toByteArray()
        }
        throw Failed("Bild zu groß")
    }

    /** Lädt das Bild auf den Node und liefert die Adresse und eine Meldung dazu. */
    suspend fun send(b: Bitmap): Pair<String, String> {
        val d = withContext(Dispatchers.Default) { jpeg(b) }
        val j = Api.bytes("/api/thumbpub", "image/jpeg", d)
        if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
        val (a, safe) = base()
        if (a.isEmpty()) throw Failed("Die öffentliche Adresse des Servers ist unbekannt. Trage die Bild-Adresse von Hand ein.")
        val u = a + j.optString("path")
        return u to tr("Hochgeladen") + ": " + u + if (safe) "" else " – " + tr("ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht")
    }

    /** Bild vom Handy lesen, höchstens so groß wie nötig */
    suspend fun read(c: Context, u: Uri, most: Int): Bitmap = withContext(Dispatchers.IO) {
        val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        c.contentResolver.openInputStream(u)?.use { BitmapFactory.decodeStream(it, null, o) }
        if (o.outWidth <= 0) throw Failed("Das Bild lässt sich nicht lesen")
        var s = 1
        while (max(o.outWidth, o.outHeight) / (s * 2) >= most) s *= 2
        val b = c.contentResolver.openInputStream(u)?.use { BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply { inSampleSize = s }) } ?: throw Failed("Das Bild lässt sich nicht lesen")
        val turn = try {
            c.contentResolver.openInputStream(u)?.use {
                if (Build.VERSION.SDK_INT >= 24) when (android.media.ExifInterface(it).getAttributeInt(android.media.ExifInterface.TAG_ORIENTATION, 1)) {
                    3 -> 180f
                    6 -> 90f
                    8 -> 270f
                    else -> 0f
                } else 0f
            } ?: 0f
        } catch (e: Exception) {
            0f
        }
        if (turn == 0f) b else Bitmap.createBitmap(b, 0, 0, b.width, b.height, android.graphics.Matrix().apply { postRotate(turn) }, true)
    }

    /** Höchstens so breit, wie ein Vorschaubild sein muss */
    fun small(b: Bitmap): Bitmap = if (b.width <= 1280) b else Bitmap.createScaledBitmap(b, 1280, max(1, b.height * 1280 / b.width), true)

    /** Mittig auf ein Seitenverhältnis zuschneiden und verkleinern */
    fun crop(b: Bitmap, w: Int, h: Int): Bitmap {
        val k = max(w.toFloat() / b.width, h.toFloat() / b.height)
        val f = min(1f, 1 / k)
        val tw = max(w / 4, (w * f).toInt())
        val th = max(h / 4, (h * f).toInt())
        val o = Bitmap.createBitmap(tw, th, Bitmap.Config.ARGB_8888)
        val c = Canvas(o)
        c.drawColor(android.graphics.Color.WHITE)
        val s = max(tw.toFloat() / b.width, th.toFloat() / b.height)
        val a = b.width * s
        val e = b.height * s
        c.drawBitmap(b, null, RectF((tw - a) / 2, (th - e) / 2, (tw + a) / 2, (th + e) / 2), Paint(Paint.FILTER_BITMAP_FLAG))
        return o
    }
}

/** Formular zum Veröffentlichen. Gesendet wird erst nach „Prüfen“ und Passwort. */
object Pub {
    var sd by mutableStateOf("")
        private set
    private var file = JSONObject()
    var name = ""
        private set
    var size = 0L
        private set

    /** Statt „Datei: …“, zum Beispiel bei einem Textbeitrag */
    var what by mutableStateOf("")
        private set
    var channel by mutableStateOf("")
    var title by mutableStateOf("")
        private set
    var url by mutableStateOf("")
        private set
    private var typed = false
    var desc by mutableStateOf("")
    var thumb by mutableStateOf("")
    var cat by mutableStateOf("")
    var tags by mutableStateOf("")
    var lang by mutableStateOf("")
    var licence by mutableStateOf("")
    var author by mutableStateOf("")
    var mature by mutableStateOf(false)
    var prem by mutableStateOf(false)
    var at by mutableStateOf(0L)
    var feed by mutableStateOf(true)
    var cur by mutableStateOf("")
    var amt by mutableStateOf("")
    var bid by mutableStateOf("0.001")
    var pw by mutableStateOf("")
    var quote by mutableStateOf<JSONObject?>(null)
        private set
    var msg by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set

    /** Nach dem Senden: Transaktion und Adresse */
    var sent by mutableStateOf("")
        private set
    var sentUrl by mutableStateOf("")
        private set
    var fed by mutableStateOf("")
        private set

    /** Maße und Länge des Videos, sie werden im Eintrag gespeichert */
    var w by mutableStateOf(0)
        private set
    var h by mutableStateOf(0)
        private set
    var dur by mutableStateOf(0L)
        private set

    /** Ergebnis der Prüfung: Text und wie ernst es ist (0 gut, 1 Hinweis, 2 schlecht) */
    val notes = mutableStateListOf<Pair<String, Int>>()
    var probing by mutableStateOf(false)
        private set
    var fix by mutableStateOf(0)
        private set
    var draft by mutableStateOf(0L)
        private set
    var done by mutableStateOf<Set<String>>(emptySet())
        private set
    private var probe: Job? = null
    private var keep: Job? = null

    fun slug(s: String): String = s.trim().lowercase().replace(Regex("[^\\p{L}\\p{N}]+"), "-").trim('-').take(80)

    suspend fun known() {
        try {
            done = Api.get("/api/publish/list").list("published").map { it.optString("sd_hash") }.toSet()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    fun title(s: String) {
        title = s.take(200)
        if (!typed) url = slug(title)
        dirty()
    }

    fun url(s: String) {
        url = s
        typed = true
        dirty()
    }

    /** Etwas hat sich geändert: Kosten gelten nicht mehr, Entwurf sichern */
    fun dirty() {
        quote = null
        pw = ""
        msg = ""
        val id = sd
        if (id.isEmpty()) return
        keep?.cancel()
        keep = Store.scope.launch {
            delay(500)
            if (sd == id) save(id)
        }
    }

    val tagList: List<String>
        get() {
            val l = LinkedHashSet<String>()
            if (mature) l.add("mature")
            if (cat.isNotEmpty() && cat != "datei") l.add(cat)
            tags.split(',').map { it.trim().lowercase() }.filter { it.isNotEmpty() }.forEach { l.add(it) }
            return l.toList()
        }

    fun open(x: JSONObject) {
        fill(x)
        val d = drafts().optJSONObject(sd)
        draft = 0
        if (d != null) {
            put(d, true)
            typed = d.optBoolean("nt")
            draft = d.optLong("at")
        }
        check()
    }

    private fun fill(x: JSONObject) {
        Cover.close()
        file = x
        sd = x.optString("sd_hash")
        name = x.optString("name")
        size = x.optLong("size")
        what = ""
        sent = ""
        fed = ""
        val old = channel
        channel = (Acc.chans.firstOrNull { it.name == old } ?: Acc.channel ?: Acc.chans.firstOrNull())?.name.orEmpty()
        typed = false
        title = x.optString("ptitle").ifEmpty { name.replace(Regex("\\.[^.]+$"), "") }.take(200)
        url = slug(title)
        desc = x.optString("hint")
        thumb = ""
        cat = ""
        tags = ""
        lang = if (LANGS.any { it.first == Lang.code }) Lang.code else ""
        licence = ""
        author = ""
        mature = false
        prem = false
        at = 0
        cur = ""
        amt = ""
        bid = "0.001"
        pw = ""
        quote = null
        msg = if (Acc.chans.isEmpty()) "Du brauchst zuerst einen Kanal (oben anlegen)." else ""
        w = 0
        h = 0
        dur = 0
    }

    /** Textbeitrag: Titel, Adresse und Text stehen schon fest */
    fun post(x: JSONObject, ch: String, t: String, u: String, d: String) {
        fill(x)
        channel = ch
        title = t
        url = u
        typed = true
        desc = d
        what = tr("Beitrag") + ": " + t + " (" + tr("Text") + ")"
    }

    /** Entwurf verwerfen und mit den Angaben der Datei neu beginnen */
    fun reset() {
        drop(sd)
        fill(file)
        draft = 0
        check()
    }

    fun close() {
        keep?.cancel()
        probe?.cancel()
        Cover.close()
        sd = ""
        sent = ""
        quote = null
        msg = ""
    }

    // ---- Entwürfe und Vorlagen, nur auf diesem Handy ----

    private fun drafts(): JSONObject = try {
        JSONObject(Store.get("crdrafts").ifEmpty { "{}" })
    } catch (e: Exception) {
        JSONObject()
    }

    private fun snap(all: Boolean) = JSONObject().put("cat", cat).put("tags", tags).put("lang", lang).put("lic", licence).put("auth", author).put("bid", bid).put("mature", mature).also {
        if (all) it.put("title", title).put("name", url).put("desc", desc).put("thumb", thumb).put("nt", typed).put("at", System.currentTimeMillis())
    }

    private fun put(o: JSONObject, all: Boolean) {
        cat = o.optString("cat")
        tags = o.optString("tags")
        lang = o.optString("lang")
        licence = o.optString("lic")
        author = o.optString("auth")
        bid = o.optString("bid").ifEmpty { "0.001" }
        mature = o.optBoolean("mature")
        if (all) {
            title = o.optString("title")
            url = o.optString("name")
            desc = o.optString("desc")
            thumb = o.optString("thumb")
        }
        quote = null
    }

    private fun save(id: String) {
        val d = drafts().put(id, snap(true))
        val l = d.keys().asSequence().toList().sortedByDescending { d.sub(it).optLong("at") }
        l.drop(30).forEach { d.remove(it) }
        Store.put("crdrafts", d.toString())
    }

    private fun drop(id: String) {
        keep?.cancel()
        Store.put("crdrafts", drafts().apply { remove(id) }.toString())
    }

    var turn by mutableStateOf(0)
        private set

    fun templates(): List<JSONObject> = try {
        JSONArray(Store.get("crtpl").ifEmpty { "[]" }).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it) } }
    } catch (e: Exception) {
        emptyList()
    }

    private fun templates(l: List<JSONObject>) {
        Store.put("crtpl", JSONArray(l.takeLast(30)).toString())
        turn++
    }

    fun keepAs(n: String) = templates(templates().filter { it.optString("name") != n } + snap(false).put("name", n).put("desc", desc))
    fun forget(n: String) = templates(templates().filter { it.optString("name") != n })
    fun apply(t: JSONObject) {
        put(t, false)
        val d = t.optString("desc")
        val c = desc.trim()
        if (d.isNotBlank() && d.trim() !in c) desc = ((if (c.isEmpty()) "" else "$c\n\n") + d).take(1500)
        dirty()
    }

    // ---- Datei prüfen ----

    val source: String get() = Api.BASE + "/file/" + sd + "?live=1" + if (size > 0) "&size=$size" else ""

    private fun head(): ByteArray? = try {
        val c = Api.open(source)
        c.setRequestProperty("Range", "bytes=0-524287")
        c.connectTimeout = 4_000
        c.readTimeout = 20_000
        try {
            if (c.responseCode == 206) c.inputStream.use { it.readBytes() } else null
        } finally {
            c.disconnect()
        }
    } catch (e: Exception) {
        null
    }

    private fun check() {
        probe?.cancel()
        notes.clear()
        fix = 0
        probing = false
        val id = sd
        if (Kind.TEXT.containsMatchIn(name)) return
        val vid = Up.isVideo(name)
        probing = vid
        probe = Store.scope.launch {
            var bad = false
            val b = if (vid && Regex("\\.(mp4|m4v|mov)$", RegexOption.IGNORE_CASE).containsMatchIn(name)) withContext(Dispatchers.IO) { head() } else null
            val m = dim { it.setDataSource(source, Api.auth(source)) }
            if (m == null) bad = true else if (sd == id) {
                w = m.w
                h = m.h
                dur = m.dur
            }
            if (sd != id || !vid) return@launch
            probing = false
            val l = ArrayList<Pair<String, Int>>()
            if (bad || w <= 0) l.add("Dieses Handy kann das Video nicht abspielen. Viele Zuschauer sehen dann nur Ton oder gar nichts. Am sichersten ist MP4 mit H.264 und AAC." to 2)
            if (Regex("\\.(mkv|avi|wmv|flv|mpe?g|ts|mov)$", RegexOption.IGNORE_CASE).containsMatchIn(name)) l.add("Dieses Dateiformat spielen nicht alle Browser ab. Am sichersten ist MP4 mit H.264 und AAC." to 1)
            val t = if (b == null) "" else String(b, Charsets.ISO_8859_1)
            val moov = box(b, "moov")
            val late = b != null && moov < 0 && box(b, "mdat") >= 0
            val hevc = moov >= 0 && ("hvc1" in t || "hev1" in t)
            if (hevc) l.add("Das Video ist in H.265 (HEVC). Viele Browser spielen das nicht ab. H.264 läuft fast überall." to 1)
            if (late) l.add("Das Inhaltsverzeichnis steht am Ende der Datei. Das Video startet dadurch langsamer. Das Studio behebt das in Sekunden, ohne Qualitätsverlust." to 1)
            val mb = if (dur > 1 && size > 0) size * 8.0 / dur / 1e6 else 0.0
            if (mb > 10) l.add(tr("Die Datei braucht zum Abspielen etwa") + " " + Math.round(mb) + " Mbit/s. " + tr("Bei langsamen Verbindungen wird es stocken.") to 1)
            if (l.isEmpty()) l.add("Datei geprüft: spielt auf diesem Handy ab, keine Auffälligkeiten." to 0)
            val exact = mb > 10 || bad || w <= 0 || hevc
            if (exact || late) {
                val there = try {
                    Api.get("/api/upload", 8_000).list("files").any { it.optString("name") == name }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    false
                }
                fix = if (!there) 3 else if (exact) 2 else 1
            }
            notes.addAll(l)
        }
    }

    /** Stelle eines obersten Kastens in einer MP4-Datei */
    private fun box(b: ByteArray?, k: String): Int {
        if (b == null) return -1
        val q = java.nio.ByteBuffer.wrap(b)
        var p = 0L
        while (p + 16 <= b.size) {
            val i = p.toInt()
            if (String(b, i + 4, 4, Charsets.ISO_8859_1) == k) return i
            var n = q.getInt(i).toLong() and 0xffffffffL
            if (n == 1L) n = q.getLong(i + 8)
            if (n < 8) break
            p += n
        }
        return -1
    }

    // ---- Senden ----

    private fun body() = JSONObject().put("sd_hash", sd).put("channel", channel).put("name", url.trim()).put("title", title.trim()).put("desc", desc).put("thumb", thumb.trim())
        .put("tags", tagList.take(5).joinToString(", ")).put("bid", bid.trim().replace(',', '.')).put("lang", lang).put("license", licence).put("author", author.trim())
        .put("w", w).put("h", h).put("dur", dur).put("fee_cur", cur).put("fee_amt", if (cur.isEmpty()) "" else amt.trim().replace(',', '.')).put("release", if (prem) (if (at > 0) at else 1) else 0)

    fun preview() {
        if (busy) return
        quote = null
        pw = ""
        msg = when {
            channel.isEmpty() -> "Kein Kanal vorhanden"
            title.isBlank() || url.isBlank() -> "Titel und Name angeben"
            else -> ""
        }
        if (msg.isNotEmpty()) return
        busy = true
        msg = "prüfe Kanal, Namen und Münzen beim Server … (kann etwas dauern)"
        work {
            try {
                val j = ask("/api/publish/preview", body())
                if (j.optBoolean("ok")) {
                    quote = j
                    msg = ""
                } else msg = j.optString("error").ifEmpty { "Fehler" }
            } catch (e: Exception) {
                msg = "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }

    fun cancel() {
        quote = null
        pw = ""
        msg = ""
    }

    fun go() {
        val q = quote ?: return
        if (busy) return
        if (pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return
        }
        busy = true
        msg = "signiere und sende …"
        val id = sd
        work {
            try {
                val o = body().put("pw", pw).put("expect_bid", q.optLong("bid")).put("expect_fee", q.optLong("fee"))
                val j = ask("/api/publish/create", o)
                pw = ""
                if (!j.optBoolean("ok")) {
                    msg = j.optString("error").ifEmpty { "Fehler" }
                    return@work
                }
                msg = ""
                quote = null
                sent = j.optString("txid")
                sentUrl = j.optString("url")
                drop(id)
                done = done + id
                sd = ""
                Own.touched()
                Box1.pull()
                val claim = j.optString("claim_id")
                if (feed && claim.isNotEmpty()) {
                    fed = "…"
                    val rel = o.optLong("release")
                    val pre = if (rel * 1000 > System.currentTimeMillis() + 60_000) tr("Premiere") + " " + stamp(rel) + "\n" else ""
                    val e = Posts.send("post", text = pre + "▶ " + o.optString("title").take(200) + "\n" + sentUrl, vid = claim, channel = o.optString("channel"))
                    fed = if (e == null) tr("Im Feed angekündigt.") else tr("Nicht im Feed angekündigt") + " (" + tr(e) + ")"
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (sent.isEmpty()) msg = LOST
            } finally {
                busy = false
            }
        }
    }

    val LANGS = listOf(
        "de" to "Deutsch", "en" to "English", "fr" to "Français", "es" to "Español", "it" to "Italiano", "pt" to "Português", "nl" to "Nederlands", "pl" to "Polski", "ru" to "Русский", "uk" to "Українська",
        "tr" to "Türkçe", "ar" to "العربية", "zh" to "中文", "ja" to "日本語", "ko" to "한국어", "hi" to "हिन्दी", "sv" to "Svenska", "no" to "Norsk", "da" to "Dansk", "fi" to "Suomi", "cs" to "Čeština", "sk" to "Slovenčina",
        "hu" to "Magyar", "ro" to "Română", "bg" to "Български", "sr" to "Српски", "hr" to "Hrvatski", "sl" to "Slovenščina", "el" to "Ελληνικά", "he" to "עברית", "id" to "Bahasa Indonesia", "vi" to "Tiếng Việt",
        "th" to "ไทย", "lt" to "Lietuvių", "lv" to "Latviešu", "et" to "Eesti",
    )
    val LICENCES = listOf(
        "" to "Lizenz: keine Angabe", "arr" to "Alle Rechte vorbehalten", "pd" to "Gemeinfrei (Public Domain)", "cc0" to "CC0 (frei, ohne Bedingungen)", "by" to "CC BY 4.0 (Namensnennung)",
        "by-sa" to "CC BY-SA 4.0 (… Weitergabe unter gleichen Bedingungen)", "by-nc" to "CC BY-NC 4.0 (… nicht kommerziell)", "by-nd" to "CC BY-ND 4.0 (… keine Bearbeitung)", "by-nc-sa" to "CC BY-NC-SA 4.0", "by-nc-nd" to "CC BY-NC-ND 4.0",
    )
}

/** Vorschaubild bearbeiten: Ausschnitt, Text, Filter und Rahmen. Hochgeladen wird erst mit „Übernehmen“. */
object Cover {
    const val W = 1280
    const val H = 720

    data class S(
        val x: Float = 0f, val y: Float = 0f, val zoom: Int = 100, val fit: Boolean = false, val light: Int = 0, val text: String = "", val font: String = "std", val size: Int = 110,
        val color: Int = -1, val style: String = "out", val ax: String = "left", val ay: String = "bottom", val frame: String = "", val fcol: Int = -1, val look: String = "",
    )

    var src by mutableStateOf<Bitmap?>(null)
        private set
    var s by mutableStateOf(S())
    var msg by mutableStateOf("")
    var busy by mutableStateOf(false)
        private set

    /** Standbild aus dem Video wählen */
    var picking by mutableStateOf(false)
    var frame by mutableStateOf<Bitmap?>(null)
        private set
    var pos by mutableStateOf(0)
    private var job: Job? = null

    fun open(b: Bitmap) {
        picking = false
        msg = ""
        s = S()
        src = b
    }

    fun close() {
        src = null
        picking = false
        frame = null
        job?.cancel()
        msg = ""
    }

    /** Bild an der gewählten Stelle holen, die letzte Bitte zählt */
    fun seek(t: Int) {
        pos = t
        job?.cancel()
        job = Store.scope.launch {
            if (frame == null) msg = "Das Video wird geladen …"
            delay(220)
            val u = Pub.source
            val b = withContext(Dispatchers.IO) {
                val r = MediaMetadataRetriever()
                try {
                    r.setDataSource(u, Api.auth(u))
                    if (Build.VERSION.SDK_INT >= 27) r.getScaledFrameAtTime(t * 1_000_000L, MediaMetadataRetriever.OPTION_CLOSEST, 1920, 1920) else r.getFrameAtTime(t * 1_000_000L, MediaMetadataRetriever.OPTION_CLOSEST)
                } catch (e: Exception) {
                    null
                } finally {
                    try {
                        r.release()
                    } catch (e: Exception) {
                    }
                }
            }
            msg = if (b == null) "Dieses Video lässt sich hier nicht als Bild lesen" else ""
            if (b != null) frame = b
        }
    }

    /** Ausschnitt in den erlaubten Grenzen halten */
    private fun bounds(b: Bitmap, s: S): FloatArray {
        val k = (if (s.fit) min(W / b.width.toFloat(), H / b.height.toFloat()) else max(W / b.width.toFloat(), H / b.height.toFloat())) * s.zoom / 100f
        val iw = b.width * k
        val ih = b.height * k
        val mx = max(0f, (iw - W) / 2)
        val my = max(0f, (ih - H) / 2)
        return floatArrayOf(iw, ih, s.x.coerceIn(-mx, mx), s.y.coerceIn(-my, my))
    }

    fun drag(dx: Float, dy: Float) {
        val b = src ?: return
        val q = bounds(b, s)
        s = s.copy(x = q[2] + dx, y = q[3] + dy).let { n -> bounds(b, n).let { n.copy(x = it[2], y = it[3]) } }
    }

    fun photo(b: Bitmap, s: S, w: Int, h: Int): Bitmap {
        val o = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        val c = Canvas(o)
        c.drawColor(android.graphics.Color.BLACK)
        val f = w / W.toFloat()
        val (iw, ih, x, y) = bounds(b, s)
        val l = ((W - iw) / 2 + x) * f
        val t = ((H - ih) / 2 + y) * f
        c.drawBitmap(b, null, RectF(l, t, l + iw * f, t + ih * f), Paint(Paint.FILTER_BITMAP_FLAG))
        return o
    }

    fun paint(b: Bitmap, s: S, w: Int, h: Int): Bitmap {
        var o = photo(b, s, w, h)
        if (s.look.isNotEmpty()) o = Art.tint(o, Art.look(s.look))
        val c = Canvas(o)
        if (s.light != 0) c.drawColor(if (s.light > 0) android.graphics.Color.argb(255 * s.light / 200, 255, 255, 255) else android.graphics.Color.argb(255 * -s.light / 125, 0, 0, 0))
        Art.frame(c, w.toFloat(), h.toFloat(), s.frame, s.fcol)
        Art.text(c, w.toFloat(), h.toFloat(), s.text, s.font, s.size.toFloat(), s.color, s.style, s.ax, s.ay)
        return o
    }

    /** Klappt das Hochladen nicht, bleibt der Editor offen, damit die Arbeit nicht verloren ist. */
    fun take(plain: Boolean) {
        val b = src ?: return
        if (busy) return
        busy = true
        msg = "lade hoch …"
        work {
            try {
                val o = withContext(Dispatchers.Default) {
                    if (!plain) paint(b, s, W, H) else PicHost.small(b)
                }
                val (u, m) = PicHost.send(o)
                Pub.thumb = u
                Pub.dirty()
                src = null
                msg = m
            } catch (e: Exception) {
                msg = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }

    /** Das fertige Bild in die Galerie legen */
    fun save(c: Context) = work {
        val b = src ?: return@work
        val ok = withContext(Dispatchers.IO) {
            try {
                val d = PicHost.jpeg(paint(b, s, W, H))
                val v = ContentValues().apply {
                    put(MediaStore.Images.Media.DISPLAY_NAME, "vorschaubild.jpg")
                    put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
                }
                val u = c.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, v) ?: return@withContext false
                c.contentResolver.openOutputStream(u)?.use { it.write(d) } != null
            } catch (e: Exception) {
                false
            }
        }
        msg = if (ok) "In der Galerie gespeichert" else "Fehler"
    }
}

@Composable
private fun Range1(label: String, v: Int, lo: Int, hi: Int, step: Int, set: (Int) -> Unit) = Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
    T(label, 13.5f, 400, pal.mut, Modifier.width(110.dp))
    Box(Modifier.weight(1f)) { Slide(v - lo, hi - lo, step, Modifier, true) { set(it + lo) } }
}

@Composable
private fun TilesOf(label: String, all: List<Pair<String, String>>, on: String, key: Any, draw: (Bitmap, String) -> Bitmap, act: (String) -> Unit) {
    val p = pal
    val b = Cover.src
    val r = RoundedCornerShape(8.dp)
    val l by produceState<List<Bitmap>>(emptyList(), b, key) { if (b != null) value = withContext(Dispatchers.Default) { all.map { (k, _) -> draw(Cover.photo(b, Cover.S(), 200, 112), k) } } }
    T(label, 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 5.dp))
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(2.dp, 3.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        all.forEachIndexed { i, (k, n) ->
            Column(Modifier.clip(r).border(2.dp, if (k == on) p.ac else Color.Transparent, r).tap { act(k) }.padding(5.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Box(Modifier.size(80.dp, 45.dp).clip(RoundedCornerShape(6.dp)).background(Color.Black)) { l.getOrNull(i)?.let { Image(it.asImageBitmap(), null, Modifier.fillMaxSize()) } }
                T(n, 11f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1)
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CoverEdit(b: Bitmap) = Card(Modifier.padding(top = 10.dp), 12.dp) {
    val p = pal
    val c = LocalContext.current
    val t = Cover
    val s = t.s
    T("Vorschaubild bearbeiten", 15f, 600)
    Hint("Mit dem Finger das Bild verschieben.", Modifier.padding(top = 2.dp, bottom = 8.dp))
    var shown by remember(b) { mutableStateOf<Bitmap?>(null) }
    LaunchedEffect(b, s) { shown = withContext(Dispatchers.Default) { t.paint(b, s, 640, 360) } }
    Box(Modifier.fillMaxWidth().aspectRatio(16 / 9f).clip(RoundedCornerShape(10.dp)).background(Color.Black).pointerInput(b) {
        detectDragGestures { ch, d ->
            ch.consume()
            val f = Cover.W / size.width.toFloat()
            Cover.drag(d.x * f, d.y * f)
        }
    }) { shown?.let { Image(it.asImageBitmap(), null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop) } }
    Field(s.text, "Text auf dem Bild (optional)", Modifier.padding(top = 10.dp).fillMaxWidth().heightIn(min = 64.dp), single = false) { t.s = t.s.copy(text = it.take(120)) }
    Range1("Schriftgröße", s.size, 50, 220, 2) { t.s = t.s.copy(size = it) }
    Range1("Zoom", s.zoom, 100, 300, 2) { t.s = t.s.copy(zoom = it) }
    Range1("Helligkeit", s.light, -100, 100, 2) { t.s = t.s.copy(light = it) }
    T("Schrift", 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 5.dp))
    val r = RoundedCornerShape(8.dp)
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(2.dp, 3.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        Art.FONTS.forEach { (k, n) ->
            val f = remember(k) { FontFamily(Art.face(k)) }
            BasicText(n, Modifier.clip(r).border(2.dp, if (k == s.font) p.ac else Color.Transparent, r).tap { t.s = t.s.copy(font = k) }.padding(12.dp, 8.dp), style = TextStyle(color = if (k == s.font) p.fg else p.mut, fontSize = 17.sp, fontFamily = f), maxLines = 1)
        }
    }
    Pick("Textstil", Art.STYLES, s.style) { t.s = t.s.copy(style = it) }
    Colors("Textfarbe", s.color) { t.s = t.s.copy(color = it) }
    Pick("Höhe", listOf("top" to "Oben", "middle" to "Mitte", "bottom" to "Unten"), s.ay) { t.s = t.s.copy(ay = it) }
    Pick("Ausrichtung", listOf("left" to "Links", "center" to "Mitte", "right" to "Rechts"), s.ax) { t.s = t.s.copy(ax = it) }
    TilesOf("Filter", Art.LOOKS.map { it.key to it.name }, s.look, 0, { x, k -> if (k.isEmpty()) x else Art.tint(x, Art.look(k)) }) { t.s = t.s.copy(look = it) }
    TilesOf("Rahmen", Art.FRAMES, s.frame, s.fcol, { x, k -> x.also { Art.frame(Canvas(it), it.width.toFloat(), it.height.toFloat(), k, s.fcol) } }) { t.s = t.s.copy(frame = it) }
    Colors("Rahmenfarbe", s.fcol) { t.s = t.s.copy(fcol = it) }
    Tick(s.fit, "Ganzes Bild zeigen (mit Rand)", Modifier.padding(top = 6.dp)) { t.s = t.s.copy(fit = it, x = 0f, y = 0f) }
    FlowRow(Modifier.padding(top = 6.dp)) {
        Btn("Übernehmen", c = p.fg, live = !t.busy) { t.take(false) }
        Btn("Ohne Bearbeitung nehmen", live = !t.busy) { t.take(true) }
        Btn("Als Datei speichern", live = !t.busy) { t.save(c.applicationContext) }
        Btn("Abbrechen") { t.close() }
    }
    if (t.msg.isNotEmpty()) Hint(t.msg)
}

/** Alles, was zu einem Eintrag gehört: Titel, Bild, Tags, Lizenz, Preis und Termin. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.PubForm() {
    val p = pal
    val c = LocalContext.current
    val f = Pub
    Lead("Veröffentlichen")
    if (f.sent.isNotEmpty()) {
        Sent(tr("Gesendet") + ": " + f.sentUrl + " · " + tr("Transaktion"), f.sent)
        if (f.fed.isNotEmpty()) Hint(f.fed, Modifier.padding(top = 6.dp), raw = true)
        Foot()
        return
    }
    Hint(f.what.ifEmpty { tr("Datei") + ": " + f.name + " (" + Fmt.size(f.size) + ")" }, raw = true)
    if (f.probing) Hint("Datei wird geprüft …", Modifier.padding(top = 5.dp))
    f.notes.forEach { (s, k) -> T(s, 13.5f, 400, if (k == 0) p.ac else if (k == 1) GOLD else BAD, Modifier.padding(top = 5.dp), lh = 19.5f) }
    if (f.fix in 1..2) Btn("Im Studio beheben") { Studio.enterWith(f.name, f.fix == 2) }
    if (f.fix == 3) Hint("Zum Beheben lade das Original noch einmal hoch und öffne es im Studio.", Modifier.padding(top = 5.dp))
    if (f.draft > 0) Row(verticalAlignment = Alignment.CenterVertically) {
        Hint(tr("Entwurf geladen") + " · " + stamp(f.draft / 1000), raw = true)
        Btn("Verwerfen") { f.reset() }
    }
    Templates()
    val full = Modifier.padding(top = 7.dp).fillMaxWidth()
    if (Acc.chans.isNotEmpty()) Select(Acc.chans.map { it.name to it.name }, f.channel, full, raw = true) { f.channel = it; f.dirty() }
    Field(f.title, "Titel", full) { f.title(it) }
    Field(f.url, "Name in der Adresse (z. B. mein-video)", full) { f.url(it) }
    Field(f.desc, "Beschreibung (optional)", full.heightIn(min = 78.dp), single = false) { f.desc = it.take(1500); f.dirty() }
    val ch = remember(f.desc) { Chap.lines(f.desc) }
    val e = Chap.check(ch, f.dur)
    if (ch.isEmpty()) Hint("Kapitel: Schreibe je Zeile eine Zeit und einen Titel, zum Beispiel „0:00 Start“ und „2:30 Thema“.", Modifier.padding(top = 6.dp))
    else T(if (e.isEmpty()) tr("Kapitel erkannt") + ": ${ch.size}" else tr(e), 13.5f, 400, if (e.isEmpty()) p.ac else GOLD, Modifier.padding(top = 6.dp), raw = true)
    Picture(c)
    Select(listOf("" to "Kategorie: Video / allgemein", "software" to "Software", "ai" to "KI-Modell / Datensatz", "3d-print" to "3D-Druck", "datei" to "Sonstige Datei"), f.cat, full) { f.cat = it; f.dirty() }
    Field(f.tags, "Tags, mit Komma getrennt (optional, höchstens 5)", full) { f.tags = it; f.dirty() }
    val tl = f.tagList
    Hint(
        if (tl.isEmpty()) tr("Bis zu 5 Tags, mit Komma getrennt.") else tr("Tags") + ": " + tl.take(5).joinToString(" · ") + " (${min(5, tl.size)}/5)" + if (tl.size > 5) " – " + tr("nur die ersten 5 werden verwendet") else "",
        Modifier.padding(top = 4.dp), raw = true,
    )
    Select(listOf("" to tr("Keine Angabe")) + Pub.LANGS, f.lang, full, raw = true) { f.lang = it; f.dirty() }
    Select(Pub.LICENCES, f.licence, full) { f.licence = it; f.dirty() }
    Field(f.author, "Autor / Urheber (optional)", full) { f.author = it.take(100); f.dirty() }
    Tick(f.mature, "Nur für Erwachsene (Tag „mature“)", Modifier.padding(top = 4.dp)) { f.mature = it; f.dirty() }
    T("Wann veröffentlichen?", 13.5f, 600, modifier = Modifier.padding(top = 8.dp))
    Select(listOf("now" to "Sofort veröffentlichen", "prem" to "Als Premiere ankündigen"), if (f.prem) "prem" else "now", full) {
        f.prem = it == "prem"
        if (f.prem && f.at == 0L) f.at = System.currentTimeMillis() / 1000 + 86400
        f.dirty()
    }
    if (f.prem) {
        T(stamp(f.at), 15f, 400, modifier = full.clip(RoundedCornerShape(12.dp)).background(p.soft).border(1.dp, p.bd, RoundedCornerShape(12.dp)).tap { moment(c, f.at) { f.at = it; f.dirty() } }.padding(14.dp, 12.dp), raw = true)
        Hint("Eine Premiere ist eine Ankündigung, höchstens 7 Tage im Voraus. Die Daten liegen schon im Netz, wer die Adresse kennt, kann sie vorher laden. In „Neu“ erscheint das Video erst zum Termin.", Modifier.padding(top = 6.dp))
    }
    if (f.dur > 0 || f.w > 0) Hint(tr("Erkannt") + ": " + (if (f.w > 0) "${f.w}×${f.h} · " else "") + Chap.clock(f.dur.toInt()) + " " + tr("Minuten") + " (" + tr("wird im Eintrag gespeichert") + ")", Modifier.padding(top = 6.dp), raw = true)
    Tick(f.feed, "Im Feed ankündigen (Karte mit Titel und Diskussion für deine Follower)", Modifier.padding(top = 4.dp)) { f.feed = it }
    Price(f.cur, f.amt) { a, b -> f.cur = a; f.amt = b; f.dirty() }
    Row(Modifier.padding(top = 7.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(f.bid, "0.001", Modifier.weight(1f), number = true) { f.bid = it; f.dirty() }
        T("LBC Einsatz", 14f, 400, p.mut, Modifier.padding(start = 12.dp))
    }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Prüfen", main = true, live = !f.busy) { f.preview() }
        Btn("Schließen", Modifier.padding(start = 10.dp)) { f.close() }
    }
    f.quote?.let { q ->
        val b = q.optLong("bid")
        val g = q.optLong("fee")
        Column(Modifier.padding(top = 8.dp)) {
            Say("Adresse", q.optString("url"), true)
            Say("Datei", Fmt.size(q.optLong("size")) + " · " + q.optString("media_type"), true)
            if (f.cur.isNotEmpty()) Say("Preis für Zuschauer", f.amt.trim().replace(',', '.') + " LBC", true)
            Say("Einsatz", f8(b), true)
            Say("Gebühr", feeLine(q), true)
            Say("Gesamt", f8(b + g), true)
            Say("Wechselgeld", q.optLong("change").let { if (it > 0) f8(it) else tr("keines") }, true)
        }
        PwField(f.pw, { f.pw = it }, "Passwort zur Bestätigung", Modifier.padding(top = 10.dp).fillMaxWidth()) { f.go() }
        Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Btn("Jetzt veröffentlichen", main = true, live = !f.busy) { f.go() }
            Btn("Abbrechen", Modifier.padding(start = 10.dp)) { f.cancel() }
        }
    }
    if (f.msg.isNotEmpty()) T(f.msg, 13.5f, 400, modifier = Modifier.padding(top = 6.dp), lh = 19.5f)
    Foot()
}

@Composable
private fun Foot() = Hint(
    "Der Einsatz bleibt auf dem Eintrag liegen und kommt zurück, wenn du ihn aufgibst. Nach einer Bestätigung (ca. 5 Minuten) ist der Eintrag im Netz sichtbar. Dein Node muss danach online bleiben, solange sonst niemand die Datei hat.",
    Modifier.padding(top = 10.dp),
)

/** Tag und Uhrzeit wählen, von in fünf Minuten bis in sieben Tagen */
private fun moment(c: Context, t: Long, set: (Long) -> Unit) {
    val k = Calendar.getInstance().apply { timeInMillis = t * 1000 }
    val now = System.currentTimeMillis()
    DatePickerDialog(c, { _, y, m, d ->
        TimePickerDialog(c, { _, h, n ->
            k.set(y, m, d, h, n, 0)
            set(k.timeInMillis.coerceIn(now + 5 * 60_000L, now + 7 * 86_400_000L) / 1000)
        }, k.get(Calendar.HOUR_OF_DAY), k.get(Calendar.MINUTE), true).show()
    }, k.get(Calendar.YEAR), k.get(Calendar.MONTH), k.get(Calendar.DAY_OF_MONTH)).apply {
        datePicker.minDate = now
        datePicker.maxDate = now + 7 * 86_400_000L
    }.show()
}

@Composable
private fun Templates() {
    val p = pal
    var open by remember { mutableStateOf(false) }
    var n by remember { mutableStateOf("") }
    T((if (open) "▾ " else "▸ ") + tr("Vorlagen"), 13.5f, 400, p.mut, Modifier.tap { open = !open }.padding(vertical = 8.dp), raw = true)
    if (!open) return
    val l = remember(Pub.turn) { Pub.templates() }
    if (l.isEmpty()) Hint("Noch keine Vorlage.")
    l.forEach { x ->
        Line()
        Row(verticalAlignment = Alignment.CenterVertically) {
            T(x.optString("name"), 14f, 400, modifier = Modifier.weight(1f), max = 1, raw = true)
            Btn("Anwenden") { Pub.apply(x) }
            Btn("✕") { Pub.forget(x.optString("name")) }
        }
    }
    Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(n, "Name der Vorlage", Modifier.weight(1f)) { n = it.take(40) }
        Btn("Als Vorlage speichern") {
            if (n.isNotBlank()) {
                Pub.keepAs(n.trim())
                n = ""
            }
        }
    }
    Hint("Gespeichert werden Beschreibung, Tags, Kategorie, Sprache, Lizenz, Autor und Einsatz. Vorlagen und Entwürfe liegen nur auf diesem Handy.", Modifier.padding(top = 6.dp))
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Picture(c: Context) {
    val p = pal
    val f = Pub
    val t = Cover
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { u ->
        if (u != null) work {
            try {
                t.open(PicHost.read(c.applicationContext, u, 2560))
            } catch (e: Exception) {
                t.msg = if (e is Failed) e.message ?: "Fehler" else "Das Bild lässt sich nicht lesen"
            }
        }
    }
    FlowRow(Modifier.padding(top = 14.dp)) {
        T(tr("Vorschaubild") + " ", 13.5f, 600, raw = true)
        T("(Titelbild in Listen, 16:9 passt am besten)", 13.5f, 400, p.mut)
    }
    val r = RoundedCornerShape(12.dp)
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.width(150.dp).aspectRatio(16 / 9f).clip(r).background(p.soft).border(1.dp, p.bd, r), Alignment.Center) {
            T("Kein Bild", 12.5f, 400, p.mut)
            if (f.thumb.isNotEmpty()) AsyncImage(thumbUrl(f.thumb) ?: f.thumb, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        }
        Column(Modifier.padding(start = 12.dp)) {
            Btn("Bild wählen …") { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }
            if (f.w > 0) Btn("Bild aus dem Video") {
                t.picking = !t.picking
                if (t.picking) t.seek(0)
            }
            if (f.thumb.isNotEmpty()) Btn("Entfernen") {
                f.thumb = ""
                f.dirty()
                t.msg = ""
            }
        }
    }
    if (t.picking) Card(Modifier.padding(top = 10.dp), 12.dp) {
        Box(Modifier.fillMaxWidth().aspectRatio(if (f.w > 0 && f.h > 0) (f.w / f.h.toFloat()).coerceIn(.8f, 2.4f) else 16 / 9f).clip(RoundedCornerShape(10.dp)).background(Color.Black), Alignment.Center) {
            t.frame?.let { Image(it.asImageBitmap(), null, Modifier.fillMaxSize()) } ?: Spinner()
        }
        Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) { Slide(t.pos, max(1, f.dur.toInt()), 1, Modifier, true) { t.seek(it) } }
            T(Chap.clock(t.pos), 13f, 400, p.mut, Modifier.padding(start = 10.dp), raw = true)
        }
        FlowRow {
            Btn("Dieses Bild übernehmen", c = p.fg, live = t.frame != null) { t.frame?.let { t.open(it) } }
            Btn("Kapitel hier einfügen") { t.msg = chapter(t.pos) }
            Btn("Schließen") { t.picking = false }
        }
        if (t.msg.isNotEmpty()) Hint(t.msg)
    }
    t.src?.let { CoverEdit(it) }
    if (!t.picking && t.src == null && t.msg.isNotEmpty()) Hint(t.msg, Modifier.padding(top = 6.dp), raw = true)
    var hand by remember { mutableStateOf(false) }
    T((if (hand) "▾ " else "▸ ") + tr("Oder eine Bild-Adresse eintragen"), 13.5f, 400, p.mut, Modifier.tap { hand = !hand }.padding(vertical = 8.dp), raw = true)
    if (hand) Field(f.thumb, "Vorschaubild-Adresse (optional, https://…)", Modifier.fillMaxWidth().padding(bottom = 2.dp)) { f.thumb = it; f.dirty() }
}

/** Kapitel an der Stelle einfügen, die im Bildwähler gerade zu sehen ist. Liefert die Meldung dazu. */
private fun chapter(t: Int): String {
    var s = Pub.desc.trimEnd()
    val has = Chap.lines(s)
    val add: String
    if (has.isEmpty()) add = "0:00 " + tr("Start") + if (t > 0) "\n" + Chap.clock(t) + " " + tr("Kapitel") else ""
    else {
        if (has.any { it.t == t }) return ""
        add = Chap.clock(t) + " " + tr("Kapitel")
    }
    if (has.isNotEmpty() && has.last().t > t) {
        val l = s.split("\n").toMutableList()
        val i = l.indexOfFirst { x -> Chap.lines(x).firstOrNull()?.let { it.t > t } == true }
        l.add(if (i < 0) l.size else i, add)
        s = l.joinToString("\n")
    } else s = if (s.isEmpty()) add else s + (if (has.isNotEmpty()) "\n" else "\n\n") + add
    if (s.length > 1500) return "Die Beschreibung ist voll (höchstens 1500 Zeichen)."
    Pub.desc = s
    Pub.dirty()
    return "Kapitel eingefügt. Den Titel änderst du in der Beschreibung."
}
