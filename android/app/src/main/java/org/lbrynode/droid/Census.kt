package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitHorizontalTouchSlopOrCancellation
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import kotlin.math.abs
import kotlin.math.floor
import kotlin.math.log10
import kotlin.math.max

/* Zensus: wie viele LBRY Oxide es gibt, wer in den letzten 24 Stunden wann da war und was sie zusammen halten. Gezählt wird im Node
   (census.rs). Das Handy zählt nur, wenn man es verlangt, und meldet sich selbst nicht. Ältere Werte der Kurve kommen aus den Berichten der
   anderen. */

private class Count(val t: Long, val seen: Int, val on: Int, val own: Boolean)

private const val DAY = 86_400L

private fun counts(j: JSONObject, k: String): List<Count> = j.rows(k).map { Count(it.optLong(0), it.optInt(1), it.optInt(2), it.optInt(3) == 1) }

private fun two(de: String, en: String) = if (german) de else en

private fun date(t: Long, form: String): String = SimpleDateFormat(form, Fmt.loc).format(Date(t * 1000))

private fun short(t: Long): String = date(t, if (german) "d. MMM" else "d MMM")

/** Anteil mit zwei Stellen, die zählen: 91 %, 5,7 %, 0,0056 % */
private fun pct(v: Double): String {
    if (v <= 0) return "0 %"
    val d = if (v >= 10) 0 else max(0, 1 - floor(log10(v)).toInt()).coerceAtMost(8)
    return dec(v, d) + " %"
}

private fun ago(t: Long): String {
    val m = max(0L, (System.currentTimeMillis() / 1000 - t + 30) / 60)
    if (m < 2) return two("Gerade gezählt", "Counted just now")
    return if (m < 90) two("Vor $m Minuten gezählt", "Counted $m minutes ago")
    else if (m < 2880) two("Vor ${Math.round(m / 60.0)} Stunden gezählt", "Counted ${Math.round(m / 60.0)} hours ago")
    else two("Vor ${Math.round(m / 1440.0)} Tagen gezählt", "Counted ${Math.round(m / 1440.0)} days ago")
}

/** Hochgerechnete Zahlen: „rund“ und zwei Stellen, die zählen. */
private fun about(n: Long, est: Boolean): String {
    if (!est || n <= 0) return nf(n)
    var k = 1L
    while (n / k >= 100) k *= 10
    return two("rund ", "around ") + nf((n + k / 2) / k * k)
}

/** Volle Stunde nach der Uhr am Handy, `end`: mit „Uhr“ dahinter. */
private fun clock(t: Long, end: Boolean): String = if (german) date(t, "H") + (if (end) " Uhr" else "") else date(t, "H:mm")

/** Überschrift: verglichen wird mit der Zählung vor einer Woche, sonst mit der ältesten, die wenigstens zwei Tage her ist. */
private fun head(j: JSONObject?, days: List<Count>): Pair<String, String> {
    if (j == null || j.optInt("v") != 2) return tr("Noch nicht gezählt") to tr("Tippe auf „Neu zählen“, dann fragt die App im LBRY-Netz nach.")
    val n = j.optInt("seen")
    val on = j.optInt("on")
    val back = { c: Count -> j.optLong("at") - c.t }
    val near = days.filter { back(it) in 6 * DAY..9 * DAY }.minByOrNull { abs(back(it) - 7 * DAY) }
    val old = near ?: days.firstOrNull { back(it) >= 2 * DAY && back(it) < 6 * DAY }
    if (old == null) return two("${nf(n)} LBRY Oxide im Netz", "${nf(n)} LBRY Oxide in the network") to
        if (on == n) two("Alle sind gerade an", "All of them are on right now")
        else if (on == 0) two("Davon ist gerade keiner an", "None of them is on right now")
        else two("${nf(on)} davon ${if (on == 1) "ist" else "sind"} gerade an", "${nf(on)} of them ${if (on == 1) "is" else "are"} on right now")
    val m = old.seen
    val d = Math.round(back(old) / DAY.toDouble())
    val then = if (near != null) two("vor einer Woche", "a week ago") else two("vor $d Tagen", "$d days ago")
    val title = tr(if (n > m) "Das Netz wächst" else if (n < m) "Das Netz ist kleiner geworden" else "Das Netz ist stabil")
    return title to if (n == m) two("${nf(n)} LBRY Oxide, so viele wie $then", "${nf(n)} LBRY Oxide, as many as $then")
    else two("${nf(n)} LBRY Oxide, $then ${if (m == 1) "war" else "waren"} es ${nf(m)}", "${nf(n)} LBRY Oxide, $then there ${if (m == 1) "was" else "were"} ${nf(m)}")
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.Census() {
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var h by remember { mutableStateOf(JSONObject()) }
    var msg by remember { mutableStateOf("") }
    var range by remember { mutableStateOf(Store.get("czr").ifEmpty { "30" }) }
    var at by remember { mutableIntStateOf(-1) }
    val x = j
    val run = x?.optBoolean("running") == true
    Poll(if (run) 1_500 else 30_000, run) { j = Api.get("/api/census", 10_000) }
    Poll(600_000, x?.optLong("at"), run) { if (!run) h = Api.get("/api/census/days", 10_000) }
    val days = remember(h) { counts(h, "days") }
    val week = remember(h) { counts(h, "week") }
    val say = head(x, days)
    Row(Modifier.fillMaxWidth().padding(top = 22.dp)) {
        Column(Modifier.weight(1f).padding(end = 12.dp)) {
            T(say.first, 20f, 600, ls = -.01f, lh = 25f, raw = true)
            T(say.second, 13.5f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 18.5f, raw = true)
        }
        Row(
            Modifier.tap {
                if (!run) work {
                    msg = ""
                    Api.post("/api/census/run").let { if (!it.optBoolean("ok")) msg = it.optString("error").ifEmpty { "Fehler" } }
                    delay(300)
                    j = Api.get("/api/census", 10_000)
                }
            }.padding(vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Ic(Icons.again, 14.dp, p.mut, stroke = 1.9f)
            T(if (run) "Zählt …" else "Neu zählen", 13.5f, 500, p.mut, Modifier.padding(start = 7.dp))
        }
    }
    val note = if (run) {
        if (x!!.optInt("phase") == 2 && x.optInt("total") > 0) two("${nf(x.optInt("done"))} von ${nf(x.optInt("total"))} Nodes gefragt", "${nf(x.optInt("done"))} of ${nf(x.optInt("total"))} nodes asked") else tr("Sucht im LBRY-Netz …")
    } else tr(msg.ifEmpty { x?.optString("error").orEmpty() })
    if (note.isNotEmpty()) Hint(note, Modifier.padding(top = 10.dp), raw = true)
    val now = System.currentTimeMillis() / 1000
    val pts = remember(h, range) { if (range == "7") week else if (range == "30") days.filter { it.t > now - 30 * DAY } else days }
    if (max(days.size, week.size) > 1) {
        Row(Modifier.padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
            listOf("7" to "7 Tage", "30" to "30 Tage", "all" to "Alles").forEach { (k, n) ->
                T(n, 13.5f, 500, if (range == k) p.fg else p.mut, Modifier.tap { range = k; at = -1; Store.put("czr", k) }.padding(vertical = 7.dp))
            }
        }
        if (pts.size > 1) Growth(pts, range, at) { at = it }
    }
    // Die Werte stehen am Ende der Kurve. Unter ihr stehen sie nur, wenn es noch keine gibt oder ein Finger darauf liegt
    val say2 = pts.getOrNull(at) ?: if (pts.size > 1) null else pts.lastOrNull()
    if (pts.isNotEmpty()) FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(18.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        listOf("in 24 Stunden gesehen" to true, "gerade an" to false).forEach { (n, full) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Canvas(Modifier.width(14.dp).height(3.dp)) {
                    drawLine(
                        if (full) p.ac else p.mut, Offset(0f, center.y), Offset(size.width, center.y), 1.5.dp.toPx(), StrokeCap.Round,
                        if (full) null else PathEffect.dashPathEffect(floatArrayOf(.1f, 3.4.dp.toPx())),
                    )
                }
                T(n, 13f, 400, p.mut, Modifier.padding(start = 7.dp))
                if (say2 != null) T(nf(if (full) say2.seen else say2.on), 13f, 600, modifier = Modifier.padding(start = 6.dp), raw = true)
            }
        }
        if (at >= 0 && say2 != null) T(date(say2.t, if (range == "7") "EEE HH:mm" else if (german) "d. MMMM" else "d MMMM"), 13f, 400, p.mut, raw = true)
    }
    if (x == null || x.optInt("v") != 2) return
    Present(x)
    val c = x.sub("copies")
    val part = listOf("1×" to c.optInt("one"), "2×" to c.optInt("two"), "3×" to c.optInt("three"), "4× +" to c.optInt("more"))
    val n = part.sumOf { it.second }
    val est = x.optBoolean("about")
    val sure = x.optBoolean("sure")
    // Mit nur einem Node gibt es nichts zu vergleichen
    if (n > 0 && c.optInt("nodes") > 1) {
        Title("Kopien", tr("wie viele Nodes ein Video haben"))
        part.forEach { (k, v) ->
            val m = if (est) Math.round(x.optLong("videos").toDouble() * v / n) else v.toLong()
            Figure(k, about(m, est) + " " + tr(if (m == 1L) "Video" else "Videos"), pct(100.0 * v / n), v.toFloat() / part.maxOf { it.second })
        }
        if (!sure) Hint("Ältere LBRY Oxide fehlen hier, sie nennen ihre Videos nicht.", Modifier.padding(top = 9.dp))
    }
    val twice = sure && x.optLong("videos") < x.optLong("copies_all")
    Title("Zusammen", about(x.optLong("videos"), est) + " " + tr(if (x.optLong("videos") == 1L) "Video" else if (twice) "verschiedene Videos" else "Videos"))
    if (twice) Figure("", tr("ohne doppelte"), szs(x.optLong("bytes_once")))
    Figure("", tr(if (twice) "mit allen Kopien" else "alles zusammen"), szs(x.optLong("bytes")))
    Hint(
        ago(x.optLong("at")) + ". " + tr("Die Zahlen nennt jeder Node selbst, geprüft sind sie nicht.") + (if (days.any { !it.own }) " " + tr("Ältere Werte der Kurve haben andere Nodes gezählt.") else "") + " " + tr("Dein Handy meldet sich dabei nicht selbst."),
        Modifier.padding(top = 26.dp), raw = true,
    )
}

/** Überschrift eines Abschnitts, rechts klein, worum es geht. */
@Composable
private fun Title(t: String, sub: String) = Row(Modifier.fillMaxWidth().padding(top = 30.dp, bottom = 5.dp), verticalAlignment = Alignment.CenterVertically) {
    T(t, 15.5f, 600, modifier = Modifier.weight(1f))
    T(sub, 12.5f, 400, pal.mut, Modifier.padding(start = 12.dp), align = TextAlign.End, raw = true)
}

/** Zeile mit einem Wert. Ihre Trennlinie zeigt den Anteil. */
@Composable
private fun Figure(k: String, what: String, v: String, part: Float = 0f) {
    val p = pal
    Row(
        Modifier.fillMaxWidth().height(38.dp).drawBehind {
            val y = size.height - .5.dp.toPx()
            drawLine(p.bd, Offset(0f, y), Offset(size.width, y), 1.dp.toPx())
            if (part > 0) drawLine(p.ac.copy(alpha = .85f), Offset(0f, y), Offset(size.width * part, y), 1.5.dp.toPx())
        },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (k.isNotEmpty()) T(k, 13.5f, 400, modifier = Modifier.width(50.dp), raw = true)
        T(what, 13.5f, 400, p.mut, Modifier.weight(1f), max = 1, raw = true)
        T(v, 14f, 600, raw = true)
    }
}

/** Wer sich nur gemeldet hat, steht nicht einzeln da. */
@Composable
private fun Quiet(n: Int, more: Boolean) = Hint(
    if (n == 1) two("1 ${if (more) "weiterer" else "Node"} hat sich gemeldet, antwortet aber nicht.", "1 ${if (more) "more" else "node"} has announced itself but does not answer.") + " " + tr("Ältere Versionen nennen ihre Stunden nicht.")
    else two("${nf(n)} ${if (more) "weitere" else "Nodes"} haben sich gemeldet, antworten aber nicht.", "${nf(n)} ${if (more) "more" else "nodes"} have announced themselves but do not answer.") + " " + tr("Ältere Versionen nennen ihre Stunden nicht."),
    Modifier.padding(top = 9.dp), raw = true,
)

/** Wer war wann da: je Node ein Strich für jede der letzten 24 Stunden. */
@Composable
private fun ColumnScope.Present(x: JSONObject) {
    val p = pal
    val pen = rememberTextMeasurer(8)
    var all by remember { mutableStateOf(false) }
    val a = remember(x) { x.optJSONArray("hours").let { l -> List(24) { i -> l?.optInt(i) ?: 0 } } }
    val list = remember(x) { x.list("list") }
    val first = x.optLong("at") / 3600 * 3600 - 23 * 3600L
    val fresh = System.currentTimeMillis() / 1000 - x.optLong("at") < 3600
    val now = tr("jetzt")
    Title("Nodes", tr("die letzten 24 Stunden"))
    if (list.isEmpty()) return Quiet(x.optInt("mute"), false)
    // Alle zusammen, darunter die Uhrzeiten
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        T("Alle", 13f, 400, p.mut, Modifier.width(56.dp))
        Canvas(Modifier.weight(1f).height(26.dp)) {
            val w = size.width / 24
            val b = minOf(w - 3.dp.toPx(), 9.dp.toPx())
            val top = max(1, a.max())
            a.forEachIndexed { i, v ->
                val hi = max(1.5.dp.toPx(), size.height * v / top)
                drawRoundRect(p.ac.copy(alpha = if (i == 23) .85f else .3f), Offset(i * (size.width - b) / 23, size.height - hi), Size(b, hi), CornerRadius(1.dp.toPx()))
            }
        }
        T(nf(x.optInt("on")) + " " + tr("an"), 13f, 500, modifier = Modifier.width(74.dp), align = TextAlign.End, raw = true)
    }
    Row(Modifier.fillMaxWidth().padding(top = 2.dp, bottom = 3.dp)) {
        Spacer(Modifier.width(56.dp))
        Canvas(Modifier.weight(1f).height(16.dp)) {
            val ink = look(11f, 400, p.mut)
            for (i in listOf(0, 6, 12, 18, 23)) {
                val m = pen.measure(if (i == 23 && fresh) now else clock(first + i * 3600L, i == 0), ink)
                val o = if (i == 0) 0f else if (i == 23) size.width - m.size.width else size.width * i / 24 - m.size.width / 2f
                drawText(m, topLeft = Offset(o, 0f))
            }
        }
        Spacer(Modifier.width(74.dp))
    }
    val l = if (all) list else list.take(24)
    l.forEach { n ->
        val me = n.optBoolean("me")
        val h = n.optString("h")
        Row(Modifier.fillMaxWidth().height(28.dp), verticalAlignment = Alignment.CenterVertically) {
            T(if (me) "Du" else when (n.optString("how")) { "o" -> "Offen"; "d" -> "Direkt"; else -> "Still" }, 13f, if (me) 600 else 400, if (me) p.fg else p.mut, Modifier.width(56.dp), max = 1)
            Canvas(Modifier.weight(1f).height(13.dp)) {
                val w = size.width / 24
                val b = minOf(w - 3.dp.toPx(), 9.dp.toPx())
                for (i in 0 until 24) {
                    val on = h.getOrNull(i) == '1'
                    val hi = if (on) size.height else 1.6.dp.toPx()
                    drawRoundRect(if (on) p.ac.copy(alpha = if (me) .82f else .5f) else p.fg.copy(alpha = .14f), Offset(i * (size.width - b) / 23, (size.height - hi) / 2), Size(b, hi), CornerRadius(1.dp.toPx()))
                }
            }
            T(if (n.has("up")) szs(n.optLong("bytes")) else "–", 13f, 500, modifier = Modifier.width(74.dp), max = 1, align = TextAlign.End, raw = true)
        }
    }
    val mute = x.optInt("mute")
    val seen = x.optInt("seen") - mute
    if (list.size > l.size) {
        T(
            if (seen > list.size) two("Die ${nf(list.size)} größten zeigen", "Show the ${nf(list.size)} largest") else two("Alle ${nf(list.size)} zeigen", "Show all ${nf(list.size)}"),
            13.5f, 500, p.ac, Modifier.tap { all = true }.padding(vertical = 9.dp), raw = true,
        )
    } else if (seen > list.size) {
        Hint(two("Gezeigt sind die ${nf(list.size)} größten von ${nf(seen)}.", "These are the ${nf(list.size)} largest of ${nf(seen)}."), Modifier.padding(top = 9.dp), raw = true)
    }
    if (mute > 0) Quiet(mute, true)
    val lo = a.min()
    val av = Math.round(a.average()).toInt()
    val sum = if (lo == a.max()) two("Es ${if (lo == 1) "war" else "waren"} durchgehend ${nf(lo)} an.", "${nf(lo)} ${if (lo == 1) "was" else "were"} on all the time.")
    else if (av == lo) two(if (av == 1) "Meist war 1 an." else "Meist waren ${nf(av)} zugleich an.", "Mostly ${nf(av)} ${if (av == 1) "was" else "were"} on.")
    else clock(first + a.indexOf(lo) * 3600L, true).let { t -> two("Im Schnitt waren ${nf(av)} zugleich an, am wenigsten ${nf(lo)} gegen $t.", "On average ${nf(av)} were on at the same time, the fewest ${nf(lo)} around $t.") }
    Hint(tr("Ein Strich ist eine Stunde.") + " " + sum, Modifier.padding(top = 10.dp), raw = true)
    Hint("Offen: von außen erreichbar. Direkt: Der Router ist zu, andere LBRY Oxide kommen trotzdem durch. Still: hat sich gemeldet, antwortet aber nicht.", Modifier.padding(top = 9.dp))
}

/** Die Kurve: durchgezogen, wer in 24 Stunden da war, gepunktet, wer gerade an war. Mit dem Finger lässt sich jede Zählung ablesen. */
@Composable
private fun Growth(l: List<Count>, range: String, at: Int, pick: (Int) -> Unit) {
    val p = pal
    val pen = rememberTextMeasurer(16)
    val t0 = l.first().t
    val t1 = max(l.last().t, t0 + 1)
    val most = max(1, l.maxOf { it.seen })
    val today = tr("heute")
    val long = range == "all" && t1 - t0 > 300 * DAY
    Canvas(
        Modifier.padding(top = 6.dp).fillMaxWidth().height(134.dp).pointerInput(l) {
            val near = { x: Float -> val t = t0 + (t1 - t0) * (x / size.width).toDouble(); l.indices.minBy { abs(l[it].t - t) } }
            awaitEachGesture {
                val d = awaitFirstDown()
                pick(near(d.position.x))
                val s = awaitHorizontalTouchSlopOrCancellation(d.id) { c, _ -> c.consume() }
                if (s != null) horizontalDrag(s.id) { pick(near(it.position.x)); it.consume() }
                pick(-1)
            }
        },
    ) {
        val last = l.last()
        val big = pen.measure(nf(last.seen), look(12f, 600, p.fg))
        val small = pen.measure(nf(last.on), look(12f, 400, p.mut))
        val left = 1.dp.toPx()
        val right = size.width - 11.dp.toPx() - max(big.size.width, small.size.width)
        val high = 11.dp.toPx()
        val low = size.height - 23.dp.toPx()
        val px = { t: Long -> left + (right - left) * ((t - t0).toDouble() / (t1 - t0)).toFloat() }
        val py = { v: Int -> low - (low - high) * v / most }
        val way = { f: (Count) -> Int ->
            Path().apply {
                l.forEachIndexed { i, c ->
                    val a = px(c.t)
                    val b = py(f(c))
                    if (i == 0) moveTo(a, b) else {
                        val q = l[i - 1]
                        val m = (px(q.t) + a) / 2
                        cubicTo(m, py(f(q)), m, b, a, b)
                    }
                }
            }
        }
        drawLine(p.fg.copy(alpha = .12f), Offset(0f, low), Offset(right, low), 1.dp.toPx())
        drawPath(way { it.on }, p.mut, style = Stroke(1.3.dp.toPx(), cap = StrokeCap.Round, pathEffect = PathEffect.dashPathEffect(floatArrayOf(.1f, 4.dp.toPx()))))
        drawPath(way { it.seen }, p.ac, style = Stroke(1.6.dp.toPx(), cap = StrokeCap.Round))
        // Am Ende stehen beide Werte, außer sie sind gleich
        val ya = py(last.seen) - big.size.height / 2f
        drawText(big, topLeft = Offset(right + 7.dp.toPx(), ya))
        if (last.on != last.seen) drawText(small, topLeft = Offset(right + 7.dp.toPx(), max(py(last.on) - small.size.height / 2f, ya + 13.dp.toPx())))
        val ink = look(11f, 400, p.mut)
        for (i in 0..3) {
            val t = t0 + (t1 - t0) * i / 3
            val m = pen.measure(if (i == 3 && System.currentTimeMillis() / 1000 - t1 < 18 * 3600) today else if (long) date(t, "MMM yyyy") else short(t), ink)
            val a = if (i == 0) left else if (i == 3) size.width - m.size.width else px(t) - m.size.width / 2f
            drawText(m, topLeft = Offset(a, low + 6.dp.toPx()))
        }
        val c = l.getOrNull(at) ?: last
        val a = px(c.t)
        if (at >= 0) drawLine(p.fg.copy(alpha = .22f), Offset(a, high - 4.dp.toPx()), Offset(a, low), 1.dp.toPx())
        drawCircle(p.ac, 2.9.dp.toPx(), Offset(a, py(c.seen)))
        drawCircle(p.mut, 2.2.dp.toPx(), Offset(a, py(c.on)))
    }
}
