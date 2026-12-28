package org.lbrynode.droid

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitHorizontalTouchSlopOrCancellation
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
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
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.log10
import kotlin.math.max
import kotlin.math.sin
import kotlin.math.sqrt

/* Zensus: wie viele LBRY Oxide es gibt und was sie zusammen halten. Gezählt wird im Node (census.rs). Das Handy zählt nur, wenn man es
   verlangt, und meldet sich selbst nicht. Ältere Werte der Kurve kommen aus den Berichten der anderen. */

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

private fun runs(s: Long): String = if (s >= 2 * DAY) two("${s / DAY} Tagen", "${s / DAY} days") else if (s >= 7200) two("${s / 3600} Stunden", "${s / 3600} hours") else two("${max(1, s / 60)} Minuten", "${max(1, s / 60)} minutes")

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
            T(say.first, 21f, 600, ls = -.01f, lh = 26f, raw = true)
            T(say.second, 13.5f, 400, p.mut, Modifier.padding(top = 5.dp), lh = 18.5f, raw = true)
        }
        Row(
            Modifier.clip(CircleShape).border(1.dp, p.bd, CircleShape).tap {
                if (!run) work {
                    msg = ""
                    Api.post("/api/census/run").let { if (!it.optBoolean("ok")) msg = it.optString("error").ifEmpty { "Fehler" } }
                    delay(300)
                    j = Api.get("/api/census", 10_000)
                }
            }.padding(14.dp, 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Ic(Icons.again, 14.dp, if (run) p.mut else p.ac, stroke = 2f)
            T(if (run) "Zählt …" else "Neu zählen", 13.5f, 500, if (run) p.mut else p.fg, Modifier.padding(start = 8.dp))
        }
    }
    val note = if (run) {
        if (x!!.optInt("phase") == 2 && x.optInt("total") > 0) two("${nf(x.optInt("done"))} von ${nf(x.optInt("total"))} Nodes gefragt", "${nf(x.optInt("done"))} of ${nf(x.optInt("total"))} nodes asked") else tr("Sucht im LBRY-Netz …")
    } else tr(msg.ifEmpty { x?.optString("error").orEmpty() })
    if (note.isNotEmpty()) Hint(note, Modifier.padding(top = 10.dp), raw = true)
    val now = System.currentTimeMillis() / 1000
    val pts = remember(h, range) { if (range == "7") week else if (range == "30") days.filter { it.t > now - 30 * DAY } else days }
    if (max(days.size, week.size) > 1) {
        Row(Modifier.padding(top = 16.dp, bottom = 4.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            listOf("7" to "7 Tage", "30" to "30 Tage", "all" to "Alles").forEach { (k, n) ->
                T(
                    n, 13.5f, 500, if (range == k) p.fg else p.mut,
                    Modifier.clip(CircleShape).background(if (range == k) p.soft else Color.Transparent).tap { range = k; at = -1; Store.put("czr", k) }.padding(14.dp, 8.dp),
                )
            }
        }
        if (pts.size > 1) Growth(pts, range, at) { at = it }
    }
    (pts.getOrNull(at) ?: pts.lastOrNull())?.let { c ->
        FlowRow(Modifier.padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(18.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Dot(p.ac, 9.dp)
                T("in 24 Stunden gesehen", 13.5f, 400, p.mut, Modifier.padding(start = 7.dp, end = 6.dp))
                T(nf(c.seen), 13.5f, 600, raw = true)
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Canvas(Modifier.width(16.dp).height(3.dp)) { for (i in 0..3) drawCircle(p.mut, 1.1.dp.toPx(), Offset((1.5f + i * 4.3f).dp.toPx(), center.y)) }
                T("gerade an", 13.5f, 400, p.mut, Modifier.padding(start = 7.dp, end = 6.dp))
                T(nf(c.on), 13.5f, 600, raw = true)
            }
            if (at >= 0) T(date(c.t, if (range == "7") "EEE HH:mm" else if (german) "d. MMMM" else "d MMMM"), 13.5f, 400, p.mut, raw = true)
        }
    }
    if (x == null || x.optInt("v") != 2) return
    Hint(ago(x.optLong("at")) + ". " + (if (pts.any { !it.own }) tr("Ältere Werte haben andere Nodes gezählt.") + " " else "") + tr("Dein Handy meldet sich dabei nicht selbst."), Modifier.padding(top = 7.dp, bottom = 14.dp), raw = true)
    Line()
    val part = { k: String, n: String -> x.optInt(k).let { if (it > 0) nf(it) + " " + tr(n) else "" } }
    Topic(null, p.ac, "Nodes", listOf(part("open", "offen"), part("direct", "direkt"), part("silent", "still")).filter { it.isNotEmpty() }.joinToString(", "), nf(x.optInt("seen"))) { NodeMap(x) }
    Topic(
        null, p.ac, "Zusammen gesichert",
        nf(x.optLong("videos")) + " " + tr(if (!x.optBoolean("sure")) "Videos, einige davon vielleicht mehrfach" else if (x.optLong("videos") < x.optLong("copies_all")) "verschiedene Videos" else "Videos"), szs(x.optLong("bytes_once")),
    ) {
        if (x.optBoolean("sure") && x.optLong("videos") < x.optLong("copies_all")) {
            Hint(two("Mit allen Kopien sind es ${nf(x.optLong("copies_all"))} Videos und ${szs(x.optLong("bytes"))}.", "Including all copies, that is ${nf(x.optLong("copies_all"))} videos and ${szs(x.optLong("bytes"))}."), Modifier.padding(bottom = 8.dp), raw = true)
        }
        val of = pct(100 * x.optLong("bytes_once") / 9.4e15)
        Hint(
            two(
                "Im ganzen LBRY-Netz liegen rund 9,4 PB, hochgerechnet aus unserer Messung vom 28. November 2026. Davon halten die LBRY Oxide $of.",
                "The whole LBRY network holds around 9.4 PB, extrapolated from our measurement of 28 November 2026. The LBRY Oxide nodes hold $of of it.",
            ),
            raw = true,
        )
        Hint("Die Zahlen nennt jeder Node selbst, geprüft sind sie nicht.", Modifier.padding(top = 8.dp))
    }
    val c = x.sub("copies")
    val n = c.optInt("one") + c.optInt("two") + c.optInt("more")
    if (n > 0) Topic(null, p.ac, "Kopien", tr("der Videos liegen nur bei einem einzigen Node"), pct(100.0 * c.optInt("one") / n)) { Copies(c, n, x.optBoolean("sure")) }
    val vers = x.rows("vers")
    if (vers.isNotEmpty()) {
        val all = vers.sumOf { it.optInt(1) }
        Topic(null, p.ac, "Versionen", two("${nf(vers[0].optInt(1))} von ${nf(all)} auf dem neuesten Stand", "${nf(vers[0].optInt(1))} of ${nf(all)} up to date"), vers[0].optString(0)) {
            val most = max(1, vers.maxOf { it.optInt(1) })
            vers.take(12).forEachIndexed { i, v ->
                Row(Modifier.fillMaxWidth().padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                    T(v.optString(0), 13.5f, 400, if (i == 0) p.fg else p.mut, Modifier.width(74.dp), max = 1, raw = true)
                    Box(Modifier.weight(1f)) { Bar(v.optInt(1).toFloat() / most, if (i == 0) p.ac else p.ac.copy(alpha = .42f)) }
                    T(nf(v.optInt(1)), 13.5f, 400, modifier = Modifier.width(44.dp), align = TextAlign.End, raw = true)
                }
            }
        }
    }
}

/** Die Kurve: durchgezogen, wer in 24 Stunden da war, gepunktet, wer gerade an ist. Mit dem Finger lässt sich jede Zählung ablesen. */
@Composable
private fun Growth(l: List<Count>, range: String, at: Int, pick: (Int) -> Unit) {
    val p = pal
    val pen = rememberTextMeasurer(24)
    val t0 = l.first().t
    val t1 = max(l.last().t, t0 + 1)
    val most = max(1, l.maxOf { it.seen })
    val step = listOf(1, 2, 5, 10, 20, 50, 100, 200, 500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000).firstOrNull { it * 3 >= most } ?: 100_000
    val top = max(step * 2, (most + step - 1) / step * step)
    val today = tr("heute")
    val long = range == "all" && t1 - t0 > 300 * DAY
    Canvas(
        Modifier.padding(top = 8.dp).fillMaxWidth().height(190.dp).pointerInput(l) {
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
        val left = 2.dp.toPx()
        val right = size.width - 14.dp.toPx()
        val high = 18.dp.toPx()
        val low = size.height - 24.dp.toPx()
        val px = { t: Long -> left + (right - left) * ((t - t0).toDouble() / (t1 - t0)).toFloat() }
        val py = { v: Int -> low - (low - high) * v / top }
        val ink = look(10.5f, 400, p.mut)
        for (v in step..top step step) {
            drawLine(p.fg.copy(alpha = .07f), Offset(left, py(v)), Offset(right, py(v)), 1.dp.toPx())
            val m = pen.measure(nf(v), ink)
            drawText(m, topLeft = Offset(left, py(v) - m.size.height - 2.dp.toPx()))
        }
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
        val line = way { it.seen }
        val area = Path().apply { addPath(line); lineTo(px(t1), low); lineTo(px(t0), low); close() }
        drawPath(area, Brush.verticalGradient(listOf(p.ac.copy(alpha = .3f), p.ac.copy(alpha = 0f)), 0f, low))
        drawPath(line, p.ac, style = Stroke(2.3.dp.toPx(), cap = StrokeCap.Round))
        drawPath(way { it.on }, p.fg.copy(alpha = .45f), style = Stroke(1.6.dp.toPx(), cap = StrokeCap.Round, pathEffect = PathEffect.dashPathEffect(floatArrayOf(.1f, 5.dp.toPx()))))
        for (i in 0..3) {
            val t = t0 + (t1 - t0) * i / 3
            val m = pen.measure(if (i == 3 && System.currentTimeMillis() / 1000 - t1 < 18 * 3600) today else if (long) date(t, "MMM yyyy") else short(t), ink)
            val a = if (i == 0) left else if (i == 3) size.width - m.size.width else px(t) - m.size.width / 2f
            drawText(m, topLeft = Offset(a, low + 7.dp.toPx()))
        }
        val c = l.getOrNull(at) ?: l.last()
        val a = px(c.t)
        if (at >= 0) drawLine(p.fg.copy(alpha = .22f), Offset(a, high), Offset(a, low), 1.dp.toPx())
        drawCircle(p.ac.copy(alpha = .2f), 9.dp.toPx(), Offset(a, py(c.seen)))
        drawCircle(p.ac, 4.3.dp.toPx(), Offset(a, py(c.seen)))
        drawCircle(p.fg.copy(alpha = .75f), 3.dp.toPx(), Offset(a, py(c.on)))
    }
}

private val HOW = mapOf("o" to "Von außen erreichbar", "d" to "Direkt erreichbar, ohne offenen Port", "s" to "Hat nicht geantwortet")

/** Die Nodes als Karte: du in der Mitte, die Größe zeigt, wie viel ein Node hält. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.NodeMap(x: JSONObject) {
    val p = pal
    val pen = rememberTextMeasurer(24)
    val l = remember(x) { x.list("list").filter { !it.optBoolean("me") }.take(60) }
    var on by remember(x) { mutableIntStateOf(-1) }
    val most = max(1L, l.maxOfOrNull { it.optLong("bytes") } ?: 1L)
    // Lage im Feld 366 mal 286, vom größten Node innen nach außen
    val pos = remember(l) {
        l.indices.map { i ->
            val a = -2.2 + i * 2.39996
            val q = if (l.size == 1) .55 else .42 + .58 * sqrt((i + .5) / l.size)
            Offset((183 + 148 * q * cos(a)).toFloat(), (140 + 104 * q * sin(a)).toFloat())
        }
    }
    val rad = { j: JSONObject -> if (!j.has("ver")) 4.5f else 4.5f + 12f * sqrt(j.optLong("bytes").toDouble() / most).toFloat() }
    val you = tr("Du")
    Canvas(
        Modifier.align(Alignment.CenterHorizontally).widthIn(max = 460.dp).fillMaxWidth().aspectRatio(366f / 286f).pointerInput(pos) {
            detectTapGestures { o ->
                val k = 366f / size.width
                on = pos.indices.minByOrNull { hypot(pos[it].x - o.x * k, pos[it].y - o.y * k) }?.takeIf { hypot(pos[it].x - o.x * k, pos[it].y - o.y * k) < 26 } ?: -1
            }
        },
    ) {
        val k = size.width / 366f
        val mid = Offset(183 * k, 140 * k)
        for (r in listOf(62f, 112f, 158f)) {
            drawOval(p.fg.copy(alpha = .06f), Offset(mid.x - r * k, mid.y - r * .8f * k), Size(2 * r * k, 1.6f * r * k), style = Stroke(k, pathEffect = PathEffect.dashPathEffect(floatArrayOf(1.5f * k, 5 * k))))
        }
        l.forEachIndexed { i, j ->
            val how = j.optString("how")
            drawLine(
                if (how == "s") p.mut.copy(alpha = .28f) else p.ac.copy(alpha = if (how == "o") .5f else .34f), mid, pos[i] * k, (if (how == "o") 1.5f else 1.1f) * k,
                pathEffect = if (how == "s") PathEffect.dashPathEffect(floatArrayOf(3 * k, 5 * k)) else null,
            )
        }
        drawCircle(Brush.radialGradient(listOf(p.ac.copy(alpha = .34f), p.ac.copy(alpha = 0f)), mid, 46 * k), 46 * k, mid)
        val label = { s: String, o: Offset, c: Color ->
            val m = pen.measure(s, look(11f, 400, c))
            drawText(m, topLeft = Offset(o.x - m.size.width / 2f, o.y))
        }
        l.forEachIndexed { i, j ->
            val o = pos[i] * k
            val r = rad(j) * k
            when (j.optString("how")) {
                "o" -> drawCircle(p.ac, r, o)
                "d" -> {
                    drawCircle(p.bg, r, o)
                    drawCircle(p.ac, r, o, style = Stroke(1.9f * k))
                }
                else -> {
                    drawCircle(p.bg, r, o)
                    drawCircle(p.mut, r, o, style = Stroke(1.3f * k, pathEffect = PathEffect.dashPathEffect(floatArrayOf(2 * k, 2.4f * k))))
                }
            }
            if (i == on) drawCircle(p.fg.copy(alpha = .85f), r + 5 * k, o, style = Stroke(1.3f * k))
            if (i < 5 && j.optLong("bytes") > most / 200) label(szs(j.optLong("bytes")), Offset(o.x, o.y + r + 4 * k), p.mut)
        }
        drawCircle(p.bg, 8 * k, mid)
        drawCircle(p.fg.copy(alpha = .6f), 8 * k, mid, style = Stroke(1.6f * k))
        label(you, Offset(mid.x, mid.y + 12 * k), p.fg)
    }
    FlowRow(Modifier.align(Alignment.CenterHorizontally).padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        listOf("open" to "offen", "direct" to "direkt", "silent" to "still").forEach { (key, name) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Canvas(Modifier.width(10.dp).height(10.dp)) {
                    val r = size.width / 2 - 1.dp.toPx()
                    if (key == "open") drawCircle(p.ac, r)
                    else drawCircle(if (key == "direct") p.ac else p.mut, r, style = Stroke(1.6.dp.toPx(), pathEffect = if (key == "direct") null else PathEffect.dashPathEffect(floatArrayOf(2.dp.toPx(), 2.dp.toPx()))))
                }
                T(name, 13.5f, 400, p.mut, Modifier.padding(start = 7.dp, end = 5.dp))
                T(nf(x.optInt(key)), 13.5f, 600, raw = true)
            }
        }
    }
    Card(Modifier.padding(top = 12.dp)) {
        val j = l.getOrNull(on)
        if (j == null) Hint("Tippe auf einen Kreis.") else Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f).padding(end = 10.dp)) {
                T(HOW[j.optString("how")] ?: "", 14.5f, 600, lh = 18f)
                T(
                    if (j.has("ver")) tr("Version") + " " + j.optString("ver") + " · " + two("läuft seit ", "running for ") + runs(j.optLong("up")) else tr(if (j.optBoolean("on")) "Gerade an, aber nicht zu erreichen" else "In den letzten 24 Stunden gesehen"),
                    13f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 17f, raw = true,
                )
            }
            if (j.has("ver")) Column(horizontalAlignment = Alignment.End) {
                T(szs(j.optLong("bytes")), 14.5f, 600, raw = true)
                T(nf(j.optLong("videos")) + " " + tr(if (j.optLong("videos") == 1L) "Video" else "Videos"), 13f, 400, p.mut, Modifier.padding(top = 3.dp), raw = true)
            }
        }
    }
    Hint(
        tr("„Direkt“ heißt: Der Router lässt von außen niemanden herein, andere LBRY Oxide kommen trotzdem durch. „Still“ ist, wer sich gemeldet hat, aber nicht antwortet, weil er aus ist oder nicht zu erreichen.") +
            if (x.optInt("seen") > 61) " " + tr("Gezeigt sind die 60 größten.") else "",
        Modifier.padding(top = 12.dp), raw = true,
    )
}

/** Wie viele Kopien es gibt: ein Balken, darunter ein Kästchen je Video der Stichprobe. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Copies(c: JSONObject, n: Int, sure: Boolean) {
    val p = pal
    val l = listOf(Triple(c.optInt("one"), .3f, "1 Kopie"), Triple(c.optInt("two"), .64f, "2 Kopien"), Triple(c.optInt("more"), 1f, "3 und mehr"))
    Row(Modifier.fillMaxWidth().height(9.dp), horizontalArrangement = Arrangement.spacedBy(3.dp)) {
        l.filter { it.first > 0 }.forEach { (v, a, _) -> Box(Modifier.weight(max(v.toFloat() / n, .012f)).height(9.dp).clip(CircleShape).background(p.ac.copy(alpha = a))) }
    }
    FlowRow(Modifier.padding(top = 11.dp), horizontalArrangement = Arrangement.spacedBy(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        l.forEach { (v, a, s) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Dot(p.ac.copy(alpha = a), 9.dp)
                T(s, 13.5f, 400, p.mut, Modifier.padding(start = 7.dp, end = 5.dp))
                T(pct(100.0 * v / n), 13.5f, 600, raw = true)
            }
        }
    }
    val each = c.optString("each")
    val wide = 33
    val rows = (each.length + wide - 1) / wide
    if (rows > 0) Canvas(Modifier.padding(top = 13.dp).fillMaxWidth().aspectRatio(wide.toFloat() / rows)) {
        val s = size.width / wide
        val g = 1.dp.toPx()
        each.forEachIndexed { i, q ->
            drawRoundRect(p.ac.copy(alpha = if (q == '1') .28f else if (q == '2') .62f else 1f), Offset(i % wide * s + g, i / wide * s + g), Size(s - 2 * g, s - 2 * g), CornerRadius(2.dp.toPx()))
        }
    }
    Hint(
        tr(if (each.length < 512) "Jedes Kästchen ist ein Video. Je kräftiger, desto mehr LBRY Oxide haben es." else "Jedes Kästchen ist ein Video aus einer Stichprobe von 512. Je kräftiger, desto mehr LBRY Oxide haben es.") +
            if (sure) "" else " " + tr("Nodes vor Version 0.8.1 fehlen hier, sie nennen keine Stichprobe."),
        Modifier.padding(top = 10.dp), raw = true,
    )
}
