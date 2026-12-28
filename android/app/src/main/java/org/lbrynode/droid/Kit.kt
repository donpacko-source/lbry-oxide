package org.lbrynode.droid

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.layout.Layout
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.text.DateFormat
import java.text.NumberFormat
import java.util.Date

/* Bausteine für Node, Netzwerk und Einstellungen */

/** Fragt etwas regelmäßig ab, aber nur, solange die Seite zu sehen ist. */
@Composable
fun Poll(ms: Long, vararg key: Any?, f: suspend () -> Unit) = LaunchedEffect(*key) {
    while (true) {
        if (Store.ready && Store.visible) try {
            f()
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        delay(if (Store.ready) ms else 400)
    }
}

@Composable
fun Page(content: @Composable ColumnScope.() -> Unit) =
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(Side, 10.dp, Side, 100.dp), content = content)

val BAD = Color(0xffff6b5e)
val WARN = Color(0xfff0b04a)

@Composable
fun Sec(s: String, top: Dp = 26.dp) =
    if (pal.kl) T(s, 17f, 600, modifier = Modifier.padding(top = top, bottom = 8.dp)) else T(tr(s).uppercase(), 12f, 500, pal.mut, Modifier.padding(top = top, bottom = 8.dp), ls = .12f, raw = true)

@Composable
fun Line(top: Dp = 0.dp) = Box(Modifier.padding(top = top).fillMaxWidth().height(1.dp).background(pal.bd))

@Composable
fun Hint(s: String, modifier: Modifier = Modifier, raw: Boolean = false, c: Color = pal.mut) = T(s, 13.5f, 400, c, modifier, lh = 19.5f, raw = raw)

@Composable
fun Dot(c: Color, size: Dp = 7.dp, modifier: Modifier = Modifier) = Box(modifier.size(size).background(c, CircleShape))

/** Zeile „Bezeichnung … Wert“. note: kleiner Zusatz an der Bezeichnung, sub: kleiner Zusatz am Wert. */
@Composable
fun Kv(k: String, v: String, note: String = "", sub: String = "", dot: Color? = null, line: Boolean = false, end: @Composable () -> Unit = {}) {
    val p = pal
    if (line) Line()
    // Steht beides nicht in einer Zeile, bekommt der Wert die größere Hälfte
    Layout(
        {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (dot != null) Dot(dot, modifier = Modifier.padding(end = 9.dp))
                val a = tr(k)
                val b = if (note.isEmpty()) "" else "  " + tr(note)
                BasicText(
                    remember(a, b) {
                        buildAnnotatedString {
                            append(a)
                            if (b.isNotEmpty()) withStyle(SpanStyle(fontSize = 11.5.sp)) { append(b) }
                        }
                    },
                    style = look(14f, 400, p.mut, lh = 18f),
                )
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                T(v, 14f, 600, modifier = Modifier.weight(1f, false), lh = 19f, align = TextAlign.End, raw = true)
                if (sub.isNotEmpty()) T(sub, 11.5f, 400, p.mut, Modifier.padding(start = 7.dp), raw = true)
                end()
            }
        },
        Modifier.fillMaxWidth().padding(vertical = if (line) 8.dp else 9.dp),
    ) { m, c ->
        val w = c.maxWidth
        val gap = 12.dp.roundToPx()
        val need = m[0].maxIntrinsicWidth(c.maxHeight)
        val r = m[1].measure(Constraints(maxWidth = maxOf((w * .56f).toInt(), w - need - gap)))
        val l = m[0].measure(Constraints(maxWidth = (w - r.width - gap).coerceAtLeast(0)))
        val h = maxOf(l.height, r.height)
        layout(w, h) {
            l.place(0, (h - l.height) / 2)
            r.place(w - r.width, (h - r.height) / 2)
        }
    }
}

@Composable
fun Bar(part: Float, c: Color = pal.ac, modifier: Modifier = Modifier) {
    val r = CircleShape
    Box(modifier.fillMaxWidth().height(6.dp).clip(r).background(pal.soft)) {
        if (part > 0f) Box(Modifier.fillMaxHeight().fillMaxWidth(part.coerceIn(.005f, 1f)).clip(r).background(c))
    }
}

/** Aufklappbarer Teil in Akzentfarbe. */
@Composable
fun Fold(s: String, start: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    var open by remember { mutableStateOf(start) }
    T(tr(s) + if (open) " ▾" else " ▸", 13.5f, 600, pal.ac, Modifier.tap { open = !open }.padding(vertical = 10.dp), raw = true, lh = 18f)
    if (open) Column(content = content)
}

/** Aufklappbare Erklärung mit dem kleinen i davor. */
@Composable
fun Info(s: String, bold: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val p = pal
    var open by remember { mutableStateOf(false) }
    Row(Modifier.tap { open = !open }.padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(14.dp).border(1.dp, p.mut.copy(alpha = .6f), CircleShape), Alignment.Center) { T("i", 8.5f, 600, p.mut, raw = true) }
        T(s, 13.5f, if (bold) 600 else 400, p.mut, Modifier.padding(start = 7.dp))
    }
    if (open) Column(Modifier.padding(bottom = 6.dp), content = content)
}

/** Zeile, die sich aufklappen lässt, mit Stand rechts. */
@Composable
fun Drop(s: String, state: String = "", start: Boolean = false, muted: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val p = pal
    var open by remember { mutableStateOf(start) }
    Row(Modifier.fillMaxWidth().tap { open = !open }.padding(vertical = 15.dp), verticalAlignment = Alignment.CenterVertically) {
        T(s, 15f, 400, if (muted) p.mut else p.fg, Modifier.weight(1f))
        if (state.isNotEmpty()) T(state, 13.5f, 400, p.mut, Modifier.padding(end = 6.dp))
        Ic(Icons.down, 13.dp, p.mut, stroke = 2f)
    }
    if (open) Column(Modifier.padding(bottom = 12.dp), content = content)
    Line()
}

/** Thema mit Zeichen, einem Satz und einem Wert rechts, wie auf der Node-Seite am PC. Antippen klappt die Einzelheiten auf. */
@Composable
fun Topic(
    ic: List<String>?, c: Color, title: String, sub: String, value: String = "", bar: Float = -1f, start: Boolean = false, end: (@Composable () -> Unit)? = null,
    content: (@Composable ColumnScope.() -> Unit)? = null,
) {
    val p = pal
    var open by remember(title) { mutableStateOf(start) }
    Row(Modifier.fillMaxWidth().let { m -> if (content != null) m.tap { open = !open } else m }.padding(vertical = 13.dp), verticalAlignment = Alignment.CenterVertically) {
        if (ic != null) Box(Modifier.padding(end = 13.dp).size(40.dp).clip(RoundedCornerShape(11.dp)).background(p.soft), Alignment.Center) { Ic(ic, 20.dp, c, stroke = 1.6f) }
        Column(Modifier.weight(1f).padding(end = 10.dp)) {
            T(title, 15.5f, 600)
            if (sub.isNotEmpty()) T(sub, 13f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 17f, raw = true)
            if (bar >= 0f) Bar(bar, modifier = Modifier.padding(top = 8.dp))
        }
        if (value.isNotEmpty()) T(value, 15f, 600, raw = true)
        if (end != null) end()
        if (content != null) Ic(if (open) Icons.top else Icons.down, 14.dp, p.mut, Modifier.padding(start = 9.dp), stroke = 2f)
    }
    if (open && content != null) Column(Modifier.padding(bottom = 14.dp), content = content)
    Line()
}

/** Knopf. main: der wichtige Schritt in Akzentfarbe mit Zeichen, sonst ruhig. */
@Composable
fun Btn(s: String, modifier: Modifier = Modifier, main: Boolean = false, c: Color? = null, live: Boolean = true, on: () -> Unit) {
    val p = pal
    if (p.kl) {
        val r = RoundedCornerShape(10.dp)
        val a = if (live) 1f else .5f
        // Ohne eigene Maße steht ein Knopf oft neben einem anderen. Die im Standard-Look haben keinen Rand und brauchen keinen Abstand
        val m = if (modifier == Modifier) Modifier.padding(top = 3.dp, end = 8.dp, bottom = 3.dp) else modifier
        return Box(m.clip(r).background(if (main) p.ac.copy(alpha = a) else p.card).border(1.dp, if (main) Color.Transparent else p.rim, r).tap { if (live) on() }.padding(16.dp, 11.dp), Alignment.Center) {
            T(s, 15f, 600, (if (main) p.onAc else c ?: p.fg).copy(alpha = a), align = TextAlign.Center)
        }
    }
    val f = (c ?: if (main) p.ac else p.mut).copy(alpha = if (live) 1f else .45f)
    Row(modifier.clip(RoundedCornerShape(10.dp)).tap { if (live) on() }.padding(if (main) 4.dp else 10.dp, 11.dp), verticalAlignment = Alignment.CenterVertically) {
        T(s, 14.5f, if (main) 500 else 400, f)
        if (main) Ic(Icons.up, 19.dp, f, Modifier.padding(start = 10.dp))
    }
}

@Composable
fun Toggle(on: Boolean, name: String = "", modifier: Modifier = Modifier, live: Boolean = true, set: (Boolean) -> Unit) {
    val p = pal
    val say = tr(name)
    if (p.kl) {
        val r = RoundedCornerShape(7.dp)
        val a = if (live) 1f else .45f
        return Box(modifier.size(44.dp, 34.dp).tap { if (live) set(!on) }.semantics { contentDescription = say; role = Role.Switch }, Alignment.CenterEnd) {
            Box(Modifier.size(25.dp).clip(r).background(if (on) p.ac.copy(alpha = a) else p.card).border(2.dp, if (on) Color.Transparent else p.mut.copy(alpha = a), r), Alignment.Center) {
                if (on) Ic(Icons.ok, 18.dp, p.onAc, stroke = 3.2f)
            }
        }
    }
    Box(
        modifier.size(44.dp, 26.dp).clip(CircleShape).background(if (on) p.ac.copy(alpha = if (live) 1f else .4f) else p.soft).border(1.dp, if (on) Color.Transparent else p.bd, CircleShape)
            .tap { if (live) set(!on) }.semantics { contentDescription = say; role = Role.Switch },
    ) { Box(Modifier.align(Alignment.CenterStart).offset(x = if (on) 21.dp else 3.dp).size(20.dp).background(if (on) Color.White else p.mut, CircleShape)) }
}

@Composable
fun Tick(on: Boolean, s: String, modifier: Modifier = Modifier, size: Float = 14f, set: (Boolean) -> Unit) {
    Row(modifier.tap { set(!on) }.padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        TickBox(on)
        T(s, size, 400, modifier = Modifier.padding(start = 9.dp), lh = 19f)
    }
}

@Composable
fun TickBox(on: Boolean, live: Boolean = true) {
    val p = pal
    val r = RoundedCornerShape(5.dp)
    Box(Modifier.size(18.dp).clip(r).background(if (on) p.ac else p.soft).border(1.dp, if (on) p.ac else p.mut.copy(alpha = if (live) .7f else .3f), r), Alignment.Center) {
        if (on) Ic(Icons.ok, 13.dp, if (p.kl) p.onAc else if (p.dark) Color(0xff06110e) else Color.White, stroke = 3f)
    }
}

/** Auswahl in einer Pille, wie „Netz · Wege · Hilfe“. */
@Composable
fun Seg(l: List<Pair<String, String>>, on: String, modifier: Modifier = Modifier, pick: (String) -> Unit) {
    val p = pal
    if (p.kl) return KChoice(l, on, modifier, pick = pick)
    Row(modifier.fillMaxWidth().clip(CircleShape).background(p.soft).border(1.dp, p.bd, CircleShape).padding(3.dp)) {
        l.forEach { (k, n) ->
            val s = k == on
            T(
                n, 13.5f, if (s) 600 else 500, if (s) p.fg else p.mut,
                Modifier.weight(1f).clip(CircleShape).background(if (s) p.bg else Color.Transparent).tap { pick(k) }.padding(4.dp, 10.dp), align = TextAlign.Center, max = 1,
            )
        }
    }
}

/** Tabelle mit festen Anteilen je Spalte. */
@Composable
fun Table(head: List<String>, rows: List<List<String>>, w: List<Float>, bold: Int = -1) {
    val p = pal
    Row(Modifier.fillMaxWidth().padding(vertical = 8.dp)) { head.forEachIndexed { i, s -> T(s, 12f, 400, p.mut, Modifier.weight(w[i]).padding(horizontal = 3.dp), max = 1) } }
    rows.forEach { r ->
        Line()
        Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            r.forEachIndexed { i, s -> T(s, 12.5f, if (i == bold) 700 else 400, modifier = Modifier.weight(w[i]).padding(horizontal = 3.dp), raw = true, lh = 16f) }
        }
    }
}

/** Zeile mit Titel, kleinem Text und etwas rechts daneben. */
@Composable
fun Entry2(title: String, sub: String, raw: Boolean = true, on: (() -> Unit)? = null, end: @Composable () -> Unit = {}) {
    val p = pal
    Line()
    Row(Modifier.fillMaxWidth().let { if (on != null) it.tap(on) else it }.padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            T(title, 14f, 600, max = 2, lh = 18f, raw = raw)
            if (sub.isNotEmpty()) T(sub, 12f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 16.5f, raw = true)
        }
        end()
    }
}

/** Kasten wie auf der Webseite. */
@Composable
fun Card(modifier: Modifier = Modifier, pad: Dp = 14.dp, on: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val p = pal
    val r = RoundedCornerShape(if (p.kl) 10.dp else 14.dp)
    Column(modifier.fillMaxWidth().clip(r).background(p.card).border(if (on) 1.5.dp else 1.dp, if (on) p.ac else p.bd, r).padding(pad), verticalArrangement = Arrangement.Top, content = content)
}

fun nf(n: Long): String = NumberFormat.getInstance(if (german) java.util.Locale.GERMANY else java.util.Locale.US).format(n)
fun nf(n: Int): String = nf(n.toLong())

/** Datenmenge wie auf der Webseite, auch null. */
fun sz(b: Long): String = when {
    b >= 1L shl 30 -> dec(b / 1073741824.0, 2) + " GB"
    b >= 1L shl 20 -> dec(b / 1048576.0, 1) + " MB"
    b >= 1024 -> "${Math.round(b / 1024.0)} KB"
    else -> "$b B"
}

/** Kurze Datenmenge für Zeilen: „343 GB“ statt „342,90 GB“ */
fun szs(b: Long): String {
    val u = listOf("B", "KB", "MB", "GB", "TB")
    var v = b.toDouble()
    var i = 0
    while (v >= 1000 && i < 4) {
        v /= 1024
        i++
    }
    val d = if (i == 0 || v >= 100) 0 else if (v >= 10) 1 else 2
    val t = num(v, d).let { if (d > 0) it.trimEnd('0').trimEnd('.') else it }
    return (if (german) t.replace('.', ',') else t) + " " + u[i]
}

/** „343 von 500 GB“ statt zweimal GB */
fun szOf(a: Long, b: Long): String {
    val x = szs(a)
    val y = szs(b)
    return (if (x.substringAfter(' ') == y.substringAfter(' ')) x.substringBefore(' ') else x) + (if (german) " von " else " of ") + y
}

/** Zahl zum Anzeigen, mit dem Komma der Sprache. Was an den Node geht, macht `num`. */
fun dec(v: Double, d: Int): String = num(v, d).let { if (german) it.replace('.', ',') else it }

/** Laufzeit */
fun up(s: Long): String = if (s >= 86400) "${s / 86400} ${if (german) "T" else "d"} ${s % 86400 / 3600} h" else if (s >= 3600) "${s / 3600} h ${s % 3600 / 60} min" else "${s / 60} min"
fun day(t: Long, style: Int = DateFormat.MEDIUM): String = DateFormat.getDateInstance(style, Fmt.loc).format(Date(t * 1000))
fun stamp(t: Long): String = DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.SHORT, Fmt.loc).format(Date(t * 1000))
fun num(v: Double, d: Int): String = String.format(java.util.Locale.US, "%.${d}f", v)

fun org.json.JSONObject.list(k: String): List<org.json.JSONObject> = optJSONArray(k)?.let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it) } } ?: emptyList()
fun org.json.JSONObject.rows(k: String): List<org.json.JSONArray> = optJSONArray(k)?.let { a -> (0 until a.length()).mapNotNull { a.optJSONArray(it) } } ?: emptyList()
fun org.json.JSONObject.sub(k: String): org.json.JSONObject = optJSONObject(k) ?: org.json.JSONObject()

/** Etwas im Hintergrund tun, unabhängig davon, ob die Seite offen bleibt. */
fun work(f: suspend () -> Unit) {
    Store.scope.launch {
        try {
            f()
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            Store.say("nicht erreichbar")
        }
    }
}
