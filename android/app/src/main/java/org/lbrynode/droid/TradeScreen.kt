package org.lbrynode.droid

import android.graphics.Paint
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import org.json.JSONObject
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

val UP = Color(0xff2e9e5b)
val DOWN = Color(0xffd9534f)
val MID = Color(0xffe0a800)

/** Der Handel hat wie auf der Webseite sein eigenes dunkles Aussehen, auch im hellen Design. */
private val NIGHT = Pal(Color(0xff0e1217), Color(0xffeaecef), Color(0xff848e9c), Color(0xff151a21), Color(0xff1e2329), Color(0xff262e38), UP, UP.copy(alpha = .16f), true)
private val PANEL: Color @Composable get() = if (pal.kl) pal.card else Color(0xff12171d)

/** Ruhiger Knopf des Handels. on: gewählt, fill: volle Farbe */
@Composable
fun KBtn(s: String, modifier: Modifier = Modifier, on: Boolean = false, fill: Color? = null, live: Boolean = true, raw: Boolean = false, pad: Dp = 12.dp, act: () -> Unit) {
    val p = pal
    val r = RoundedCornerShape(8.dp)
    T(
        s, 14f, if (on || fill != null) 700 else 400, (if (fill != null) Color.White else p.fg).copy(alpha = if (live) 1f else .45f),
        modifier.clip(r).background(fill?.copy(alpha = if (live) 1f else .5f) ?: p.soft).border(if (on) 2.dp else 1.dp, if (on) UP else if (fill != null) Color.Transparent else p.bd, r).tap { if (live) act() }.padding(pad, 9.dp),
        max = 1, raw = raw, align = TextAlign.Center,
    )
}

private val COL = mapOf(
    "LBC" to (0xff0b7a5c to "L"), "LTC" to (0xff345d9d to "Ł"), "KMD" to (0xff2b6ea8 to "K"), "DOGE" to (0xffc2a633 to "Ð"), "DGB" to (0xff0066cc to "D"), "FIRO" to (0xff9b1c2e to "F"),
    "DASH" to (0xff1c75bc to "D"), "BCH" to (0xff0ac18e to "B"), "QTUM" to (0xff2e9ad0 to "Q"), "BTC" to (0xfff7931a to "₿"),
)

/** Runder Punkt mit Buchstabe je Coin, keine Marken-Logos */
@Composable
fun CoinDot(c: String, size: Dp = 18.dp) {
    val k = COL[c.substringBefore('-')] ?: (0xff666666 to c.take(1))
    Box(Modifier.size(size).background(Color(k.first), CircleShape), Alignment.Center) { T(k.second, size.value * .56f, 700, Color.White, raw = true) }
}

@Composable
fun Coin(c: String, w: Int = 400) = Row(verticalAlignment = Alignment.CenterVertically) {
    CoinDot(c)
    T(c, 14f, w, modifier = Modifier.padding(start = 5.dp), raw = true)
}

/** Reiter mit grünem Strich darunter */
@Composable
fun KTabs(l: List<Pair<String, String>>, on: String, modifier: Modifier = Modifier, pick: (String) -> Unit) {
    val p = pal
    if (p.kl) return Row(modifier.padding(bottom = 8.dp)) { KChoice(l, on, pick = pick) }
    Column(modifier) {
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState())) {
            l.forEach { (k, n) ->
                val s = k == on
                T(
                    n, 14f, if (s) 700 else 400, p.fg.copy(alpha = if (s) 1f else .7f),
                    Modifier.tap { pick(k) }.drawBehind { if (s) drawRect(UP, Offset(0f, size.height - 2.dp.toPx()), Size(size.width, 2.dp.toPx())) }.padding(12.dp, 9.dp),
                )
            }
        }
        Line()
    }
}

/** Aufklappbarer Hinweis des Handels */
@Composable
fun KInfo(s: String, start: Boolean = false, raw: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    val p = pal
    var open by remember { mutableStateOf(start) }
    Row(Modifier.tap { open = !open }.padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(14.dp).border(1.dp, p.mut.copy(alpha = .6f), CircleShape), Alignment.Center) { T("i", 8.5f, 600, p.mut, raw = true) }
        T(s, 13f, 400, p.mut, Modifier.padding(start = 7.dp), raw = raw)
    }
    if (open) Column(Modifier.padding(bottom = 8.dp), content = content)
}

@Composable
fun ColumnScope.TradePage() {
    val outer = pal
    LaunchedEffect(Unit) {
        Kd.init()
        Kd.watch()
    }
    val slow = when (Prefs.energy) { "low" -> 15_000L; "mid" -> 8_000L; else -> 4_000L }
    Poll(slow + 1_000, Kd.konto) {
        Kd.status()
        if (Kd.konto) {
            Kd.account()
            if (Kd.tab == "handeln" || Kd.tab == "portfolio") Kd.balances()
        }
    }
    val on = Kd.run
    val book = on && (Kd.tab == "markt" || Kd.tab == "handeln")
    Poll(slow, book, Kd.rel) { if (book) Kd.book() }
    Poll(if (book) 300_000 else 60_000, on) { if (on) Kd.partnersPull() }
    Poll(20_000, on, Kd.konto) { if (on && Kd.konto) Kd.own() }
    // Im klassischen Look bleibt der Handel in dessen Farben, nur der Akzent ist wie immer das Grün des Kaufens
    CompositionLocalProvider(LocalPal provides if (outer.kl) outer.copy(ac = UP) else NIGHT) {
        val p = pal
        val r = RoundedCornerShape(10.dp)
        Column(Modifier.padding(top = 16.dp).fillMaxWidth().then(if (outer.dark || outer.kl) Modifier else Modifier.clip(r).background(p.bg).padding(12.dp, 0.dp, 12.dp, 14.dp))) {
            Sec("Handel (Atomic Swaps)", 12.dp)
            if (Kd.tab == "konto") KInfo("Was ist das?") {
                Hint("Tausche LBC direkt gegen andere Coins, ohne Börse, über das Komodo DeFi Framework (KDF). Orderbuch und Preisverlauf siehst du ohne Konto. Für Guthaben und Einzahlungen legst du ein eigenes Handelskonto an (mit Passwort und 12 Wörtern). Es ist vom LBC-Wallet des Nodes getrennt. Kaufen und Verkaufen sind nach jedem Start gesperrt und gehen nur mit eingeschaltetem Handelskonto, nach bewusster Freischaltung und mit Bestätigung je Order.")
            }
            Power()
            Main()
            when (Kd.tab) {
                "handeln" -> Deal()
                "portfolio" -> Portfolio()
                "konto" -> Account()
                "feed" -> Announce()
                else -> Market()
            }
        }
    }
}

/** Zustand von KDF und der Knopf zum Ein- und Ausschalten */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Power() {
    val p = pal
    val j = Kd.st
    if (j.length() == 0) return Hint("lade …")
    val job = j.sub("job")
    val miss = listOf("bin" to "Programm kdf", "coins" to "Datei coins", "electrums" to "Datei electrums.json").filter { !j.optBoolean(it.first) }.map { tr(it.second) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        if (Kd.run) Dot(p.fg, 9.dp, Modifier.padding(end = 6.dp))
        T(
            if (Kd.run) "KDF " + tr("läuft") + " · " + (j.optLong("secs") / 60).let { if (it >= 60) "${it / 60} h ${it % 60} min" else "$it min" }
            else if (miss.isNotEmpty()) tr("nicht eingerichtet") + ": " + tr("es fehlt") + " " + miss.joinToString(", ") else tr("bereit, aus"),
            13f, 400, raw = true, lh = 19f,
        )
    }
    j.optString("err").let { if (it.isNotEmpty() && it != "null") Hint(it) }
    if (job.optBoolean("running")) T("⏳ " + tr(job.optString("phase")), 13f, 400, modifier = Modifier.padding(top = 3.dp), raw = true)
    else job.optString("err").let { if (it.isNotEmpty() && it != "null") Hint(it) }
    if (miss.isNotEmpty() && !job.optBoolean("supported")) Hint("Für dieses Gerät gibt es kein fertiges KDF (nur Linux x86-64 und Windows x86-64).")
    FlowRow(Modifier.padding(top = 9.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (!Kd.run && miss.isNotEmpty() && job.optBoolean("supported")) KBtn("KDF einrichten", live = !job.optBoolean("running")) {
            Ask.open(tr("Coin-Liste laden?") + "\n\n" + tr("Quelle") + ": raw.githubusercontent.com/KomodoPlatform/coins\n" + tr("Das Programm KDF steckt schon in der App. Geladen werden nur die Daten für LBC und die Partner-Coins und ihre Server."), "Laden") {
                Kd.act("/api/kdf/install", "Installation gestartet")
            }
        }
        if (Kd.run) KBtn("Ausschalten") {
            Kd.stop("Es läuft ein Swap. Beendest du KDF jetzt, wird er unterbrochen. KDF versucht beim nächsten Start mit demselben Konto, ihn fortzusetzen. Ob das klappt, hängt vom Stand des Swaps und vom Partner ab, im schlimmsten Fall bleibt Geld bis zur Rückgabe gesperrt. Trotzdem beenden?", { Kd.msg = it }) { Kd.msg = "beendet" }
        } else if (miss.isEmpty()) KBtn("Einschalten") { Kd.act("/api/kdf/start", "gestartet") }
        if (Kd.msg.isNotEmpty()) Hint(Kd.msg, Modifier.padding(top = 9.dp))
    }
}

@Composable
private fun Main() {
    val p = pal
    val l = listOf("markt" to "Markt", "handeln" to "Handeln", "portfolio" to "Portfolio", "konto" to "Konto", "feed" to "Ankündigen")
    if (p.kl) return KChoice(l, Kd.tab, Modifier.padding(top = 12.dp).fillMaxWidth(), wide = true) { Kd.show(it) }
    Row(Modifier.padding(top = 12.dp).fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(p.card).padding(3.dp)) {
        l.forEach { (k, n) ->
            val on = k == Kd.tab
            T(
                n, if (german) 12.5f else 14f, if (on) 700 else 400, if (on) Color.White else p.fg.copy(alpha = .75f),
                Modifier.weight(if (k == "feed") 1.2f else 1f).clip(RoundedCornerShape(9.dp)).background(if (on) Color(0xff232b35) else Color.Transparent).tap { Kd.show(k) }.padding(1.dp, 10.dp), max = 1, align = TextAlign.Center,
            )
        }
    }
}

/* ---- Markt ---- */

@Composable
private fun ColumnScope.Market() {
    if (Kd.run) {
        Chips()
        Ticker()
        Stats()
        KTabs(listOf("chart" to "Chart", "book" to "Orderbuch", "depth" to "Tiefe", "trend" to "Trend", "scan" to "Paare"), Kd.view, Modifier.padding(top = 12.dp)) { Kd.view = it }
        when (Kd.view) {
            "book" -> Book()
            "depth" -> Depth()
            "trend" -> Trend()
            "scan" -> Scan()
            else -> Chart1()
        }
    }
    KInfo("Märkte") { Markets() }
}

@Composable
fun Chips() = Row(Modifier.padding(top = 14.dp).fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
    val p = pal
    Kd.partners.forEach { c ->
        val on = c == Kd.rel
        Row(
            Modifier.clip(CircleShape).background(p.soft).border(if (on) 2.dp else 1.dp, if (on) UP else p.bd, CircleShape).tap { Kd.pick(c) }.padding(12.dp, 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) { Coin(c, if (on) 700 else 400) }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Ticker() {
    val p = pal
    val cur = Kd.mid
    if (!(cur > 0)) return
    var flash by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(Kd.jump, cur) {
        if (Kd.jump == 0) return@LaunchedEffect
        for (i in 10 downTo 0) {
            flash = i / 10f
            delay(80)
        }
        Kd.jump = 0
    }
    FlowRow(Modifier.padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(Modifier.height(32.dp), verticalAlignment = Alignment.CenterVertically) {
            CoinDot("LBC")
            T("LBC", 14f, 400, modifier = Modifier.padding(start = 5.dp))
            T("   /   ", 14f, 400, raw = true)
            Coin(Kd.rel)
        }
        Box(Modifier.height(32.dp), Alignment.Center) {
            T(px(cur), 24f, 700, modifier = Modifier.clip(RoundedCornerShape(4.dp)).background((if (Kd.jump > 0) UP else DOWN).copy(alpha = if (Kd.jump == 0) 0f else .55f * flash)).padding(horizontal = 4.dp), raw = true, max = 1)
        }
        val b = Kd.pts.map { it.bid }.filter { !it.isNaN() }
        if (b.size > 1 && b.first() > 0) ((b.last() / b.first() - 1) * 100).let { Box(Modifier.height(32.dp), Alignment.Center) { T((if (it >= 0) "+" else "") + num(it, 1) + " %", 13f, 700, if (it >= 0) UP else DOWN, raw = true) } }
        if (Kd.rate > 0) Box(Modifier.height(32.dp), Alignment.Center) { T("≈ $" + (if (Kd.rate >= 1) num(Kd.rate, 2) else prec(Kd.rate, 3)) + " / LBC", 14f, 400, p.mut) }
        Box(Modifier.size(42.dp, 30.dp).clip(CircleShape).background(p.soft).border(1.dp, p.bd, CircleShape).tap { alarm() }, Alignment.Center) { T("🔔", 13f, 400, raw = true) }
    }
}

private fun alarm() {
    val rel = Kd.rel
    Ask.input(
        tr("Alarm für LBC/") + rel + ": " + tr("Preis mit > oder < davor, zum Beispiel") + " >0.00002 " + tr("oder") + " <0.00001\n" + tr("Der Alarm läuft auf dem Node, auch wenn die Seite zu ist (solange Node und KDF laufen)."), "", "Setzen", 24,
    ) { s ->
        val m = Regex("([<>])\\s*([0-9]*\\.?[0-9]+)").matchEntire(s.trim().replace(',', '.'))
        if (m == null) Store.say("Format: > oder < und eine Zahl") else work {
            val (d, v) = m.destructured
            val j = Api.trade("/api/kdf/alarms/add", JSONObject().put("rel", rel).put("dir", d).put("price", v))
            Store.say(if (j.optBoolean("ok")) "🔔 " + tr("Alarm gesetzt") + ": $d$v" else j.optString("error").ifEmpty { "Fehler" })
            Kd.alarmsPull()
        }
    }
}

@Composable
private fun RowScope.Fig(h: String, v: String) {
    val p = pal
    val r = RoundedCornerShape(10.dp)
    Column(Modifier.weight(1f).fillMaxHeight().clip(r).background(p.card).border(1.dp, if (p.kl) p.bd else Color(0xff1f262e), r).padding(9.dp, 6.dp)) {
        T(h, 11f, 400, p.mut, max = 2, lh = 14f)
        T(v, 13f, 600, modifier = Modifier.padding(top = 3.dp), raw = true, max = 2, lh = 17f)
    }
}

@Composable
private fun Stats() {
    val p = pal
    val cur = Kd.mid
    if (!(cur > 0)) return
    val pts = Kd.pts
    val b = pts.map { it.bid }.filter { !it.isNaN() }
    val bb = Kd.bestBid
    val aa = Kd.bestAsk
    val last = pts.lastOrNull()
    val sp = if (bb > 0 && aa > 0) (aa - bb) / cur * 100 else last?.let { if (it.bid.isNaN() || it.ask.isNaN()) null else (it.ask - it.bid) / cur * 100 }
    val l = arrayListOf(
        "Hoch (Gebot)" to (b.maxOrNull()?.let { px(it) } ?: "–"), "Tief (Gebot)" to (b.minOrNull()?.let { px(it) } ?: "–"), "Spanne" to (sp?.let { num(it, 1) + " %" } ?: "–"),
    )
    if (Kd.more) {
        l.add("Bestes Gebot" to if (bb > 0) px(bb) else "–")
        l.add("Bestes Angebot" to if (aa > 0) px(aa) else "–")
        l.add("Mitte" to px(cur))
        l.add("Zu verkaufen bis +10 %" to qv(Kd.asks.filter { it.p <= cur * 1.1 }.sumOf { it.v }) + " LBC")
        l.add("Gesucht bis −10 %" to qv(Kd.bids.filter { it.p >= cur * .9 }.sumOf { it.v }) + " LBC")
        l.add("Angebote / Gebote" to "${Kd.asks.size} / ${Kd.bids.size}")
        if (Kd.rate > 0 && aa > 0) l.add("Kaufpreis in USD" to "$" + prec(Kd.rate, 3) + " / LBC")
        l.add("Messungen" to "${pts.size}")
        if (last != null && last.t > 0) l.add("Letzte Messung" to Swap.clock(last.t * 1000))
    }
    Column(Modifier.padding(top = 8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        l.chunked(3).forEach { r ->
            Row(Modifier.fillMaxWidth().height(androidx.compose.foundation.layout.IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                r.forEach { (h, v) -> Fig(h, v) }
                repeat(3 - r.size) { Box(Modifier.weight(1f)) }
            }
        }
        KBtn(tr("Mehr Kennzahlen") + if (Kd.more) " ▴" else " ▾", Modifier.fillMaxWidth(), raw = true) { Kd.more = !Kd.more }
    }
}

/* ---- Diagramme ---- */

/** Kleine Beschriftung in einem Diagramm. at: 0 links, 1 Mitte, 2 rechts */
fun DrawScope.word(s: String, x: Float, y: Float, c: Color, at: Int = 0, size: Float = 10.5f) {
    val q = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = c.toArgb()
        textSize = size.sp.toPx()
        textAlign = when (at) { 0 -> Paint.Align.LEFT; 1 -> Paint.Align.CENTER; else -> Paint.Align.RIGHT }
    }
    drawContext.canvas.nativeCanvas.drawText(s, x, y, q)
}

private fun wide(s: String, size: Float) = Paint().apply { textSize = size }.measureText(s)
private val GRID = Color(0x40808080)
private fun hm(t: Long): String = java.text.SimpleDateFormat("HH:mm", Fmt.loc).format(java.util.Date(t * 1000))
private fun dm(t: Long): String = java.text.SimpleDateFormat(if (german) "dd.MM." else "MM/dd", Fmt.loc).format(java.util.Date(t * 1000))

/** Antippen oder ziehen meldet die Stelle, das Rollen der Seite bleibt möglich. */
private fun Modifier.touch(key: Any?, at: (Float) -> Unit): Modifier = pointerInput(key) {
    awaitEachGesture {
        val d = awaitFirstDown(requireUnconsumed = false)
        at(d.position.x)
        while (true) {
            val e = awaitPointerEvent().changes.firstOrNull { it.id == d.id } ?: break
            if (!e.pressed || e.isConsumed) break
            at(e.position.x)
        }
    }
}

/** Bestes Gebot und bestes Angebot als Stufenlinien mit der Spanne dazwischen. Keine Kerzen: Es gibt keine gehandelten Preise. */
@Composable
private fun ColumnScope.Chart1() {
    val p = pal
    Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Kd.ranges().forEach { (h, n) -> KBtn(n, on = h == Kd.hrs, raw = true, pad = 10.dp) { Kd.hrs = h; work { Kd.chart() } } }
    }
    val pts = Kd.pts
    val all = pts.flatMap { listOf(it.bid, it.ask) }.filter { !it.isNaN() }
    if (pts.size > 1 && all.isNotEmpty()) {
        val t0 = pts.first().t
        val t1 = max(pts.last().t, t0 + 1)
        val own = Kd.mine.filter { it.rel == Kd.rel && it.t in t0..t1 && it.price >= all.min() * .5 && it.price <= all.max() * 2 }
        var hit by remember(pts) { mutableFloatStateOf(-1f) }
        val names = listOf(tr("Angebot"), tr("Gebot"), tr("Spanne"))
        Canvas(Modifier.padding(top = 8.dp).fillMaxWidth().aspectRatio(1 / .55f).touch(pts) { hit = it }) {
            val L = 76.dp.toPx()
            val B = 34.dp.toPx()
            val top = 24.dp.toPx()
            val R = 10.dp.toPx()
            val w = size.width
            val h = size.height
            val v = all + own.map { it.price }
            var lo = v.min()
            var hi = v.max()
            if (hi == lo) {
                hi *= 1.05
                lo *= .95
            }
            ((hi - lo) * .08).let { lo -= it; hi += it }
            val x = { t: Long -> L + (t - t0).toFloat() / (t1 - t0) * (w - L - R) }
            val y = { a: Double -> top + ((1 - (a - lo) / (hi - lo)) * (h - top - B)).toFloat() }
            for (g in 0..4) {
                val a = lo + (hi - lo) * g / 4
                drawLine(GRID, Offset(L, y(a)), Offset(w - R, y(a)), 1f)
                word(prec(a, 3), L - 6.dp.toPx(), y(a) + 4.dp.toPx(), p.fg, 2)
            }
            var day = ""
            val step = steps(t0, t1)
            step.second.forEach { t ->
                val a = x(t)
                drawLine(GRID.copy(alpha = .18f), Offset(a, top), Offset(a, h - B), 1f)
                if (step.first >= 86_400) word(dm(t), a, h - B + 14.dp.toPx(), p.fg.copy(alpha = .85f), 1) else {
                    word(hm(t), a, h - B + 14.dp.toPx(), p.fg.copy(alpha = .85f), 1)
                    dm(t).let { if (it != day) { day = it; word(it, a, h - B + 27.dp.toPx(), p.fg.copy(alpha = .6f), 1) } }
                }
            }
            // Lücken über 15 Minuten ohne Messung werden nicht verbunden
            val seg = ArrayList<ArrayList<Kd.P>>()
            var cur = ArrayList<Kd.P>()
            pts.forEach { q ->
                val none = q.bid.isNaN() || q.ask.isNaN()
                if (none || cur.isNotEmpty() && q.t - cur.last().t > 900) {
                    if (cur.isNotEmpty()) seg.add(cur)
                    cur = ArrayList()
                }
                if (!none) cur.add(q)
            }
            if (cur.isNotEmpty()) seg.add(cur)
            val line = { s: List<Kd.P>, f: (Kd.P) -> Double ->
                Path().apply {
                    moveTo(x(s[0].t), y(f(s[0])))
                    for (i in 1 until s.size) {
                        lineTo(x(s[i].t), y(f(s[i - 1])))
                        lineTo(x(s[i].t), y(f(s[i])))
                    }
                }
            }
            seg.filter { it.size > 1 }.forEach { s ->
                val a = line(s) { it.ask }
                for (i in s.indices.reversed()) {
                    a.lineTo(x(s[i].t), y(s[i].bid))
                    if (i > 0) a.lineTo(x(s[i].t), y(s[i - 1].bid))
                }
                a.close()
                drawPath(a, Color(0x24808080))
            }
            val st = Stroke(2.dp.toPx(), join = StrokeJoin.Round)
            seg.forEach { s ->
                listOf<Pair<(Kd.P) -> Double, Color>>({ q: Kd.P -> q.ask } to DOWN, { q: Kd.P -> q.bid } to UP).forEach { (f, c) ->
                    if (s.size < 2) drawCircle(c, 2.dp.toPx(), Offset(x(s[0].t), y(f(s[0])))) else drawPath(line(s, f), c, style = st)
                }
            }
            own.forEach { o ->
                val k = if (o.buy) 1 else -1
                val c = Offset(x(o.t), y(o.price))
                val a = Path().apply {
                    moveTo(c.x, c.y - k * 7.dp.toPx())
                    lineTo(c.x - 6.dp.toPx(), c.y + k * 4.dp.toPx())
                    lineTo(c.x + 6.dp.toPx(), c.y + k * 4.dp.toPx())
                    close()
                }
                drawPath(a, if (o.buy) UP else DOWN)
                drawPath(a, Color.White, style = Stroke(1.5.dp.toPx()))
            }
            word("● " + names[0], L + 4.dp.toPx(), top - 8.dp.toPx(), DOWN)
            word("● " + names[1], L + 84.dp.toPx(), top - 8.dp.toPx(), UP)
            word("▒ " + names[2], L + 150.dp.toPx(), top - 8.dp.toPx(), p.fg.copy(alpha = .7f))
            if (hit >= 0) {
                val q = pts.minByOrNull { abs(x(it.t) - hit) } ?: return@Canvas
                val a = x(q.t)
                drawLine(Color(0x99808080), Offset(a, top), Offset(a, h - B), 1f)
                val n = { z: Double -> if (z.isNaN()) "–" else prec(z, 4) }
                val s = dm(q.t) + " " + hm(q.t) + "   " + names[1] + " " + n(q.bid) + "   " + names[0] + " " + n(q.ask)
                val tw = wide(s, 10.5.sp.toPx()) + 12.dp.toPx()
                val bx = (a - tw / 2).coerceIn(min(L, w - R - tw), max(L, w - R - tw)).coerceAtLeast(0f)
                drawRoundRect(Color(0xe01e1e1e), Offset(bx, top + 4.dp.toPx()), Size(tw, 20.dp.toPx()), androidx.compose.ui.geometry.CornerRadius(4.dp.toPx()))
                word(s, bx + 6.dp.toPx(), top + 18.dp.toPx(), Color.White)
            }
        }
        T(
            tr("Bestes Gebot und bestes Angebot aus dem Orderbuch, vom Node alle 2 min gemessen. Das sind keine gehandelten Preise.") + " · ${Kd.count}" + if (own.isNotEmpty()) " · ▲ " + tr("Dein Kauf") + " ▼ " + tr("Dein Verkauf") else "",
            11.5f, 400, p.mut, Modifier.padding(top = 6.dp), lh = 16.5f, raw = true,
        )
    } else T("Noch kein Verlauf. Der Node misst ab jetzt alle 2 Minuten, solange KDF läuft.", 12f, 400, p.mut, Modifier.padding(top = 10.dp), lh = 17f)
    Liquid()
}

private fun steps(a: Long, b: Long): Pair<Long, List<Long>> {
    val s = longArrayOf(60, 120, 300, 600, 900, 1800, 3600, 7200, 10800, 21600, 43200, 86400, 172800, 604800)
    val st = s.firstOrNull { (b - a) / it.toDouble() <= 6 } ?: s.last()
    val off = java.util.TimeZone.getDefault().getOffset(a * 1000) / 1000
    val l = ArrayList<Long>()
    var t = ((a + off + st - 1) / st) * st - off
    while (t <= b) {
        l.add(t)
        t += st
    }
    return st to l
}

/** Menge in LBC nahe der Mitte über die Zeit */
@Composable
private fun Liquid() {
    val p = pal
    Row(Modifier.padding(top = 14.dp)) {
        T("Liquidität", 13f, 700)
        T(" " + tr("Menge in LBC bis 10 % um die Mitte"), 13f, 400, p.mut, raw = true)
    }
    val pts = Kd.pts
    val has = pts.filter { !it.av.isNaN() || !it.bv.isNaN() }
    if (has.size < 2) return T(tr("Die Liquidität misst der Node ab diesem Update mit. Der Verlauf erscheint nach einigen Messungen.") + if (has.isNotEmpty()) " (${has.size})" else "", 12f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 17f, raw = true)
    val top = max(1.0, has.maxOf { max(if (it.av.isNaN()) 0.0 else it.av, if (it.bv.isNaN()) 0.0 else it.bv) })
    Canvas(Modifier.padding(top = 4.dp).fillMaxWidth().height(80.dp)) {
        val L = 76.dp.toPx()
        val R = 10.dp.toPx()
        val m = 7.dp.toPx()
        val t0 = pts.first().t
        val t1 = max(pts.last().t, t0 + 1)
        val x = { t: Long -> L + (t - t0).toFloat() / (t1 - t0) * (size.width - L - R) }
        val y = { v: Double -> m + ((1 - v / top) * (size.height - 2 * m)).toFloat() }
        for (g in 0..2) {
            val v = top * g / 2
            drawLine(GRID, Offset(L, y(v)), Offset(size.width - R, y(v)), 1f)
            word(qv(v), L - 6.dp.toPx(), y(v) + 4.dp.toPx(), p.fg, 2)
        }
        listOf<Pair<(Kd.P) -> Double, Color>>({ q: Kd.P -> q.av } to DOWN, { q: Kd.P -> q.bv } to UP).forEach { (f, c) ->
            var s = ArrayList<Pair<Long, Double>>()
            val flush = {
                if (s.size > 1) {
                    val a = Path().apply {
                        moveTo(x(s[0].first), y(s[0].second))
                        for (i in 1 until s.size) {
                            lineTo(x(s[i].first), y(s[i - 1].second))
                            lineTo(x(s[i].first), y(s[i].second))
                        }
                    }
                    drawPath(a, c, style = Stroke(2.dp.toPx(), join = StrokeJoin.Round))
                    a.lineTo(x(s.last().first), y(0.0))
                    a.lineTo(x(s[0].first), y(0.0))
                    a.close()
                    drawPath(a, c.copy(alpha = .12f))
                }
                s = ArrayList()
            }
            pts.forEach { q ->
                val v = f(q)
                if (v.isNaN() || s.isNotEmpty() && q.t - s.last().first > 900) flush()
                if (!v.isNaN()) s.add(q.t to v)
            }
            flush()
        }
    }
    T("Rot: zum Verkauf angebotene Menge. Grün: gesuchte Menge. Je höher, desto leichter lässt sich handeln.", 12f, 400, p.mut, Modifier.padding(top = 3.dp, bottom = 6.dp), lh = 17f)
}

/* ---- Orderbuch ---- */

@Composable
fun ColumnScope.Book() {
    val p = pal
    val r = RoundedCornerShape(10.dp)
    val a = Kd.asks
    val b = Kd.bids
    val sa = a.sumOf { it.v }
    val sb = b.sumOf { it.v }
    if (sa + sb > 0) Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, if (p.kl) p.bd else Color(0xff1f262e), r).padding(11.dp, 9.dp)) {
        val f = { v: Double -> (if (v >= 1000) num(v / 1000, 1) + "k" else num(v, 0)) + " LBC" + if (Kd.rate > 0) " (≈$" + num(v * Kd.rate, 0) + ")" else "" }
        T(tr("Zu verkaufen") + ": " + f(sa) + " · " + tr("Gesucht") + ": " + f(sb) + " (${Kd.rel})", 12.5f, 400, raw = true, lh = 18f)
        Row(Modifier.padding(top = 6.dp).fillMaxWidth().height(8.dp).clip(CircleShape)) {
            Box(Modifier.weight((sa / (sa + sb)).toFloat().coerceIn(.01f, .99f)).fillMaxHeight().background(DOWN))
            Box(Modifier.weight((sb / (sa + sb)).toFloat().coerceIn(.01f, .99f)).fillMaxHeight().background(UP))
        }
    }
    Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(r).background(PANEL).padding(8.dp, 7.dp)) {
        if (Kd.bmsg.isNotEmpty() && a.isEmpty() && b.isEmpty()) return@Column Hint(Kd.bmsg)
        val na = a.take(8)
        val nb = b.take(8)
        val ca = na.runningFold(0.0) { s, x -> s + x.v }.drop(1)
        val cb = nb.runningFold(0.0) { s, x -> s + x.v }.drop(1)
        val mx = max(1e-30, max(ca.lastOrNull() ?: 0.0, cb.lastOrNull() ?: 0.0))
        val mine = Kd.orders?.filter { it.maker && it.coin == Kd.rel }?.map { it.price } ?: emptyList()
        Row(Modifier.padding(6.dp, 3.dp)) {
            T(tr("Preis") + " (${Kd.rel})", 12f, 400, p.mut, Modifier.weight(1.3f), raw = true)
            T("LBC", 12f, 400, p.mut, Modifier.weight(1f), align = TextAlign.End)
            T("Σ LBC", 12f, 400, p.mut, Modifier.weight(1f), align = TextAlign.End)
        }
        if (na.isEmpty()) Hint("keine Angebote")
        na.indices.reversed().forEach { Rung(na[it], ca[it], ca[it] / mx, DOWN, mine) }
        val bp = nb.firstOrNull()?.p ?: 0.0
        val ap = na.firstOrNull()?.p ?: 0.0
        val mid = if (bp > 0 && ap > 0) (bp + ap) / 2 else max(bp, ap)
        Line(3.dp)
        T(px(mid) + if (bp > 0 && ap > 0) "  ·  " + tr("Spanne") + " " + num((ap - bp) / mid * 100, 1) + " %" else "", 16f, 700, modifier = Modifier.fillMaxWidth().padding(vertical = 7.dp), align = TextAlign.Center, raw = true)
        Line()
        nb.indices.forEach { Rung(nb[it], cb[it], cb[it] / mx, UP, mine) }
        if (nb.isEmpty()) Hint("keine Angebote")
        T("Zeile antippen = Preis übernehmen.", 12.5f, 400, p.mut, Modifier.padding(top = 5.dp))
    }
    KInfo(tr("Alle Angebote") + " (${a.size} " + tr("Verkauf") + " · ${b.size} " + tr("Kauf") + ")", raw = true) { Offers() }
}

@Composable
private fun Rung(x: Kd.O, sum: Double, part: Double, c: Color, mine: List<Double>) = Row(
    Modifier.fillMaxWidth().clip(RoundedCornerShape(3.dp)).drawBehind { (size.width * part.toFloat()).let { drawRect(c.copy(alpha = .22f), Offset(size.width - it, 0f), Size(it, size.height)) } }
        .tap { Order.price = px(x.p) }.padding(6.dp, 4.dp),
) {
    T((if (mine.any { abs(it - x.p) <= x.p * 1e-6 }) "▸ " else "") + px(x.p), 13f, 400, c, Modifier.weight(1.3f), raw = true, max = 1)
    T(qv(x.v), 13f, 400, modifier = Modifier.weight(1f), raw = true, align = TextAlign.End, max = 1)
    T(qv(sum), 13f, 400, modifier = Modifier.weight(1f), raw = true, align = TextAlign.End, max = 1)
}

@Composable
private fun Offers() {
    val p = pal
    val w = floatArrayOf(1.2f, 1.15f, 1f, .8f)
    val row = @Composable { l: List<String>, c: Color?, size: Float, on: (() -> Unit)? ->
        Row(Modifier.fillMaxWidth().let { if (on != null) it.tap(on) else it }.padding(3.dp, 4.dp), horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            l.forEachIndexed { i, s -> T(s, size, 400, if (c == null) p.mut else if (i == 0) c else p.fg, Modifier.weight(w[i]), raw = true, align = if (i == 0) TextAlign.Start else TextAlign.End, max = 2, lh = 15f) }
        }
    }
    row(listOf(tr("Preis") + " (${Kd.rel})", "LBC", tr("Summe") + " (${Kd.rel})", tr("Minimum") + " LBC"), null, 11.5f, null)
    listOf(Triple("Verkaufen", Kd.asks, DOWN), Triple("Kaufen", Kd.bids, UP)).forEach { (t, l, c) ->
        if (l.isEmpty()) return@forEach
        T(t, 13f, 700, c, Modifier.padding(top = 8.dp, bottom = 3.dp))
        l.take(100).forEach { x ->
            Line()
            row(listOf((if (x.mine) "▸ " else "") + px(x.p), qv(x.v) + if (Kd.rate > 0) " (≈$" + num(x.v * Kd.rate, 2) + ")" else "", short(x.p * x.v, 3), if (x.min > 0) qv(x.min) else "–"), c, 12f) { Order.price = px(x.p) }
        }
    }
    if (Kd.asks.isEmpty() && Kd.bids.isEmpty()) Hint("keine Angebote")
}

/* ---- Tiefe und Preis-Rechner ---- */

@Composable
private fun ColumnScope.Depth() {
    val p = pal
    var buy by remember { mutableStateOf(true) }
    var amt by remember { mutableStateOf("") }
    val v = Order.d(amt)
    val l = if (buy) Kd.asks else Kd.bids
    var rem = v
    var cost = 0.0
    val parts = ArrayList<Pair<Double, Double>>()
    if (v > 0) for (x in l) {
        if (!(x.p > 0 && x.v > 0)) continue
        val t = min(rem, x.v)
        cost += t * x.p
        rem -= t
        parts.add(x.p to t)
        if (rem <= 1e-12) break
    }
    val fill = parts.sumOf { it.second }
    val end = parts.lastOrNull()?.first
    val a = Kd.asks.filter { it.p > 0 }
    val b = Kd.bids.filter { it.p > 0 }
    if (a.isNotEmpty() || b.isNotEmpty()) {
        Row(Modifier.padding(top = 10.dp)) {
            T("Markttiefe", 13f, 700)
            T(" " + tr("(Summe der Angebote, die bis zu diesem Preis zu haben sind)"), 13f, 400, p.mut, raw = true, lh = 18f)
        }
        val here = tr("Deine Menge endet hier")
        val ca = a.runningFold(0.0) { s, x -> s + x.v }.drop(1)
        val cb = b.runningFold(0.0) { s, x -> s + x.v }.drop(1)
        val mx = max(1.0, max(ca.lastOrNull() ?: 0.0, cb.lastOrNull() ?: 0.0))
        val lo = min(a.minOfOrNull { it.p } ?: Double.MAX_VALUE, b.minOfOrNull { it.p } ?: Double.MAX_VALUE)
        val hi = max(a.maxOfOrNull { it.p } ?: 0.0, b.maxOfOrNull { it.p } ?: 0.0)
        Canvas(Modifier.padding(top = 6.dp).fillMaxWidth().aspectRatio(2.5f)) {
            val L = 58.dp.toPx()
            val R = 8.dp.toPx()
            val top = 8.dp.toPx()
            val B = 20.dp.toPx()
            val x = { q: Double -> L + ((q - lo) / max(1e-30, hi - lo)).toFloat() * (size.width - L - R) }
            val y = { q: Double -> top + (1 - q / mx).toFloat() * (size.height - top - B) }
            for (g in 0..3) {
                val q = mx * g / 3
                drawLine(GRID, Offset(L, y(q)), Offset(size.width - R, y(q)), 1f)
                word(if (q >= 1000) num(q / 1000, 0) + "k" else num(q, 0), L - 6.dp.toPx(), y(q) + 4.dp.toPx(), p.fg, 2)
            }
            word(prec(lo, 3), L, size.height - 5.dp.toPx(), p.fg)
            word(prec(hi, 3), size.width - R, size.height - 5.dp.toPx(), p.fg, 2)
            listOf(Triple(b, cb, UP), Triple(a, ca, DOWN)).forEach { (o, c, k) ->
                if (o.isEmpty()) return@forEach
                val z = Path().apply {
                    moveTo(x(o[0].p), y(0.0))
                    o.forEachIndexed { i, q ->
                        if (i > 0) lineTo(x(q.p), y(c[i - 1]))
                        lineTo(x(q.p), y(c[i]))
                    }
                    lineTo(x(o.last().p), y(0.0))
                    close()
                }
                drawPath(z, k.copy(alpha = .25f))
                drawPath(z, k, style = Stroke(2.dp.toPx()))
            }
            if (end != null && end in lo..hi) {
                val q = x(end)
                val c = if (buy) DOWN else UP
                drawLine(c, Offset(q, top), Offset(q, size.height - B), 1.5.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(5.dp.toPx(), 4.dp.toPx())))
                val right = q > size.width / 2
                word(here, q + (if (right) -4 else 4).dp.toPx(), top + 10.dp.toPx(), c, if (right) 2 else 0)
            }
        }
    }
    Column(Modifier.padding(top = 14.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Color(0x1a808080)).padding(11.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            T("Preis-Rechner", 14f, 700, modifier = Modifier.weight(1f))
            KBtn("Kaufen", fill = if (buy) UP else null, pad = 10.dp) { buy = true }
            KBtn("Verkaufen", Modifier.padding(start = 5.dp), fill = if (!buy) DOWN else null, pad = 10.dp) { buy = false }
        }
        T("Wie viel LBC willst du kaufen oder verkaufen? Hier siehst du, über welche Angebote das läuft und was es kostet. Nur eine Rechnung, es wird nichts gesendet.", 12f, 400, p.mut, Modifier.padding(vertical = 7.dp), lh = 17f)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
            Field(amt, "Menge in LBC", Modifier.weight(1f), number = true) { amt = it }
            listOf(100, 500, 1000, 5000).forEach { n -> KBtn("$n", raw = true, pad = 8.dp) { amt = "$n" } }
        }
        if (v > 0) {
            if (fill <= 0) return@Column T("⚠ " + tr("Auf dieser Seite des Orderbuchs ist nichts zu haben."), 13f, 400, modifier = Modifier.padding(top = 9.dp), raw = true, lh = 19f)
            val avg = cost / fill
            val best = l.firstOrNull()?.p ?: 0.0
            val dev = if (best > 0) (avg / best - 1) * 100 * (if (buy) 1 else -1) else 0.0
            val s = arrayListOf(
                tr(if (buy) "Du zahlst" else "Du bekommst") + ": ≈ " + px(cost) + " ${Kd.rel}" + if (Kd.rate > 0) "  (≈ $" + num(fill * Kd.rate, 2) + " " + tr("für") + " " + qv(fill) + " LBC)" else "",
                tr("Durchschnittspreis") + ": " + px(avg) + " ${Kd.rel}/LBC · " + tr("bester Preis") + " " + px(best) + " · " + if (dev < .05) tr("kaum Abweichung") else num(dev, 1) + " % " + tr("schlechter als der beste Preis"),
                tr("Läuft über") + " ${parts.size} " + tr("Angebote") + ", " + tr("letzter Preis") + " " + px(end ?: 0.0),
            )
            if (fill + 1e-9 < v) s.add("⚠ " + tr("Mehr als") + " " + qv(fill) + " LBC " + tr("gibt es im Orderbuch nicht."))
            s.add(tr("Zum Vergleich") + ": " + tr("KDF-Gebühr ca. 2 %") + " (" + tr("Schätzung") + ")")
            Column(Modifier.padding(top = 8.dp)) { s.forEach { T(it, 13f, 400, raw = true, lh = 19.5f) } }
            Row(Modifier.padding(top = 8.dp).fillMaxWidth().height(12.dp).clip(RoundedCornerShape(4.dp))) {
                parts.forEachIndexed { i, q ->
                    if (i > 0) Box(Modifier.width(1.dp).fillMaxHeight().background(Color(0x59000000)))
                    Box(Modifier.weight((q.second / fill).toFloat().coerceAtLeast(.004f)).fillMaxHeight().background((if (buy) DOWN else UP).copy(alpha = 1 - min(.6f, i * .08f))))
                }
            }
            T("Jedes Stück = ein Angebot, Breite = Menge", 11f, 400, p.mut, Modifier.padding(top = 4.dp))
        }
    }
}

/* ---- Trend ---- */

private fun kk(v: Double) = if (v >= 1e6) num(v / 1e6, 1) + " M" else if (v >= 1e3) num(v / 1e3, 1) + " k" else "${v.roundToInt()}"

@Composable
private fun ColumnScope.Trend() {
    val p = pal
    var days by remember { mutableIntStateOf(7) }
    var read by remember(Kd.rel, days) { mutableStateOf("") }
    Poll(20_000, Kd.rel) { Kd.trendPull() }
    val j = Kd.trend
    Row(Modifier.padding(top = 12.dp, bottom = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        T(tr("Verlauf") + " LBC/${Kd.rel}", 15f, 700, modifier = Modifier.weight(1f), raw = false)
        Row(Modifier.clip(CircleShape).border(1.dp, p.bd, CircleShape)) {
            listOf(1, 7, 30).forEach { d -> T("$d " + if (german) "T" else "d", 12f, 400, p.fg.copy(alpha = if (d == days) 1f else .7f), Modifier.background(if (d == days) UP.copy(alpha = .18f) else Color.Transparent).tap { days = d }.padding(12.dp, 6.dp), raw = true) }
        }
    }
    if (j == null) return Hint("lade …")
    val since = System.currentTimeMillis() / 1000 - days * 86_400L
    val v = { a: org.json.JSONArray, i: Int -> if (a.isNull(i)) Double.NaN else a.optDouble(i) }
    val all = j.rows("rows").filter { it.optLong(0) >= since }
    val rows = all.filter { v(it, 1) > 0 && v(it, 2) > 0 }
    if (rows.size < 6) Hint(tr("Noch zu wenig Daten für einen Trend: es wird stündlich ein Punkt gemessen, solange Node und KDF laufen.") + " (${rows.size})", raw = true) else {
        val ts = rows.map { it.optLong(0) }
        val spr = rows.map { (v(it, 2) - v(it, 1)) / ((v(it, 1) + v(it, 2)) / 2) * 100 }
        val tell = { s: String -> read = s }
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Spark("Spanne", spr, ts, UP, false, tell) { num(max(0.0, it), 0) + " %" }
                Spark("Offene Angebote", rows.map { v(it, 5) + v(it, 6) }, ts, Color(0xff378add), null, tell) { "${it.roundToInt()}" }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Spark(tr("Angebot") + " (LBC)", rows.map { v(it, 3) }, ts, Color(0xffd85a30), false, tell) { kk(it) }
                Spark(tr("Gesuch") + " (LBC)", rows.map { v(it, 4) }, ts, UP, true, tell) { kk(it) }
            }
        }
        T(read.ifEmpty { tr("Antippen zeigt Wert und Uhrzeit") }, 11.5f, 400, p.mut, Modifier.padding(top = 7.dp), raw = true)
    }
    T("Markt im Überblick", 15f, 700, modifier = Modifier.padding(top = 16.dp, bottom = 3.dp))
    val l = ArrayList<Pair<String, String>>()
    Kd.usd?.let { u ->
        if (Kd.rate > 0) l.add(
            tr("Außenpreis") + " (" + (if (u.optString("src") == "uniswap") "wLBC Uniswap" else "CoinPaprika") + ")" to
                "$" + prec(Kd.rate, 3) + if (u.isNull("chg24")) "" else " · 24 h " + u.dec("chg24").let { (if (it >= 0) "+" else "") + num(it, 1) + " %" },
        )
        if (u.dec("liq") > 0) l.add(tr("Liquidität") + " (Uniswap)" to "$" + kk(u.dec("liq")))
    }
    (Kd.asks + Kd.bids).map { it.who }.filter { it.isNotEmpty() }.toSet().let { if (it.isNotEmpty()) l.add(tr("Anbieter") + " LBC/${Kd.rel}" to "${it.size}") }
    Kd.asks.map { it.min }.filter { it > 0 }.minOrNull()?.let { l.add(tr("Kleinste Mindestmenge") to kk(it) + " LBC") }
    if (Kd.konto) l.add(tr("Dein Volumen 24 h") to "${Kd.mine.filter { it.t >= System.currentTimeMillis() / 1000 - 86_400 }.sumOf { it.lbc }.roundToInt()} LBC")
    j.rows("market").lastOrNull { it.optLong(0) >= since }?.let { if (!v(it, 1).isNaN()) l.add(tr("Marktvolumen 24 h") + " (CoinPaprika)" to "$" + kk(v(it, 1))) }
    if (l.isEmpty()) l.add(tr("Noch keine Zusatzdaten") to "–")
    l.forEachIndexed { i, (a, b) ->
        if (i > 0) Line()
        Row(Modifier.padding(vertical = 10.dp)) {
            T(a, 13f, 400, p.mut, Modifier.weight(1f), lh = 18f)
            T(b, 13f, 400, modifier = Modifier.padding(start = 12.dp), raw = true)
        }
    }
    val hid = all.size - rows.size
    T(
        (if (hid > 0) "$hid " + tr("unvollständige Messpunkte ausgeblendet") + ". " else "") + tr("Angebot und Gesuch: LBC im Preisband ±10 % um die Mitte") + if (rows.isNotEmpty()) ". ${rows.size} " + tr("Messungen") + " " + tr("seit") + " " + day(rows[0].optLong(0)) else "",
        11.5f, 400, p.mut, Modifier.padding(top = 10.dp, bottom = 4.dp), lh = 17f, raw = true,
    )
}

/** Kennzahl mit Veränderung und kleinem Verlauf. good: ob ein Anstieg gut ist (null: weder noch) */
@Composable
private fun RowScope.Spark(name: String, v: List<Double>, ts: List<Long>, c: Color, good: Boolean?, tell: (String) -> Unit, f: (Double) -> String) {
    val p = pal
    val r = RoundedCornerShape(12.dp)
    val idx = v.indices.filter { !v[it].isNaN() }
    val label = tr(name)
    var at by remember(ts) { mutableIntStateOf(-1) }
    Column(Modifier.weight(1f).clip(r).border(1.dp, p.bd, r).padding(12.dp, 10.dp)) {
        T(name, 12f, 400, p.mut, max = 1)
        if (idx.size < 2) return@Column T("–", 18f, 400, p.mut, raw = true)
        val a = v[idx.first()]
        val z = v[idx.last()]
        val ch = if (a != 0.0) (z - a) / abs(a) * 100 else 0.0
        Row(Modifier.padding(top = 3.dp, bottom = 5.dp), verticalAlignment = Alignment.Bottom) {
            T(f(z), 18f, 700, raw = true)
            T((if (ch >= 0) "▲ " else "▼ ") + num(abs(ch), 0) + " %", 11f, 400, if (good != null && abs(ch) >= 5) (if ((ch >= 0) == good) UP else Color(0xffd4483b)) else p.mut, Modifier.padding(start = 6.dp, bottom = 1.dp), raw = true)
        }
        // Skala von der 5. bis zur 95. Perzentile, Ausreißer werden am Rand abgeschnitten
        val s = idx.map { v[it] }.sorted()
        val q = { k: Double -> ((s.size - 1) * k).let { i -> s[i.toInt()] + (s[kotlin.math.ceil(i).toInt()] - s[i.toInt()]) * (i - i.toInt()) } }
        var lo = q(.05)
        var hi = q(.95)
        if (hi <= lo) (if (lo == 0.0) 1.0 else abs(lo) * .05).let { lo -= it; hi += it }
        val t0 = ts[idx.first()]
        val tr = max(1L, ts[idx.last()] - t0)
        val x = { i: Int, w: Float -> 3f + (ts[i] - t0).toFloat() / tr * (w - 6f) }
        var wide by remember { mutableFloatStateOf(1f) }
        Canvas(
            Modifier.fillMaxWidth().height(28.dp).touch(ts) { q0 ->
                val i = idx.minByOrNull { abs(x(it, wide) - q0) } ?: return@touch
                at = i
                tell(label + ": " + f(v[i]) + " · " + dm(ts[i]) + " " + hm(ts[i]))
            },
        ) {
            wide = size.width
            val y = { i: Int -> size.height - 4.dp.toPx() - ((v[i] - lo) / (hi - lo)).coerceIn(0.0, 1.0).toFloat() * (size.height - 10.dp.toPx()) }
            val l = Path().apply { idx.forEachIndexed { k, i -> if (k == 0) moveTo(x(i, wide), y(i)) else lineTo(x(i, wide), y(i)) } }
            drawPath(l, c, style = Stroke(1.5.dp.toPx(), join = StrokeJoin.Round))
            l.lineTo(x(idx.last(), wide), size.height)
            l.lineTo(x(idx.first(), wide), size.height)
            l.close()
            drawPath(l, c.copy(alpha = .14f))
            val i = if (at in v.indices && !v[at].isNaN()) at else idx.last()
            drawCircle(c, 2.6.dp.toPx(), Offset(x(i, wide), y(i)))
        }
    }
}

/* ---- Paare ---- */

object Pairs {
    var msg by mutableStateOf("")
    var restart by mutableStateOf(false)
    var busy by mutableStateOf(false)

    /** Paar nachladen (Coin-Daten von Komodo holen) */
    fun add(c: String, ok: () -> Unit = {}) {
        if (busy) return
        busy = true
        msg = tr("lade") + " $c … " + tr("das dauert einen Moment (große Coin-Liste)")
        work {
            try {
                val j = Api.trade("/api/kdf/trade/partner_add", JSONObject().put("coin", c))
                msg = if (j.optBoolean("ok")) c + " " + tr(if (j.optBoolean("restart", true)) "geladen. Damit KDF das Paar kennt, muss es einmal neu starten." else "geladen. Du kannst das Paar gleich benutzen.") else tr(j.optString("error").ifEmpty { "Fehler" })
                if (j.optBoolean("ok")) {
                    restart = j.optBoolean("restart", true)
                    Kd.partnersPull()
                    Kd.scanPull()
                    ok()
                }
            } catch (e: Exception) {
                msg = tr("nicht erreichbar")
            } finally {
                busy = false
            }
        }
    }

    /** Neu starten, damit das Paar überall bekannt ist. Bricht nie einen laufenden Swap ab. */
    fun again() {
        val go: (String?) -> Unit = { pw ->
            work {
                busy = true
                try {
                    val s = Api.trade("/api/kdf/stop", JSONObject().put("force", false))
                    if (!s.optBoolean("ok")) {
                        msg = tr(if (s.optInt("swap_active") > 0) "Es läuft ein Swap. Neustart erst nach dem Swap." else s.optString("error").ifEmpty { "Fehler" })
                        return@work
                    }
                    delay(800)
                    val j = Api.trade("/api/kdf/start", JSONObject().also { if (pw != null) it.put("password", pw) })
                    msg = tr(if (j.optBoolean("ok")) "KDF neu gestartet. Das Paar ist jetzt überall verfügbar." else j.optString("error").ifEmpty { "Fehler" })
                    if (j.optBoolean("ok")) restart = false
                    delay(1500)
                    Kd.status()
                } catch (e: Exception) {
                    msg = tr("nicht erreichbar")
                } finally {
                    busy = false
                }
            }
        }
        if (Kd.konto) PwAsk.open("Passwort des Handelskontos:") { go(it) } else go(null)
    }
}

@Composable
private fun ColumnScope.Scan() {
    val p = pal
    Poll(300_000) { Kd.scanPull() }
    val j = Kd.scan
    // Zuerst die Coins mit Angeboten im Swap-Netz (KDF), denn die lassen sich handeln oder nachladen. Die Börsen stehen zugeklappt darunter.
    val own = j?.list("own") ?: emptyList()
    val exch = j?.list("rows") ?: emptyList()
    val ext = own.isEmpty() && exch.isNotEmpty()
    val l = if (ext) exch else own
    val bad = j != null && j.optString("status").let { it.isNotEmpty() && !it.startsWith("ok") }
    LaunchedEffect(l.isEmpty(), bad) {
        var n = 0
        while (l.isEmpty() && n++ < 12) {
            delay(if (bad) 180_000 else 15_000)
            Kd.scanPull()
        }
    }
    // KDF antwortet im Hintergrund: bis die Liste da ist, wird nachgefragt, solange der Reiter offen ist
    val ready = j?.optString("kdf") == "ok"
    val net = j?.optBoolean("net") == true
    val warm = j?.optBoolean("warm") == true
    LaunchedEffect(ready, warm) {
        var n = 0
        while ((!ready || warm) && n++ < 60) {
            delay(if (ready) 31_000 else if (n <= 3) 4_000 else 15_000)
            Kd.scanPull()
        }
    }
    Row(Modifier.padding(top = 12.dp), verticalAlignment = Alignment.Bottom) {
        T("Aktivste Paare", 15f, 700, modifier = Modifier.weight(1f))
        T(if (ext) "CoinPaprika" else if (net) "KDF" else "", 12f, 400, p.mut, raw = true)
    }
    T(if (ext) "Sortiert nach Volumen 24 h, alle Börsen" else if (net || own.isEmpty()) "Offene Angebote gegen LBC im Netz der Atomic Swaps, nach Menge sortiert" else "Nur deine geladenen Paare, noch nicht die ganze Liste", 12f, 400, p.mut, Modifier.padding(top = 3.dp, bottom = 7.dp), lh = 17f)
    if (j != null && !ready && l.isNotEmpty()) Hint(
        when (val k = j.optString("kdf")) {
            "" -> tr("Frage KDF nach allen Coins mit Angeboten …")
            "KDF läuft nicht" -> tr("KDF ist aus. Schalte es oben ein, dann erscheinen alle Coins mit Angeboten.")
            else -> tr("KDF hat noch keine Liste geliefert") + ": " + tr(k) + ". " + tr("Der Node fragt weiter nach.")
        },
        raw = true,
    )
    if (l.isEmpty()) Hint(
        if (j == null) tr("lade …") else if (bad) tr("Abruf fehlgeschlagen") + ": " + j.optString("status") + ". " + tr("Neuer Versuch in wenigen Minuten.")
        else j.optString("kdf").let { if (it.isNotEmpty() && it != "ok" && it != "null") "KDF: $it" else tr("Erste Messung läuft … (der Node fragt einmal pro Stunde nach)") },
        raw = true,
    )
    if (ready && j?.optBoolean("few") == true) {
        Hint("KDF kennt bisher nur wenige Coins, deshalb fehlen Paare. Die ganze Liste kommt beim nächsten Start von KDF dazu.")
        Ghost("KDF jetzt neu starten", Modifier.padding(top = 7.dp, bottom = 9.dp)) { if (!Pairs.busy) Pairs.again() }
    }
    // Lange Liste: erst die größten, der Rest auf Wunsch
    var all by remember { mutableStateOf(false) }
    val cut = if (!ext && l.size > 15 && !all) 12 else l.size
    ScanRows(l.take(cut), ext)
    if (cut < l.size) Ghost(tr("Alle anzeigen") + " (${l.size})", Modifier.padding(vertical = 10.dp)) { all = true }
    var open by remember { mutableStateOf(false) }
    if (own.isNotEmpty() && exch.isNotEmpty()) {
        Line()
        T((if (open) "▾ " else "▸ ") + tr("An Börsen") + " (CoinPaprika)", 13f, 400, p.mut, Modifier.fillMaxWidth().tap { open = !open }.padding(vertical = 10.dp), raw = true)
        if (open) ScanRows(exch, true)
    }
    T(
        tr("Nur Anzeige. Ausschlag: Preissprung über 25 % zwischen zwei Messungen. Dünn: wenig Volumen oder höchstens 2 Angebote.") + (if (exch.isNotEmpty() && j?.isNull("age") == false) " · " + (if (german) "gemessen vor ${j.optLong("age") / 60} min" else "measured ${j.optLong("age") / 60} min ago") else ""),
        11.5f, 400, p.mut, Modifier.padding(top = 9.dp), lh = 17f, raw = true,
    )
    var add by remember { mutableStateOf("") }
    val go = { if (!Regex("[A-Z0-9]{2,12}").matches(add)) Pairs.msg = tr("Kürzel ungültig") else Pairs.add(add) { add = "" } }
    Row(Modifier.padding(top = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(add, "Kürzel hinzufügen, z. B. PPC", Modifier.weight(1f), done = go) { s -> add = s.uppercase().filter { it.isLetterOrDigit() }.take(12) }
        Ghost("Laden", Modifier.padding(start = 9.dp)) { go() }
    }
    if (Pairs.msg.isNotEmpty()) Hint(Pairs.msg, Modifier.padding(top = 7.dp), raw = true)
    if (Pairs.restart) Ghost("KDF jetzt neu starten", Modifier.padding(top = 9.dp)) { if (!Pairs.busy) Pairs.again() }
}

@Composable
private fun ScanRows(l: List<JSONObject>, ext: Boolean) {
    val p = pal
    l.forEachIndexed { i, x ->
        Line()
        val c = x.optString("other")
        val go = x.optBoolean("partner")
        // Tipp auf ein handelbares Paar: direkt in seinen Markt (Orderbuch)
        Row((if (go) Modifier.fillMaxWidth().tap { Kd.pick(c); Kd.view = "book" } else Modifier).padding(vertical = 11.dp), verticalAlignment = Alignment.CenterVertically) {
            T("${i + 1}", 12f, 400, p.mut, Modifier.width(30.dp), raw = true)
            Column(Modifier.weight(1f)) {
                Coin(c, 700)
                val s = ArrayList<String>()
                if (ext) {
                    s.add(x.optString("ex"))
                    s.add("$" + kk(x.dec("vol")) + " 24 h")
                } else {
                    s.add("${x.optInt("offers")} " + tr(if (x.optInt("offers") == 1) "offenes Angebot" else "Angebote"))
                    if (!x.isNull("lbc") && x.dec("lbc") > 0) s.add(kk(x.dec("lbc")) + " LBC")
                }
                if (!x.isNull("chg")) x.optDouble("chg").let { if (!it.isNaN()) s.add((if (it >= 0) "+" else "") + num(it, if (abs(it) < 10) 1 else 0) + " %") }
                if (x.optBoolean("jump")) s.add(tr("Ausschlag"))
                if (x.optBoolean("thin")) s.add(tr("dünn"))
                if (x.optBoolean("outlier")) s.add(tr("Ausreißer"))
                T(s.joinToString(" · "), 12f, 400, p.mut, Modifier.padding(top = 4.dp), raw = true)
            }
            if (go) T(tr("Handelbar") + " ›", 12f, 400, UP, raw = true) else if (x.optBoolean("can")) Ghost("Laden") { Pairs.add(c) } else T("nur Börse", 12f, 400, p.mut)
        }
    }
}

@Composable
private fun Ghost(s: String, modifier: Modifier = Modifier, on: () -> Unit) = T(s, 12.5f, 400, UP, modifier.clip(CircleShape).border(1.dp, UP.copy(alpha = .6f), CircleShape).tap(on).padding(15.dp, 7.dp))

/* ---- Märkte im Vergleich ---- */

@Composable
private fun Markets() {
    val p = pal
    var sort by remember { mutableStateOf("vol") }
    var fav by remember { mutableStateOf(Store.get("kdFav").split(',').filter { it.isNotEmpty() }) }
    Poll(20_000) { if (Kd.run) Kd.overview() }
    val l = Kd.over
    if (l == null) return Hint(Kd.omsg.ifEmpty { "lade …" })
    val chg = { r: JSONObject -> Kd.charts[r.optString("rel")]?.let { if (it.size > 1 && it[0] > 0) (it.last() / it[0] - 1) * 100 else null } }
    val rows = l.sortedWith(
        compareByDescending<JSONObject> { it.optString("rel") in fav }.then(
            when (sort) { "name" -> compareBy { it.optString("rel") }; "chg" -> compareByDescending { chg(it) ?: -1e9 }; else -> compareByDescending { it.dec("ask_vol") } },
        ),
    )
    Row(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        listOf("vol" to "Menge (LBC)", "chg" to "24 h", "name" to "Paar").forEach { (k, n) -> T(tr(n) + if (sort == k) " ▾" else "", 12f, 400, if (sort == k) p.fg else p.mut, Modifier.tap { sort = k }.padding(vertical = 5.dp), raw = true) }
    }
    rows.forEach { r ->
        val c = r.optString("rel")
        val f = c in fav
        Line()
        Row(Modifier.fillMaxWidth().background(if (c == Kd.rel) UP.copy(alpha = .1f) else Color.Transparent).tap { Kd.pick(c) }.padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            T(if (f) "★" else "☆", 16f, 400, if (f) Color(0xfff0b90b) else p.fg, Modifier.tap { fav = if (f) fav - c else fav + c; Store.put("kdFav", fav.joinToString(",")) }.padding(4.dp, 6.dp, 9.dp, 6.dp), raw = true)
            Column(Modifier.weight(1f)) {
                Coin(c)
                val e = r.optString("error")
                if (e.isNotEmpty() && e != "null") T(e.take(70), 12f, 400, p.mut, Modifier.padding(top = 3.dp)) else {
                    val a = r.dec("ask")
                    val b = r.dec("bid")
                    val spr = if (a > 0 && b > 0) (a - b) / ((a + b) / 2) * 100 else -1.0
                    val m = min(r.dec("ask_vol"), r.dec("bid_vol"))
                    Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                        Dot(if (spr < 0) Color(0xff888888) else if (spr <= 15 && m >= 500) UP else if (spr <= 50) MID else DOWN)
                        T(" " + (if (spr < 0) "–" else num(spr, 0) + " %") + " · " + qv(r.dec("ask_vol")) + " / " + qv(r.dec("bid_vol")), 12f, 400, p.mut, raw = true)
                    }
                }
            }
            val s = Kd.charts[c] ?: emptyList()
            val d = chg(r)
            if (s.size > 1) Canvas(Modifier.padding(horizontal = 8.dp).size(66.dp, 20.dp)) {
                val lo = s.min()
                val h = (s.max() - lo).let { if (it > 0) it else 1.0 }
                val z = Path().apply { s.forEachIndexed { i, v -> (Offset(i / (s.size - 1f) * size.width, size.height * .9f - ((v - lo) / h).toFloat() * size.height * .8f)).let { if (i == 0) moveTo(it.x, it.y) else lineTo(it.x, it.y) } } }
                drawPath(z, if ((d ?: 0.0) >= 0) UP else DOWN, style = Stroke(1.5.dp.toPx()))
            }
            Column(horizontalAlignment = Alignment.End) {
                val a = r.dec("ask")
                val b = r.dec("bid")
                T((if (a > 0 && b > 0) (a + b) / 2 else max(a, b)).let { if (it > 0) px(it) else "–" }, 13f, 600, raw = true)
                T(d?.let { (if (it >= 0) "+" else "") + num(it, 1) + " %" } ?: "–", 12f, 400, if (d == null) p.mut else if (d >= 0) UP else DOWN, Modifier.padding(top = 3.dp), raw = true)
            }
        }
    }
    T("Ampel: ● grün = Spanne bis 15 % und je Seite mindestens 500 LBC, ● gelb = Spanne bis 50 %, ● rot = größer, ● grau = eine Seite leer. Das sind Richtwerte des Nodes, keine Bewertung des Marktes.", 11.5f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 17f)
}
