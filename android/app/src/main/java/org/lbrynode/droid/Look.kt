package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.PlaceholderVerticalAlign
import androidx.compose.ui.text.Placeholder
import androidx.compose.foundation.text.appendInlineContent
import androidx.compose.foundation.text.InlineTextContent
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage

/** Farben der Webseite (hell und dunkel), gemessen an der laufenden Oberfläche. */
data class Pal(
    val bg: Color, val fg: Color, val mut: Color, val card: Color, val soft: Color, val bd: Color, val ac: Color,
    val glow: Color, val dark: Boolean,

    /** Verlauf für die runden Senden-Knöpfe */
    val g1: Color = Color(0xff14b8a6), val g2: Color = Color(0xff2f7df6),

    /** Look „Klassisch“ (Classic.kt) */
    val kl: Boolean = false,
)

private val DARK = Pal(
    Color(0xff0c0d10), Color(0xffececee), Color(0xff80828b), Color(0xff111317), Color(0xff16181d),
    Color(0x12ffffff), Color(0xff6fb8a8), Color(0x1f6fb8a8), true,
)
private val LIGHT = Pal(
    Color.White, Color(0xff111111), Color(0xff555b61), Color(0xfff4f5f7), Color(0xffeceff2),
    Color(0xffdfe3e7), Color(0xff0f7a55), Color.Transparent, false,
)

val LocalPal = staticCompositionLocalOf { DARK }
val pal: Pal
    @Composable get() = LocalPal.current

/** Design, Weißton und Akzentfarbe aus den Einstellungen, mit denselben Regeln wie auf der Webseite. */
@Composable
private fun palette(): Pal {
    val dark = when (Prefs.get("theme", "auto")) {
        "dark" -> true
        "light" -> false
        else -> isSystemInDarkTheme()
    }
    if (klassisch) return if (dark) KL_DARK else KL_LIGHT
    var p = if (dark) DARK else LIGHT
    val white = Prefs.get("white", "100").toIntOrNull()?.coerceIn(0, 100) ?: 100
    if (!dark && white < 100) {
        val t = (100 - white) / 100f
        val bg = 255 - t * 34
        val g = { n: Float, b: Float -> Color((n / 255).coerceIn(0f, 1f), ((n + b) / 255).coerceIn(0f, 1f), ((n - 2 * b) / 255).coerceIn(0f, 1f)) }
        p = p.copy(bg = g(bg, t * 1.2f), card = g(bg - 9, 0f), soft = g(bg - 16, 0f), bd = g(bg - 32, 0f))
    }
    val h = Prefs.hue
    if (h.key.isEmpty()) return p
    val a = Color(h.a)
    return p.copy(ac = if (dark) a else a.dim(.72f), glow = a.copy(alpha = if (dark) .16f else .12f), g1 = a, g2 = Color(h.b))
}

@Composable
fun Look(content: @Composable () -> Unit) {
    val d = LocalDensity.current
    val f = (Prefs.get("fsize", "100").toIntOrNull() ?: 100).coerceIn(80, 140) / 100f
    CompositionLocalProvider(LocalPal provides palette(), LocalDensity provides if (f == 1f) d else Density(d.density * f, d.fontScale), content = content)
}

private val Inter = FontFamily(Font(R.font.inter_400, FontWeight.W400), Font(R.font.inter_500, FontWeight.W500), Font(R.font.inter_600, FontWeight.W600))
private val Oxanium = FontFamily(Font(R.font.oxanium_400, FontWeight.W400), Font(R.font.oxanium_600, FontWeight.W600))

/** Schriftart aus den Einstellungen */
private val face: FontFamily
    get() = when (Prefs.get("ui:ff")) {
        "inter" -> Inter
        "system" -> FontFamily.Default
        "oxanium" -> Oxanium
        "serif" -> FontFamily.Serif
        "mono" -> FontFamily.Monospace
        else -> if (klassisch) KlarFont else Jakarta
    }

private val Jakarta = FontFamily(
    Font(R.font.jakarta_400, FontWeight.W400),
    Font(R.font.jakarta_500, FontWeight.W500),
    Font(R.font.jakarta_600, FontWeight.W600),
    Font(R.font.jakarta_700, FontWeight.W700),
)

/** Kleine Überschriften in Großbuchstaben gibt es nur im Standard-Look */
fun String.caps(): String = if (klassisch) this else uppercase()

fun look(size: Float, w: Int, c: Color, ls: Float = -.003f, lh: Float = 0f, align: TextAlign = TextAlign.Unspecified) = TextStyle(
    color = c,
    // Die Schrift des klassischen Looks läuft schmaler und fällt kleiner aus
    fontSize = (if (klassisch && Prefs.get("ui:ff").isEmpty()) size * 1.08f else size).sp,
    fontWeight = FontWeight(w),
    fontFamily = face,
    letterSpacing = (if (klassisch) ls.coerceIn(-.015f, .01f) else ls).em,
    lineHeight = if (lh > 0) lh.sp else TextUnit.Unspecified,
    textAlign = align,
    platformStyle = PlatformTextStyle(includeFontPadding = false),
)

@Composable
/** Text der Oberfläche, wird übersetzt. raw: Text von Menschen (Titel, Namen, Kommentare), bleibt, wie er ist. */
fun T(
    s: String, size: Float, w: Int = 400, c: Color = pal.fg, modifier: Modifier = Modifier, ls: Float = -.003f, lh: Float = 0f,
    max: Int = Int.MAX_VALUE, align: TextAlign = TextAlign.Unspecified, raw: Boolean = false, coin: Boolean = true,
) {
    val t = if (raw) s else tr(s)
    val st = look(size, w, c, ls, lh, align)
    val m = if (coin && "LBC" in t) (if (raw) COIN else COINS).findAll(t).toList() else emptyList()
    if (m.isEmpty()) return BasicText(t, modifier, style = st, maxLines = max, overflow = TextOverflow.Ellipsis)
    BasicText(
        remember(t) {
            buildAnnotatedString {
                var i = 0
                m.forEach {
                    val gap = it.value.startsWith(" ")
                    append(t, i, it.range.first)
                    appendInlineContent(if (gap) "lbc1" else "lbc0", if (gap) " " else "\u200b")
                    append("LBC")
                    i = it.range.last + 1
                }
                append(t, i, t.length)
            }
        },
        modifier, style = st, maxLines = max, overflow = TextOverflow.Ellipsis, inlineContent = Coins,
    )
}

/** Vor jedem LBC-Betrag steht wie auf der Webseite das kleine Zeichen. In Texten von Menschen nur, wenn eine Zahl davorsteht. */
private val COINS = Regex(" ?\\bLBC\\b")
private val COIN = Regex("(?<=\\d) LBC\\b")
private val Coins = listOf("lbc1" to Alignment.Center, "lbc0" to Alignment.CenterStart).associate { (k, at) ->
    k to InlineTextContent(Placeholder((if (k == "lbc1") 1.56f else 1.3f).em, 1.05f.em, PlaceholderVerticalAlign.TextCenter)) {
        // Im Handel stehen die Zeichen still, dort sind es zu viele
        val still = pal.ac == UP
        Box(Modifier.fillMaxSize(), at) {
            Mark(Modifier.fillMaxHeight().aspectRatio(1f), still)
        }
    }
}

/** Antippen ohne Android-Welle, wie auf der Webseite. */
fun Modifier.tap(on: () -> Unit): Modifier = composed {
    clickable(remember { MutableInteractionSource() }, null, onClick = on)
}

/** Antippen und lange drücken (öffnet wie auf der Webseite die Seitenleiste). */
@OptIn(ExperimentalFoundationApi::class)
fun Modifier.hold(long: () -> Unit, on: () -> Unit): Modifier = composed {
    combinedClickable(remember { MutableInteractionSource() }, null, onLongClick = long, onClick = on)
}

private fun circle(x: Float, y: Float, r: Float) = "M${x - r} ${y}a$r $r 0 1 0 ${2 * r} 0a$r $r 0 1 0 ${-2 * r} 0z"
private fun rect(x: Float, y: Float, w: Float, h: Float, r: Float) =
    "M${x + r} ${y}h${w - 2 * r}a$r $r 0 0 1 $r ${r}v${h - 2 * r}a$r $r 0 0 1 ${-r} ${r}h${-(w - 2 * r)}a$r $r 0 0 1 ${-r} ${-r}v${-(h - 2 * r)}a$r $r 0 0 1 $r ${-r}z"

/** Dieselben Linienzeichen wie auf der Webseite (Raster 24 x 24). */
object Icons {
    val start = listOf("M3 11l9-8 9 8", "M5 10v10h5v-6h4v6h5V10")
    val shorts = listOf(rect(6.5f, 2.5f, 11f, 19f, 3f), "M10.5 9.5v5l4-2.5z")
    val lbry = listOf("M4 14.5V18a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3.5", "M12 4v10", "M8 10.5l4 4 4-4")
    val media = listOf(rect(3f, 4f, 18f, 16f, 3f), circle(9f, 10f, 1.8f), "M4 18l5-5 4 4 3-3 4 4")
    val feed = listOf("M4 5h16v11H10l-4 4v-4H4z", "M8 9h8M8 12h5")
    val bell = listOf("M6 16v-5a6 6 0 1 1 12 0v5l1.5 2h-15z", "M10 21a2 2 0 0 0 4 0")
    val cards = listOf(rect(4f, 4f, 16f, 7f, 2f), rect(4f, 14f, 16f, 6f, 2f))
    val grid = listOf(rect(4f, 4f, 7f, 7f, 1.5f), rect(13f, 4f, 7f, 7f, 1.5f), rect(4f, 13f, 7f, 7f, 1.5f), rect(13f, 13f, 7f, 7f, 1.5f))
    val list = listOf("M4 7h3M10 7h10M4 12h3M10 12h10M4 17h3M10 17h10")
    val search = listOf(circle(11f, 11f, 7f), "M20 20l-4.2-4.2")
    val gear = listOf(
        circle(12f, 12f, 3.2f), circle(12f, 12f, 6.6f),
        "M12 2.8v2.6M12 18.6v2.6M2.8 12h2.6M18.6 12h2.6M5.5 5.5l1.8 1.8M16.7 16.7l1.8 1.8M5.5 18.5l1.8-1.8M16.7 7.3l1.8-1.8",
    )
    val go = listOf("M5 12h14M13 6l6 6-6 6")
    val play = listOf("M6 4l14 8-14 8z")
    val load = listOf("M12 4v11", "M7 11l5 5 5-5", "M5 20h14")
    val pause = listOf("M9 5v14M15 5v14")
    val repost = listOf("M17 2l4 4-4 4", "M3 11V9a3 3 0 0 1 3-3h15", "M7 22l-4-4 4-4", "M21 13v2a3 3 0 0 1-3 3H3")
    val more = listOf(circle(5f, 12f, 1.8f), circle(12f, 12f, 1.8f), circle(19f, 12f, 1.8f))
    val down = listOf("M6 10l6 6 6-6")
    val close = listOf("M6 6l12 12M18 6L6 18")
    val back = listOf("M19 12H5M11 6l-6 6 6 6")
    val top = listOf("M6 14l6-6 6 6")
    val left = listOf("M15 6l-6 6 6 6")
    val later = listOf(circle(12f, 12f, 9f), "M12 7v5l3 2")
    val add = listOf("M4 6h11M4 11h7M4 16h7", "M17 12v8M13 16h8")
    val up = listOf("M12 16V4", "M7 9l5-5 5 5", "M5 16h14a1.500 1.500 0 0 1 1.500 1.500v1a1.500 1.500 0 0 1-1.500 1.500h-14a1.500 1.500 0 0 1-1.500-1.500v-1a1.500 1.500 0 0 1 1.500-1.500z")
    val ok = listOf("M5 12.500l4.500 4.500L19 7.500")
    val again = listOf("M20 11.5a8 8 0 1 0 -2.4 6.2", "M20 5.5v6h-6")
    val out = listOf("M12 3v12", "M7 8l5-5 5 5", "M5 13v7h14v-7")
    val msg = listOf("M4 5h16v11H9l-5 4z")
    val lines = listOf("M4 6h16M4 12h16M4 18h10")
    val bin = listOf("M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13")
    val stop = listOf(rect(6f, 6f, 12f, 12f, 2f))
    val heart = listOf("M12 20.5s-8-4.8-8-10.6A4.4 4.4 0 0 1 12 7.2a4.4 4.4 0 0 1 8 2.7c0 5.8-8 10.6-8 10.6z")
    val nope = listOf("M7 10V3M7 10l4.5 7.5a2 2 0 0 0 3.7-1.3L14.5 13H19a2 2 0 0 0 2-2.3l-1.4-8A2 2 0 0 0 17.6 1H7")
    val snd = listOf("M4 9v6h4l5 4V5L8 9z", "M16.5 9a4 4 0 0 1 0 6")
    val mute = listOf("M4 9v6h4l5 4V5L8 9z", "M17 9l5 6M22 9l-5 6")
    val shield = listOf("M12 3l7 3v5.5c0 4.4-3 7.8-7 9.5-4-1.7-7-5.1-7-9.5V6z")
    val hook = listOf("M8.8 12.2l2.3 2.3 4.2-4.6")
    val globe = listOf(circle(12f, 12f, 9f), "M3.5 12h17M12 3c2.6 2.5 3.8 5.5 3.8 9s-1.2 6.500-3.8 9c-2.600-2.500-3.800-5.500-3.800-9S9.400 5.500 12 3Z")
    val give = listOf("M12 15.500V4M7.500 8.500 12 4l4.500 4.500M4.500 15v3a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2v-3")
    val disk = listOf("M4.500 6.500a7.500 2.800 0 1 0 15 0a7.500 2.800 0 1 0-15 0z", "M4.500 6.500v11c0 1.500 3.400 2.800 7.500 2.800s7.500-1.300 7.500-2.800v-11M4.500 12c0 1.500 3.400 2.800 7.500 2.800s7.500-1.300 7.500-2.800")
    val net = listOf(circle(12f, 5.5f, 2.3f), circle(5f, 18f, 2.3f), circle(19f, 18f, 2.3f), "M10.900 7.600 6.200 16M13.100 7.600 17.800 16M7.300 18h9.400")
    val chip = listOf(rect(6.5f, 6.5f, 11f, 11f, 2f), "M9.500 3.500v3M14.500 3.500v3M9.500 17.500v3M14.500 17.500v3M3.500 9.500h3M3.500 14.500h3M17.500 9.500h3M17.500 14.500h3")
    val share = listOf(circle(6f, 12f, 2.5f), circle(18f, 6f, 2.5f), circle(18f, 18f, 2.5f), "M8.2 10.9l7.6-3.8M8.2 13.1l7.6 3.8")
}

@Composable
fun Ic(d: List<String>, size: Dp, c: Color, modifier: Modifier = Modifier, stroke: Float = 1.7f, fill: Boolean = false) {
    val ps = remember(d) { d.map { PathParser().parsePathString(it).toPath() } }
    Canvas(modifier.size(size)) {
        scale(this.size.width / 24f, pivot = Offset.Zero) {
            ps.forEach { drawPath(it, c, style = if (fill) Fill else Stroke(stroke, cap = StrokeCap.Round, join = StrokeJoin.Round)) }
        }
    }
}

/** Runder Kanal-Kreis: Bild, wenn bekannt, sonst Anfangsbuchstabe. */
@Composable
fun Avatar(name: String, size: Dp, img: String? = null, modifier: Modifier = Modifier) {
    val n = Item.clean(name).ifBlank { "?" }
    Box(modifier.size(size).clip(CircleShape).background(remember(n) { Fmt.avatar(n) }), Alignment.Center) {
        T(Fmt.first(n), size.value * .42f, 700, Color(0xff041014), raw = true)
        if (!img.isNullOrBlank()) AsyncImage(img, null, Modifier.matchParentSize(), contentScale = ContentScale.Crop)
    }
}

val Dp.half: Dp get() = this / 2
fun thumbUrl(u: String): String? = if (Prefs.thumbs && u.startsWith("https://")) Api.BASE + "/api/thumb?u=" + Api.enc(u) else null
val Side = 12.dp
