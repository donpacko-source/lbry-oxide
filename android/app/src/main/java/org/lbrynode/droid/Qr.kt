package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.math.floor
import kotlin.math.max

/** QR-Code: Byte-Modus, Fehlerkorrektur M, Fassung 1 bis 10 (bis 213 Bytes). Ohne fremde Bibliothek, gleich wie auf der Webseite. */
object Qr {
    private val EC = intArrayOf(10, 16, 26, 18, 24, 16, 18, 22, 22, 26)
    private val NB = intArrayOf(1, 1, 1, 2, 2, 4, 4, 4, 5, 5)
    private val EXP = IntArray(512)
    private val LOG = IntArray(256)

    init {
        var x = 1
        for (i in 0 until 255) {
            EXP[i] = x
            LOG[x] = i
            x = x shl 1
            if (x and 256 != 0) x = x xor 0x11d
        }
        for (i in 255 until 512) EXP[i] = EXP[i - 255]
    }

    private fun mul(a: Int, b: Int) = if (a != 0 && b != 0) EXP[LOG[a] + LOG[b]] else 0

    private fun gen(n: Int): IntArray {
        var g = intArrayOf(1)
        for (i in 0 until n) {
            val h = IntArray(g.size + 1)
            for (j in g.indices) {
                h[j] = h[j] xor g[j]
                h[j + 1] = h[j + 1] xor mul(g[j], EXP[i])
            }
            g = h
        }
        return g
    }

    private fun rem(data: IntArray, n: Int): IntArray {
        val g = gen(n)
        val r = IntArray(n)
        for (b in data) {
            val f = b xor r[0]
            for (i in 0 until n - 1) r[i] = r[i + 1]
            r[n - 1] = 0
            for (i in 0 until n) r[i] = r[i] xor mul(g[i + 1], f)
        }
        return r
    }

    private fun mods(v: Int): Int {
        var r = (16 * v + 128) * v + 64
        if (v >= 2) {
            val a = v / 7 + 2
            r -= (25 * a - 10) * a - 55
            if (v >= 7) r -= 36
        }
        return r
    }

    private fun align(v: Int): List<Int> {
        if (v == 1) return emptyList()
        val a = v / 7 + 2
        val size = v * 4 + 17
        val step = ((v * 4 + 4) + (a * 2 - 2) - 1) / (a * 2 - 2) * 2
        val r = mutableListOf(6)
        var p = size - 7
        while (r.size < a) {
            r.add(1, p)
            p -= step
        }
        return r
    }

    fun encode(text: String): Array<BooleanArray>? {
        val bytes = text.toByteArray()
        val v = (1..10).firstOrNull { t -> bytes.size + (if (t >= 10) 3 else 2) <= mods(t) / 8 - EC[t - 1] * NB[t - 1] } ?: return null
        val total = mods(v) / 8
        val nb = NB[v - 1]
        val ec = EC[v - 1]
        val dcw = total - ec * nb
        val bits = ArrayList<Int>()
        fun put(x: Int, n: Int) {
            for (i in n - 1 downTo 0) bits.add((x ushr i) and 1)
        }
        put(4, 4)
        put(bytes.size, if (v >= 10) 16 else 8)
        bytes.forEach { put(it.toInt() and 255, 8) }
        put(0, minOf(4, dcw * 8 - bits.size))
        while (bits.size % 8 != 0) bits.add(0)
        val data = ArrayList<Int>()
        for (i in bits.indices step 8) {
            var b = 0
            for (j in 0 until 8) b = b shl 1 or bits[i + j]
            data.add(b)
        }
        var p = 0xec
        while (data.size < dcw) {
            data.add(p)
            p = p xor 0xec xor 0x11
        }
        val short = nb - total % nb
        val sl = total / nb
        var k = 0
        val blocks = (0 until nb).map { i ->
            val len = sl - ec + if (i < short) 0 else 1
            val d = IntArray(len) { data[k + it] }
            k += len
            d to rem(d, ec)
        }
        val out = ArrayList<Int>()
        for (i in blocks.last().first.indices) blocks.forEach { if (i < it.first.size) out.add(it.first[i]) }
        for (i in 0 until ec) blocks.forEach { out.add(it.second[i]) }
        return (0 until 8).map { matrix(v, out, it) }.minByOrNull { penalty(it) }
    }

    private fun matrix(v: Int, cw: List<Int>, mask: Int): Array<BooleanArray> {
        val n = v * 4 + 17
        val m = Array(n) { BooleanArray(n) }
        val f = Array(n) { BooleanArray(n) }
        fun set(x: Int, y: Int, d: Boolean) {
            if (x in 0 until n && y in 0 until n) {
                m[y][x] = d
                f[y][x] = true
            }
        }
        for (i in 0 until n) {
            set(6, i, i % 2 == 0)
            set(i, 6, i % 2 == 0)
        }
        for ((cx, cy) in listOf(3 to 3, n - 4 to 3, 3 to n - 4)) for (dy in -4..4) for (dx in -4..4) {
            val d = max(abs(dx), abs(dy))
            set(cx + dx, cy + dy, d != 2 && d != 4)
        }
        val ap = align(v)
        ap.forEachIndexed { i, cy ->
            ap.forEachIndexed { j, cx ->
                if (!((i == 0 && j == 0) || (i == 0 && j == ap.size - 1) || (i == ap.size - 1 && j == 0))) {
                    for (dy in -2..2) for (dx in -2..2) set(cx + dx, cy + dy, max(abs(dx), abs(dy)) != 1)
                }
            }
        }
        var r = mask
        repeat(10) { r = (r shl 1) xor ((r ushr 9) * 0x537) }
        val fmt = (mask shl 10 or r) xor 0x5412
        fun bit(i: Int) = (fmt ushr i) and 1 != 0
        for (i in 0..5) set(8, i, bit(i))
        set(8, 7, bit(6))
        set(8, 8, bit(7))
        set(7, 8, bit(8))
        for (i in 9 until 15) set(14 - i, 8, bit(i))
        for (i in 0 until 8) set(n - 1 - i, 8, bit(i))
        for (i in 8 until 15) set(8, n - 15 + i, bit(i))
        set(8, n - 8, true)
        if (v >= 7) {
            var q = v
            repeat(12) { q = (q shl 1) xor ((q ushr 11) * 0x1f25) }
            val vb = v shl 12 or q
            for (i in 0 until 18) {
                val b = (vb ushr i) and 1 != 0
                val a = n - 11 + i % 3
                val c = i / 3
                set(a, c, b)
                set(c, a, b)
            }
        }
        var k = 0
        val tb = cw.size * 8
        var right = n - 1
        while (right >= 1) {
            if (right == 6) right = 5
            for (vert in 0 until n) for (j in 0 until 2) {
                val x = right - j
                val y = if ((right + 1) and 2 == 0) n - 1 - vert else vert
                if (!f[y][x] && k < tb) {
                    m[y][x] = (cw[k ushr 3] ushr (7 - (k and 7))) and 1 != 0
                    k++
                }
            }
            right -= 2
        }
        for (y in 0 until n) for (x in 0 until n) if (!f[y][x]) {
            val inv = when (mask) {
                0 -> (x + y) % 2 == 0
                1 -> y % 2 == 0
                2 -> x % 3 == 0
                3 -> (x + y) % 3 == 0
                4 -> (x / 3 + y / 2) % 2 == 0
                5 -> x * y % 2 + x * y % 3 == 0
                6 -> (x * y % 2 + x * y % 3) % 2 == 0
                else -> ((x + y) % 2 + x * y % 3) % 2 == 0
            }
            if (inv) m[y][x] = !m[y][x]
        }
        return m
    }

    private fun penalty(m: Array<BooleanArray>): Int {
        val n = m.size
        var p = 0
        for (pass in 0..1) for (a in 0 until n) {
            var run = 1
            for (b in 1 until n) {
                val c = if (pass == 1) m[b][a] else m[a][b]
                val q = if (pass == 1) m[b - 1][a] else m[a][b - 1]
                if (c == q) {
                    run++
                    if (run == 5) p += 3 else if (run > 5) p++
                } else run = 1
            }
        }
        for (y in 0 until n - 1) for (x in 0 until n - 1) {
            val c = m[y][x]
            if (c == m[y][x + 1] && c == m[y + 1][x] && c == m[y + 1][x + 1]) p += 3
        }
        val dark = m.sumOf { r -> r.count { it } }
        return p + floor(abs(dark * 20 - n * n * 10) / (n * n).toDouble()).toInt() * 10
    }
}

/** QR-Code unter einer Adresse. Antippen vergrößert. */
@Composable
fun QrBox(text: String, modifier: Modifier = Modifier) {
    val m = remember(text) { Qr.encode(text) } ?: return
    var big by remember { mutableStateOf(false) }
    Box(modifier.clip(RoundedCornerShape(10.dp)).background(Color.White).tap { big = !big }.padding(6.dp)) {
        Canvas(Modifier.size(if (big) 300.dp else 150.dp)) {
            val u = size.width / (m.size + 8)
            for (y in m.indices) {
                var x = 0
                while (x < m.size) {
                    if (m[y][x]) {
                        val a = x
                        while (x < m.size && m[y][x]) x++
                        drawRect(Color.Black, Offset((a + 4) * u, (y + 4) * u), Size((x - a) * u + .4f, u + .4f))
                    } else x++
                }
            }
        }
    }
}
