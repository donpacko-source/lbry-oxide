package org.lbrynode.droid

import android.text.Html
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import coil.compose.AsyncImage
import coil.compose.AsyncImagePainter

/** Markdown in Bausteine zerlegen, dieselben Regeln wie der Leser der Webseite. HTML wird nie ausgeführt, nur in Markdown übersetzt. */
object Md {
    sealed class B
    class Text(val s: String) : B()
    class Head(val n: Int, val s: String) : B()
    class Li(val mark: String, val deep: Int, val s: String) : B()
    class Code(val s: String) : B()
    class Quote(val l: List<B>) : B()
    class Table(val rows: List<List<String>>) : B()
    class Pic(val url: String, val alt: String) : B()
    object Line : B()

    private val FENCE = Regex("^\\s*(```|~~~)")
    private val PARTS = Regex("(^[ \\t]*(?:```|~~~)[^\\n]*\\n[\\s\\S]*?^[ \\t]*(?:```|~~~)[ \\t]*$|`[^`\\n]+`)", RegexOption.MULTILINE)

    /** Code unverändert lassen, alles andere umformen */
    private fun outside(s: String, f: (String) -> String): String {
        val o = StringBuilder()
        var p = 0
        for (m in PARTS.findAll(s)) {
            o.append(f(s.substring(p, m.range.first))).append(m.value)
            p = m.range.last + 1
        }
        return o.append(f(s.substring(p))).toString()
    }

    private fun attr(t: String, n: String): String =
        Regex("\\s$n\\s*=\\s*(?:\"([^\"]*)\"|'([^']*)'|([^\\s>]+))", RegexOption.IGNORE_CASE).find(t)?.groupValues?.drop(1)?.firstOrNull { it.isNotEmpty() } ?: ""

    private fun safe(u: String) = u.replace(Regex("[()\\s]")) { if (it.value == "(") "%28" else if (it.value == ")") "%29" else "%20" }
    private val I = RegexOption.IGNORE_CASE

    fun entities(s: String): String = Regex("&(#x?[0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*);").replace(s) {
        when (it.value) {
            "&nbsp;" -> " "
            "&amp;" -> "&"
            "&lt;" -> "<"
            "&gt;" -> ">"
            "&quot;" -> "\""
            else -> Html.fromHtml(it.value, Html.FROM_HTML_MODE_LEGACY).toString().trim('\n').ifEmpty { it.value }
        }
    }

    fun html(s0: String): String {
        var s = s0
        s = s.replace(Regex("<!--[\\s\\S]*?-->"), "").replace(Regex("<(script|style|head)\\b[\\s\\S]{0,200000}?</\\1>", I), "")
        s = s.replace(Regex("\\[!\\[([^\\]]*)\\]\\(([^)\\s]+)[^)]*\\)\\]\\(([^)\\s]+)[^)]*\\)"), "![$1]($2)").replace(Regex("\\]\\(<?([^)\\s>]+)>?\\s+[\"'][^)]*\\)"), "]($1)")
        s = Regex("<(?:img|image)\\b[^>]*>", I).replace(s) { m ->
            val u = attr(m.value, "src").ifEmpty { attr(m.value, "(?:xlink:)?href") }
            if (u.isEmpty()) "" else "![" + attr(m.value, "alt").replace(Regex("[\\[\\]\\n]"), " ") + "](" + safe(u) + ")"
        }
        s = Regex("<a\\b([^>]*)>([^<]{0,2000})</a>", I).replace(s) { m ->
            val u = attr(" " + m.groupValues[1], "href")
            val x = m.groupValues[2]
            if (u.isNotEmpty() && x.isNotBlank() && "![" !in x) "[" + x.replace(Regex("[\\[\\]\\n]"), " ").trim() + "](" + safe(u) + ")" else x
        }
        s = Regex("<h([1-6])\\b[^>]*>([\\s\\S]*?)</h\\1>", I).replace(s) { m -> "\n\n" + "#".repeat(m.groupValues[1].toInt()) + " " + m.groupValues[2].replace(Regex("<[^>]+>"), "").replace(Regex("\\s+"), " ").trim() + "\n\n" }
        s = s.replace(Regex("<(b|strong)>([^<\\n]*)</\\1>", I), "**$2**").replace(Regex("<(i|em)>([^<\\n]*)</\\1>", I), "*$2*").replace(Regex("<(code|kbd|tt)>([^<`\\n]*)</\\1>", I), "`$2`")
            .replace(Regex("<summary>([^<\\n]*)</summary>", I), "\n**$1**\n").replace(Regex("<li\\b[^>]*>", I), "\n- ").replace(Regex("<br\\s*/?>", I), "\n").replace(Regex("<hr\\b[^>]*>", I), "\n---\n")
            .replace(Regex("</?(p|div|center|details|ul|ol|table|tr|section|article|figure|figcaption|blockquote|h[1-6]|picture)\\b[^>]*>", I), "\n")
            .replace(Regex("</?[a-zA-Z][a-zA-Z0-9:-]*(\\s[^<>]*)?/?>"), "")
        return entities(s)
    }

    /** Verweise wie [name]: adresse einsetzen */
    private fun refs(s: String): String {
        val m = HashMap<String, String>()
        val t = outside(s) { p ->
            Regex("^ {0,3}\\[([^\\]\\n]{1,100})\\]:[ \\t]*<?([^\\s>]+)>?[^\\n]*$", RegexOption.MULTILINE).replace(p) {
                m[it.groupValues[1].lowercase()] = it.groupValues[2]
                ""
            }
        }
        if (m.isEmpty()) return t
        return outside(t) { p ->
            Regex("(!?)\\[([^\\]\\n]*)\\](?:\\[([^\\]\\n]*)\\])?(?!\\(|:)").replace(p) {
                val (b, x, k) = it.destructured
                val u = m[k.ifEmpty { x }.lowercase()]
                if (u == null) it.value else "$b[$x]($u)"
            }
        }
    }

    /** base: GitHub-Projekt für Adressen ohne https:// */
    fun url(u: String, img: Boolean, base: String): String {
        if (Regex("^(https?://|file:)", I).containsMatchIn(u)) return u
        val g = Regex("^https://github\\.com/([\\w.-]+)/([\\w.-]+?)/?$").find(base) ?: return ""
        if (Regex("^[a-z][a-z0-9+.-]*:|^#|^//", I).containsMatchIn(u) || ".." in u) return ""
        return (if (img) "https://raw.githubusercontent.com/" else "https://github.com/") + g.groupValues[1] + "/" + g.groupValues[2] + (if (img) "/HEAD/" else "/blob/HEAD/") + u.removePrefix("/").removePrefix("./")
    }

    private val LI = Regex("^(\\s*)([-*+]|\\d+[.)])\\s+(.*)$")
    private val PIC = Regex("!\\[([^\\]]*)\\]\\((\\S+?)\\)")

    /** Adressen aller Bilder im Text. */
    fun pics(l: List<B>): List<String> = l.flatMap { b -> if (b is Pic) listOf(b.url) else if (b is Quote) pics(b.l) else emptyList() }

    fun parse(src: String, base: String = ""): List<B> = blocks(outside(refs(src.replace("\r\n", "\n").replace('\r', '\n')), ::html).split('\n'), base)

    private fun blocks(l: List<String>, base: String): List<B> {
        val o = ArrayList<B>()
        val para = ArrayList<String>()

        /** Bilder mitten im Absatz werden eigene Bausteine */
        fun text(s: String, make: (String) -> B) {
            var p = 0
            for (m in PIC.findAll(s)) {
                s.substring(p, m.range.first).trim().takeIf { it.isNotEmpty() }?.let { o.add(make(it)) }
                val u = url(m.groupValues[2], true, base)
                if (u.isNotEmpty()) o.add(Pic(u, m.groupValues[1])) else if (m.groupValues[1].isNotBlank()) o.add(make(m.groupValues[1]))
                p = m.range.last + 1
            }
            s.substring(p).trim().takeIf { it.isNotEmpty() }?.let { o.add(make(it)) }
        }

        fun flush() {
            if (para.isNotEmpty()) text(para.joinToString(" ")) { Text(it) }
            para.clear()
        }

        var i = 0
        while (i < l.size) {
            val s = l[i]
            val head = Regex("^(#{1,6})\\s+(.*)$").find(s)
            when {
                FENCE.containsMatchIn(s) -> {
                    flush()
                    val e = s.trim().take(3)
                    val c = ArrayList<String>()
                    i++
                    while (i < l.size && !l[i].trim().startsWith(e)) c.add(l[i++])
                    i++
                    o.add(Code(c.joinToString("\n")))
                }
                head != null -> {
                    flush()
                    text(head.groupValues[2].trimEnd('#', ' ')) { Head(minOf(4, head.groupValues[1].length), it) }
                    i++
                }
                para.size == 1 && Regex("^\\s{0,3}(=+|-+)\\s*$").matches(s) -> {
                    o.add(Head(if (s.trim()[0] == '=') 1 else 2, para[0]))
                    para.clear()
                    i++
                }
                Regex("^\\s*([-*_])(\\s*\\1){2,}\\s*$").matches(s) -> {
                    flush()
                    o.add(Line)
                    i++
                }
                s.startsWith(">") -> {
                    flush()
                    val q = ArrayList<String>()
                    while (i < l.size && l[i].startsWith(">")) q.add(l[i++].replace(Regex("^>\\s?"), ""))
                    o.add(Quote(blocks(q, base)))
                }
                '|' in s && i + 1 < l.size && '-' in l[i + 1] && '|' in l[i + 1] && Regex("^[\\s|:-]+$").matches(l[i + 1]) -> {
                    flush()
                    fun cells(x: String) = x.trim().removePrefix("|").removeSuffix("|").split(Regex("(?<!\\\\)\\|")).map { it.replace("\\|", "|").trim() }
                    val rows = arrayListOf(cells(s))
                    i += 2
                    while (i < l.size && '|' in l[i] && l[i].isNotBlank()) rows.add(cells(l[i++]))
                    o.add(Table(rows))
                }
                LI.matches(s) -> {
                    flush()
                    var n = 0
                    while (i < l.size) {
                        val m = LI.find(l[i]) ?: break
                        val deep = minOf(5, m.groupValues[1].replace("\t", "    ").length / 2)
                        var t = m.groupValues[3].replace(Regex("^\\[ \\]\\s"), "☐ ").replace(Regex("^\\[[xX]\\]\\s"), "☑ ")
                        i++
                        while (i < l.size && Regex("^\\s{2,}\\S").containsMatchIn(l[i]) && !LI.matches(l[i]) && !FENCE.containsMatchIn(l[i])) t += " " + l[i++].trim()
                        val num = m.groupValues[2][0].isDigit()
                        if (num) n++
                        var first = true
                        text(t) { x ->
                            Li(if (!first) "" else if (num) "$n." else "•", deep, x).also { first = false }
                        }
                    }
                }
                s.isBlank() -> {
                    flush()
                    i++
                }
                else -> {
                    para.add(s.trim())
                    i++
                }
            }
        }
        flush()
        return o
    }

    private val INLINE = Regex("\\[([^\\]]+)\\]\\((\\S+?)\\)|\\*\\*([^*]+)\\*\\*|__([^_]+)__|\\*([^*\\n]+)\\*|`([^`]+)`|(https?://[^\\s<)\\]]+)")

    /** Verweis auf einen Eintrag im LBRY-Netz: gleich hier öffnen */
    private fun entry(u: String) = work {
        val x = Item.list(Api.get("/api/resolve?u=" + Api.enc(u)).optJSONArray("items")).firstOrNull()
        if (x == null || x.claim.isEmpty()) Store.say(tr("Nicht gefunden")) else if (x.kind == "channel") Store.channel(x.claim, x.title) else FileSheet.open(x)
    }

    fun line(s: String, ac: Color, base: String = ""): AnnotatedString = buildAnnotatedString {
        fun go(t: String) {
            var p = 0
            for (m in INLINE.findAll(t)) {
                append(plain(t.substring(p, m.range.first)))
                p = m.range.last + 1
                val g = m.groups
                val st = TextLinkStyles(SpanStyle(color = ac, textDecoration = TextDecoration.Underline))
                when {
                    g[2] != null -> {
                        val u = url(g[2]!!.value, false, base)
                        val n = plain(g[1]!!.value.replace(Regex("[*`]"), ""))
                        val to = g[2]!!.value
                        if (u.startsWith("http")) withLink(LinkAnnotation.Url(u, st)) { append(n) }
                        else if (to.startsWith("lbry://", true) && to.length in 10..300) withLink(LinkAnnotation.Clickable(to, st) { entry(to) }) { append(n) }
                        else append(n)
                    }
                    g[3] != null || g[4] != null -> withStyle(SpanStyle(fontWeight = FontWeight.W700)) { go((g[3] ?: g[4])!!.value) }
                    g[5] != null -> withStyle(SpanStyle(fontStyle = FontStyle.Italic)) { go(g[5]!!.value) }
                    g[6] != null -> withStyle(SpanStyle(fontFamily = FontFamily.Monospace, fontSize = .92f.em, background = Color(0x2e7f7f7f))) { append(plain(g[6]!!.value)) }
                    else -> withLink(LinkAnnotation.Url(m.value, st)) { append(m.value) }
                }
            }
            append(plain(t.substring(p)))
        }
        go(s)
    }

    /** Beim Lesen von Büchern stehen Sonderzeichen verdeckt im Text, damit sie nicht als Formatierung gelten. */
    private const val SPECIAL = "*_#[]`|>~<&-+.)"
    private fun mask(c: Char) = '\uE000' + SPECIAL.indexOf(c)
    fun hide(s: String): String = buildString { entities(s).forEach { c -> append(if (SPECIAL.indexOf(c) in 0..10) mask(c) else c) } }
        // „1984. “ oder „- “ am Anfang ist in einem Buch keine Aufzählung
        .replace(Regex("^(\\s*\\d*)([-+.)])(?=\\s)")) { it.groupValues[1] + mask(it.groupValues[2][0]) }
    private fun plain(s: String): String = if (s.none { it in '\uE000'..'\uE00F' }) s else buildString { s.forEach { append(if (it in '\uE000'..'\uE00F') SPECIAL.getOrElse(it - '\uE000') { ' ' } else it) } }
}

/** Ein Baustein. k: Schriftgröße im Verhältnis (1 = 16 sp). */
@Composable
fun MdBlock(b: Md.B, k: Float = 1f, base: String = "", dim: Boolean = false, ask: Boolean = false, lost: (String) -> Unit = {}) {
    val p = pal
    val c = if (dim) p.mut else p.fg
    @Composable
    fun line(s: String, size: Float, w: Int, modifier: Modifier) =
        BasicText(remember(s, p.ac, base) { Md.line(s, p.ac, base) }, modifier, style = look(size * k, w, c, lh = size * k * if (w > 500) 1.25f else 1.65f))
    when (b) {
        is Md.Text -> line(b.s, 16f, 400, Modifier.padding(vertical = 5.5.dp))
        is Md.Head -> line(b.s, 16f * floatArrayOf(1.45f, 1.25f, 1.1f, 1.1f)[b.n - 1], 700, Modifier.padding(top = 18.dp, bottom = 6.dp))
        is Md.Li -> Row(Modifier.padding(start = (4 + b.deep * 14).dp, top = 2.dp, bottom = 2.dp)) {
            T(b.mark, 16f * k, 400, c, Modifier.widthIn(min = 20.dp), lh = 26.4f * k, raw = true)
            line(b.s, 16f, 400, Modifier.weight(1f))
        }
        is Md.Code -> Box(
            Modifier.padding(vertical = 8.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Color(0xff07131b)).horizontalScroll(rememberScrollState()).padding(10.dp),
        ) { SelectionContainer { BasicText(b.s, style = look(12.5f * k, 400, Color(0xffdfe9f0), lh = 18f * k).copy(fontFamily = FontFamily.Monospace), softWrap = false) } }
        is Md.Quote -> Column(Modifier.padding(vertical = 8.dp).fillMaxWidth().drawBehind { drawRect(p.ac, size = Size(3.dp.toPx(), size.height)) }.padding(start = 16.dp)) { b.l.forEach { MdBlock(it, k, base, true, ask, lost) } }
        is Md.Table -> Box(Modifier.padding(vertical = 8.dp).fillMaxWidth().horizontalScroll(rememberScrollState())) {
            val n = b.rows.maxOf { it.size }
            val w = (330 / n).coerceIn(90, 170).dp
            Column(Modifier.border(1.dp, p.bd)) {
                b.rows.forEachIndexed { r, row ->
                    Row(Modifier.height(IntrinsicSize.Min)) {
                        repeat(n) { i -> Box(Modifier.width(w).fillMaxHeight().border(.5.dp, p.bd).padding(10.dp, 4.dp)) { line(row.getOrElse(i) { "" }, 14.7f, if (r == 0) 500 else 400, Modifier) } }
                    }
                }
            }
        }
        is Md.Pic -> {
            var bad by remember(b.url) { mutableStateOf(false) }
            // Bilder von fremden Servern in einer README erst auf Tipp laden
            var show by remember(b.url) { mutableStateOf(!ask || !b.url.startsWith("https://")) }
            if (!show) T(tr("Bild laden") + if (b.alt.isNotBlank()) ": " + b.alt.take(60) else "", 13f * k, 500, p.fg, Modifier.padding(vertical = 4.dp).border(1.dp, p.bd, RoundedCornerShape(99.dp)).tap { show = true }.padding(12.dp, 6.dp), raw = true, max = 1)
            else if (bad) T(b.alt.ifBlank { tr("Bild nicht erreichbar") }, 14f * k, 400, p.mut, Modifier.padding(vertical = 6.dp), raw = true)
            else AsyncImage(
                if (b.url.startsWith("file:") && "/cache/read/" in b.url && ".." !in b.url) java.io.File(b.url.removePrefix("file://").removePrefix("file:")) else thumbUrl(b.url) ?: b.url, b.alt,
                Modifier.padding(vertical = 8.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)), contentScale = ContentScale.FillWidth, onState = {
                    if (it is AsyncImagePainter.State.Error) {
                        bad = true
                        lost(b.url)
                    }
                },
            )
        }
        Md.Line -> Box(Modifier.padding(vertical = 18.dp).fillMaxWidth().height(1.dp).background(p.bd))
    }
}
