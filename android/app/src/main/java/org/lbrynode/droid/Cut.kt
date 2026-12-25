package org.lbrynode.droid

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMetadataRetriever
import android.media.MediaMuxer
import java.io.File
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.channels.FileChannel
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sqrt

/** Eckdaten einer Datei. w und h so, wie das Bild zu sehen ist (Drehung schon berücksichtigt). */
class Meta(val dur: Double, val w: Int, val h: Int, val fps: Float, val video: Boolean, val audio: Boolean)

/** Ein Stück einer Datei, Zeiten in Sekunden. */
class Part(val file: File, val a: Double, val b: Double)

class CutError(m: String) : Exception(m)

/** Alles, was ohne Neuberechnung geht: Eckdaten lesen, verlustfrei schneiden, Verzeichnis nach vorn stellen, Lautstärke messen. */
object Cut {
    private const val MIX = "Die Teile sind verschieden aufgebaut. Wähle „Genau“, dann werden sie angeglichen."

    private fun MediaFormat.int(k: String, d: Int = 0): Int = try {
        if (containsKey(k)) getInteger(k) else d
    } catch (e: ClassCastException) {
        try {
            getFloat(k).roundToInt()
        } catch (e: Exception) {
            d
        }
    }

    private fun MediaFormat.mime(): String = getString(MediaFormat.KEY_MIME) ?: ""

    private class Src(f: File) {
        val x = MediaExtractor()
        var v = -1
        var a = -1

        init {
            try {
                x.setDataSource(f.path)
            } catch (e: Exception) {
                x.release()
                throw CutError("Diese Datei lässt sich nicht lesen.")
            }
            for (i in 0 until x.trackCount) {
                val m = x.getTrackFormat(i).mime()
                if (v < 0 && m.startsWith("video/")) v = i
                if (a < 0 && m.startsWith("audio/")) a = i
            }
        }

        val vf: MediaFormat? get() = if (v < 0) null else x.getTrackFormat(v)
        val af: MediaFormat? get() = if (a < 0) null else x.getTrackFormat(a)
    }

    private inline fun <R> open(f: File, go: (Src) -> R): R {
        val s = Src(f)
        try {
            return go(s)
        } finally {
            s.x.release()
        }
    }

    fun meta(f: File): Meta = open(f) { s ->
        val v = s.vf
        val a = s.af
        if (v == null && a == null) throw CutError("In dieser Datei ist weder Bild noch Ton.")
        var us = 0L
        for (t in listOfNotNull(v, a)) if (t.containsKey(MediaFormat.KEY_DURATION)) us = max(us, t.getLong(MediaFormat.KEY_DURATION))
        var rot = v?.int("rotation-degrees") ?: 0
        val r = MediaMetadataRetriever()
        try {
            r.setDataSource(f.path)
            if (us <= 0) us = (r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L) * 1000
            if (v != null && rot == 0) rot = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION)?.toIntOrNull() ?: 0
        } catch (e: Exception) {
        } finally {
            r.release()
        }
        if (us <= 0) throw CutError("Die Länge der Datei ist unbekannt.")
        val w = v?.int(MediaFormat.KEY_WIDTH) ?: 0
        val h = v?.int(MediaFormat.KEY_HEIGHT) ?: 0
        val turn = rot % 180 != 0
        Meta(us / 1e6, if (turn) h else w, if (turn) w else h, (v?.int(MediaFormat.KEY_FRAME_RATE, 30) ?: 0).toFloat(), v != null, a != null)
    }

    /** Beim schnellen Weg beginnt ein Teil immer bei einem vollständigen Bild. Diese Stelle liegt an oder vor [t]. */
    fun key(f: File, t: Double): Double = open(f) { s ->
        if (s.v < 0) return@open t
        s.x.selectTrack(s.v)
        s.x.seekTo((t * 1e6).toLong(), MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
        if (s.x.sampleTime < 0) t else s.x.sampleTime / 1e6
    }

    private fun same(a: ByteBuffer?, b: ByteBuffer?): Boolean {
        if (a == null || b == null) return a == null && b == null
        return a.duplicate().apply { rewind() } == b.duplicate().apply { rewind() }
    }

    private fun like(a: MediaFormat?, b: MediaFormat?): Boolean {
        if (a == null || b == null) return a == null && b == null
        return a.mime() == b.mime() && listOf(MediaFormat.KEY_WIDTH, MediaFormat.KEY_HEIGHT, MediaFormat.KEY_SAMPLE_RATE, MediaFormat.KEY_CHANNEL_COUNT, "rotation-degrees").all { a.int(it) == b.int(it) } &&
            listOf("csd-0", "csd-1").all { same(a.getByteBuffer(it), b.getByteBuffer(it)) }
    }

    /** Endung für das Ergebnis des schnellen Wegs. */
    fun ext(f: File): String = open(f) { s ->
        val v = s.vf?.mime() ?: ""
        val a = s.af?.mime() ?: ""
        if (v.contains("vp8") || v.contains("vp9") || v.isEmpty() && (a.contains("opus") || a.contains("vorbis"))) "webm" else if (v.isEmpty()) "m4a" else "mp4"
    }

    /**
     * Teile, die in derselben Datei nahtlos aufeinander folgen, zusammenfassen. Sonst begänne der zweite beim schnellen Weg wieder etwas
     * früher und ein Stück wäre doppelt im Ergebnis.
     */
    fun merge(parts: List<Part>): List<Part> {
        val o = ArrayList<Part>()
        for (p in parts) {
            val l = o.lastOrNull()
            if (l != null && l.file == p.file && abs(l.b - p.a) < .02) o[o.size - 1] = Part(l.file, l.a, p.b) else o.add(p)
        }
        return o
    }

    /** Verlustfrei schneiden und verbinden: Die Daten werden nur umkopiert. */
    fun fast(all: List<Part>, out: File, go: (Float) -> Unit, stop: () -> Boolean) {
        val parts = merge(all)
        val total = parts.sumOf { it.b - it.a }.coerceAtLeast(.1)
        val vf: MediaFormat?
        val af: MediaFormat?
        Src(parts[0].file).let {
            vf = it.vf
            af = it.af
            it.x.release()
        }
        for (f in parts.map { it.file }.distinct().drop(1)) open(f) { if (!like(vf, it.vf) || !like(af, it.af)) throw CutError(MIX) }
        val webm = ext(parts[0].file) == "webm"
        val mux = MediaMuxer(out.path, if (webm) MediaMuxer.OutputFormat.MUXER_OUTPUT_WEBM else MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
        var open = false
        try {
            val vt: Int
            val at: Int
            try {
                vt = if (vf == null) -1 else mux.addTrack(vf)
                at = if (af == null) -1 else mux.addTrack(af)
                if (vf != null && !webm) mux.setOrientationHint(vf.int("rotation-degrees"))
                mux.start()
            } catch (e: Exception) {
                throw CutError("Dieses Format lässt sich nur mit „Genau“ schneiden.")
            }
            open = true
            val cap = max(4 shl 20, max(vf?.int(MediaFormat.KEY_MAX_INPUT_SIZE) ?: 0, af?.int(MediaFormat.KEY_MAX_INPUT_SIZE) ?: 0))
            val buf = ByteBuffer.allocateDirect(cap)
            val info = MediaCodec.BufferInfo()
            var base = 0L
            var past = 0.0
            for (p in parts) {
                base += copy(p, vt, at, mux, buf, info, base, stop) { go(((past + it) / total).toFloat().coerceIn(0f, 1f)) }
                past += p.b - p.a
            }
            mux.stop()
            open = false
        } finally {
            if (open) try {
                mux.stop()
            } catch (e: Exception) {
            }
            mux.release()
        }
    }

    /** Einen Teil umkopieren. Liefert seine Länge im Ergebnis. */
    private fun copy(p: Part, vt: Int, at: Int, mux: MediaMuxer, buf: ByteBuffer, info: MediaCodec.BufferInfo, base: Long, stop: () -> Boolean, go: (Double) -> Unit): Long = open(p.file) { s ->
        val from = (p.a * 1e6).toLong()
        val to = (p.b * 1e6).toLong()
        var k = from
        if (s.v >= 0) {
            s.x.selectTrack(s.v)
            s.x.seekTo(from, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
            if (s.x.sampleTime >= 0) k = s.x.sampleTime
        }
        if (s.a >= 0) s.x.selectTrack(s.a)
        s.x.seekTo(k, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
        var vGo = s.v < 0
        var vDone = s.v < 0
        var aDone = s.a < 0
        var vMax = k
        var vN = 0
        var aLast = -1L
        var aStep = 0L
        var n = 0
        while (!(vDone && aDone)) {
            if (++n % 64 == 0) {
                if (stop()) throw CutError("abgebrochen")
                go((max(vMax, aLast) - k) / 1e6)
            }
            val i = s.x.sampleTrackIndex
            if (i < 0) break
            val t = s.x.sampleTime
            val key = s.x.sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC != 0
            val vid = i == s.v
            var use = t >= k
            if (vid) {
                if (!vGo) if (use && key) vGo = true else use = false
                if (vGo && use && t >= to) {
                    vDone = true
                    s.x.unselectTrack(s.v)
                    continue
                }
            } else if (t >= to) {
                aDone = true
                s.x.unselectTrack(s.a)
                continue
            }
            if (use && !(if (vid) vDone else aDone)) {
                buf.clear()
                val len = s.x.readSampleData(buf, 0)
                if (len > 0 && (vid || t > aLast)) {
                    info.set(0, len, base + t - k, if (key) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0)
                    mux.writeSampleData(if (vid) vt else at, buf, info)
                    if (vid) {
                        vMax = max(vMax, t)
                        vN++
                    } else {
                        if (aLast >= 0) aStep = t - aLast
                        aLast = t
                    }
                }
            }
            if (!s.x.advance()) break
        }
        if (vN == 0 && aLast < 0) throw CutError("In diesem Teil ist nichts, was sich kopieren lässt.")
        val vEnd = if (vN > 1) vMax + (vMax - k) / (vN - 1) else vMax + 33_000
        max(if (vN > 0) vEnd else 0, if (aLast >= 0) aLast + aStep else 0) - k
    }

    /**
     * Das Inhaltsverzeichnis einer MP4-Datei an den Anfang stellen. Steht es hinten, muss ein Player erst das Ende der Datei holen,
     * bevor er das erste Bild zeigt.
     */
    fun front(f: File): Boolean {
        RandomAccessFile(f, "r").use { r ->
            val len = r.length()
            var at = 0L
            var head = 0L
            var moov = -1L
            var size = 0L
            var data = -1L
            val b = ByteArray(16)
            while (at + 8 <= len) {
                r.seek(at)
                r.readFully(b, 0, 8)
                val q = ByteBuffer.wrap(b)
                var n = q.getInt(0).toLong() and 0xffffffffL
                val k = String(b, 4, 4, Charsets.ISO_8859_1)
                if (n == 1L) {
                    r.readFully(b, 8, 8)
                    n = q.getLong(8)
                } else if (n == 0L) n = len - at
                if (n < 8 || at + n > len) return false
                if (k == "ftyp" && at == 0L) head = n
                if (k == "mdat" && data < 0) data = at
                if (k == "moov") {
                    moov = at
                    size = n
                }
                at += n
            }
            if (head == 0L || moov < 0 || data < 0 || moov < data || size > 64L shl 20 || len + size > 0xffffffffL) return false
            val m = ByteArray(size.toInt())
            r.seek(moov)
            r.readFully(m)
            if (!shift(ByteBuffer.wrap(m).order(ByteOrder.BIG_ENDIAN), 8, m.size, size, moov)) return false
            val o = File(f.path + ".vorn.part")
            try {
                RandomAccessFile(o, "rw").use { w ->
                    w.setLength(0)
                    val c = r.channel
                    pipe(c, 0, head, w.channel)
                    w.channel.write(ByteBuffer.wrap(m))
                    pipe(c, head, moov - head, w.channel)
                    pipe(c, moov + size, len - moov - size, w.channel)
                    if (w.length() != len) return false
                }
                return o.renameTo(f)
            } finally {
                o.delete()
            }
        }
    }

    private fun pipe(c: FileChannel, from: Long, n: Long, to: FileChannel) {
        var p = 0L
        while (p < n) {
            val k = c.transferTo(from + p, min(n - p, 8L shl 20), to)
            if (k <= 0) throw CutError("Die Datei ließ sich nicht umschreiben.")
            p += k
        }
    }

    /** Verweise auf die Bilddaten anpassen: Alles vor dem alten Platz des Verzeichnisses rückt um dessen Länge nach hinten. */
    private fun shift(b: ByteBuffer, from: Int, to: Int, by: Long, old: Long): Boolean {
        var p = from
        while (p + 8 <= to) {
            val n = b.getInt(p)
            if (n < 8 || p + n > to) return false
            when (String(byteArrayOf(b.get(p + 4), b.get(p + 5), b.get(p + 6), b.get(p + 7)), Charsets.ISO_8859_1)) {
                "trak", "mdia", "minf", "stbl" -> if (!shift(b, p + 8, p + n, by, old)) return false
                "stco" -> {
                    val c = b.getInt(p + 12)
                    if (c < 0 || 16L + 4L * c > n) return false
                    for (i in 0 until c) {
                        val v = b.getInt(p + 16 + 4 * i).toLong() and 0xffffffffL
                        if (v < old) b.putInt(p + 16 + 4 * i, (v + by).toInt())
                    }
                }
                "co64" -> {
                    val c = b.getInt(p + 12)
                    if (c < 0 || 16L + 8L * c > n) return false
                    for (i in 0 until c) {
                        val v = b.getLong(p + 16 + 8 * i)
                        if (v < old) b.putLong(p + 16 + 8 * i, v + by)
                    }
                }
            }
            p += n
        }
        return true
    }

    /**
     * Wie stark ein Teil verstärkt werden muss, damit er üblich laut ist (ungefähr -16 LUFS). Gemessen wird an höchstens 60 Stellen von je
     * einer Sekunde, Stille zählt nicht mit.
     */
    fun gain(p: Part, stop: () -> Boolean): Float = open(p.file) { s ->
        val f = s.af ?: return@open 1f
        s.x.selectTrack(s.a)
        val c = MediaCodec.createDecoderByType(f.mime())
        val sum = ArrayList<Double>()
        var peak = 0f
        try {
            c.configure(f, null, null, 0)
            c.start()
            val len = p.b - p.a
            val n = min(60, max(1, len.roundToInt()))
            val info = MediaCodec.BufferInfo()
            for (i in 0 until n) {
                if (stop()) throw CutError("abgebrochen")
                val t0 = ((p.a + len * i / n) * 1e6).toLong()
                val t1 = t0 + 1_000_000
                s.x.seekTo(t0, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
                if (i > 0) c.flush()
                var fed = false
                var idle = 0
                var sq = 0.0
                var cnt = 0L
                while (idle < 25) {
                    if (!fed) {
                        val q = c.dequeueInputBuffer(5_000)
                        if (q >= 0) {
                            val k = c.getInputBuffer(q)?.let { s.x.readSampleData(it, 0) } ?: -1
                            val t = s.x.sampleTime
                            if (k < 0 || t >= t1) {
                                fed = true
                                c.queueInputBuffer(q, 0, 0, max(0, t1), 0)
                            } else {
                                c.queueInputBuffer(q, 0, k, t, 0)
                                s.x.advance()
                            }
                        }
                    }
                    val q = c.dequeueOutputBuffer(info, if (fed) 4_000 else 0)
                    if (q >= 0) {
                        idle = 0
                        val b = c.getOutputBuffer(q)
                        if (b != null && info.size > 1 && info.presentationTimeUs >= t0) {
                            b.position(info.offset)
                            b.limit(info.offset + info.size)
                            val z = b.order(ByteOrder.nativeOrder()).asShortBuffer()
                            while (z.hasRemaining()) {
                                val v = z.get() / 32768f
                                sq += v * v
                                peak = max(peak, abs(v))
                                cnt++
                            }
                        }
                        c.releaseOutputBuffer(q, false)
                        if (info.presentationTimeUs >= t1) break
                    } else if (fed) idle++
                }
                if (cnt > 0) sum.add(sq / cnt)
            }
        } finally {
            c.release()
        }
        level(sum, peak)
    }

    /** Leise Stellen herausnehmen (unter -50 dB und mehr als 10 dB unter dem Mittel), dann auf -18,3 dB bringen, ohne zu übersteuern. */
    fun level(sq: List<Double>, peak: Float): Float {
        val loud = sq.filter { it > 1e-5 }
        if (loud.isEmpty() || peak <= 0f) return 1f
        val mid = loud.average()
        val m = loud.filter { it > mid / 10 }.average()
        val g = 10.0.pow((-18.3 - 10 * log10(m)) / 20)
        return min(g, min(8.0, .97 / peak * sqrt(2.0))).toFloat().coerceAtLeast(.1f)
    }
}
