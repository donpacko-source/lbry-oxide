package org.lbrynode.droid

import android.content.Context
import android.graphics.BitmapFactory
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** Hochladen: erkennt am Namen und am Anfang der Datei, was es ist, und führt durch die nächsten Schritte. Veröffentlicht wird erst nach „Prüfen“ und Passwort. */
object Up {
    class F(val uri: Uri, val name: String, val size: Long) {
        var k = "file"
        var os = ""
        var cpu = ""
        var ver = ""
        var warn = ""
        var ask: List<String> = emptyList()
        val ext: String get() = ext(name)
        val side: Boolean get() = SIDE.matches(ext) || Regex("checksum|sha256sum", RegexOption.IGNORE_CASE).containsMatchIn(name)
    }

    /** Die Dateiauswahl gleich öffnen */
    var pick by mutableStateOf(false)
    var files by mutableStateOf<List<F>>(emptyList())
        private set
    var kind by mutableStateOf("")
        private set
    var ask by mutableStateOf<List<String>>(emptyList())
        private set

    /** Selbst gewählt statt erkannt */
    var own by mutableStateOf(false)
        private set
    var extra by mutableStateOf("")
        private set
    var msg by mutableStateOf("")

    /** Schritt in der Liste, der gerade läuft. -1: noch nichts */
    var step by mutableIntStateOf(-1)
        private set
    var pct by mutableFloatStateOf(-1f)
        private set
    var line by mutableStateOf("")
        private set

    /** Hinweise, bevor ein Video zerlegt wird: danach lässt es sich nicht mehr ändern */
    var hint by mutableStateOf<List<String>>(emptyList())
        private set
    private var fix = false
    private var name = ""
    private var job: Job? = null
    val busy: Boolean get() = pct >= 0

    private val VIDEO = Regex("mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|3gp|ts|m2ts")
    private val KINDS = listOf(
        "video" to VIDEO,
        "audio" to Regex("mp3|m4a|aac|ogg|oga|opus|flac|wav|wma|aiff?"),
        "image" to Regex("jpe?g|png|gif|webp|avif|heic|heif|bmp|tiff?|svg|dng|raw"),
        "doc" to Regex("pdf|epub|mobi|azw3?|fb2|djvu|cbz|cbr|docx?|odt|rtf|xlsx?|ods|pptx?|odp"),
        "prog" to Regex("exe|msi|msix|msixbundle|appx|appxbundle|apk|aab|dmg|pkg|deb|rpm|appimage|flatpak|snap|run|jar"),
        "post" to Regex("md|markdown|txt"),
    )
    private val SIDE = Regex("sha\\d*|sha\\d*sums?|asc|sig|minisig|blockmap|sbom")
    private val SECRET = Regex("default_wallet|wallet(\\.(dat|json|aes))?|id_(rsa|ed25519|ecdsa|dsa)|\\.env.*|.*\\.(pem|key|kdbx|keystore|jks|p12|pfx|ovpn)", RegexOption.IGNORE_CASE)
    private val PHOTO = Regex("jpe?g|heic|heif|tiff?|dng|raw")
    private val PACK = Regex("gz|xz|bz2|zst|tgz|7z|rar")
    fun ext(n: String): String = Regex("\\.([a-z0-9]{1,12})$", RegexOption.IGNORE_CASE).find(n)?.groupValues?.get(1)?.lowercase().orEmpty()
    fun isVideo(n: String): Boolean = VIDEO.matches(ext(n))
    private fun byName(e: String) = KINDS.firstOrNull { it.second.matches(e) }?.first ?: "file"

    private val PUB = listOf("Hochladen", "Vorbereiten", "Titel, Vorschaubild und Preis", "Prüfen und mit Passwort bestätigen")
    val NAMES = linkedMapOf(
        "video" to ("Video" to PUB), "audio" to ("Musik oder Ton" to PUB), "image" to ("Bild" to PUB), "doc" to ("Buch oder Dokument" to PUB), "file" to ("Datei" to PUB), "post" to ("Textbeitrag" to PUB),
        "prog" to ("Programm" to listOf("Hochladen", "System, Version und Neuerungen prüfen", "Kosten sehen und mit Passwort bestätigen")),
        "git" to ("Quellcode (Git-Bundle)" to listOf("Hochladen", "Ansehen und nach Zugangsdaten suchen", "Kosten sehen und mit Passwort bestätigen")),
        "readme" to ("README für ein Projekt" to listOf("In den Entwurf übernehmen", "Ansehen und ändern", "Veröffentlichen, wenn sie fertig ist")),
        "yt" to ("YouTube-Export" to listOf("Export lesen", "Videos auswählen", "Kosten sehen und mit Passwort bestätigen")),
        "many" to ("Mehrere Dateien" to listOf("Titel und Schlagworte prüfen", "Kosten sehen und mit Passwort bestätigen", "Hochladen und veröffentlichen läuft dann von selbst")),
        "secret" to ("Schlüssel oder Wallet-Datei" to emptyList()),
    )

    // ---- Erkennen ----

    private class Hit(val k: String, val os: String = "", val cpu: String = "", val ask: List<String> = emptyList(), val warn: String = "")

    /** Kennung am Dateianfang. null heißt: nichts Eindeutiges. */
    private fun magic(b: ByteArray, n: String): Hit? {
        fun at(o: Int, vararg x: Int) = o + x.size <= b.size && x.indices.all { b[o + it].toInt() and 255 == x[it] }
        fun st(o: Int, l: Int) = if (o >= b.size) "" else String(b, o, minOf(l, b.size - o), Charsets.ISO_8859_1)
        val e = ext(n)
        val d = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN)
        if (st(4, 4) == "ftyp") {
            val t = st(8, 4)
            return Hit(if (t.startsWith("M4A") || t.startsWith("M4B")) "audio" else if (Regex("heic|heix|hevc|mif1|msf1|avif|avis").matches(t)) "image" else "video")
        }
        if (at(0, 0x1A, 0x45, 0xDF, 0xA3) || st(0, 3) == "FLV" || at(0, 0x30, 0x26, 0xB2, 0x75) && e != "wma" || at(0, 0, 0, 1, 0xBA)) return Hit("video")
        if (st(0, 4) == "RIFF") return Hit(if (st(8, 4) == "WAVE") "audio" else if (st(8, 4) == "WEBP") "image" else "video")
        if (st(0, 3) == "ID3" || st(0, 4) == "fLaC" || b.size > 1 && b[0].toInt() and 255 == 0xFF && b[1].toInt() and 0xE0 == 0xE0 && b[1].toInt() and 255 < 0xFE) return Hit("audio")
        if (st(0, 4) == "OggS") return Hit(if ("theora" in st(0, 200)) "video" else "audio")
        if (at(0, 0x89, 0x50, 0x4E, 0x47) || at(0, 0xFF, 0xD8, 0xFF) || st(0, 4) == "GIF8" || st(0, 2) == "BM" && e == "bmp") return Hit("image")
        if (st(0, 5) == "%PDF-") return Hit("doc")
        if (Regex("^# v\\d git bundle\n").containsMatchIn(st(0, 20))) return Hit("git")
        if (st(0, 2) == "MZ") {
            val p = if (b.size > 64) d.getInt(60) else 0
            var cpu = ""
            if (p > 0 && p + 6 <= b.size && st(p, 2) == "PE") cpu = mapOf(0x8664 to "x86-64", 0xAA64 to "ARM64", 0x14c to "x86")[d.getShort(p + 4).toInt() and 0xffff].orEmpty()
            return Hit("prog", "Windows", if (cpu == "x86" && Regex("setup|install", RegexOption.IGNORE_CASE).containsMatchIn(n)) "" else cpu)
        }
        if (at(0, 0x7F, 0x45, 0x4C, 0x46)) return Hit("prog", "Linux", mapOf(0x3E to "x86-64", 0xB7 to "ARM64", 0x28 to "ARM", 3 to "x86")[if (b.size > 20) d.getShort(18).toInt() and 0xffff else 0].orEmpty())
        if (at(0, 0xCF, 0xFA, 0xED, 0xFE) || at(0, 0xFE, 0xED, 0xFA, 0xCF) || at(0, 0xCE, 0xFA, 0xED, 0xFE) || at(0, 0xFE, 0xED, 0xFA, 0xCE) || st(0, 4) == "xar!") return Hit("prog", "macOS")
        if (at(0, 0xED, 0xAB, 0xEE, 0xDB) || st(0, 21) == "!<arch>\ndebian-binary") return Hit("prog", "Linux")
        return null
    }

    /** In ein ZIP hineinschauen */
    private fun zip(c: Context, f: F, head: ByteArray): Hit {
        val n = try {
            Zip.list(c, f.uri).map { it.name }
        } catch (e: Exception) {
            return Hit("file", warn = "Das ZIP ist unvollständig oder beschädigt.")
        }
        fun has(r: String, x: Set<RegexOption> = emptySet()) = Regex(r, x).let { q -> n.any { q.containsMatchIn(it) } }
        val i = setOf(RegexOption.IGNORE_CASE)
        val first = n.firstOrNull()
        if (first == "mimetype" && String(head, 38, minOf(32, maxOf(0, head.size - 38)), Charsets.ISO_8859_1).startsWith("application/epub")) return Hit("doc")
        if (has("^\\[Content_Types]\\.xml$") || first == "mimetype") return Hit("doc")
        if (has("^AndroidManifest\\.xml$")) return Hit("prog", "Android")
        if (has("^META-INF/MANIFEST\\.MF$", i) && f.ext == "jar") return Hit("prog")
        if (has("(^|/)youtube( |%20|_)?(and|und|y|et|e|en|i)?.*/.*\\.(csv|mp4|mov|webm|mkv)$", i) || f.name.startsWith("takeout-", true) && has("\\.(csv|mp4|mov|webm|mkv)$", i)) return Hit("yt")
        val g = Rel.guess(f.name)
        val bin = n.firstOrNull { Regex("\\.(exe|msi|appimage|dll|so|dylib)$", RegexOption.IGNORE_CASE).containsMatchIn(it) } ?: if (has("\\.app/Contents/MacOS/")) "app" else ""
        if (bin.isNotEmpty() || g.os.isNotEmpty()) return Hit("prog", g.os.ifEmpty { if (Regex("\\.(exe|msi|dll)$", RegexOption.IGNORE_CASE).containsMatchIn(bin)) "Windows" else if (bin == "app" || bin.endsWith(".dylib", true)) "macOS" else "Linux" })
        val src = has("(^|/)(Cargo\\.toml|package\\.json|go\\.mod|CMakeLists\\.txt|Makefile|setup\\.py|pyproject\\.toml|pom\\.xml|build\\.gradle)$")
        return if (src || g.version.isNotEmpty()) Hit("file", ask = listOf("prog", "file")) else Hit("file")
    }

    private fun look(c: Context, u: Uri): F {
        var n = u.lastPathSegment?.substringAfterLast('/') ?: "datei"
        var size = 0L
        c.contentResolver.query(u, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use {
            if (it.moveToFirst()) {
                it.getString(0)?.let { x -> n = x }
                if (!it.isNull(1)) size = it.getLong(1)
            }
        }
        if (size <= 0) c.contentResolver.openFileDescriptor(u, "r")?.use { size = maxOf(0, it.statSize) }
        val f = F(u, n, size)
        val e = f.ext
        val own = byName(e)
        f.k = own
        if (SECRET.matches(n)) {
            f.k = "secret"
            return f
        }
        val head = c.contentResolver.openInputStream(u)?.use { s ->
            val b = ByteArray(4096)
            var at = 0
            while (at < b.size) {
                val k = s.read(b, at, b.size - at)
                if (k < 0) break
                at += k
            }
            b.copyOf(at)
        } ?: ByteArray(0)
        val hit = if (head.size > 3 && head[0].toInt() == 0x50 && head[1].toInt() == 0x4B && head[2].toInt() == 3) zip(c, f, head) else magic(head, n)
        if (hit != null) {
            f.k = hit.k
            f.os = hit.os
            f.cpu = hit.cpu
            f.ask = hit.ask
            f.warn = hit.warn
            if (own != "file" && own != f.k && own != "doc" && f.k != "yt") f.warn = "Die Endung passt nicht zum Inhalt. Sieh dir die Datei an, bevor du sie veröffentlichst."
            if (own == "doc" && f.k == "file") f.k = "doc"
        } else if (head.none { it.toInt() == 0 }) {
            val t = String(head)
            if (Regex("-----BEGIN [A-Z ]*PRIVATE KEY|\"(private_key|private-key|seed|signing_private_key)\"\\s*:|\"encrypt-on-disk\"").containsMatchIn(t)) f.k = "secret"
            else if (f.k == "post") {
                val read = Regex("^(readme|liesmich)", RegexOption.IGNORE_CASE).containsMatchIn(n)
                f.k = if (read) "readme" else "post"
                if (!read) f.ask = listOf("post", "readme")
            }
        } else if (f.k == "post") f.k = "file"
        if (f.k == "prog") Rel.guess(n).let { g ->
            f.os = g.os.ifEmpty { f.os }
            f.cpu = g.cpu.ifEmpty { f.cpu }
            f.ver = g.version
        }
        if (f.k == "file" && PACK.matches(e)) {
            val g = Rel.guess(n)
            if (Rel.auto(n, "", "") != null) {
                f.k = "prog"
                f.os = g.os
                f.cpu = g.cpu
                f.ver = g.version
            } else if (f.ask.isEmpty() && g.version.isNotEmpty()) f.ask = listOf("prog", "file")
        }
        return f
    }

    /** Maße und Länge, wenn das Handy das Format kennt */
    private fun media(c: Context, f: F): String = try {
        if (f.k == "image") {
            val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            c.contentResolver.openInputStream(f.uri)?.use { BitmapFactory.decodeStream(it, null, o) }
            if (o.outWidth > 0) "${o.outWidth} × ${o.outHeight}" else ""
        } else {
            val r = MediaMetadataRetriever()
            try {
                r.setDataSource(c, f.uri)
                fun g(k: Int) = r.extractMetadata(k)?.toLongOrNull() ?: 0
                val turn = g(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION) % 180 != 0L
                val w = g(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH)
                val h = g(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT)
                listOf(Fmt.dur(Math.round(g(MediaMetadataRetriever.METADATA_KEY_DURATION) / 1000.0)), if (w > 0) (if (turn) "$h × $w" else "$w × $h") else "").filter { it.isNotEmpty() }.joinToString(" · ")
            } finally {
                r.release()
            }
        }
    } catch (e: Exception) {
        ""
    }

    fun take(c0: Context, l: List<Uri>) {
        if (l.isEmpty() || busy) return
        val c = c0.applicationContext
        drop()
        msg = "Sehe mir die Auswahl an …"
        job = Store.scope.launch {
            try {
                val r = withContext(Dispatchers.IO) { l.take(40).map { look(c, it) } }.filter { it.size > 0 }
                msg = ""
                if (r.isEmpty()) {
                    msg = "Diese Datei ist leer."
                    return@launch
                }
                val main = r.filter { !it.side }
                if (r.any { it.k == "secret" }) kind = "secret"
                else if (r.size == 1) {
                    kind = r[0].k
                    ask = r[0].ask
                } else kind = if (main.any { it.k == "yt" }) "yt" else if (l.size <= 40 && main.isNotEmpty() && main.all { it.k == "prog" }) "prog" else "many"
                files = r
                if (r.size == 1 && kind in setOf("video", "audio", "image")) extra = withContext(Dispatchers.IO) { media(c, r[0]) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = if (e is Failed) e.message ?: "Fehler" else "Diese Datei lässt sich nicht lesen."
            }
        }
    }

    fun choose(k: String) {
        kind = k
        ask = emptyList()
        own = true
    }

    fun drop() {
        job?.cancel()
        clear()
    }

    fun clear() {
        files = emptyList()
        kind = ""
        ask = emptyList()
        own = false
        extra = ""
        msg = ""
        step = -1
        pct = -1f
        line = ""
        hint = emptyList()
    }

    val warnings: List<String>
        get() {
            val l = ArrayList<String>()
            if (files.any { it.k == "secret" }) l.add("Das sieht nach Schlüsseln oder einer Wallet-Datei aus. Wer sie hat, kann an dein Guthaben oder deine Zugänge. Veröffentliche sie nicht.")
            l.addAll(files.map { it.warn }.filter { it.isNotEmpty() }.distinct())
            if (kind != "many" && files.any { PHOTO.matches(it.ext) }) l.add("In Fotos steckt oft der Aufnahmeort. Er wird mit veröffentlicht und lässt sich nicht zurückholen.")
            return l
        }

    // ---- Auf den Node ----

    /** Dateien nacheinander in den Ordner des Nodes kopieren. Danach geht es mit den neuen Namen weiter. */
    fun send(c0: Context, then: suspend (List<String>) -> Unit) {
        if (busy) return
        val c = c0.applicationContext
        step = 0
        pct = 0f
        msg = ""
        val l = files
        val all = l.sumOf { it.size }
        val t0 = System.currentTimeMillis()
        job = Store.scope.launch {
            val names = ArrayList<String>()
            var tmp: File? = null
            try {
                val lim = Api.get("/api/upload", 10_000).optLong("max_bytes")
                if (lim > 0 && l.any { it.size > lim }) throw Failed("Die Datei ist größer als erlaubt. Die Grenze stellst du weiter unten bei „Große Dateien“ ein.")
                if (Studio.dir.apply { mkdirs() }.usableSpace < all + (100L shl 20)) throw Failed("Auf dem Handy ist nicht genug Platz.")
                var sum = 0L
                var said = 0L
                for (f in l) {
                    val fin = withContext(Dispatchers.IO) {
                        val n = Studio.free(Studio.clean(f.name).ifEmpty { "datei" })
                        val t = File(Studio.dir, "$n.part")
                        tmp = t
                        (c.contentResolver.openInputStream(f.uri) ?: throw Failed("Diese Datei lässt sich nicht lesen.")).use { s ->
                            t.outputStream().use { o ->
                                val b = ByteArray(1 shl 18)
                                while (true) {
                                    coroutineContext.ensureActive()
                                    val k = s.read(b)
                                    if (k < 0) break
                                    o.write(b, 0, k)
                                    sum += k
                                    val now = System.currentTimeMillis()
                                    if (now - said > 200) {
                                        said = now
                                        val q = (now - t0) / 1000.0
                                        val left = if (q > 4) q * (all - sum) / sum else 0.0
                                        val s1 = "${(100 * sum / all)} % · " + Fmt.size(sum) + " " + tr("von") + " " + Fmt.size(all) + if (left > 5) " · " + tr("noch etwa") + " " + (if (left < 90) "${left.toInt() + 1} s" else "${(left / 60).toInt() + 1} min") else ""
                                        val at = sum.toFloat() / all
                                        withContext(Dispatchers.Main) {
                                            pct = at
                                            line = s1
                                        }
                                    }
                                }
                            }
                        }
                        if (!t.renameTo(File(Studio.dir, n))) throw Failed("Die Datei ließ sich nicht ablegen.")
                        tmp = null
                        n
                    }
                    names.add(fin)
                }
                Box1.pull()
                pct = -1f
                line = ""
                if (Store.area != "upload" || Make.page != "up") {
                    clear()
                    msg = "Fertig hochgeladen. Die Datei liegt unten bei „Dateien auf dem Node“."
                    return@launch
                }
                then(names)
            } catch (e: CancellationException) {
                tmp?.delete()
                throw e
            } catch (e: Exception) {
                tmp?.delete()
                pct = -1f
                step = -1
                line = ""
                msg = tr(if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar") + if (names.isNotEmpty()) " " + tr("Bereits geladene Dateien liegen unten bei „Dateien auf dem Node“.") else ""
            }
        }
    }

    fun stop() {
        job?.cancel()
        pct = -1f
        step = -1
        line = ""
        msg = "Abgebrochen"
        work { Box1.pull() }
    }

    /** Vor dem Zerlegen sagen, wenn ein Video schlecht laufen würde. */
    suspend fun ready(n: String) {
        name = n
        step = 1
        if (kind == "video") {
            line = "Prüfe das Video …"
            val w = withContext(Dispatchers.IO) { Weak.of(File(Studio.dir, n)) }
            line = ""
            if (w != null && w.notes.isNotEmpty()) {
                hint = w.notes
                fix = w.exact
                return
            }
        }
        cut(n)
    }

    fun onward() {
        hint = emptyList()
        job = Store.scope.launch { cut(name) }
    }

    fun repair() {
        val n = name
        val x = fix
        clear()
        Studio.enterWith(n, x)
    }

    /** In Blobs zerlegen und das Formular öffnen */
    private suspend fun cut(n: String) {
        pct = 0f
        val k = kind
        try {
            val sd = Box1.prepare(n) { p, _ ->
                pct = p
                line = "${(p * 100).toInt()} %"
            }
            val x = Box1.mine.firstOrNull { it.optString("sd_hash") == sd }
            val here = Store.area == "upload" && Make.page == "up"
            clear()
            if (x == null || !x.optBoolean("publishable") || Box1.parts(n) > 1 || !here) {
                msg = "Fertig vorbereitet. Weiter geht es unter „Vorbereitet“."
                if (here) Make.go("ve")
                return
            }
            Make.go("ve")
            Pub.open(x)
            if ('_' in Pub.title) Pub.title(Pub.title.replace(Regex("_+"), " ").trim())
            if (Pub.cat.isEmpty() && k in setOf("doc", "file", "image")) Pub.cat = "datei"
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            clear()
            msg = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
        }
    }
}

/** Läuft ein Video überall gut? late: Verzeichnis steht am Ende, exact: Nur neu rechnen hilft. */
class Weak(val notes: List<String>, val exact: Boolean) {
    companion object {
        private val seen = HashMap<String, Weak?>()

        fun of(f: File): Weak? = seen.getOrPut(f.path + f.length()) {
            try {
                val x = MediaExtractor()
                var mime = ""
                var us = 0L
                try {
                    x.setDataSource(f.path)
                    for (i in 0 until x.trackCount) x.getTrackFormat(i).let { t ->
                        val m = t.getString(MediaFormat.KEY_MIME).orEmpty()
                        if (m.startsWith("video/") && mime.isEmpty()) mime = m
                        if (t.containsKey(MediaFormat.KEY_DURATION)) us = maxOf(us, t.getLong(MediaFormat.KEY_DURATION))
                    }
                } finally {
                    x.release()
                }
                val mbit = if (us > 0) f.length() * 8.0 / us else 0.0
                val odd = mime.isNotEmpty() && mime !in setOf("video/avc", "video/x-vnd.on2.vp8", "video/x-vnd.on2.vp9", "video/av01")
                val l = ArrayList<String>()
                if (late(f)) l.add("Startet langsam (Inhaltsverzeichnis am Ende).")
                if (mbit > 10) l.add("Braucht viel Bandbreite und kann stocken.")
                if (odd) l.add("Viele Browser spielen dieses Format nicht ab.")
                Weak(l, mbit > 10 || odd)
            } catch (e: Exception) {
                null
            }
        }

        /** Oberste MP4-Kästen: Steht „moov“ (Verzeichnis) hinter „mdat“ (Bilddaten)? */
        private fun late(f: File): Boolean {
            if (!Regex(".*\\.(mp4|m4v|mov)$", RegexOption.IGNORE_CASE).matches(f.name)) return false
            RandomAccessFile(f, "r").use { r ->
                val len = r.length()
                var at = 0L
                var data = false
                val b = ByteArray(16)
                while (at + 16 <= len) {
                    r.seek(at)
                    r.readFully(b)
                    val q = ByteBuffer.wrap(b)
                    var n = q.getInt(0).toLong() and 0xffffffffL
                    when (String(b, 4, 4, Charsets.ISO_8859_1)) {
                        "moov" -> return data
                        "mdat" -> data = true
                    }
                    if (n == 1L) n = q.getLong(8) else if (n == 0L) n = len - at
                    if (n < 8) return false
                    at += n
                }
            }
            return false
        }
    }
}

/** Was im Ordner des Nodes liegt, was gerade zerlegt wird und was fertig vorbereitet ist. */
object Box1 {
    val files = mutableStateListOf<JSONObject>()
    val jobs = mutableStateListOf<JSONObject>()
    val mine = mutableStateListOf<JSONObject>()
    var loaded by mutableStateOf(false)
        private set
    var msg by mutableStateOf("")

    /** Quelldatei nach dem Vorbereiten löschen */
    var del by mutableStateOf(true)
    val busy: Boolean get() = jobs.any { it.optString("state") == "läuft" }

    private fun take(j: JSONObject): Boolean {
        if (!j.optBoolean("ok")) {
            msg = j.optString("error").ifEmpty { "Fehler" }
            return false
        }
        msg = ""
        files.clear()
        files.addAll(j.list("files"))
        jobs.clear()
        jobs.addAll(j.list("jobs"))
        mine.clear()
        mine.addAll(j.list("mine"))
        loaded = true
        return true
    }

    suspend fun pull() {
        take(Api.get("/api/upload", 10_000))
    }

    fun parts(n: String) = jobs.firstOrNull { it.optString("name") == n }?.optInt("parts", 1) ?: 1

    fun run(path: String) = work { take(Api.post(path)) }

    /** Eine Datei in Blobs zerlegen und warten, bis sie fertig ist. Liefert die Kennung. */
    suspend fun prepare(n: String, drop: Boolean = del, tell: (Float, JSONObject) -> Unit): String {
        val p = Api.post("/api/upload/prepare?name=" + Api.enc(n) + "&del=" + if (drop) 1 else 0)
        if (!p.optBoolean("ok")) throw Failed(p.optString("error").ifEmpty { "Fehler" })
        var miss = 0
        while (true) {
            delay(700)
            val j = try {
                Api.get("/api/upload", 10_000)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (++miss > 30) throw e
                continue
            }
            if (!j.optBoolean("ok")) continue
            val x = j.list("jobs").firstOrNull { it.optString("name") == n } ?: throw Failed("Die Vorbereitung ist abgebrochen. Die Datei liegt unten bei „Dateien auf dem Node“.")
            val s = x.optString("state")
            if (s == "läuft") {
                tell(if (x.optLong("total") > 0) x.optLong("done").toFloat() / x.optLong("total") else 0f, x)
                continue
            }
            take(j)
            if (s != "fertig") throw Failed(x.optString("error").ifEmpty { "Fehler" })
            return x.optString("sd_hash")
        }
    }
}

@Composable
private fun Note1(s: String) = T(s, 13f, 400, modifier = Modifier.padding(top = 10.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Color(0x1fffaa3c)).padding(12.dp, 10.dp), lh = 19.5f)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.UpPage() {
    val c = LocalContext.current
    val u = Up
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { u.take(c, it) }
    LaunchedEffect(u.pick) {
        if (u.pick) {
            u.pick = false
            if (!u.busy) pick.launch(arrayOf("*/*"))
        }
    }
    Poll(if (Box1.busy) 1_500 else 6_000, Box1.busy) { Box1.pull() }
    Lead("Hochladen", "Wähle eine oder mehrere Dateien. Der Node erkennt, was es ist, und zeigt dir die nächsten Schritte.")
    Pill2("Dateien auswählen", modifier = Modifier.padding(top = 10.dp), live = !u.busy) { pick.launch(arrayOf("*/*")) }
    if (u.msg.isNotEmpty()) T(u.msg, 13.5f, 400, modifier = Modifier.padding(top = 10.dp), lh = 19.5f)
    if (u.files.isNotEmpty()) Found()
    Line(22.dp)
    Sec("Dateien auf dem Node")
    if (!Box1.loaded) Hint("lade …") else if (Box1.files.isEmpty()) Hint("Keine Dateien.")
    Box1.files.forEach { f -> FileRow(f) }
    Tick(Box1.del, "Quelldatei nach dem Vorbereiten löschen (spart Platz)", Modifier.padding(top = 6.dp)) { Box1.del = it }
    if (Box1.msg.isNotEmpty()) Hint(Box1.msg)
    Line(16.dp)
    Sec("Vorbereitung")
    if (Box1.jobs.isEmpty()) Hint("Keine Aufträge.")
    Box1.jobs.forEach { x ->
        val s = when (x.optString("state")) {
            "läuft" -> (if (x.optLong("total") > 0) 100 * x.optLong("done") / x.optLong("total") else 0).toString() + " %"
            "fertig" -> tr("fertig") + ", ${x.optInt("blobs")} Blobs, SD " + x.optString("sd_hash").take(12) + "…"
            else -> tr("Fehler") + ": " + tr(x.optString("error"))
        }
        T(x.optString("name") + " – " + s, 13.5f, 400, pal.mut, Modifier.padding(vertical = 3.dp), lh = 19f, raw = true)
        if (x.optInt("parts", 1) > 1) Hint("${x.optInt("parts")} " + tr("Teile: jeder Teil ist ein eigener Stream (Endungen .001, .002 …). Veröffentliche alle und fasse sie danach unter „Playlists“ zusammen."), raw = true)
    }
    Line(16.dp)
    Big()
}

/** Was erkannt wurde, mit den nächsten Schritten */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Found() = Card(Modifier.padding(top = 14.dp)) {
    val p = pal
    val c = LocalContext.current
    val u = Up
    val main = u.files.firstOrNull { it.k == "secret" } ?: u.files.firstOrNull { !it.side } ?: u.files[0]
    val k = u.kind
    val os = u.files.map { it.os }.filter { it.isNotEmpty() }.distinct().joinToString(", ")
    val ver = u.files.firstOrNull { it.ver.isNotEmpty() }?.ver.orEmpty()
    if (u.ask.isNotEmpty()) T("Was ist das?", 16f, 600) else FlowRow {
        T(tr(if (u.own) "Ausgewählt" else "Erkannt") + ": ", 15f, 400, p.mut, raw = true, lh = 21f)
        T(tr(Up.NAMES[k]!!.first) + if (k == "prog") (if (os.isNotEmpty()) " · $os" else "") + (if (ver.isNotEmpty()) " · " + tr("Version") + " $ver" else "") else "", 16f, 600, raw = true, lh = 21f)
    }
    val all = u.files.sumOf { it.size }
    T((if (u.files.size == 1) main.name else "${u.files.size} " + tr("Dateien")) + " · " + Fmt.size(all) + if (u.extra.isNotEmpty()) " · " + u.extra else "", 13.5f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 19f, raw = true)
    u.warnings.forEach { Note1(it) }
    if (u.ask.isNotEmpty()) {
        FlowRow(Modifier.padding(top = 14.dp)) { u.ask.forEachIndexed { i, x -> Pill2(Up.NAMES[x]!!.first, i > 0, Modifier.padding(end = 8.dp, bottom = 8.dp)) { u.choose(x) } } }
        return@Card
    }
    var pro by remember(k) { mutableStateOf(if (k == "prog" || k == "git") Rel.cut(if (k == "git") main.name.substringBeforeLast('.') else main.name).take(60) else "") }
    var own by remember(k) { mutableStateOf<List<String>>(emptyList()) }
    if (k == "prog" || k == "readme" || k == "git") {
        var typed by remember { mutableStateOf(false) }
        LaunchedEffect(k) {
            own = Dev.names()
            val q = Rel.key(pro)
            val hit = own.firstOrNull { q.isNotEmpty() && Rel.key(it) == q } ?: own.firstOrNull { q.isNotEmpty() && (Rel.key(it).startsWith(q) || q.startsWith(Rel.key(it))) } ?: own.singleOrNull()?.takeIf { k == "readme" }
            if (!typed && hit != null) pro = hit
        }
        Lab("Projekt") { Field(pro, "", Modifier.fillMaxWidth()) { pro = it.take(60); typed = true } }
        val more = own.filter { it != pro }
        if (more.isNotEmpty()) Chips(more.take(12).map { Triple(it, it, -1) }, pro, raw = true) { pro = it; typed = true }
    }
    val steps = Up.NAMES[k]!!.second
    if (steps.isNotEmpty()) Column(Modifier.padding(top = 12.dp)) {
        steps.forEachIndexed { i, s ->
            val on = i == u.step
            Row(Modifier.padding(vertical = 2.dp)) {
                val col = if (on) p.fg else if (i < u.step) p.ac else p.mut
                T("${i + 1}.", 14f, if (on) 600 else 400, col, Modifier.width(22.dp), raw = true)
                T(s, 14f, if (on) 600 else 400, col, lh = 20f)
            }
        }
    }
    if (u.hint.isNotEmpty()) {
        Note1(u.hint.joinToString(" ") { tr(it) })
        FlowRow(Modifier.padding(top = 12.dp)) {
            Pill2("Im Studio beheben", modifier = Modifier.padding(end = 8.dp)) { u.repair() }
            Btn("Trotzdem weiter") { u.onward() }
        }
        return@Card
    }
    if (u.busy || u.line.isNotEmpty()) {
        if (u.busy) Bar(maxOf(.005f, u.pct), modifier = Modifier.padding(top = 12.dp))
        T(u.line, 13f, 400, p.mut, Modifier.padding(top = 7.dp), coin = false)
        if (u.busy && u.step == 0) Btn("Abbrechen", Modifier.padding(top = 4.dp)) { u.stop() }
        return@Card
    }
    if (u.step >= 0) return@Card
    FlowRow(Modifier.padding(top = 14.dp)) {
        val b = Modifier.padding(end = 8.dp, bottom = 6.dp)
        when (k) {
            "secret" -> {}
            "yt" -> Pill2("Weiter zur Übernahme", modifier = b) { val l = u.files.map { it.uri }; u.drop(); Make.go("yt"); Tube.read(c, l) }
            "many" -> Pill2("Weiter", modifier = b) { val l = u.files.map { it.uri }; u.drop(); Make.go("od"); Bulky.files(c, l) }
            "prog" -> Pill2("Hochladen und weiter", modifier = b) {
                val n = pro.replace(Regex("\\s+"), " ").trim()
                if (n.isEmpty()) u.msg = "Gib einen Projektnamen ein" else {
                    val l = u.files
                    u.send(c) { names ->
                        u.clear()
                        Dev.open("rel", n)
                        Release.of = n
                        Release.local(n, l.mapIndexed { i, x -> names.getOrElse(i) { x.name } to Triple(x.os, x.cpu, x.side) }.toMap(), ver)
                    }
                }
            }
            "git" -> Pill2("Hochladen und weiter", modifier = b) {
                val n = pro.replace(Regex("\\s+"), " ").trim()
                if (n.isEmpty()) u.msg = "Gib einen Projektnamen ein" else u.send(c) { names ->
                    u.clear()
                    Dev.open("gc", n)
                    Code.show(n, names[0])
                }
            }
            "readme" -> Pill2("In den Entwurf übernehmen", modifier = b) {
                val n = pro.replace(Regex("\\s+"), " ").trim()
                if (n.isEmpty()) u.msg = "Gib einen Projektnamen ein" else {
                    val f = main.uri
                    u.drop()
                    Dev.open("rm", n)
                    work {
                        Draft.open(n)
                        Draft.file(c, f)
                    }
                }
            }
            else -> Pill2("Hochladen und weiter", modifier = b) { u.send(c) { u.ready(it[0]) } }
        }
        if (k == "video") Pill2("Erst im Studio bearbeiten", true, b) { u.send(c) { u.clear(); Studio.enterWith(it[0], null) } }
        Pill2("Verwerfen", true, b) { u.drop() }
    }
    var other by remember { mutableStateOf(false) }
    T((if (other) "▾ " else "▸ ") + tr("Ist etwas anderes"), 13.5f, 400, p.mut, Modifier.tap { other = !other }.padding(vertical = 8.dp), raw = true)
    if (other) {
        val l = (if (u.files.size > 1) listOf("many", "prog", "yt") else listOf("video", "audio", "image", "doc", "prog", "git", "post", "readme", "yt", "file")).filter { it != k }
        Select(listOf("" to "Bitte wählen") + l.map { it to Up.NAMES[it]!!.first }, "") { if (it.isNotEmpty()) u.choose(it) }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FileRow(f: JSONObject) {
    val p = pal
    val n = f.optString("name")
    val vid = Up.isVideo(n)
    var weak by remember(n, f.optLong("size")) { mutableStateOf<Weak?>(null) }
    if (vid) LaunchedEffect(n, f.optLong("size")) { weak = withContext(Dispatchers.IO) { Weak.of(File(Studio.dir, n)) } }
    val runs = Box1.jobs.any { it.optString("name") == n && it.optString("state") == "läuft" }
    Column {
        Line()
        T(n + " · " + Fmt.size(f.optLong("size")), 14f, 400, modifier = Modifier.padding(top = 10.dp), lh = 19f, raw = true)
        weak?.let { w ->
            if (w.notes.isEmpty()) T("✓ " + tr("Gut abspielbar"), 13f, 400, p.mut, Modifier.padding(top = 3.dp), raw = true)
            w.notes.forEach { T(it, 13f, 400, GOLD, Modifier.padding(top = 3.dp), lh = 18f) }
            if (w.notes.isNotEmpty()) Btn("Im Studio beheben") { Studio.enterWith(n, w.exact) }
        }
        FlowRow(Modifier.padding(bottom = 6.dp)) {
            if (vid) Btn("Bearbeiten", c = p.fg) { Studio.enterWith(n, null) }
            Btn("Fertig, vorbereiten", c = if (vid) null else p.fg, live = !runs) { Box1.run("/api/upload/prepare?name=" + Api.enc(n) + "&del=" + if (Box1.del) 1 else 0) }
            Btn("Löschen", live = !runs) { Ask.open(tr("Datei löschen?"), "Löschen") { Box1.run("/api/upload/del?name=" + Api.enc(n)) } }
        }
    }
}

/** Große Dateien: Größe eines Teils und Obergrenze */
@Composable
private fun ColumnScope.Big() {
    var part by remember { mutableStateOf("") }
    var most by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    val dir = remember { mutableStateMapOf<String, String>() }
    LaunchedEffect(Unit) {
        try {
            Api.get("/api/settings").list("settings").forEach { x -> dir[x.optString("key")] = x.optString("value").ifEmpty { x.optString("default") } }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        part = dir["upload_part_gb"].orEmpty().ifEmpty { "20" }
        most = dir["upload_max_gb"].orEmpty().ifEmpty { "200" }
    }
    Lead("Große Dateien", "Ein LBRY-Stream fasst höchstens etwa 21 GB. Größere Dateien teilt der Node beim Vorbereiten in gleich große Teile mit den Endungen .001, .002 und so weiter. Jeder Teil ist ein eigener Stream, den man einzeln laden und seeden kann. Die Teile fasst du danach unter „Playlists“ zusammen.")
    Hint("Größe eines Teils in GB (1 bis 20)", Modifier.padding(top = 6.dp, bottom = 5.dp))
    Field(part, "", Modifier.fillMaxWidth(), number = true) { part = it }
    Hint("Größte Datei in GB (1 bis 5000)", Modifier.padding(top = 10.dp, bottom = 5.dp))
    Field(most, "", Modifier.fillMaxWidth(), number = true) { most = it }
    Hint("Du brauchst Platz für die Datei und noch einmal so viel für die vorbereiteten Teile.", Modifier.padding(top = 8.dp))
    Row(verticalAlignment = Alignment.CenterVertically) {
        Btn("Speichern", c = pal.fg) {
            if (part.trim().toIntOrNull() == null || most.trim().toIntOrNull() == null) {
                msg = "Bitte ganze Zahlen eingeben."
                return@Btn
            }
            msg = "speichere …"
            work {
                msg = try {
                    val j = Api.post("/api/settings", JSONObject().put("upload_part_gb", part.trim()).put("upload_max_gb", most.trim()).toString())
                    if (j.optBoolean("ok")) "gespeichert" else j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    "nicht erreichbar"
                }
            }
        }
        if (msg.isNotEmpty()) Hint(msg, Modifier.padding(start = 6.dp))
    }
}

/** Fertig vorbereitete Streams, darunter das Formular zum Veröffentlichen */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.ReadyPage() {
    val p = pal
    Poll(if (Box1.busy) 1_500 else 6_000, Box1.busy) { Box1.pull() }
    LaunchedEffect(Unit) { Pub.known() }
    Lead("Meine vorbereiteten Streams")
    if (Up.msg.isNotEmpty()) T(Up.msg, 13.5f, 400, modifier = Modifier.padding(bottom = 8.dp), lh = 19.5f)
    val isP = { x: JSONObject -> x.optBoolean("pub") || x.optString("sd_hash") in Pub.done }
    val open = Box1.mine.filter { !isP(it) }
    val done = Box1.mine.filter(isP)
    if (!Box1.loaded) Hint("lade …") else if (Box1.mine.isEmpty()) Hint("Noch keine.") else if (open.isEmpty()) Hint("Nichts mehr zu veröffentlichen.")
    val row = @Composable { x: JSONObject, old: Boolean ->
        val sd = x.optString("sd_hash")
        Line()
        Row(Modifier.fillMaxWidth().padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                T(x.optString("name"), 14f, 400, p.mut, max = 1, raw = true)
                T(Fmt.size(x.optLong("size")) + " · " + sd.take(10) + "…", 13f, 400, p.mut, Modifier.padding(top = 2.dp), raw = true)
                if (!old && !x.optBoolean("queued") && !x.optBoolean("publishable")) Hint("Aus einer älteren Version, lässt sich so nicht mehr veröffentlichen. Lade die Datei bei Bedarf neu hoch.")
            }
            if (old) Hint("✓ " + tr("veröffentlicht"), raw = true)
            else if (x.optBoolean("queued")) Hint("in der Warteschlange")
            else if (x.optBoolean("publishable")) {
                Btn("Veröffentlichen", c = p.fg) { Pub.open(x) }
                Btn("Verwerfen") {
                    Ask.open(tr("Diesen vorbereiteten Stream endgültig löschen? Er ist noch nicht veröffentlicht. Hast du die Originaldatei nicht mehr, ist das Video danach weg."), "Verwerfen") {
                        if (Pub.sd == sd) Pub.close()
                        Box1.run("/api/upload/discard?sd=$sd")
                    }
                }
            } else Btn("Entfernen") { Ask.open(tr("Diesen alten Eintrag und seine Daten vom Node entfernen?"), "Entfernen") { Box1.run("/api/upload/discard?sd=$sd") } }
        }
    }
    open.forEach { row(it, false) }
    if (done.isNotEmpty()) {
        var all by remember { mutableStateOf(false) }
        T((if (all) "▾ " else "▸ ") + tr("Bereits veröffentlicht") + " (${done.size})", 13.5f, 400, p.mut, Modifier.tap { all = !all }.padding(vertical = 10.dp), raw = true)
        if (all) done.forEach { row(it, true) }
    }
    if (Box1.msg.isNotEmpty()) Hint(Box1.msg)
    Line(8.dp)
    if (Pub.sd.isNotEmpty() || Pub.sent.isNotEmpty()) PubForm()
}
