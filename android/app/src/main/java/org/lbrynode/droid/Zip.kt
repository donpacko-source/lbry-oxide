package org.lbrynode.droid

import android.content.Context
import android.net.Uri
import java.io.FileInputStream
import java.io.InputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.channels.FileChannel
import java.util.zip.Inflater
import java.util.zip.InflaterInputStream

/** Inhaltsverzeichnis einer ZIP-Datei auf dem Handy lesen, auch über 4 GB (ZIP64), ohne sie auszupacken. */
object Zip {
    class E(val uri: Uri, val name: String, val m: Int, val enc: Boolean, val packed: Long, val size: Long, val at: Long)

    private const val HALF = "Diese Datei ist kein vollständiges ZIP. Lade sie noch einmal bei Google herunter."
    private const val BAD = "Die ZIP-Datei ist beschädigt"

    private fun view(c: FileChannel, a: Long, n: Int): ByteBuffer {
        val b = ByteBuffer.allocate(n).order(ByteOrder.LITTLE_ENDIAN)
        c.position(a)
        while (b.hasRemaining()) if (c.read(b) < 0) break
        b.flip()
        return b
    }

    private fun u32(b: ByteBuffer, i: Int) = b.getInt(i).toLong() and 0xffffffffL
    private fun u16(b: ByteBuffer, i: Int) = b.getShort(i).toInt() and 0xffff

    fun <R> open(c: Context, u: Uri, f: (FileChannel) -> R): R {
        val d = c.contentResolver.openFileDescriptor(u, "r") ?: throw Failed("Diese Datei lässt sich nicht lesen.")
        return d.use { FileInputStream(it.fileDescriptor).use { s -> f(s.channel) } }
    }

    fun list(c: Context, u: Uri): List<E> = open(c, u) { ch ->
        val size = ch.size()
        val from = maxOf(0L, size - 65558)
        val d = view(ch, from, (size - from).toInt())
        var e = -1
        for (i in d.limit() - 22 downTo 0) if (d.getInt(i) == 0x06054b50) {
            e = i
            break
        }
        if (e < 0) throw Failed(HALF)
        var cs = u32(d, e + 12)
        var co = u32(d, e + 16)
        if ((co == 0xffffffffL || cs == 0xffffffffL || u16(d, e + 10) == 0xffff) && e >= 20 && d.getInt(e - 20) == 0x07064b50) {
            val z = view(ch, d.getLong(e - 12), 56)
            if (z.limit() < 56 || z.getInt(0) != 0x06064b50) throw Failed(BAD)
            cs = z.getLong(40)
            co = z.getLong(48)
        }
        if (cs < 0 || co < 0 || co + cs > size || cs > 300_000_000L) throw Failed(BAD)
        val b = view(ch, co, cs.toInt())
        val out = ArrayList<E>()
        var o = 0
        while (o + 46 <= b.limit() && b.getInt(o) == 0x02014b50) {
            val nl = u16(b, o + 28)
            val xl = u16(b, o + 30)
            val kl = u16(b, o + 32)
            if (o + 46 + nl + xl > b.limit()) throw Failed(BAD)
            val name = String(b.array(), o + 46, nl)
            var full = u32(b, o + 24)
            var packed = u32(b, o + 20)
            var at = u32(b, o + 42)
            var x = o + 46 + nl
            val end = x + xl
            while (x + 4 <= end) {
                val id = u16(b, x)
                val l = u16(b, x + 2)
                if (id == 1) {
                    var p = x + 4
                    val big = { val v = b.getLong(p); p += 8; v }
                    if (full == 0xffffffffL) full = big()
                    if (packed == 0xffffffffL) packed = big()
                    if (at == 0xffffffffL) at = big()
                }
                x += 4 + l
            }
            if (!name.endsWith("/")) out.add(E(u, name, u16(b, o + 10), u16(b, o + 8) and 1 == 1, packed, full, at))
            o += 46 + nl + xl + kl
        }
        out
    }

    /** Inhalt eines Eintrags lesen. */
    fun <R> read(c: Context, e: E, f: (InputStream) -> R): R = stream(c, e).use(f)

    /** Inhalt eines Eintrags als Strom, der die Datei beim Schließen mit schließt */
    fun stream(c: Context, e: E): InputStream {
        val d = c.contentResolver.openFileDescriptor(e.uri, "r") ?: throw Failed("Diese Datei lässt sich nicht lesen.")
        val s = FileInputStream(d.fileDescriptor)
        try {
            val ch = s.channel
            val h = view(ch, e.at, 30)
            if (h.limit() < 30 || h.getInt(0) != 0x04034b50 || e.enc) throw Failed(BAD)
            ch.position(e.at + 30 + u16(h, 26) + u16(h, 28))
            val raw = Cut(s, e.packed)
            val i = if (e.m == 0) raw else if (e.m == 8) InflaterInputStream(raw, Inflater(true), 1 shl 16) else throw Failed(BAD)
            return object : java.io.FilterInputStream(i) {
                override fun close() {
                    super.close()
                    s.close()
                    d.close()
                }
            }
        } catch (x: Exception) {
            s.close()
            d.close()
            throw x
        }
    }

    /** Liest höchstens so viele Bytes, wie zum Eintrag gehören. */
    private class Cut(val s: InputStream, var left: Long) : InputStream() {
        override fun read(): Int {
            if (left <= 0) return -1
            val r = s.read()
            if (r >= 0) left--
            return r
        }

        override fun read(b: ByteArray, off: Int, len: Int): Int {
            if (left <= 0) return -1
            val r = s.read(b, off, minOf(len.toLong(), left).toInt())
            if (r > 0) left -= r
            return r
        }
    }
}
