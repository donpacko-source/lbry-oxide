package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapShader
import android.graphics.Matrix
import android.graphics.PorterDuff
import android.graphics.PorterDuffColorFilter
import android.graphics.RectF
import android.graphics.Shader
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.graphics.asComposeColorFilter
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import kotlinx.coroutines.delay
import kotlin.math.PI
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin

/**
 * Das Logo als kleiner 3D-Block, Rechnung und Farben aus der Weboberfläche: Vorderseite, sechs farbige Kanten mit Licht und dahinter die
 * Strahlen. Die beiden Edelsteine sind dort ein 3D-Modell, hier liegen sie als 72 fertige Drehbilder bei.
 */
object LogoArt {
    private val V = arrayOf(0f to -95.75f, 87.5f to -17.65f, 87.5f to 17.65f, 0f to 95.75f, -87.5f to 17.65f, -87.5f to -17.65f)
    private const val DEEP = 14f

    /** Je Kante: Richtung nach außen und sieben Farben von einer Ecke zur nächsten */
    private val N = arrayOf(.666f to -.746f, 1f to 0f, .666f to .746f, -.666f to .746f, -1f to 0f, -.666f to -.746f)
    private val EDGE = arrayOf(
        "ff841bff7a196affe636cefe21d1ff1dc6ff94febe",
        "94febe94ffc898ffc78bfecd8bfecd93ffc888ffd7",
        "88ffd779fedd6afff74ef2ff3de6ff1bd0fe1ac6ff",
        "1ac6ff19c6ffff4bb4f524ffeb19ffe919ffffc520",
        "ffc520ffc71fffc71fffc71fffc71fffc71fffc222",
        "ffc222ffc620ffc623ffc71cffae1eff981bff841b",
    ).map(::colors)

    private fun colors(s: String) = s.chunked(6).map { Color(0xff000000L or it.toLong(16)) }

    private var face: Bitmap? = null
    private var rays: Bitmap? = null

    /** Je Kante der Farbverlauf als schmales Bild: Das zeichnet jede Grafikeinheit, auch schwache */
    private val STRIP by lazy {
        EDGE.map { l ->
            Bitmap.createBitmap(IntArray(65) { x ->
                val f = x / 64f * 6
                val i = f.toInt().coerceAtMost(5)
                lerp(l[i], l[i + 1], f - i).toArgb()
            }, 65, 1, Bitmap.Config.ARGB_8888)
        }
    }
    private val ink = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG or android.graphics.Paint.FILTER_BITMAP_FLAG)
    private val flat = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG)
    private val path = android.graphics.Path()
    private val box = RectF()

    private fun load(c: Context, id: Int): Bitmap = BitmapFactory.decodeResource(c.resources, id, BitmapFactory.Options().apply { inScaled = false })
    fun face(c: Context): Bitmap = face ?: load(c, R.drawable.logo_face).also { face = it }
    fun rays(c: Context): Bitmap = rays ?: load(c, R.drawable.logo_rays).also { rays = it }

    /** Beim Laden legt sich Rot über das Zeichen */
    private fun reddish(r: Float) = if (r < .01f) null else PorterDuffColorFilter(android.graphics.Color.argb((255 * .8f * r).toInt().coerceIn(0, 255), 218, 16, 10), PorterDuff.Mode.SRC_ATOP)

    /** Es ist immer nur das gerade gezeigte Drehbild im Speicher */
    private var gem: Pair<String, ImageBitmap>? = null

    fun gem(c: Context, style: String, angle: Float): ImageBitmap? {
        val k = (if (style == "gemb") "b" else "c") + "%02d".format(java.util.Locale.US, Math.floorMod((angle / 5f).roundToInt(), 72))
        gem?.let { if (it.first == k) return it.second }
        val b = try {
            c.assets.open("logo/$k.webp").use { BitmapFactory.decodeStream(it) }
        } catch (e: Exception) {
            null
        } ?: return null
        return b.asImageBitmap().also { gem = k to it }
    }

    /** Ohne Bewegung steht der Block leicht gedreht, damit man die Kante sieht. Die Edelsteine zeigen ihre Vorderseite. */
    val rest: Float get() = if (style == "klass") -32f else 0f
    val style: String get() = Prefs.get("lgst").takeIf { it == "gemc" || it == "gemb" } ?: "klass"

    /** Der Block, sz: Kantenlänge des Zeichens. shine: Leuchten der Kanten, red: 0 bis 1 */
    fun DrawScope.block(img: Bitmap, m: Offset, sz: Float, deg: Float, shine: Float, t: Float, red: Float = 0f) = drawIntoCanvas {
        val c = it.nativeCanvas
        val a = deg * PI.toFloat() / 180
        val ca = cos(a)
        val sa = sin(a)
        val k = sz / 205
        val tint = reddish(red)
        ink.colorFilter = tint
        flat.colorFilter = tint
        for (i in 0 until 6) {
            val (nx, ny) = N[i]
            val vx = nx * ca
            val vz = -nx * sa
            if (vz <= 0) continue
            val p = V[i]
            val q = V[(i + 1) % 6]
            // Beide Enden der Kante, jeweils vorn und hinten
            val px = m.x + p.first * ca * k
            val qx = m.x + q.first * ca * k
            val py = m.y + p.second * k
            val qy = m.y + q.second * k
            val d = DEEP * sa * k
            path.rewind()
            path.moveTo(px + d, py)
            path.lineTo(qx + d, qy)
            path.lineTo(qx - d, qy)
            path.lineTo(px - d, py)
            path.close()
            val glow = shine * (.85f + .15f * sin(t / .6f + i * 1.9f))
            if (glow > .02f) {
                flat.style = android.graphics.Paint.Style.STROKE
                flat.strokeJoin = android.graphics.Paint.Join.ROUND
                flat.color = EDGE[i][3].copy(alpha = min(1f, glow * .2f)).toArgb()
                for (w in GLOW) {
                    flat.strokeWidth = sz * w
                    c.drawPath(path, flat)
                }
            }
            flat.style = android.graphics.Paint.Style.FILL
            ink.shader = BitmapShader(STRIP[i], Shader.TileMode.CLAMP, Shader.TileMode.CLAMP).apply {
                setLocalMatrix(Matrix().apply {
                    setScale(hypot(qx - px, qy - py) / 65f, 1f)
                    postRotate(atan2(qy - py, qx - px) * 180 / PI.toFloat())
                    postTranslate(px + d, py)
                })
            }
            c.drawPath(path, ink)
            // Licht von links oben, dazu ein Glanzpunkt
            val lam = max(0f, vx * -.35f + ny * -.55f + vz * .76f)
            val sp = max(0f, (vx * -.175f + ny * -.275f + vz * .88f) / .9384f).pow(14)
            flat.color = android.graphics.Color.argb((255 * (.3f - .26f * lam)).toInt().coerceIn(0, 255), 0, 0, 0)
            c.drawPath(path, flat)
            flat.color = android.graphics.Color.argb((255 * min(.85f, sp * 1.1f)).toInt().coerceIn(0, 255), 255, 255, 255)
            c.drawPath(path, flat)
        }
        ink.shader = null
        // Vorder- oder Rückseite, je nachdem was gerade zu sehen ist. Hinten steht das Zeichen nicht spiegelverkehrt.
        val sg = if (ca >= 0) 1f else -1f
        val w = ca * sg * k
        if (w > .002f) {
            val x = m.x + sg * DEEP * sa * k - 93.6f * w
            val y = m.y - 95.75f * k
            box.set(x, y, x + 192 * w, y + 192 * k)
            c.drawBitmap(img, null, box, ink)
        }
        ink.colorFilter = null
        flat.colorFilter = null
    }

    private val GLOW = floatArrayOf(.24f, .12f)

    /** Strahlen rund um das Zeichen: ein Bild, das sich langsam dreht. g: 0 bis 2 */
    fun DrawScope.rays(img: Bitmap, m: Offset, sz: Float, g: Float, t: Float) {
        if (g <= .02f) return
        drawIntoCanvas {
            val c = it.nativeCanvas
            val h = sz * 1.1f
            box.set(m.x - h, m.y - h, m.x + h, m.y + h)
            c.save()
            c.rotate(t * .05f * 180 / PI.toFloat(), m.x, m.y)
            var left = g
            while (left > .02f) {
                ink.alpha = (255 * min(1f, left)).toInt()
                c.drawBitmap(img, null, box, ink)
                left -= 1f
            }
            ink.alpha = 255
            c.restore()
        }
    }

    /** Farbschein und Drehbild eines Edelsteins. shine: 0 bis 1, wandernder Glanz, darunter keiner */
    fun DrawScope.gem(img: ImageBitmap, m: Offset, sz: Float, g: Float, shine: Float, red: Float = 0f) {
        val fs = sz * 1.15f
        if (g > .02f) drawCircle(
            Brush.radialGradient(
                0f to Color(140, 110, 255).copy(alpha = min(1f, .34f * g)), .29f to Color(140, 110, 255).copy(alpha = min(1f, .34f * g)), .64f to Color(60, 160, 230).copy(alpha = min(1f, .12f * g)),
                1f to Color(60, 160, 230).copy(alpha = 0f), center = m, radius = fs * .62f,
            ),
            fs * .6f, m,
        )
        val o = IntOffset((m.x - fs / 2).roundToInt(), (m.y - fs / 2).roundToInt())
        val s = IntSize(fs.roundToInt(), fs.roundToInt())
        if (shine < 0) return drawImage(img, dstOffset = o, dstSize = s, colorFilter = reddish(red)?.asComposeColorFilter())
        val box = Rect(Offset(o.x.toFloat(), o.y.toFloat()), Size(fs, fs))
        drawContext.canvas.saveLayer(box, Paint())
        drawImage(img, dstOffset = o, dstSize = s)
        val k = -.5f + shine * 2
        val w = Color.White
        drawRect(
            Brush.linearGradient(listOf(w.copy(alpha = 0f), w.copy(alpha = .45f * sin(shine * PI.toFloat())), w.copy(alpha = 0f)), box.topLeft + Offset(fs * (k - .15f), fs * (k - .15f)), box.topLeft + Offset(fs * (k + .15f), fs * (k + .15f))),
            box.topLeft, box.size, blendMode = BlendMode.SrcAtop,
        )
        drawContext.canvas.restore()
    }
}

/** Alle Zeichen drehen sich im selben Takt wie das Logo oben. */
object Spin {
    val a = mutableFloatStateOf(0f)
    private var last = 0L

    /** secs: Dauer einer Umdrehung. Sind zwei Logos zu sehen, dreht es trotzdem nicht doppelt so schnell. */
    fun step(now: Long, secs: Float) {
        val dt = min(.1f, (now - last) / 1e9f)
        last = now
        if (secs > 0 && dt > 0) a.floatValue = (a.floatValue + dt / secs * 360) % 360
    }
}

/** Das kleine Zeichen vor Beträgen und auf Knöpfen. still: im Handel stehen die Zeichen, dort sind es zu viele */
@Composable
fun Mark(modifier: Modifier, still: Boolean = false) {
    val c = LocalContext.current
    val st = LogoArt.style
    val move = Prefs.anim == "voll" && !still
    Canvas(modifier) {
        val a = if (move) Spin.a.floatValue else 0f
        val sz = size.minDimension
        with(LogoArt) {
            if (st == "klass") block(face(c), center, sz * 1.07f, a, 0f, 0f) else gem(c, st, a)?.let { gem(it, center, sz, 0f, -1f) }
        }
    }
}

/** Das große Logo mit Drehung und Leuchten aus den Einstellungen. Lädt gerade ein Video, wird es rot und dreht schneller. */
@Composable
fun Logo(size: Dp, modifier: Modifier = Modifier) {
    val c = LocalContext.current
    val st = LogoArt.style
    val full = Prefs.anim == "voll"
    val secs = Prefs.get("lgs", "11").toFloatOrNull() ?: 11f
    val load = Play.busy
    val play = Play.playing
    val glow = (Prefs.get("lgg", "100").toIntOrNull() ?: 100) / 100f
    var a by Spin.a
    var t by remember { mutableFloatStateOf(0f) }

    /** Wie stark die Strahlen gerade sind: beim Abspielen voll, sonst zurückhaltend */
    var sun by remember { mutableFloatStateOf(.25f) }
    var red by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(full, secs, load, play, st) {
        if (!full) {
            a = LogoArt.rest
            sun = .25f
            red = if (load) .6f else 0f
            return@LaunchedEffect
        }
        var last = System.nanoTime()
        val t0 = last
        while (true) {
            delay(33)
            val now = System.nanoTime()
            val dt = min(.1f, (now - last) / 1e9f)
            last = now
            if (!Store.visible) continue
            Spin.step(now, if (load) secs * .155f else secs)
            t = (t + dt) % 7200
            sun += ((if (load) .3f else if (play) 1f else .25f) - sun) * min(1f, dt / .7f)
            // Beim Laden wird das Zeichen nach und nach rot
            red = if (load) 1 - (1 - min(1f, (now - t0) / 14e9f)).pow(2) else max(0f, red - dt)
        }
    }
    Box(modifier.size(size), Alignment.Center) {
        Canvas(Modifier.size(size)) {
            val sz = this.size.minDimension
            val m = center
            with(LogoArt) {
                if (load && glow > 0) drawCircle(Brush.radialGradient(listOf(Color(0xffff140a).copy(alpha = .55f), Color(0x00ff140a)), m, sz * .85f), sz * .85f, m)
                else if (st == "klass") rays(rays(c), m, sz, glow * sun, t)
                if (st == "klass") block(face(c), m, sz, a, glow * sun, t, red)
                else gem(c, st, a)?.let {
                    val beat = if (load) 2.6f else 7.5f
                    val p = t % beat / beat
                    gem(it, m, sz, if (load) 0f else glow, if (full && p < .3f && red < .01f) p / .3f else -1f, red)
                }
            }
        }
    }
}
