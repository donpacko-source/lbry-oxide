package org.lbrynode.droid

import java.io.ByteArrayOutputStream
import java.io.File
import java.io.RandomAccessFile
import java.util.ArrayDeque

/**
 * WebM zum Senden in Stücken: ein Kopf, danach Cluster ohne feste Länge, so wie es auch Browser erzeugen.
 * Jedes Schlüsselbild beginnt ein neues Cluster, dort können Zuschauer einsteigen.
 * Bild und Ton kommen aus zwei Quellen und werden hier nach Zeit sortiert, weil Browser das im Cluster verlangen.
 */
class Webm(w: Int, h: Int, private val opus: ByteArray?) {
    private class F(val ms: Long, val key: Boolean, val data: ByteArray)

    private val video = ArrayDeque<F>()
    private val audio = ArrayDeque<F>()
    private val out = ByteArrayOutputStream()
    private var cluster = -1L
    private var last = 0L
    private var newest = 0L

    init {
        out.write(el(0x1A45DFA3, num(0x4286, 1) + num(0x42F7, 1) + num(0x42F2, 4) + num(0x42F3, 8) + el(0x4282, "webm".toByteArray()) + num(0x4287, 4) + num(0x4285, 2)))
        out.write(id(0x18538067) + OPEN)
        out.write(el(0x1549A966, num(0x2AD7B1, 1_000_000) + el(0x4D80, "LBRY Oxide".toByteArray()) + el(0x5741, "LBRY Oxide".toByteArray())))
        val v = el(0xAE, num(0xD7, 1) + num(0x73C5, 1) + num(0x9C, 0) + num(0x83, 1) + el(0x86, "V_VP8".toByteArray()) + el(0xE0, num(0xB0, w.toLong()) + num(0xBA, h.toLong())))
        val rate = java.nio.ByteBuffer.allocate(4).putFloat(48_000f).array()
        val a = if (opus == null) ByteArray(0) else el(0xAE, num(0xD7, 2) + num(0x73C5, 2) + num(0x9C, 0) + num(0x83, 2) + el(0x86, "A_OPUS".toByteArray()) + el(0x63A2, opus) + num(0x56BB, 80_000_000) + el(0xE1, el(0xB5, rate) + num(0x9F, 1)))
        out.write(el(0x1654AE6B, v + a))
    }

    fun video(us: Long, key: Boolean, d: ByteArray) = add(video, F(us / 1000, key, d))
    fun audio(us: Long, d: ByteArray) = add(audio, F(us / 1000, true, d))

    /** Zum Schluss: was noch auf die andere Quelle wartet */
    @Synchronized
    fun end() {
        while (true) {
            val a = video.peek()
            val b = audio.peek()
            if (a == null && b == null) return
            val v = b == null || a != null && a.ms <= b.ms
            put(v, (if (v) video else audio).poll()!!)
        }
    }

    @Synchronized
    private fun add(q: ArrayDeque<F>, f: F) {
        if (opus == null) return put(true, f)
        q.add(f)
        newest = maxOf(newest, f.ms)
        // Solange beide Quellen liefern, ist die Reihenfolge sicher. Hängt eine über eine Sekunde, geht es ohne sie weiter.
        while (true) {
            val a = video.peek()
            val b = audio.peek()
            val s = if (a != null && b != null) (if (a.ms <= b.ms) video else audio) else if (a != null && newest - a.ms > 1_000) video else if (b != null && newest - b.ms > 1_000) audio else return
            put(s === video, s.poll()!!)
        }
    }

    /** Nächster Platz im Ton-Raster, 20 ms je Paket. -1: noch kein Ton */
    private var slot = -1L

    /**
     * Browser verwerfen nach jeder Lücke im Ton die Bilder bis zum nächsten Schlüsselbild. Deshalb läuft der Ton in einem festen Raster:
     * Setzt das Mikrofon aus, füllt Stille den Platz, und was danach noch verspätet kommt, fällt weg.
     */
    private fun put(v: Boolean, f: F) {
        // Vor dem ersten Schlüsselbild ist nichts brauchbar
        if (cluster < 0 && !(v && f.key)) return
        if (v) {
            // Erst alle Ton-Plätze bis hierhin füllen, danach das Bild: So bleibt das Raster auf die Millisekunde gleichmäßig
            while (slot in 0..f.ms) {
                val h = audio.peek()
                if (h == null || h.ms >= slot + 30) hush() else put(false, audio.poll()!!)
            }
            block(true, f)
            if (slot < 0 && opus != null && audio.isEmpty()) slot = f.ms
            return
        }
        if (slot < 0) slot = maxOf(f.ms, last)
        if (f.ms < slot - 10) return
        while (f.ms >= slot + 30) hush()
        block(false, F(slot, true, f.data))
        slot += 20
    }

    private fun hush() {
        block(false, F(slot, true, QUIET))
        slot += 20
    }

    private fun block(v: Boolean, f: F) {
        val t = maxOf(f.ms, last)
        last = t
        if (v && f.key || t - cluster > 30_000) {
            cluster = t
            out.write(id(0x1F43B675) + OPEN + num(0xE7, t))
        }
        val r = (t - cluster).toInt()
        out.write(id(0xA3) + size(f.data.size + 4L) + byteArrayOf(if (v) 0x81.toByte() else 0x82.toByte(), (r shr 8).toByte(), r.toByte(), if (f.key) 0x80.toByte() else 0))
        out.write(f.data)
    }

    /** Was seit dem letzten Mal dazugekommen ist. Der Kopf geht erst mit dem ersten Cluster hinaus. */
    @Synchronized
    fun take(): ByteArray {
        if (cluster < 0) return ByteArray(0)
        val b = out.toByteArray()
        out.reset()
        return b
    }

    companion object {
        /** Länge unbekannt: Es folgen beliebig viele Stücke */
        private val OPEN = byteArrayOf(1, -1, -1, -1, -1, -1, -1, -1)
        internal fun bytes(v: Long): ByteArray {
            var n = 1
            while (n < 8 && v ushr (8 * n) != 0L) n++
            return ByteArray(n) { (v ushr (8 * (n - 1 - it))).toByte() }
        }

        internal fun id(i: Long) = bytes(i)
        internal fun size(n: Long): ByteArray {
            var k = 1
            while (n >= (1L shl (7 * k)) - 1) k++
            return ByteArray(k) { (n ushr (8 * (k - 1 - it))).toByte() }.also { it[0] = (it[0].toInt() or (0x80 ushr (k - 1))).toByte() }
        }

        internal fun el(i: Long, d: ByteArray) = id(i) + size(d.size.toLong()) + d
        internal fun num(i: Long, v: Long) = el(i, bytes(v))

        /** 20 ms Stille als Opus-Paket */
        private val QUIET = byteArrayOf(0xF8.toByte(), 0xFF.toByte(), 0xFE.toByte())

        /** Kopf der Opus-Spur: eine Tonspur, 48 kHz */
        val OPUS = "OpusHead".toByteArray() + byteArrayOf(1, 1, 0x38, 1, 0x80.toByte(), 0xBB.toByte(), 0, 0, 0, 0, 0)
    }
}

/**
 * Macht aus einem laufenden Strom einen, der bei null beginnt: Wer mitten im Stream einsteigt, bekäme sonst Zeiten wie „nach 12 Minuten“,
 * und der Player würde darauf warten. Geändert werden nur die Zeitangaben am Anfang der Cluster.
 */
class Rebase {
    private var base = -1L
    private var keep = ByteArray(0)

    /** Bytes, die noch zum angefangenen Element gehören */
    private var rest = 0L

    fun feed(d: ByteArray): ByteArray {
        val b = keep + d
        val o = ByteArrayOutputStream(b.size)
        var p = 0
        while (p < b.size) {
            if (rest > 0) {
                val n = minOf(rest, (b.size - p).toLong()).toInt()
                o.write(b, p, n)
                p += n
                rest -= n
                continue
            }
            val a = head(b, p) ?: break
            val (id, len, n) = a
            if (id == 0xE7L) {
                if (p + n + len > b.size) break
                var t = 0L
                for (i in 0 until len.toInt()) t = t shl 8 or (b[p + n + i].toLong() and 0xff)
                if (base < 0) base = t
                t = maxOf(0, t - base)
                val c = b.copyOfRange(p, p + n + len.toInt())
                for (i in 0 until len.toInt()) c[c.size - 1 - i] = (t ushr (8 * i)).toByte()
                o.write(c)
                p += c.size
                continue
            }
            o.write(b, p, n)
            p += n
            // In Segment und Cluster geht es hinein, alles andere wird als Ganzes durchgereicht
            if (id != 0x18538067L && id != 0x1F43B675L) rest = if (len < 0) 0 else len
        }
        keep = b.copyOfRange(p, b.size)
        return o.toByteArray()
    }

    /** Kennung, Länge (-1: offen) und Bytes des Kopfs. null: noch nicht vollständig da. */
    private fun head(b: ByteArray, at: Int): Triple<Long, Long, Int>? {
        val f = b[at].toInt() and 0xff
        val n = Integer.numberOfLeadingZeros(f) - 23
        if (n > 4) return Triple(0, 0, 1)
        if (at + n >= b.size) return null
        var id = 0L
        for (i in 0 until n) id = id shl 8 or (b[at + i].toLong() and 0xff)
        val g = b[at + n].toInt() and 0xff
        val m = Integer.numberOfLeadingZeros(g) - 23
        if (m > 8) return Triple(0, 0, n + 1)
        if (at + n + m > b.size) return null
        var v = (g and (0xff ushr m)).toLong()
        var all = v == (0xff ushr m).toLong()
        for (i in 1 until m) {
            val x = b[at + n + i].toLong() and 0xff
            v = v shl 8 or x
            all = all && x == 0xffL
        }
        return Triple(id, if (all) -1 else v, n + m)
    }
}

/**
 * Eine Live-Aufnahme hat keine Länge und kein Verzeichnis, darin lässt sich nicht spulen. Hier wird sie einmal neu geschrieben:
 * mit Länge, festen Größen und einem Verzeichnis der Einstiege. Bild und Ton bleiben Byte für Byte gleich.
 */
object Finish {
    private class C(val at: Long, val end: Long, val ms: Long)

    fun run(src: File, out: File): Boolean = RandomAccessFile(src, "r").use { f ->
        val n = f.length()
        val b = java.io.DataInputStream(java.io.BufferedInputStream(java.io.FileInputStream(src), 1 shl 16))
        var p = 0L
        fun one(): Int {
            val x = b.read()
            if (x < 0) throw java.io.EOFException()
            p++
            return x
        }

        fun vint(keep: Boolean): Long {
            val g = one()
            val k = Integer.numberOfLeadingZeros(g) - 23
            if (k > 8) throw java.io.IOException("kein WebM")
            var v = (if (keep) g else g and (0xff ushr k)).toLong()
            var all = g and (0xff ushr k) == 0xff ushr k
            repeat(k - 1) {
                val x = one()
                all = all && x == 0xff
                v = v shl 8 or x.toLong()
            }
            return if (all && !keep) -1 else v
        }

        fun skip(l: Long) {
            var r = l
            while (r > 0) {
                val s = b.skip(r)
                if (s <= 0) {
                    if (b.read() < 0) throw java.io.EOFException()
                    r--
                } else r -= s
            }
            p += l
        }

        var head = ByteArray(0)
        var tracks = ByteArray(0)
        val l = ArrayList<C>()
        var at = -1L
        var ms = 0L
        var base = -1L
        var last = 0L
        var good = 0L
        b.use {
            try {
                while (p < n) {
                    val s = p
                    val id = vint(true)
                    val len = vint(false)
                    if (id == 0x18538067L) continue
                    if (id == 0x1F43B675L) {
                        if (at >= 0) l.add(C(at, s, ms))
                        at = p
                        good = p
                        continue
                    }
                    if (len < 0 || p + len > n) break
                    if (id == 0x1A45DFA3L || id == 0x1654AE6BL) {
                        val d = ByteArray((p + len - s).toInt())
                        f.seek(s)
                        f.readFully(d)
                        if (id == 0x1A45DFA3L) head = d else tracks = d
                    }
                    if (id == 0xE7L) {
                        ms = 0
                        repeat(len.toInt()) { ms = ms shl 8 or one().toLong() }
                        if (base < 0) base = ms
                    } else if (id == 0xA3L && len > 4) {
                        one()
                        val hi = one()
                        val lo = one()
                        last = maxOf(last, ms + (hi shl 8 or lo).toShort())
                        skip(len - 3)
                    } else skip(len)
                    good = p
                }
            } catch (e: java.io.EOFException) {
            }
        }
        if (at >= 0) l.add(C(at, maxOf(at, good), ms))
        if (head.isEmpty() || tracks.isEmpty() || l.isEmpty()) return@use false
        val dur = java.nio.ByteBuffer.allocate(8).putDouble((last - base + 33).toDouble()).array()
        val info = Webm.el(0x1549A966, Webm.num(0x2AD7B1, 1_000_000) + Webm.el(0x4489, dur) + Webm.el(0x4D80, "LBRY Oxide".toByteArray()) + Webm.el(0x5741, "LBRY Oxide".toByteArray()))
        // Alle Zeiten beginnen bei null. Jede Zahl im Verzeichnis hat acht Bytes, damit seine Größe vorher feststeht.
        fun eight(v: Long) = ByteArray(8) { (v ushr (8 * (7 - it))).toByte() }
        fun cues(first: Long): ByteArray {
            val o = ByteArrayOutputStream()
            var q = first
            l.forEach { c ->
                o.write(Webm.el(0xBB, Webm.el(0xB3, eight(c.ms - base)) + Webm.el(0xB7, Webm.num(0xF7, 1) + Webm.el(0xF1, eight(q)))))
                q += 12 + (c.end - c.at) + stamp(f, c)
            }
            return Webm.el(0x1C53BB6B, o.toByteArray())
        }
        val first = info.size + tracks.size + cues(0).size.toLong()
        val dir = cues(first)
        val body = l.sumOf { 12 + (it.end - it.at) + stamp(f, it) }
        java.io.BufferedOutputStream(java.io.FileOutputStream(out), 1 shl 16).use { o ->
            fun big(i: Long, v: Long) {
                o.write(Webm.id(i))
                o.write(eight(v or (1L shl 56)))
            }
            o.write(head)
            big(0x18538067, first + body)
            o.write(info)
            o.write(tracks)
            o.write(dir)
            val buf = ByteArray(1 shl 16)
            l.forEach { c ->
                big(0x1F43B675, c.end - c.at + stamp(f, c))
                o.write(Webm.el(0xE7, eight(c.ms - base)))
                f.seek(c.at + old(f, c))
                var r = c.end - c.at - old(f, c)
                f.seek(c.at + old(f, c))
                while (r > 0) {
                    val k = f.read(buf, 0, minOf(r, buf.size.toLong()).toInt())
                    if (k <= 0) throw java.io.EOFException()
                    o.write(buf, 0, k)
                    r -= k
                }
            }
        }
        true
    }

    /** Länge der bisherigen Zeitangabe am Anfang des Clusters */
    private fun old(f: RandomAccessFile, c: C): Int {
        f.seek(c.at)
        return if (f.read() == 0xE7) 2 + (f.read() and 0x7f) else 0
    }

    /** Um so viel wird das Cluster durch die Zeitangabe mit fester Länge größer */
    private fun stamp(f: RandomAccessFile, c: C) = 10 - old(f, c)
}
