package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.graphics.Typeface
import androidx.core.content.res.ResourcesCompat
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** Ein Untertitel: Anfang und Ende in Sekunden im fertigen Video. */
data class Sub(val a: Double, val b: Double, val text: String)

/** Was auf das Video gezeichnet wird. Maße beziehen sich wie im Web-Studio auf 720 Pixel kurze Seite. */
data class ArtSpec(
    val frame: String = "", val frameColor: Int = Color.WHITE,
    val text: String = "", val font: String = "anton", val size: Float = 90f, val color: Int = Color.WHITE, val style: String = "out",
    val ax: String = "center", val ay: String = "bottom", val secs: Int = 0,
    val logo: Bitmap? = null, val logoPos: String = "tr", val logoSize: Float = .14f,
    val subs: List<Sub> = emptyList(), val subSize: Float = 46f, val subStyle: String = "box", val subColor: Int = Color.WHITE,
) {
    val empty: Boolean get() = frame.isEmpty() && text.isBlank() && logo == null && subs.isEmpty()
    fun showText(t: Double) = text.isNotBlank() && (secs == 0 || t < secs)
    fun subAt(t: Double) = subs.indexOfFirst { t >= it.a - .02 && t < it.b }

    /** Ändert sich nur, wenn sich das Bild ändert. */
    fun key(t: Double) = (if (showText(t)) "t" else "-") + subAt(t)
}

/** Zeichenteil des Studios: Schriften, Farbfilter, Rahmen und Text. Dieselben Werte wie ui/js/creator/24a-studio-grafik-v1.js. */
object Art {
    val FONTS = listOf(
        "std" to "Standard", "anton" to "Anton", "bebas" to "Bebas Neue", "bangers" to "Bangers", "marker" to "Permanent Marker",
        "pacifico" to "Pacifico", "playfair" to "Playfair Display", "mono" to "Mono",
    )
    val FRAMES = listOf(
        "" to "Keiner", "line" to "Schlicht", "double" to "Doppelt", "round" to "Rund", "corner" to "Ecken", "shade" to "Schatten unten",
        "cine" to "Kino", "film" to "Filmstreifen", "polaroid" to "Polaroid", "neon" to "Neon", "tape" to "Klebestreifen",
    )
    val STYLES = listOf("out" to "Umriss", "box" to "Kasten", "shadow" to "Schatten", "glow" to "Leuchten", "plain" to "Schlicht")
    val COLORS = listOf(0xffffffff, 0xffffd84d, 0xff5be08c, 0xff6cc5ff, 0xffff6b5e, 0xffc792ff, 0xff111111).map { it.toInt() }

    class Look(val key: String, val name: String, val m: FloatArray, val c: FloatArray, val dark: Boolean)

    private val ID = floatArrayOf(0f, .25f, .5f, .75f, 1f)
    private fun sat(s: Float): FloatArray {
        val r = .2126f * (1 - s)
        val g = .7152f * (1 - s)
        val b = .0722f * (1 - s)
        return floatArrayOf(r + s, g, b, r, g + s, b, r, g, b + s)
    }

    val LOOKS = listOf(
        Look("", "Original", floatArrayOf(1f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 1f), ID, false),
        Look("vivid", "Kräftig", sat(1.35f), floatArrayOf(0f, .21f, .5f, .8f, 1f), false),
        Look("pop", "Bunt", sat(1.8f), floatArrayOf(0f, .22f, .53f, .83f, 1f), false),
        Look("warm", "Warm", floatArrayOf(1.08f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, .86f), ID, false),
        Look("cool", "Kühl", floatArrayOf(.88f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 1.1f), ID, false),
        Look("film", "Film", sat(.75f), floatArrayOf(.08f, .29f, .51f, .72f, .92f), false),
        Look("sepia", "Sepia", floatArrayOf(.393f, .769f, .189f, .349f, .686f, .168f, .272f, .534f, .131f), ID, false),
        Look("bw", "Schwarzweiß", sat(0f), floatArrayOf(0f, .22f, .5f, .79f, 1f), false),
        Look("drama", "Dramatisch", sat(.8f), floatArrayOf(0f, .16f, .5f, .84f, 1f), true),
        Look("noir", "Noir", sat(0f), floatArrayOf(0f, .1f, .45f, .85f, 1f), true),
    )

    fun look(k: String): Look = LOOKS.firstOrNull { it.key == k } ?: LOOKS[0]

    private lateinit var app: Context
    private val faces = HashMap<String, Typeface>()

    fun init(c: Context) {
        app = c.applicationContext
    }

    fun face(k: String): Typeface = faces.getOrPut(k) {
        val id = when (k) {
            "anton" -> R.font.anton
            "bebas" -> R.font.bebas
            "bangers" -> R.font.bangers
            "marker" -> R.font.marker
            "pacifico" -> R.font.pacifico
            "playfair" -> R.font.playfair
            "mono" -> 0
            else -> R.font.jakarta_700
        }
        if (id == 0) Typeface.create(Typeface.MONOSPACE, Typeface.BOLD) else ResourcesCompat.getFont(app, id) ?: Typeface.DEFAULT_BOLD
    }

    /** Farbfilter auf ein kleines Bild rechnen (für die Vorschau-Kacheln). */
    fun tint(src: Bitmap, l: Look): Bitmap {
        val w = src.width
        val h = src.height
        val px = IntArray(w * h)
        src.getPixels(px, 0, w, 0, 0, w, h)
        val lut = IntArray(256) { i ->
            val x = i / 255f * 4
            val j = min(3, x.toInt())
            (255 * (l.c[j] + (l.c[j + 1] - l.c[j]) * (x - j))).roundToInt().coerceIn(0, 255)
        }
        val m = l.m
        for (i in px.indices) {
            val r = px[i] shr 16 and 255
            val g = px[i] shr 8 and 255
            val b = px[i] and 255
            val q = { a: Float -> lut[a.toInt().coerceIn(0, 255)] }
            px[i] = Color.rgb(q(r * m[0] + g * m[1] + b * m[2] + .5f), q(r * m[3] + g * m[4] + b * m[5] + .5f), q(r * m[6] + g * m[7] + b * m[8] + .5f))
        }
        val o = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        o.setPixels(px, 0, w, 0, 0, w, h)
        if (l.dark) {
            val p = Paint()
            p.shader = RadialGradient(
                w / 2f, h / 2f, hypot(w.toFloat(), h.toFloat()) / 2, intArrayOf(0, 0, Color.argb(158, 0, 0, 0)),
                floatArrayOf(0f, min(w, h) * .3f / (hypot(w.toFloat(), h.toFloat()) / 2), 1f), Shader.TileMode.CLAMP,
            )
            Canvas(o).drawRect(0f, 0f, w.toFloat(), h.toFloat(), p)
        }
        return o
    }

    fun picture(w: Int, h: Int, s: ArtSpec, t: Double): Bitmap {
        val b = Bitmap.createBitmap(max(1, w), max(1, h), Bitmap.Config.ARGB_8888)
        val c = Canvas(b)
        val fw = w.toFloat()
        val fh = h.toFloat()
        frame(c, fw, fh, s.frame, s.frameColor)
        s.logo?.let { logo(c, fw, fh, it, s) }
        if (s.showText(t)) text(c, fw, fh, s.text, s.font, s.size, s.color, s.style, s.ax, s.ay)
        s.subs.getOrNull(s.subAt(t))?.let { text(c, fw, fh, it.text, "std", s.subSize, s.subColor, s.subStyle, "center", "bottom") }
        return b
    }

    private fun logo(c: Canvas, w: Float, h: Float, i: Bitmap, s: ArtSpec) {
        val u = min(w, h)
        val f = u * s.logoSize / max(i.width, i.height) * 1.4f
        val a = i.width * f
        val b = i.height * f
        val d = u * .045f
        val x = if (s.logoPos[1] == 'r') w - a - d else d
        val y = if (s.logoPos[0] == 't') d else h - b - d
        c.drawBitmap(i, null, RectF(x, y, x + a, y + b), Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG).apply { alpha = 235 })
    }

    fun frame(c: Canvas, w: Float, h: Float, k: String, col: Int) {
        if (k.isEmpty()) return
        val u = min(w, h) / 720
        val p = Paint(Paint.ANTI_ALIAS_FLAG)
        p.color = col
        fun box(d: Float, lw: Float) {
            p.style = Paint.Style.STROKE
            p.strokeWidth = lw * u
            c.drawRect(d * u, d * u, w - d * u, h - d * u, p)
        }
        fun fill(x: Float, y: Float, a: Float, b: Float, color: Int) {
            p.style = Paint.Style.FILL
            p.color = color
            c.drawRect(x, y, x + a, y + b, p)
        }
        when (k) {
            "line" -> box(8f, 16f)
            "double" -> {
                box(10f, 8f)
                box(28f, 5f)
            }
            "round" -> {
                val path = Path().apply {
                    fillType = Path.FillType.EVEN_ODD
                    addRect(0f, 0f, w, h, Path.Direction.CW)
                    addRoundRect(RectF(20 * u, 20 * u, w - 20 * u, h - 20 * u), 70 * u, 70 * u, Path.Direction.CW)
                }
                p.style = Paint.Style.FILL
                c.drawPath(path, p)
            }
            "corner" -> {
                val d = 34 * u
                val l = 130 * u
                p.style = Paint.Style.STROKE
                p.strokeWidth = 12 * u
                p.strokeCap = Paint.Cap.SQUARE
                for ((x, y, s) in listOf(Triple(d, d, 1f to 1f), Triple(w - d, d, -1f to 1f), Triple(d, h - d, 1f to -1f), Triple(w - d, h - d, -1f to -1f))) {
                    c.drawPath(Path().apply {
                        moveTo(x + s.first * l, y)
                        lineTo(x, y)
                        lineTo(x, y + s.second * l)
                    }, p)
                }
            }
            "shade" -> {
                p.shader = LinearGradient(0f, h * .4f, 0f, h, Color.TRANSPARENT, Color.argb(217, 0, 0, 0), Shader.TileMode.CLAMP)
                c.drawRect(0f, h * .4f, w, h, p)
            }
            "cine" -> {
                fill(0f, 0f, w, h * .115f, Color.BLACK)
                fill(0f, h - h * .115f, w, h * .115f, Color.BLACK)
            }
            "film" -> {
                val b = 76 * u
                fill(0f, 0f, w, b, 0xff0b0b0b.toInt())
                fill(0f, h - b, w, b, 0xff0b0b0b.toInt())
                p.color = 0xfff3f0e6.toInt()
                val n = max(4, (w / (80 * u)).roundToInt())
                val s = w / n
                for (i in 0 until n) for (y in listOf(17 * u, h - b + 17 * u)) c.drawRoundRect(RectF(i * s + s * .24f, y, i * s + s * .76f, y + 42 * u), 8 * u, 8 * u, p)
            }
            "polaroid" -> {
                val v = 0xfff7f5ef.toInt()
                fill(0f, 0f, w, 30 * u, v)
                fill(0f, 0f, 30 * u, h, v)
                fill(w - 30 * u, 0f, 30 * u, h, v)
                fill(0f, h - 120 * u, w, 120 * u, v)
            }
            "neon" -> {
                val r = RectF(30 * u, 30 * u, w - 30 * u, h - 30 * u)
                p.style = Paint.Style.STROKE
                p.strokeWidth = 7 * u
                for (b in listOf(46f, 24f, 12f)) {
                    p.setShadowLayer(b * u * .87f, 0f, 0f, col)
                    c.drawRoundRect(r, 36 * u, 36 * u, p)
                }
                p.clearShadowLayer()
                p.color = Color.argb(230, 255, 255, 255)
                p.strokeWidth = 2.5f * u
                c.drawRoundRect(r, 36 * u, 36 * u, p)
            }
            "tape" -> {
                box(6f, 12f)
                p.style = Paint.Style.FILL
                p.color = 0xd1ead9a0.toInt()
                for ((x, y, a) in listOf(Triple(0f, 0f, -45f), Triple(w, 0f, 45f), Triple(0f, h, 45f), Triple(w, h, -45f))) {
                    c.save()
                    c.translate(x, y)
                    c.rotate(a)
                    c.drawRect(-130 * u, -32 * u, 130 * u, 32 * u, p)
                    c.restore()
                }
            }
        }
    }

    private fun wrap(p: Paint, text: String, w: Float): List<String> {
        val out = ArrayList<String>()
        for (l in text.split('\n')) {
            var cur = ""
            for (w0 in l.split(Regex("\\s+")).filter { it.isNotEmpty() }) {
                var word = w0
                val t = if (cur.isEmpty()) word else "$cur $word"
                if (p.measureText(t) <= w) {
                    cur = t
                    continue
                }
                if (cur.isNotEmpty()) out.add(cur)
                while (word.length > 1 && p.measureText(word) > w) {
                    var n = word.length - 1
                    while (n > 1 && p.measureText(word.substring(0, n)) > w) n--
                    out.add(word.substring(0, n))
                    word = word.substring(n)
                }
                cur = word
            }
            out.add(cur)
        }
        while (out.isNotEmpty() && out.last().isEmpty()) out.removeAt(out.size - 1)
        return out
    }

    fun text(c: Canvas, w: Float, h: Float, s: String, font: String, size: Float, color: Int, style: String, ax: String, ay: String) {
        if (s.isBlank()) return
        val u = min(w, h) / 720
        val sz = size * u
        val p = Paint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG)
        p.typeface = face(font)
        p.textSize = sz
        p.strokeJoin = Paint.Join.ROUND
        val pad = 56 * u
        val ls = wrap(p, s, w - 2 * pad)
        val lh = sz * 1.16f
        val th = ls.size * lh
        val y0 = (if (ay == "top") pad else if (ay == "bottom") h - pad - th else (h - th) / 2) + sz * .9f
        val dark = Color.red(color) < 48
        ls.forEachIndexed { i, l ->
            if (l.isEmpty()) return@forEachIndexed
            val tw = p.measureText(l)
            val x = if (ax == "left") pad else if (ax == "right") w - pad - tw else (w - tw) / 2
            val y = y0 + i * lh
            if (style == "box") {
                p.color = if (dark) Color.argb(217, 255, 255, 255) else Color.argb(173, 0, 0, 0)
                c.drawRect(x - 18 * u, y - sz * .92f, x + tw + 18 * u, y - sz * .92f + lh + 1, p)
            }
            if (style == "out") {
                p.style = Paint.Style.STROKE
                p.strokeWidth = max(4 * u, sz * .15f)
                p.color = if (dark) Color.WHITE else Color.BLACK
                c.drawText(l, x, y, p)
                p.style = Paint.Style.FILL
            }
            p.color = color
            if (style == "shadow") p.setShadowLayer(sz * .12f, sz * .06f, sz * .06f, Color.argb(217, 0, 0, 0))
            if (style == "glow") {
                for (b in listOf(.5f, .28f)) {
                    p.setShadowLayer(sz * b * .87f, 0f, 0f, color)
                    c.drawText(l, x, y, p)
                }
                p.clearShadowLayer()
                p.color = Color.WHITE
            }
            c.drawText(l, x, y, p)
            p.clearShadowLayer()
        }
    }

    /** SRT- oder VTT-Datei lesen, höchstens 400 Untertitel. */
    fun srt(t: String): List<Sub> {
        val time = Regex("(?:(\\d+):)?(\\d{1,2}):(\\d{1,2})(?:[.,](\\d{1,3}))?")
        fun sec(x: String): Double? = time.matchEntire(x.trim())?.let { m ->
            val (h, mi, s, f) = m.destructured
            (h.toDoubleOrNull() ?: 0.0) * 3600 + mi.toDouble() * 60 + s.toDouble() + (if (f.isEmpty()) 0.0 else "0.$f".toDouble())
        }
        return t.removePrefix("\uFEFF").replace("\r", "").split(Regex("\n[ \t]*\n")).mapNotNull { b ->
            val l = b.split('\n')
            val i = l.indexOfFirst { "-->" in it }
            if (i < 0) return@mapNotNull null
            val q = l[i].split("-->")
            val a = sec(q[0])
            val e = sec(q[1].trim().split(Regex("\\s+"))[0])
            val x = l.drop(i + 1).joinToString("\n").replace(Regex("<[^>]*>|\\{\\\\[^}]*\\}"), "").trim()
            if (a != null && e != null && e > a && x.isNotEmpty()) Sub(a, e, x.take(300)) else null
        }.take(400)
    }
}
