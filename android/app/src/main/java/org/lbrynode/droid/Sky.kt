package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.graphics.SweepGradient
import android.graphics.Typeface
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONArray
import java.util.Random
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.asin
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Anzeige oben rechts und ihr großes Bild: Globus, Ring, Karte, Radar, Sternbild, Fluss. Dieselben Bilder wie auf der Webseite, gezeichnet mit
 * den Kontakten, die der Node wirklich kennt. Gerechnet wird in Punkten (dp), die Fläche ist vorher passend skaliert.
 */
object Sky {
    val VIEWS = listOf("globe" to "Globus", "ring" to "Ring", "map" to "Karte", "radar" to "Radar", "stars" to "Sternbild", "flow" to "Fluss")
    val want: String get() = Prefs.get("ringview", Prefs.get("ringstyle", "globe")).takeIf { v -> VIEWS.any { it.first == v } } ?: "globe"
    val geo: Boolean get() = ll && me != null
    val view: String get() = if (!geo && want in setOf("globe", "map", "flow")) "ring" else want
    var open by mutableStateOf(false)

    /** Ort eines Kontakts, auf etwa 25 km gerundet */
    class P(val la: Float, val lo: Float)
    class Hop(val pos: Float, val ok: Boolean)
    class Trace(val t0: Long, val hops: List<Hop>, val key: Float, val g: List<Pair<P, Boolean>>)
    class Hit(val x: Float, val y: Float, val kind: Char, val p: P? = null, val pos: Float = 0f, val reg: String = "", val n: Int = 0, val box: RectF? = null)

    private var ll = false
    var me: P? = null
        private set
    var g: List<P> = emptyList()
        private set
    var nodes: List<Float> = emptyList()
        private set
    private var self = 0f
    var net = 0L
        private set
    var last: Pair<Int, Long>? = null
        private set
    private val seen = HashSet<Long>()
    private var traces = ArrayList<Trace>()
    private var trips = ArrayList<Triple<Long, P, Boolean>>()

    /** Zählt hoch, wenn neue Daten da sind */
    var turn by mutableStateOf(0)
        private set

    suspend fun pull() {
        val j = Api.get("/api/ring", 6_000)
        if (!j.optBoolean("ok")) return
        val now = System.currentTimeMillis()
        val f = { a: JSONArray?, i: Int -> a?.optDouble(i, 0.0)?.toFloat() ?: 0f }
        self = j.optDouble("self", 0.0).toFloat()
        nodes = j.optJSONArray("nodes").let { a -> (0 until (a?.length() ?: 0)).map { f(a, it) } }
        net = j.optLong("netsize")
        ll = j.optBoolean("geo")
        me = j.optJSONArray("me")?.let { P(f(it, 0), f(it, 1)) }
        g = j.rows("gnodes").map { P(f(it, 0), f(it, 1)) }
        val tr = j.list("traces")
        last = tr.firstOrNull()?.let { (it.optJSONArray("hops")?.length() ?: 0) to it.optLong("ago_ms") }
        val first = seen.isEmpty()
        tr.reversed().forEach { t ->
            val ago = t.optLong("ago_ms")
            if (!seen.add((now - ago) / 50) || first && ago > 20_000) return@forEach
            traces.add(Trace(now, t.rows("hops").map { Hop(f(it, 0), it.optInt(1) != 0) }, t.optDouble("key", 0.0).toFloat(), t.rows("ghops").map { P(f(it, 0), f(it, 1)) to (it.optInt(2) != 0) }))
        }
        if (Prefs.on("ringreq", false)) j.rows("traffic").forEach { q ->
            val ago = q.optLong(3)
            if (ago < 1_600 && seen.add(-((now - ago) / 25 * 1000 + (abs(f(q, 0) * 7 + f(q, 1) * 3).toLong() % 1000)))) trips.add(Triple(now - ago, P(f(q, 0), f(q, 1)), q.optInt(2) != 0))
        }
        while (trips.size > 140) trips.removeAt(0)
        while (traces.size > 12) traces.removeAt(0)
        if (seen.size > 1500) seen.clear()
        turn++
    }

    /* ---- Farben ---- */

    private val FARB = mapOf(
        "tuerkis" to (0x19c9b8 to 0x3b82f6), "blau" to (0x3b82f6 to 0x6366f1), "violett" to (0xa855f7 to 0x6366f1), "orange" to (0xf59e0b to 0xef4444), "gruen" to (0x22c55e to 0x14b8a6),
        "rosa" to (0xec4899 to 0xa855f7), "gold" to (0xffc850 to 0xf59e0b), "rot" to (0xef4444 to 0xf59e0b), "weiss" to (0xeef3fa to 0xaab8c8),
    )

    private fun mix(c: Int, to: Int, k: Float): Int {
        val m = { v: Int -> (v + (to - v) * k).roundToInt().coerceIn(0, 255) }
        return m(c shr 16 and 255) shl 16 or (m(c shr 8 and 255) shl 8) or m(c and 255)
    }

    /** a Hauptfarbe, h heller Ton für Kontakte, d dunkler Ton, g0 und g1 Grund */
    private class Hue(val a: Int, val b: Int, val own: Boolean) {
        val h = mix(a, 255, .55f)
        val d = mix(a, 0, .35f)
        val g0 = mix(a, 0, .78f)
        val g1 = mix(a, 0, .92f)
    }

    private fun hue(): Hue {
        val r = Prefs.get("ringcol", "akzent")
        val acc = FARB[Prefs.hue.key] ?: (0x6fb8a8 to 0x6fb8a8)
        val c = FARB[r] ?: acc
        return Hue(c.first, c.second, r in FARB || Prefs.hue.key.isNotEmpty())
    }

    private fun col(rgb: Int, a: Float) = ((a.coerceIn(0f, 1f) * 255).roundToInt() shl 24) or (rgb and 0xffffff)

    /* ---- Stift ---- */

    private class Pen(val c: Canvas) {
        val p = Paint(Paint.ANTI_ALIAS_FLAG)

        fun dot(x: Float, y: Float, r: Float, col: Int) {
            p.style = Paint.Style.FILL
            p.shader = null
            p.color = col
            c.drawCircle(x, y, r, p)
        }

        fun ring(x: Float, y: Float, r: Float, col: Int, w: Float) {
            p.style = Paint.Style.STROKE
            p.shader = null
            p.color = col
            p.strokeWidth = w
            c.drawCircle(x, y, r, p)
        }

        fun line(x0: Float, y0: Float, x1: Float, y1: Float, col: Int, w: Float) {
            p.style = Paint.Style.STROKE
            p.shader = null
            p.color = col
            p.strokeWidth = w
            c.drawLine(x0, y0, x1, y1, p)
        }

        fun path(q: Path, col: Int, w: Float = 0f) {
            p.style = if (w > 0) Paint.Style.STROKE else Paint.Style.FILL
            p.shader = null
            p.color = col
            p.strokeWidth = w
            c.drawPath(q, p)
        }

        fun glow(x: Float, y: Float, r: Float, col: IntArray, at: FloatArray) {
            p.style = Paint.Style.FILL
            p.color = -1
            p.shader = RadialGradient(x, y, max(.1f, r), col, at, Shader.TileMode.CLAMP)
            c.drawCircle(x, y, r, p)
            p.shader = null
        }

        fun text(s: String, x: Float, y: Float, size: Float, col: Int, align: Paint.Align = Paint.Align.LEFT, bold: Boolean = false) {
            p.style = Paint.Style.FILL
            p.shader = null
            p.color = col
            p.textSize = size
            p.textAlign = align
            p.typeface = if (bold) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
            c.drawText(s, x, y, p)
        }
    }

    /* ---- Zeichnen ---- */

    var lam = 0f
    var phi = .38f
    var zoom = 1f
    var mz = 1f
    var mlo = 10f
    var mla = 12f
    var drag = false
    var sel: Hit? = null
    var hits: List<Hit> = emptyList()
        private set
    private val found = ArrayList<Hit>()
    private var tick = 0L

    private fun key(h: Hit) = "${h.kind}${h.p?.la},${h.p?.lo}${h.pos}${h.reg}"

    fun draw(c: Canvas, w: Float, h: Float, big: Boolean, now: Long, dark: Boolean) {
        val dt = if (tick == 0L) 0L else min(300L, now - tick)
        tick = now
        val speed = when (Prefs.anim) { "voll" -> 1f; "dezent" -> .4f; else -> 0f }
        if (!drag) lam += dt * (if (big) .00009f else .00011f) * speed
        val o = Pen(c)
        val u = hue()
        found.clear()
        traces.removeAll { now - it.t0 > (max(it.hops.size, it.g.size) + 1) * 260 + 1800 }
        trips.removeAll { now - it.first > 1_300 }
        when (view) {
            "globe" -> globe(o, u, w, h, big, now)
            "map" -> map(o, u, w, h, big, now)
            "radar" -> radar(o, u, w, h, big, now)
            "stars" -> stars(o, u, w, h, big, now)
            "flow" -> flow(o, u, w, h, big, now)
            else -> ring(o, u, w, h, big, now, dark)
        }
        if (big) {
            hits = found.toList()
            mark(o, w, now)
        }
    }

    private fun ring(o: Pen, u: Hue, w: Float, h: Float, big: Boolean, now: Long, dark: Boolean) {
        val cx = w / 2
        val cy = h / 2
        val r = w / 2 - if (big) 16 else 6
        val at = { q: Float -> val a = (q - self) * 2 * PI.toFloat() - PI.toFloat() / 2; floatArrayOf(cx + cos(a) * r, cy + sin(a) * r) }
        o.ring(cx, cy, r, col(u.a, .22f), if (big) 1.2f else 1f)
        if (big) o.ring(cx, cy, r * .62f, col(u.b, .10f), 1f)
        o.c.save()
        o.c.rotate(now % 6000 / 6000f * 360, cx, cy)
        o.p.style = Paint.Style.STROKE
        o.p.strokeWidth = if (big) 3f else 2f
        o.p.color = -1
        o.p.shader = SweepGradient(cx, cy, intArrayOf(col(u.a, 0f), col(u.a, .5f), col(u.a, 0f), col(u.a, 0f)), floatArrayOf(0f, .12f, .13f, 1f))
        o.c.drawCircle(cx, cy, r, o.p)
        o.p.shader = null
        o.c.restore()
        nodes.forEachIndexed { i, q ->
            val (x, y) = at(q)
            val t = .55f + .45f * sin(now / 900f % 6283f + i * 1.7f)
            o.dot(x, y, (if (big) 2.6f else 1.6f) * (.85f + .3f * t), col(if (dark) u.h else u.a, .35f + .45f * t))
            if (big) found.add(Hit(x, y, 'r', pos = q))
        }
        traces.forEach { a ->
            val el = (now - a.t0).toFloat()
            // Die Spur beginnt erst gleich
            if (el < 0) return@forEach
            val fade = (1 - (el - a.hops.size * 140) / 1800).coerceIn(0f, 1f)
            var px = cx
            var py = cy - r
            a.hops.take((el / 140).toInt() + 1).forEachIndexed { i, q ->
                val (x, y) = at(q.pos)
                o.path(Path().apply { moveTo(px, py); quadTo(cx + (px + x - 2 * cx) * .12f, cy + (py + y - 2 * cy) * .12f, x, y) }, col(if (q.ok) u.h else 0xff785a, .75f * fade), if (big) 1.8f else 1.2f)
                val fl = max(0f, 1 - (el - i * 140) / 500)
                o.dot(x, y, (if (big) 3.6f else 2.4f) + fl * if (big) 4f else 2.5f, col(if (q.ok) 0xbef0ff else 0xff9678, fade * if (q.ok) .5f + .5f * fl else .7f))
                px = x
                py = y
            }
        }
        own(o, u, cx, cy - r, now, big, dark)
        if (big) found.add(Hit(cx, cy - r, 'm'))
    }

    /** Der eigene Node: heller Punkt mit Schein */
    private fun own(o: Pen, u: Hue, x: Float, y: Float, now: Long, big: Boolean, dark: Boolean = true, label: Boolean = true) {
        val r = (if (big) 6f else 3.6f) * (1 + .12f * sin(now / 500f % 6283f))
        o.glow(x, y, r * 3.4f, intArrayOf(col(u.a, .9f), col(u.b, .35f), col(u.b, 0f)), floatArrayOf(0f, .4f, 1f))
        o.dot(x, y, r, if (dark) 0xffe9fffb.toInt() else 0xff111111.toInt())
        if (big && label) o.text(tr("dein Node"), x, y + r + 16, 12f, 0xe6d2e1eb.toInt(), Paint.Align.CENTER, true)
    }

    /* Karte der Landmassen: grobe Umrisse, keine fremde Karte */
    private class Shape(val kind: Char, val pt: FloatArray)

    private var land: List<Shape> = emptyList()

    fun load(c: Context) {
        if (land.isNotEmpty()) return
        land = try {
            c.assets.open("land.txt").bufferedReader().useLines { l -> l.map { s -> Shape(s[0], s.drop(2).split(' ', ',').map { it.toFloat() }.toFloatArray()) }.toList() }
        } catch (e: Exception) {
            emptyList()
        }
    }

    private fun outline(s: Shape, x: (Float) -> Float, y: (Float) -> Float) = Path().apply {
        for (i in s.pt.indices step 2) if (i == 0) moveTo(x(s.pt[0]), y(s.pt[1])) else lineTo(x(s.pt[i]), y(s.pt[i + 1]))
        close()
    }

    /** Oberfläche der Kugel als flaches Bild, je Aussehen und Größe einmal gebaut */
    private class Skin(val w: Int, val h: Int, val key: String, val px: IntArray, val land: BooleanArray)

    private var small: Skin? = null
    private var large: Skin? = null

    fun free() {
        large = null
        ball = null
    }

    private fun skin(big: Boolean, u: Hue): Skin {
        val kind = Prefs.get("gskin", "erde")
        val k = kind + if (kind == "holo") u.a else 0
        (if (big) large else small)?.takeIf { it.key == k }?.let { return it }
        val w = if (big) 1024 else 512
        val s = build(kind, k, w, w / 2, u)
        if (big) large = s else small = s
        return s
    }

    private fun build(kind: String, key: String, w: Int, h: Int, u: Hue): Skin {
        val x = { lo: Float -> (lo + 180) / 360 * w }
        val y = { la: Float -> (90 - la) / 180 * h }
        val f = w / 1024f
        val bmp = { Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888) }
        val shapes = land.filter { it.kind != 's' }.map { it to outline(it, x, y) }
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        val mask = bmp()
        val mc = Canvas(mask)
        p.color = -1
        shapes.forEach { mc.drawPath(it.second, p) }
        p.xfermode = PorterDuffXfermode(PorterDuff.Mode.CLEAR)
        land.filter { it.kind == 's' }.forEach { mc.drawPath(outline(it, x, y), p) }
        p.xfermode = null
        val out = bmp()
        val t = Canvas(out)
        val ground = { c: Canvas, l: List<Pair<Float, Int>> ->
            p.shader = LinearGradient(0f, 0f, 0f, h.toFloat(), l.map { it.second }.toIntArray(), l.map { it.first }.toFloatArray(), Shader.TileMode.CLAMP)
            c.drawPaint(p)
            p.shader = null
        }
        val top = bmp()
        val l = Canvas(top)
        val cut = Paint().apply { xfermode = PorterDuffXfermode(PorterDuff.Mode.DST_IN) }
        val rnd = Random(7)
        val rgb = { v: Int -> v or (0xff shl 24) }
        when (kind) {
            "nacht" -> {
                ground(t, listOf(0f to rgb(0x030a16), .5f to rgb(0x06162c), 1f to rgb(0x030a16)))
                l.drawColor(rgb(0x0c1a2e))
                repeat(1200) {
                    p.color = if (rnd.nextBoolean()) col(0x28466e, .10f) else col(0, .14f)
                    l.drawCircle(rnd.nextFloat() * w, rnd.nextFloat() * h, (1 + rnd.nextFloat() * 3) * f, p)
                }
                l.drawBitmap(mask, 0f, 0f, cut)
                t.drawBitmap(top, 0f, 0f, null)
            }
            "holo" -> {
                ground(t, listOf(0f to rgb(0x03101c), .5f to rgb(0x051a2b), 1f to rgb(0x03101c)))
                p.style = Paint.Style.STROKE
                p.strokeWidth = max(1f, f)
                p.color = col(u.a, .20f)
                for (la in -75..75 step 15) t.drawLine(0f, y(la.toFloat()), w.toFloat(), y(la.toFloat()), p)
                for (lo in -180..180 step 15) t.drawLine(x(lo.toFloat()), 0f, x(lo.toFloat()), h.toFloat(), p)
                p.style = Paint.Style.FILL
                p.color = col(u.a, .7f)
                l.drawPaint(p)
                l.drawBitmap(mask, 0f, 0f, cut)
                t.drawBitmap(top, 0f, 0f, null)
                p.style = Paint.Style.STROKE
                p.strokeWidth = 1.6f * f
                p.color = col(u.h, .95f)
                shapes.filter { it.first.kind != 'a' }.forEach { t.drawPath(it.second, p) }
            }
            else -> {
                ground(t, listOf(0f to rgb(0x0a3568), .3f to rgb(0x0e4f94), .5f to rgb(0x115ba3), .7f to rgb(0x0e4f94), 1f to rgb(0x0a3568)))
                p.style = Paint.Style.STROKE
                p.strokeJoin = Paint.Join.ROUND
                for ((wide, a) in listOf(7f to .42f, 13f to .3f)) {
                    p.strokeWidth = wide * f
                    p.color = col(0x50b9d7, a)
                    shapes.filter { it.first.kind != 'a' }.forEach { t.drawPath(it.second, p) }
                }
                p.style = Paint.Style.FILL
                ground(
                    l, listOf(90 to 0xf4f8fa, 75 to 0xe3ebec, 67 to 0xb9c4b4, 60 to 0x5f7f4a, 47 to 0x4a7c38, 33 to 0x6d8b44, 18 to 0x3c7a35, 6 to 0x27692f, -6 to 0x27692f, -18 to 0x3f7a36, -33 to 0x778a47, -46 to 0x4e7e3b, -58 to 0x7d8a6c, -65 to 0xe8eff1, -90 to 0xf6fafb)
                        .map { (90 - it.first) / 180f to rgb(it.second) },
                )
                // Wüsten und Regenwald
                val dz = { lo: Float, la: Float, rx: Float, ry: Float, c: Int, a: Float ->
                    l.save()
                    l.translate(x(lo), y(la))
                    l.scale(rx / 360 * w, ry / 180 * h)
                    p.color = -1
                    p.shader = RadialGradient(0f, 0f, 1f, intArrayOf(col(c, a), col(c, a), col(c, 0f)), floatArrayOf(0f, .7f, 1f), Shader.TileMode.CLAMP)
                    l.drawCircle(0f, 0f, 1f, p)
                    p.shader = null
                    l.restore()
                }
                dz(10f, 24f, 28f, 8f, 0xcdac68, .95f)
                dz(46f, 24f, 13f, 7f, 0xc8a060, .95f)
                dz(103f, 41f, 13f, 5f, 0xbea573, .8f)
                dz(132f, -25f, 13f, 7f, 0xc28652, .95f)
                dz(22f, -23f, 7f, 5f, 0xbea064, .8f)
                dz(-108f, 34f, 8f, 5f, 0xbea06e, .75f)
                dz(-68f, -30f, 3f, 10f, 0xaa9669, .55f)
                dz(70f, 32f, 9f, 5f, 0xb9a06e, .7f)
                dz(-5f, 0f, 12f, 5f, 0x185f28, .55f)
                dz(-62f, -5f, 12f, 6f, 0x145a28, .6f)
                dz(112f, -1f, 9f, 4f, 0x165f28, .5f)
                repeat(1500) {
                    p.color = if (rnd.nextBoolean()) col(0x143714, .09f) else col(0xe6dcaa, .07f)
                    l.drawCircle(rnd.nextFloat() * w, rnd.nextFloat() * h, (1 + rnd.nextFloat() * 3.5f) * f, p)
                }
                l.drawBitmap(mask, 0f, 0f, cut)
                t.drawBitmap(top, 0f, 0f, null)
            }
        }
        val px = IntArray(w * h)
        mask.getPixels(px, 0, w, 0, 0, w, h)
        val m = BooleanArray(w * h) { px[it] ushr 24 > 127 }
        out.getPixels(px, 0, w, 0, 0, w, h)
        mask.recycle()
        out.recycle()
        top.recycle()
        return Skin(w, h, key, px, m)
    }

    private val ASIN = FloatArray(2049) { asin((it / 1024f - 1).coerceIn(-1f, 1f)) }
    private class Ball(val n: Int) {
        val px = IntArray(n * n)
        val bmp: Bitmap = Bitmap.createBitmap(n, n, Bitmap.Config.ARGB_8888)
    }

    private var ball: Ball? = null
    private var dotBall: Ball? = null

    private fun earth(o: Pen, u: Hue, cx: Float, cy: Float, r: Float, big: Boolean, scale: Float) {
        val s = skin(big, u)
        val n = (r * 2 * scale).roundToInt().coerceIn(48, if (big) 400 else 180)
        val b = (if (big) ball else dotBall)?.takeIf { it.n == n } ?: Ball(n).also { if (big) ball = it else dotBall = it }
        val kind = Prefs.get("gskin", "erde")
        val c0 = cos(phi)
        val s0 = sin(phi)
        val hz = n / 2f
        val hr = floatArrayOf((u.a shr 16 and 255).toFloat(), (u.a shr 8 and 255).toFloat(), (u.a and 255).toFloat())
        for (py in 0 until n) {
            val ny = (hz - py - .5f) / hz
            for (qx in 0 until n) {
                val nx = (qx + .5f - hz) / hz
                val r2 = nx * nx + ny * ny
                if (r2 >= 1) {
                    b.px[py * n + qx] = 0
                    continue
                }
                val nz = sqrt(1 - r2)
                val la = ASIN[((c0 * ny + s0 * nz + 1) * 1024).roundToInt().coerceIn(0, 2048)]
                var v = ((atan2(nx, c0 * nz - s0 * ny) + lam) / 6.2831855f + .5f) % 1f
                if (v < 0) v += 1f
                val ti = min(s.h - 1, ((.5f - la / 3.1415927f) * s.h).toInt().coerceAtLeast(0)) * s.w + (v * s.w).toInt().coerceIn(0, s.w - 1)
                val q = s.px[ti]
                var rr = (q shr 16 and 255).toFloat()
                var gg = (q shr 8 and 255).toFloat()
                var bb = (q and 255).toFloat()
                val lit = nx * -.55f + ny * .4f + nz * .73f
                val df = max(0f, lit)
                val e = 1 - nz
                when (kind) {
                    "nacht" -> {
                        val sh = .75f + .25f * df
                        val fr = e * e * e
                        rr = rr * sh; gg = gg * sh; bb = bb * sh
                        rr += (70 - rr) * fr * .6f; gg += (110 - gg) * fr * .6f; bb += (220 - bb) * fr * .7f
                    }
                    "holo" -> {
                        val sh = .78f + .22f * nz
                        val fr = e * e * .7f
                        rr = rr * sh; gg = gg * sh; bb = bb * sh
                        rr += (hr[0] - rr) * fr; gg += (hr[1] - gg) * fr; bb += (hr[2] - bb) * fr
                    }
                    else -> {
                        val sh = .3f + .78f * df
                        val sp = if (!s.land[ti] && lit > .75f) (lit - .15f).pow(22) * 230 else 0f
                        rr = rr * sh + sp; gg = gg * sh + sp; bb = bb * sh + sp
                        val fr = e * e * e
                        rr += (110 - rr) * fr * .7f; gg += (175 - gg) * fr * .7f; bb += (255 - bb) * fr * .8f
                    }
                }
                // Rand weich auslaufen lassen
                val al = min(1f, (1 - sqrt(r2)) * hz)
                b.px[py * n + qx] = ((al * 255).toInt() shl 24) or (rr.toInt().coerceIn(0, 255) shl 16) or (gg.toInt().coerceIn(0, 255) shl 8) or bb.toInt().coerceIn(0, 255)
            }
        }
        b.bmp.setPixels(b.px, 0, n, 0, 0, n, n)
        o.p.shader = null
        o.p.color = -1
        o.p.isFilterBitmap = true
        o.c.drawBitmap(b.bmp, null, RectF(cx - r, cy - r, cx + r, cy + r), o.p)
    }

    private const val RAD = PI.toFloat() / 180

    private fun proj(la: Float, lo: Float, r: Float, cx: Float, cy: Float, rise: Float): FloatArray {
        val p = la * RAD
        val l = lo * RAD - lam
        val c0 = cos(phi)
        val s0 = sin(phi)
        val k = 1 + rise
        return floatArrayOf(cx + r * cos(p) * sin(l) * k, cy - r * (c0 * sin(p) - s0 * cos(p) * cos(l)) * k, (s0 * sin(p) + c0 * cos(p) * cos(l)) * k)
    }

    private fun arc(o: Pen, a: P, b: P, r: Float, cx: Float, cy: Float, col: Int, w: Float, prog: Float) {
        val vec = { q: P -> floatArrayOf(cos(q.la * RAD) * cos(q.lo * RAD), cos(q.la * RAD) * sin(q.lo * RAD), sin(q.la * RAD)) }
        val va = vec(a)
        val vb = vec(b)
        val om = kotlin.math.acos((va[0] * vb[0] + va[1] * vb[1] + va[2] * vb[2]).coerceIn(-1f, 1f))
        if (om < .001f) return
        val n = max(8, (om * 18).roundToInt())
        val path = Path()
        var pen = false
        for (i in 0..max(1, (n * min(1f, prog)).roundToInt())) {
            val t = i / n.toFloat()
            val s1 = sin((1 - t) * om) / sin(om)
            val s2 = sin(t * om) / sin(om)
            val v = FloatArray(3) { va[it] * s1 + vb[it] * s2 }
            val q = proj(asin((v[2] / sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])).coerceIn(-1f, 1f)) / RAD, atan2(v[1], v[0]) / RAD, r, cx, cy, .22f * sin(PI.toFloat() * t) * (om / PI.toFloat()))
            if (q[2] > .02f) {
                if (pen) path.lineTo(q[0], q[1]) else path.moveTo(q[0], q[1])
                pen = true
            } else pen = false
        }
        o.path(path, col, w)
    }

    private fun globe(o: Pen, u: Hue, w: Float, h: Float, big: Boolean, now: Long) {
        val cx = w / 2
        val cy = h / 2
        val r = (w / 2 - if (big) 36 else 9) * if (big) zoom else 1f
        val kind = Prefs.get("gskin", "erde")
        val a0 = if (u.own || kind == "holo") u.h else if (kind == "nacht") 0x4664dc else 0x5aaaff
        val a1 = if (u.own || kind == "holo") u.a else if (kind == "nacht") 0x3246c8 else 0x3c82ff
        o.glow(cx, cy, r * 1.22f, intArrayOf(0, 0, col(a0, if (kind == "nacht") .35f else .5f), col(a1, .16f), col(a1, 0f)), floatArrayOf(0f, .78f, .8f, .9f, 1f))
        val m = FloatArray(9)
        @Suppress("DEPRECATION")
        o.c.matrix.getValues(m)
        earth(o, u, cx, cy, r, big, max(1f, m[0]))
        g.forEachIndexed { i, q ->
            val p = proj(q.la, q.lo, r, cx, cy, .012f)
            if (p[2] <= .02f) return@forEachIndexed
            val t = .6f + .4f * sin(now / 900f % 6283f + i * 1.7f)
            o.dot(p[0], p[1], (if (big) 2.6f else 1.5f) * (.85f + .3f * t), col(u.h, (.45f + .45f * t) * min(1f, p[2] * 2.5f)))
            if (big) found.add(Hit(p[0], p[1], 'g', q))
        }
        val home = me ?: return
        trips.forEach { (t0, q, inn) ->
            val k = (now - t0) / 1100f
            if (k < 0 || k > 1) return@forEach
            val c = col(if (inn) 0x78d7ff else 0xffb95a, (1 - k) * .8f)
            arc(o, if (inn) q else home, if (inn) home else q, r, cx, cy, c, if (big) 1.4f else 1f, min(1f, k * 1.7f))
        }
        traces.forEach { a ->
            val el = (now - a.t0).toFloat()
            val fade = (1 - (el - a.g.size * 260) / 1800).coerceIn(0f, 1f)
            var prev = home
            a.g.forEachIndexed { i, (q, ok) ->
                val st = i * 260
                if (el < st) return@forEachIndexed
                val pr = min(1f, (el - st) / 230)
                arc(o, prev, q, r, cx, cy, col(if (ok) 0x50a0ff else 0xff785a, .85f * fade), if (big) 1.8f else 1.1f, pr)
                if (pr >= 1) proj(q.la, q.lo, r, cx, cy, .012f).let { p ->
                    val fl = max(0f, 1 - (el - st - 230) / 500)
                    if (p[2] > .02f) o.dot(p[0], p[1], (if (big) 3.4f else 2.2f) + fl * if (big) 4f else 2.4f, col(if (ok) 0xc8f5ff else 0xff9678, fade * if (ok) .55f + .45f * fl else .7f))
                }
                prev = q
            }
        }
        val p = proj(home.la, home.lo, r, cx, cy, .015f)
        if (p[2] > .02f) {
            own(o, u, p[0], p[1], now, big)
            if (big) found.add(Hit(p[0], p[1], 'm'))
        }
    }

    /** Runder Ausschnitt mit dunklem Grund für die kleine Anzeige */
    private fun disc(o: Pen, u: Hue, w: Float, h: Float, body: (Float, Float, Float) -> Unit) {
        val cx = w / 2
        val cy = h / 2
        val r = min(w, h) / 2 - 1
        o.c.save()
        o.c.clipPath(Path().apply { addCircle(cx, cy, r, Path.Direction.CW) })
        o.glow(cx, cy, r, intArrayOf(col(u.g0, .96f), col(u.g1, .96f)), floatArrayOf(0f, 1f))
        body(cx, cy, r)
        o.c.restore()
    }

    private fun map(o: Pen, u: Hue, w: Float, h: Float, big: Boolean, now: Long) {
        val home = me ?: return
        if (!big) return disc(o, u, w, h) { _, _, _ ->
            val x = { lo: Float -> (lo + 180) / 360 * w }
            val y = { la: Float -> h * .5f - (la - 12) / 150 * h * 1.1f }
            land.filter { it.kind == 'l' }.forEach { o.path(outline(it, x, y), col(u.d, .75f)) }
            g.forEach { o.dot(x(it.lo), y(it.la), .9f, col(u.h, .85f)) }
            o.dot(x(home.lo), y(home.la), 3.2f * (1 + .18f * sin(now / 500f % 6283f)), col(u.h, .35f))
            o.dot(x(home.lo), y(home.la), 1.8f, -1)
        }
        val s = (w - 8) / 360 * mz
        val x = { lo: Float -> w / 2 + (lo - mlo) * s }
        val y = { la: Float -> h / 2 - (la - mla) * s }
        o.c.save()
        o.c.clipPath(Path().apply { addRoundRect(RectF(0f, 0f, w, h), 14f, 14f, Path.Direction.CW) })
        o.c.drawColor(0xff08141e.toInt())
        for (lo in -180..180 step 30) o.line(x(lo.toFloat()), 0f, x(lo.toFloat()), h, col(0x78bed2, .08f), 1f)
        for (la in -60..60 step 30) o.line(0f, y(la.toFloat()), w, y(la.toFloat()), col(0x78bed2, .08f), 1f)
        land.filter { it.kind == 'l' }.forEach { val q = outline(it, x, y); o.path(q, col(0x2c6470, .55f)); o.path(q, col(0x82d2dc, .5f), 1f) }
        g.forEachIndexed { i, q ->
            val a = x(q.lo)
            val b = y(q.la)
            if (a < -8 || a > w + 8 || b < -8 || b > h + 8) return@forEachIndexed
            o.dot(a, b, 2.2f + min(2f, mz * .15f), col(0x96fff0, .5f + .45f * (.6f + .4f * sin(now / 900f % 6283f + i * 1.7f))))
            found.add(Hit(a, b, 'g', q))
        }
        paths(o, now, x(home.lo), y(home.la)) { floatArrayOf(x(it.lo), y(it.la)) }
        own(o, u, x(home.lo), y(home.la), now, true)
        found.add(Hit(x(home.lo), y(home.la), 'm'))
        o.text("×" + num(mz.toDouble(), 1), w - 10, h - 10, 11f, col(0xb4c8d2, .7f), Paint.Align.RIGHT)
        o.c.restore()
    }

    /** Suchpfade und einzelne Anfragen als Bögen auf einer flachen Ansicht */
    private fun paths(o: Pen, now: Long, mx: Float, my: Float, at: (P) -> FloatArray) {
        val bow = { a: FloatArray, b: FloatArray, t: Float ->
            val s = if (b[0] < a[0]) -1 else 1
            val cx = (a[0] + b[0]) / 2 + (b[1] - a[1]) * .15f * s
            val cy = (a[1] + b[1]) / 2 - (b[0] - a[0]) * .15f * s
            val v = 1 - t
            floatArrayOf(v * v * a[0] + 2 * v * t * cx + t * t * b[0], v * v * a[1] + 2 * v * t * cy + t * t * b[1])
        }
        val home = floatArrayOf(mx, my)
        trips.forEach { (t0, q, inn) ->
            val k = (now - t0) / 1100f
            if (k < 0 || k > 1) return@forEach
            val p = bow(if (inn) at(q) else home, if (inn) home else at(q), k)
            o.dot(p[0], p[1], 2.2f, col(if (inn) 0x78d7ff else 0xffb95a, 1 - k * .6f))
        }
        traces.forEach { a ->
            val el = (now - a.t0).toFloat()
            val fade = (1 - (el - a.g.size * 260) / 1800).coerceIn(0f, 1f)
            var prev = home
            a.g.forEachIndexed { i, (q, ok) ->
                val st = i * 260
                if (el < st) return@forEachIndexed
                val pr = min(1f, (el - st) / 230)
                val e = at(q)
                val path = Path()
                for (k in 0..10) bow(prev, e, pr * k / 10).let { if (k == 0) path.moveTo(it[0], it[1]) else path.lineTo(it[0], it[1]) }
                o.path(path, col(if (ok) 0x50a0ff else 0xff785a, .8f * fade), 1.5f)
                if (pr >= 1) o.dot(e[0], e[1], 3 + max(0f, 1 - (el - st - 230) / 500) * 4, col(if (ok) 0xc8f5ff else 0xff9678, fade * .7f))
                prev = e
            }
        }
    }

    fun km(a: P, b: P): Float {
        val dp = (b.la - a.la) * RAD
        val dl = (b.lo - a.lo) * RAD
        val x = sin(dp / 2).pow(2) + cos(a.la * RAD) * cos(b.la * RAD) * sin(dl / 2).pow(2)
        return 12742 * asin(min(1f, sqrt(x)))
    }

    private fun hp(a: Float, b: Float): Float = (sin(a * 12.9898 + b * 78.233) * 43758.5453).let { (it - kotlin.math.floor(it)).toFloat() }

    private fun radar(o: Pen, u: Hue, w: Float, h: Float, big: Boolean, now: Long) {
        val home = me
        if (!big) return disc(o, u, w, h) { cx, cy, r ->
            floatArrayOf(.33f, .66f, .97f).forEach { o.ring(cx, cy, r * it, col(u.a, .35f), 1f) }
            sweep(o, u, cx, cy, r, now % 2600 / 2600f * 360, .55f)
            if (home != null && ll) g.forEach { q ->
                val dx = (q.lo - home.lo) * cos(home.la * RAD)
                val dy = home.la - q.la
                val a = atan2(dy, dx)
                val d = r * .95f * sqrt(min(1f, hypot(dx, dy) / 120))
                o.dot(cx + d * cos(a), cy + d * sin(a), .9f, col(u.h, .85f))
            } else nodes.forEach { q -> val a = (q - self) * 2 * PI.toFloat() - PI.toFloat() / 2; o.dot(cx + r * .9f * cos(a), cy + r * .9f * sin(a), .9f, col(u.h, .8f)) }
            o.dot(cx, cy, 1.8f, -1)
        }
        val cx = w / 2
        val cy = h / 2
        val r = w / 2 - 20
        val real = home != null && ll
        o.glow(cx, cy, r, intArrayOf(0xff0b2731.toInt(), 0xff07121b.toInt()), floatArrayOf(0f, 1f))
        if (real) listOf(500 to "500 km", 2000 to "2.000 km", 6000 to "6.000 km", 12000 to "12.000 km").forEach { (k, s) ->
            val q = r * sqrt(k / 20015f)
            o.ring(cx, cy, q, col(0x3c96a0, .28f), 1f)
            o.text(s, cx + 3, cy - q + 11, 10f, col(0x78a0af, .8f))
        } else {
            floatArrayOf(.25f, .5f, .75f, 1f).forEach { o.ring(cx, cy, r * it.pow(.7f), col(0x3c96a0, .28f), 1f) }
            o.text(tr("nah"), cx + 3, cy - r * .18f, 10f, col(0x78a0af, .8f))
            o.text(tr("fern"), cx + 3, cy - r + 11, 10f, col(0x78a0af, .8f))
        }
        o.line(cx - r, cy, cx + r, cy, col(0x3c96a0, .18f), 1f)
        o.line(cx, cy - r, cx, cy + r, col(0x3c96a0, .18f), 1f)
        if (real) {
            val c = col(0x96bec8, .75f)
            o.text("N", cx, cy - r - 5, 11f, c, Paint.Align.CENTER, true)
            o.text("S", cx, cy + r + 13, 11f, c, Paint.Align.CENTER, true)
            o.text(if (german) "O" else "E", cx + r + 5, cy + 4, 11f, c, Paint.Align.LEFT, true)
            o.text("W", cx - r - 5, cy + 4, 11f, c, Paint.Align.RIGHT, true)
        }
        val deg = now % 5000 / 5000f * 360 - 90
        sweep(o, u, cx, cy, r, deg, .4f)
        val sw = deg * RAD
        o.line(cx, cy, cx + cos(sw) * r, cy + sin(sw) * r, col(u.a, .6f), 1.2f)
        val put = { i: Int, d: Float, th: Float, q: P?, pos: Float ->
            val x = cx + sin(th) * d
            val y = cy - cos(th) * d
            var df = (sw - atan2(y - cy, x - cx)) % (2 * PI.toFloat())
            if (df < 0) df += 2 * PI.toFloat()
            val lit = if (df < 1.4f) 1 - df / 1.4f else 0f
            o.dot(x, y, 2.3f + lit * 2.2f, col(0x78f0e1, .4f + .3f * (.55f + .45f * sin(now / 900f % 6283f + i * 1.7f)) + .55f * lit))
            found.add(if (q != null) Hit(x, y, 'g', q) else Hit(x, y, 'r', pos = pos))
        }
        if (real && home != null) g.forEachIndexed { i, q ->
            val l = (q.lo - home.lo) * RAD
            val th = atan2(sin(l) * cos(q.la * RAD), cos(home.la * RAD) * sin(q.la * RAD) - sin(home.la * RAD) * cos(q.la * RAD) * cos(l))
            put(i, r * sqrt(min(1f, km(home, q) / 20015)), th, q, 0f)
        } else nodes.forEachIndexed { i, q ->
            val x = abs(q - self).let { min(it, 1 - it) * 2 }
            put(i, r * x.pow(.7f), hp(q * 100, 7f) * 6.283f, null, q)
        }
        own(o, u, cx, cy, now, true, label = false)
        found.add(Hit(cx, cy, 'm'))
    }

    private fun sweep(o: Pen, u: Hue, cx: Float, cy: Float, r: Float, deg: Float, a: Float) {
        o.c.save()
        o.c.rotate(deg, cx, cy)
        o.p.style = Paint.Style.FILL
        o.p.color = -1
        o.p.shader = SweepGradient(cx, cy, intArrayOf(col(u.a, 0f), col(u.a, 0f), col(u.a, a)), floatArrayOf(0f, .82f, 1f))
        o.c.drawCircle(cx, cy, r, o.p)
        o.p.shader = null
        o.c.restore()
    }

    private class Net(val sig: String, val pt: List<Triple<Float, Float, Hit>>, val ed: List<Pair<Int, Int>>, val at: (P) -> FloatArray)

    private var sky: Net? = null
    private val backdrop by lazy { Random(11).let { r -> List(90) { floatArrayOf(r.nextFloat(), r.nextFloat(), .4f + r.nextFloat() * .7f) } } }

    /** Sterne und ihre Verbindungen zu den nächsten Nachbarn, neu nur bei neuen Kontakten */
    private fun constellation(): Net {
        val home = me
        val real = home != null && ll
        val sig = if (real) "g${g.size}${g.firstOrNull()?.la}${g.lastOrNull()?.lo}" else "r${nodes.size}${nodes.firstOrNull()}$self"
        sky?.takeIf { it.sig == sig }?.let { return it }
        val at: (P) -> FloatArray
        val pt: List<Triple<Float, Float, Hit>>
        if (real && home != null) {
            val lo = (g.map { it.lo } + home.lo).sorted()
            val la = (g.map { it.la } + home.la).sorted()
            val pc = { l: List<Float>, k: Float -> l[((l.size - 1) * k).roundToInt()] }
            var x0 = pc(lo, .03f)
            var x1 = pc(lo, .97f)
            var y0 = pc(la, .03f)
            var y1 = pc(la, .97f)
            if (x1 - x0 < 24) ((x0 + x1) / 2).let { x0 = it - 12; x1 = it + 12 }
            if (y1 - y0 < 14) ((y0 + y1) / 2).let { y0 = it - 7; y1 = it + 7 }
            at = { q -> floatArrayOf(((q.lo - x0) / (x1 - x0) * .88f + .06f).coerceIn(.03f, .97f), (1 - ((q.la - y0) / (y1 - y0) * .88f + .06f)).coerceIn(.03f, .97f)) }
            pt = g.take(400).map { q -> at(q).let { Triple(it[0], it[1], Hit(0f, 0f, 'g', q)) } }
        } else {
            at = { floatArrayOf(.5f, .5f) }
            pt = nodes.take(400).map { q -> Triple(.06f + .88f * ((q - self + 1.5f) % 1f), .1f + .8f * hp(q * 100, 3f), Hit(0f, 0f, 'r', pos = q)) }
        }
        val ed = HashSet<Pair<Int, Int>>()
        pt.forEachIndexed { i, a ->
            var b0 = -1
            var b1 = -1
            var d0 = 9f
            var d1 = 9f
            pt.forEachIndexed { k, b ->
                if (k == i) return@forEachIndexed
                val d = (a.first - b.first) * (a.first - b.first) + (a.second - b.second) * (a.second - b.second)
                if (d < d0) { b1 = b0; d1 = d0; b0 = k; d0 = d } else if (d < d1) { b1 = k; d1 = d }
            }
            for (k in intArrayOf(b0, b1)) if (k >= 0) ed.add(min(i, k) to max(i, k))
        }
        return Net(sig, pt, ed.toList(), at).also { sky = it }
    }

    private fun stars(o: Pen, u: Hue, w: Float, h: Float, big: Boolean, now: Long) {
        val n = constellation()
        if (!big) return disc(o, u, w, h) { _, _, _ ->
            backdrop.forEach { o.dot(it[0] * w, it[1] * h, min(.8f, it[2]), col(u.h, .3f)) }
            n.ed.forEach { (i, k) -> o.line(n.pt[i].first * w, n.pt[i].second * h, n.pt[k].first * w, n.pt[k].second * h, col(u.a, .35f), .8f) }
            n.pt.forEachIndexed { i, q -> o.dot(q.first * w, q.second * h, 1.1f + i % 3 * .4f, col(u.h, .6f + .4f * (.6f + .4f * sin(now / 800f % 6283f + i * 1.9f)))) }
        }
        o.c.save()
        o.c.clipPath(Path().apply { addRoundRect(RectF(0f, 0f, w, h), 14f, 14f, Path.Direction.CW) })
        o.c.drawColor(0xff070f16.toInt())
        backdrop.forEachIndexed { i, s -> o.dot(s[0] * w, s[1] * h, s[2], col(0x96b4c8, .25f + .25f * sin(now / 1400f % 6283f + i))) }
        n.ed.forEach { (i, k) -> o.line(n.pt[i].first * w, n.pt[i].second * h, n.pt[k].first * w, n.pt[k].second * h, col(u.a, .25f), 1f) }
        n.pt.forEachIndexed { i, q ->
            val x = q.first * w
            val y = q.second * h
            val t = .6f + .4f * sin(now / 800f % 6283f + i * 1.9f)
            val r = 1.8f + i % 5 * .5f
            o.glow(x, y, r * 4, intArrayOf(col(0xbefff5, .5f * t), col(0xbefff5, 0f)), floatArrayOf(0f, 1f))
            o.dot(x, y, r, col(0xd7fffa, .65f + .35f * t))
            found.add(Hit(x, y, q.third.kind, q.third.p, q.third.pos))
        }
        val m = me?.let { n.at(it) } ?: floatArrayOf(.5f, .5f)
        if (geo) paths(o, now, m[0] * w, m[1] * h) { q -> n.at(q).let { floatArrayOf(it[0] * w, it[1] * h) } }
        own(o, u, m[0] * w, m[1] * h, now, true)
        found.add(Hit(m[0] * w, m[1] * h, 'm'))
        o.c.restore()
    }

    private class Reg(val name: String, val x0: Int, val x1: Int, val y0: Int, val y1: Int)

    private val REG = listOf(Reg("Europa", -25, 45, 35, 72), Reg("Nordamerika", -170, -50, 12, 75), Reg("Südamerika", -85, -33, -57, 12), Reg("Afrika", -20, 52, -36, 35), Reg("Asien", 45, 180, -12, 75), Reg("Ozeanien", 110, 180, -50, -12))
    fun reg(q: P): String = REG.firstOrNull { q.lo >= it.x0 && q.lo <= it.x1 && q.la >= it.y0 && q.la <= it.y1 }?.name ?: "Andere"
    fun regions(): List<Pair<String, Int>> = g.groupingBy { reg(it) }.eachCount().toList().sortedByDescending { it.second }

    private fun flow(o: Pen, u: Hue, w: Float, h: Float, big: Boolean, now: Long) {
        if (!big) return disc(o, u, w, h) { cx, cy, r ->
            val n = min(14, g.size)
            for (i in 0 until n) {
                val a = i * 2.399f % 6.283f
                val q = r * (.55f + .4f * (i * 7 % 5) / 5)
                val x = cx + q * cos(a)
                val y = cy + q * sin(a)
                val t = (now % 1800000 / 1800f + i * .137f) % 1f
                o.line(x, y, cx, cy, col(0x3caab4, .18f), .7f)
                o.dot(x + (cx - x) * t, y + (cy - y) * t, 1f, col(u.h, .9f - .6f * t))
            }
            o.dot(cx, cy, 2.2f * (1 + .18f * sin(now / 500f % 6283f)), -1)
        }
        val rows = regions()
        val tot = max(1, rows.sumOf { it.second })
        val gap = 10f
        val top = 34f
        val room = max(60f, h - 34 - top - gap * max(0, rows.size - 1))
        val lx = (w * .31f).roundToInt().toFloat()
        val rx = w - 44
        val bw = 10f
        var hs = rows.map { max(20f, it.second.toFloat() / tot * room) }
        val sc = if (hs.sum() > room) room / hs.sum() else 1f
        hs = hs.map { it * sc }
        val sh = hs.sum()
        val mh = min(h - 120, max(sh, 120f))
        val my = (h - mh) / 2
        var y = top + (room - sh) / 2
        var ty = my
        val mid = (lx + bw + rx) / 2
        rows.forEachIndexed { i, (n, v) ->
            val rh = hs[i]
            val th = rh / sh * mh
            val on = sel?.reg == n
            o.p.style = Paint.Style.FILL
            o.p.color = -1
            o.p.shader = LinearGradient(lx, 0f, rx, 0f, col(u.a, if (on) .6f else .34f), col(u.b, if (on) .6f else .34f), Shader.TileMode.CLAMP)
            o.c.drawPath(Path().apply { moveTo(lx + bw, y); cubicTo(mid, y, mid, ty, rx, ty); lineTo(rx, ty + th); cubicTo(mid, ty + th, mid, y + rh, lx + bw, y + rh); close() }, o.p)
            o.p.shader = null
            o.p.color = col(u.a, 1f)
            o.c.drawRect(lx, y, lx + bw, y + rh, o.p)
            val c = y + rh / 2
            o.text(tr(n), lx - 8, c + if (rh > 26) 0 else 4, 12f, 0xffdcebf2.toInt(), Paint.Align.RIGHT, true)
            if (rh >= 26) o.text("$v · ${Math.round(100f * v / tot)} %", lx - 8, c + 14, 11f, 0xe696aab6.toInt(), Paint.Align.RIGHT)
            // Lichtpunkt auf dem Band
            val t = (now % 2400000 / 2400f + i * .21f) % 1f
            val v1 = 1 - t
            val bx = v1 * v1 * v1 * (lx + bw) + 3 * v1 * v1 * t * mid + 3 * v1 * t * t * mid + t * t * t * rx
            val by = (v1 * v1 * v1 + 3 * v1 * v1 * t) * c + (3 * v1 * t * t + t * t * t) * (ty + th / 2)
            if (Prefs.anim != "aus") o.dot(bx, by, 2.2f, col(u.h, .9f - .5f * t))
            found.add(Hit(lx, c, 'f', reg = n, n = v, box = RectF(4f, y, lx + bw, y + rh)))
            y += rh + gap
            ty += th
        }
        o.p.color = col(u.b, 1f)
        o.c.drawRect(rx, my, rx + bw, my + mh, o.p)
        o.text(tr("dein Node"), rx + bw, my - 8, 12f, 0xf2dcebf2.toInt(), Paint.Align.RIGHT, true)
        o.text(tr("Breite = Anzahl Kontakte"), 12f, 18f, 11f, 0xd996aab6.toInt())
        found.add(Hit(rx, my + mh / 2, 'm', box = RectF(rx - 6, my, rx + bw + 6, my + mh)))
    }

    private fun mark(o: Pen, w: Float, now: Long) {
        val s = sel ?: return
        val it = found.firstOrNull { key(it) == key(s) } ?: return
        val c = col(0xffffff, .55f + .4f * (.5f + .5f * sin(now / 260f % 6283f)))
        val b = it.box
        if (b != null) {
            o.p.style = Paint.Style.STROKE
            o.p.strokeWidth = 1.6f
            o.p.color = c
            o.c.drawRect(b, o.p)
        } else o.ring(it.x, it.y, 8.5f, c, 1.6f)
        if (it.x.isNaN() || w <= 0) return
    }

    /** Was ist an dieser Stelle? Nächster Punkt im Umkreis eines Fingers. */
    fun touch(x: Float, y: Float) {
        sel = hits.firstOrNull { it.box?.contains(x, y) == true } ?: hits.filter { it.box == null }.minByOrNull { hypot(it.x - x, it.y - y) }?.takeIf { hypot(it.x - x, it.y - y) < 34 }
    }

    fun say(): String {
        val s = sel ?: return ""
        val e = !german
        val home = me
        val at = { q: P -> num(abs(q.la).toDouble(), 1) + (if (q.la >= 0) "° N, " else "° S, ") + num(abs(q.lo).toDouble(), 1) + if (q.lo >= 0) (if (e) "° E" else "° O") else "° W" }
        val cts = { n: Int -> "$n " + if (e) (if (n == 1) "contact" else "contacts") else if (n == 1) "Kontakt" else "Kontakte" }
        return when (s.kind) {
            'm' -> (if (e) "Your node" else "Dein Node") + (home?.let { " · " + tr(reg(it)) + " · ca. " + at(it) } ?: "") + " · " + cts(if (g.isEmpty()) nodes.size else g.size)
            'g' -> s.p!!.let { q ->
                val n = g.count { km(q, it) <= 250 }
                "Node · " + tr(reg(q)) + " · ca. " + at(q) + " · " + cts(n) + (if (e) " within 250 km" else " im Umkreis von 250 km") + (home?.let { " · ca. " + nf(km(it, q).roundToInt()) + if (e) " km from you" else " km von dir" } ?: "")
            }
            'f' -> tr(s.reg) + " · " + cts(s.n)
            else -> {
                val d = abs(s.pos - self).let { min(it, 1 - it) * 200 }
                if (e) "Contact on the ID ring · distance to you about ${d.roundToInt()} % of the ring. The ring only shows the ID position." else "Kontakt auf dem ID-Ring · Abstand zu dir ca. ${d.roundToInt()} % des Rings. Der Ring zeigt nur die ID-Position."
            }
        }
    }
}
