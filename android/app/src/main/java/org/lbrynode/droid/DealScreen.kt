package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import org.json.JSONObject
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.roundToInt

private val INNER: Color @Composable get() = if (pal.kl) pal.card else Color(0xff12171d)

/** Text als Datei in „Downloads“ */
private fun saveText(c: android.content.Context, name: String, s: String) = work {
    FileSheet.put(c, name, s.toByteArray().inputStream())
    Store.say(tr("Gespeichert in Downloads") + ": " + name)
}

/* ---- Handeln ---- */

@Composable
fun ColumnScope.Deal() {
    val p = pal
    if (Kd.run) {
        Chips()
        Ticker()
        Book()
    }
    if (!Kd.konto) return Hint("Zum Handeln: unter „Konto“ das Handelskonto anlegen und mit Passwort einschalten.", Modifier.padding(top = 14.dp))
    var tab by remember { mutableStateOf("ord") }
    KTabs(listOf("ord" to "Offene Orders", "sw" to "Swaps"), tab, Modifier.padding(top = 14.dp)) { tab = it }
    Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(INNER).padding(9.dp, 8.dp)) { if (tab == "ord") Orders() else Swaps() }
    if (Kd.tmsg.isNotEmpty()) T(Kd.tmsg, 13f, 400, p.fg, Modifier.padding(top = 9.dp), lh = 19f)
    Box(Modifier.height(64.dp))
}

private fun moment(t: Long): String = java.text.SimpleDateFormat(if (german) "dd.MM., HH:mm" else "MM/dd, HH:mm", Fmt.loc).format(java.util.Date(t * 1000))

@Composable
private fun Orders() {
    val p = pal
    T("Meine offenen Orders", 13.5f, 700)
    val l = Kd.orders
    if (l == null) return Hint("lade …", Modifier.padding(vertical = 6.dp))
    if (l.isEmpty()) return Hint("Du hast keine offenen Orders.", Modifier.padding(vertical = 6.dp))
    l.forEach { x ->
        Line(6.dp)
        Row(Modifier.padding(top = 7.dp), verticalAlignment = Alignment.CenterVertically) {
            T(tr(if (!x.maker) "Sofort" else if (x.inv) "Kauf-Limit" else "Verkaufs-Limit") + " · LBC/${x.coin} · ${if (x.price > 0) prec(x.price, 5) else "?"} · ${if (x.vol > 0) prec(x.vol, 5) else "?"} LBC", 13f, 400, modifier = Modifier.weight(1f), raw = true, lh = 19f)
            KBtn("Abbrechen", Modifier.padding(start = 10.dp), pad = 10.dp) { Ask.open(tr("Order abbrechen?"), "Order abbrechen") { Kd.cancel(x) } }
        }
        val s = listOf(
            if (x.made > 0) tr("Erstellt") + " " + moment(x.made) else "", if (x.total > 0) tr("Summe") + " " + prec(x.total, 5) + " " + x.coin else "", if (x.left > 0) tr("Noch offen") + " ${x.left} %" else "",
            if (x.started > 0) tr("Gestartete Swaps") + ": ${x.started}" else "", x.id.take(8),
        ).filter { it.isNotEmpty() }.joinToString(" · ")
        T(s, 12f, 400, p.mut, Modifier.padding(top = 4.dp), raw = true, lh = 17f)
    }
}

@Composable
private fun Swaps() {
    val p = pal
    val ctx = LocalContext.current
    val l = Kd.swaps
    Row(verticalAlignment = Alignment.CenterVertically) {
        T("Meine Swaps", 13.5f, 700, modifier = Modifier.weight(1f))
        KBtn("Als CSV speichern", pad = 10.dp) { work { saveText(ctx, "swaps.csv", Swap.csv(Kd.allSwaps())) } }
    }
    if (l == null) return Hint("lade …", Modifier.padding(vertical = 6.dp))
    val done = l.filter { it.optBoolean("is_finished") }
    val ok = done.filter { !Swap.bad(it) }
    val g = LinkedHashMap<String, DoubleArray>()
    ok.forEach {
        val i = it.sub("my_info")
        val b = i.optString("other_coin") == "LBC"
        val q = g.getOrPut(if (b) i.optString("my_coin") else i.optString("other_coin")) { DoubleArray(4) }
        q[if (b) 0 else 2] += i.dec(if (b) "other_amount" else "my_amount")
        q[if (b) 1 else 3] += i.dec(if (b) "my_amount" else "other_amount")
    }
    T(
        tr("Abgeschlossen") + ": ${ok.size} · " + tr("Fehlgeschlagen") + ": ${done.size - ok.size}" + g.map { (c, q) ->
            "\n" + listOf(
                if (q[0] > 0) tr("Gekauft") + " " + qv(q[0]) + " LBC " + tr("für") + " " + px(q[1]) + " $c (Ø " + px(q[1] / q[0]) + ")" else "",
                if (q[2] > 0) tr("Verkauft") + " " + qv(q[2]) + " LBC " + tr("für") + " " + px(q[3]) + " $c (Ø " + px(q[3] / q[2]) + ")" else "",
            ).filter { it.isNotEmpty() }.joinToString(" · ")
        }.joinToString(""),
        12f, 400, p.mut, Modifier.padding(vertical = 5.dp), raw = true, lh = 18f,
    )
    if (l.any { !it.optBoolean("is_finished") }) T("⏳ " + tr("Ein Swap läuft. Node und KDF online lassen, bis er fertig ist."), 13f, 400, p.mut, raw = true, lh = 19f)
    if (l.isEmpty()) Hint("Du hast noch keine Swaps gemacht.")
    l.take(15).forEach { SwapRow(it) }
}

@Composable
private fun SwapRow(x: JSONObject) {
    val p = pal
    val ctx = LocalContext.current
    val id = x.optString("uuid")
    var open by remember(id) { mutableStateOf(false) }
    val i = x.sub("my_info")
    val s = Swap.state(x)
    val a = i.dec("my_amount")
    val b = i.dec("other_amount")
    val sell = i.optString("my_coin") == "LBC"
    Column(Modifier.fillMaxWidth().tap { open = !open }) {
        Line(6.dp)
        Row(Modifier.padding(top = 7.dp)) {
            T((if (i.optLong("started_at") > 0) moment(i.optLong("started_at")) else "") + " · " + i.optString("my_amount", "?") + " " + i.optString("my_coin") + " → " + i.optString("other_amount", "?") + " " + i.optString("other_coin"), 13f, 400, modifier = Modifier.weight(1f), raw = true, lh = 19f)
            T(if (s.fin) (if (s.bad) "✗ " + tr("fehlgeschlagen") else "✓ " + tr("fertig")) else "⏳ " + tr("läuft"), 13f, 700, modifier = Modifier.padding(start = 8.dp), raw = true)
        }
        val m = Swap.minutes(x)
        T(
            listOf(
                if (a > 0 && b > 0) tr("Preis") + " " + px(if (sell) b / a else a / b) + " " + (if (sell) i.optString("other_coin") else i.optString("my_coin")) + "/LBC" else "", if (m > 0) tr("Dauer") + " $m min" else "",
                if (!s.fin) Swap.last(x).let { if (it.isEmpty()) "" else tr("Letzter Schritt") + ": " + Swap.name(it, Swap.role(x)) } else "", id.take(8), tr("Antippen für Schritte"),
            ).filter { it.isNotEmpty() }.joinToString(" · "),
            12f, 400, p.mut, Modifier.padding(top = 4.dp), raw = true, lh = 17f,
        )
        if (!s.fin) Bar(s.done.toFloat() / s.steps.size, if (s.bad) DOWN else UP, Modifier.padding(top = 5.dp).height(4.dp))
        if (!open) return@Column
        Column(Modifier.padding(start = 12.dp, top = 8.dp, bottom = 6.dp)) {
            s.steps.chunked(4).forEachIndexed { r, l ->
                Row(Modifier.padding(bottom = 7.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    l.forEachIndexed { k, z ->
                        val n = r * 4 + k
                        val cur = n == s.cur
                        Column(Modifier.weight(1f)) {
                            Box(Modifier.fillMaxWidth().height(4.dp).clip(CircleShape).background(if (z.done) UP else if (cur) (if (s.bad) DOWN else MID) else Color(0x4d808080)))
                            T((if (z.done) "✓ " else if (cur) (if (s.bad) "✗ " else "⏳ ") else "") + tr(z.name), 12f, if (z.done || cur) 600 else 400, p.fg.copy(alpha = if (z.done || cur) 1f else .55f), Modifier.padding(top = 5.dp), raw = true, lh = 15f)
                            T(if (z.t > 0 && !z.skip) Swap.clock(z.t) else "", 11f, 400, p.mut, raw = true)
                        }
                    }
                    repeat(4 - l.size) { Box(Modifier.weight(1f)) }
                }
            }
            val t = ArrayList<String>()
            if (!s.fin && !s.bad && s.cur >= 0) t.add(tr("Gerade") + ": " + tr(s.steps[s.cur].name) + " (${s.done}/${s.steps.size})")
            if (s.bad) t.add("⚠ " + tr("Der Swap ist fehlgeschlagen") + (if (s.note.isNotEmpty()) " (${s.note})" else "") + ". " + tr("Deine Einzahlung wird von KDF zurückgeholt oder bleibt bis zum Ablauf der Sperrzeit gebunden."))
            val k = Swap.lock(x)
            if (k > 0 && !s.fin) {
                val left = ((k - System.currentTimeMillis()) / 60000.0).roundToInt()
                t.add(tr("Sperrzeit") + ": " + (if (left > 0) tr("läuft in") + " " + (if (left >= 90) "${(left / 60.0).roundToInt()} h" else "$left min") + " " + tr("ab") else tr("abgelaufen seit")) + " " + Swap.clock(k) + " (" + tr("Angabe von KDF, ungeprüft") + ")")
            }
            if (!s.fin && !s.bad && s.cur >= 0) t.add(tr("Du musst nichts tun. Node und KDF online lassen."))
            t.forEach { T(it, 12f, 400, p.mut, Modifier.padding(top = 4.dp), raw = true, lh = 17f) }
            T(Swap.lines(x).joinToString("\n").ifEmpty { tr("Keine Einzelheiten") }, 12f, 400, p.mut, Modifier.padding(top = 8.dp), raw = true, lh = 18f)
            Swap.fees(x).let { if (it.isNotEmpty()) T(tr("Gebühren-Angaben aus dem Swap (ungeprüft)") + ":\n" + it.joinToString("\n"), 12f, 400, p.mut, Modifier.padding(top = 8.dp), raw = true, lh = 18f) }
            if (s.fin) {
                Swap.txs(x).let { if (it.isNotEmpty()) T(tr("Transaktionen") + ":\n" + it.joinToString("\n"), 12f, 400, p.mut, Modifier.padding(top = 8.dp), raw = true, lh = 18f) }
                KBtn("Rohdaten speichern", Modifier.padding(top = 8.dp), pad = 10.dp) { saveText(ctx, "swap-" + id.take(8) + ".json", Swap.raw(x)) }
            } else {
                val age = i.optLong("started_at").let { if (it > 0) ((System.currentTimeMillis() / 1000 - it) / 60).toInt() else 0 }
                T(
                    if (age >= 45) "⚠ " + tr("Läuft seit") + " $age min. " + tr("Swaps warten auf Bestätigungen der Coins und brauchen meist nur einige Minuten bis etwa eine Stunde. Hängt er deutlich länger, prüfe zuerst, ob Node und KDF laufen und ob dein Partner online ist.")
                    else tr("Ein Swap wartet auf Bestätigungen der Coins und kann einige Minuten dauern. Node und KDF online lassen."),
                    12f, 400, p.mut, Modifier.padding(top = 8.dp), raw = true, lh = 17f,
                )
                var msg by remember(id) { mutableStateOf("") }
                if (age >= 45) KBtn("Gelder wiederherstellen", Modifier.padding(top = 8.dp), pad = 10.dp) {
                    Ask.open("Nur für Swaps, die wirklich festhängen. KDF versucht, deine eingezahlten Mittel zurückzuholen. Das geht oft erst nach Ablauf einer Sperrzeit. Fortfahren?", "Wiederherstellen") {
                        msg = "…"
                        work {
                            val q = Api.trade("/api/kdf/trade/recover", JSONObject().put("uuid", id).put("confirm", true))
                            val e = q.sub("result").optString("error")
                            msg = if (!q.optBoolean("ok")) "✗ " + tr(q.optString("error").ifEmpty { "Fehler" }) else if (e.isNotEmpty() && e != "null") "✗ " + e.take(200) else "✓ " + q.sub("result").toString().take(200)
                        }
                    }
                }
                if (msg.isNotEmpty()) T(msg, 12f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true, lh = 17f)
            }
        }
    }
}

/** Feste Leiste „Kaufen / Verkaufen“ und das Formular, das von unten kommt. */
@Composable
fun BoxScope.TradeSheet() {
    if (Wal.tab != "trade" || Kd.tab != "handeln" || !Kd.konto) return
    val h = LocalConfiguration.current.screenHeightDp
    CompositionLocalProvider(LocalPal provides if (pal.kl) pal.copy(ac = UP) else pal.copy(bg = Color(0xff0b0e11), fg = Color(0xffeaecef), mut = Color(0xff848e9c), card = Color(0xff151a21), soft = Color(0xff1e2329), bd = Color(0xff262e38), ac = UP, dark = true)) {
        val p = pal
        if (!Kd.sheet) return@CompositionLocalProvider Column(Modifier.align(Alignment.BottomCenter).background(p.bg)) {
            Line()
            Row(Modifier.fillMaxWidth().padding(12.dp, 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf(Triple("Kaufen", true, UP), Triple("Verkaufen", false, DOWN)).forEach { (n, b, c) ->
                    T(n, 15f, 700, Color.White, Modifier.weight(1f).clip(RoundedCornerShape(8.dp)).background(c).tap { Order.side(b); Kd.tmsg = ""; Kd.sheet = true }.padding(12.dp, 13.dp), align = TextAlign.Center)
                }
            }
        }
        BackHandler { Kd.sheet = false }
        Box(Modifier.fillMaxSize().tap { Kd.sheet = false })
        val r = RoundedCornerShape(12.dp, 12.dp, 0.dp, 0.dp)
        Column(Modifier.align(Alignment.BottomCenter).fillMaxWidth().heightIn(max = (h * .78f).dp).clip(r).background(UP).padding(top = 2.dp).clip(r).background(INNER).tap { }.verticalScroll(rememberScrollState()).padding(14.dp, 12.dp)) { Form() }
    }
}

@Composable
private fun ColumnScope.Form() {
    val p = pal
    val rel = Kd.rel
    LaunchedEffect(rel) {
        Kd.need(rel)
        Kd.need("LBC")
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        T("Order", 14f, 700, modifier = Modifier.weight(1f))
        T(if (Kd.open) "🔓 " + tr("Handel offen") + Kd.trade.dec("max_lbc").let { if (it > 0) " · " + tr("Grenze") + " " + num(it, 0) + " LBC" else "" } else "🔒 " + tr("gesperrt"), 13f, 400, raw = true)
        KBtn("✕", Modifier.padding(start = 9.dp), raw = true) { Kd.sheet = false }
    }
    T("Prototyp. Kein Finanzrat. Echtes Geld, eigene Verantwortung: nur Beträge einsetzen, deren Verlust du verkraftest.", 12.5f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 18f)
    if (!Kd.open) {
        T("Handeln ist gesperrt. Mit dem Einschalten des Handelskontos wird es freigeschaltet, sonst hier per Knopf (4 Stunden). Es geht um echtes Geld: Atomic Swaps lassen sich nicht rückgängig machen, und KDF nimmt 2 % Gebühr. Fang mit kleinen Beträgen an.", 13f, 400, modifier = Modifier.padding(vertical = 8.dp), lh = 19f)
        KBtn("Handel freischalten") {
            Ask.open("Handeln betrifft echtes Geld. Atomic Swaps lassen sich nicht rückgängig machen, KDF nimmt 2 % Gebühr. Handel für 4 Stunden freischalten?", "Freischalten") {
                work {
                    val j = Api.trade("/api/kdf/trade/unlock", JSONObject().put("confirm", "HANDELN"))
                    Kd.tmsg = if (j.optBoolean("ok")) "Freigeschaltet" else j.optString("error").ifEmpty { "Fehler" }
                    Kd.account()
                }
            }
        }
        if (Kd.tmsg.isNotEmpty()) Hint(Kd.tmsg, Modifier.padding(top = 8.dp))
        return
    }
    Row(Modifier.padding(top = 8.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp))) {
        listOf(Triple("Kaufen", true, UP), Triple("Verkaufen", false, DOWN)).forEach { (n, b, c) ->
            val on = Order.buy == b
            T(n, 14f, 700, if (on) Color.White else p.fg, Modifier.weight(1f).background(if (on) c else Color(0x2e808080)).tap { Order.side(b) }.padding(10.dp, 11.dp), align = TextAlign.Center)
        }
    }
    Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        KBtn("Limit", on = Order.limit) { Order.type(true) }
        KBtn("Sofort", on = !Order.limit) { Order.type(false) }
    }
    T(
        when (Order.side) {
            "buy" -> tr("Sofort kaufen: Du zahlst") + " $rel, " + tr("bekommst LBC sofort. Ganz oder gar nicht. Der Preis ist dein Höchstpreis.")
            "sell" -> tr("Sofort verkaufen: Du gibst LBC, bekommst") + " $rel " + tr("sofort. Ganz oder gar nicht. Der Preis ist dein Mindestpreis.")
            "maker" -> tr("Verkaufs-Limit: Dein LBC steht zum Preis im Orderbuch, bis jemand es annimmt oder du es abbrichst.")
            else -> tr("Kauf-Limit: Dein") + " $rel " + tr("steht zum Preis im Orderbuch und kauft LBC, sobald jemand verkauft. Technisch ein umgedrehtes Paar.")
        },
        12f, 400, p.mut, Modifier.padding(top = 7.dp), lh = 17f, raw = true,
    )
    Entry(tr("Preis") + " ($rel)") { Field(Order.price, tr("Preis in") + " $rel " + tr("je LBC"), Modifier.weight(1f), number = true) { Order.price = it } }
    Entry("Menge") { Field(Order.vol, "in LBC", Modifier.weight(1f), number = true) { Order.vol = it; Order.pct = 0 } }
    Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        listOf(25, 50, 75, 100).forEach { n -> KBtn(if (n == 100) "Max" else "$n %", raw = true) { Order.pct = n; Order.part(n / 100f) } }
    }
    Slide(Order.pct, 100, 1, Modifier.padding(top = 4.dp), true) { Order.pct = it; if (it > 0) Order.part(it / 100f) }
    if (Order.limit) Field(Order.least, "Mindestmenge LBC (optional)", Modifier.padding(top = 4.dp).fillMaxWidth(), number = true) { Order.least = it }
    else Tick(Order.rest, "Rest als Angebot stehen lassen", size = 13f) { Order.rest = it }
    if (Order.p > 0 && Order.v > 0) Receipt()
    KBtn(
        if (Order.buy) "LBC kaufen" else "LBC verkaufen", Modifier.padding(top = 12.dp).width(210.dp), fill = if (Order.buy) UP else DOWN, live = !Order.busy,
    ) { Order.send() }
    if (Kd.tmsg.isNotEmpty()) T(Kd.tmsg, 13f, 400, modifier = Modifier.padding(top = 9.dp), lh = 19f)
}

@Composable
private fun Entry(s: String, content: @Composable androidx.compose.foundation.layout.RowScope.() -> Unit) = Row(Modifier.padding(top = 7.dp), verticalAlignment = Alignment.CenterVertically) {
    T(s, 13f, 400, modifier = Modifier.width(84.dp))
    content()
}

/** Was die Order kostet und bringt, dazu Warnungen und die Risiko-Leiste. Reine Anzeige. */
@Composable
private fun ColumnScope.Receipt() {
    val p = pal
    val rel = Kd.rel
    val q = Order.p
    val v = Order.v
    val buy = Order.buy
    val pay = if (buy) q * v else v
    val pu = if (buy) rel else "LBC"
    val tot = pay * 1.02
    val r = RoundedCornerShape(12.dp)
    val l = arrayListOf(
        Triple("Du zahlst", short(pay) + " $pu", 0), Triple("Gebühr KDF (ca. 2 %)", "+ " + short(pay * .02) + " $pu", 0), Triple("Insgesamt von dir", short(tot) + " $pu", 1),
        Triple("Du bekommst", short(if (buy) v else q * v) + " " + if (buy) "LBC" else rel, 2), Triple("Echter Preis je LBC (mit Gebühr)", px(if (buy) tot / v else q * v / (v * 1.02)) + " $rel", 0),
    )
    if (Kd.rate > 0) l.add(Triple("Die LBC sind wert (Uniswap-Kurs)", "≈ $" + num(v * Kd.rate, 2), 0))
    Column(Modifier.padding(top = 10.dp).fillMaxWidth().clip(r).border(1.dp, p.bd, r).padding(14.dp, 3.dp)) {
        l.forEachIndexed { i, (a, b, k) ->
            if (i > 0) Line()
            Row(Modifier.padding(vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
                T(a, if (k > 0) 15f else 13f, if (k > 0) 700 else 400, if (k > 0) p.fg else p.mut, Modifier.weight(1f), lh = 18f)
                T(b, if (k > 0) 15f else 13f, if (k > 0) 700 else 400, if (k == 2) UP else p.fg, Modifier.padding(start = 10.dp), raw = true)
            }
        }
        Line()
        T((if (Order.limit) tr("Das passiert nur, wenn jemand deine Order annimmt. Bis dahin bleibt dein Guthaben bei dir.") + " " else "") + tr("Dazu kommen die Netzwerkgebühren der Coins (ohne Schätzung)."), 11.5f, 400, p.mut, Modifier.padding(top = 7.dp, bottom = 8.dp), lh = 16.5f, raw = true)
    }
    val t = ArrayList<String>()
    if (!Order.limit) Order.slip()?.let { s ->
        if (s.fill + 1e-9 < v && !Order.rest) t.add("⚠ " + tr("Zu deinem Preis sind nur") + " " + qv(s.fill) + " " + tr("von") + " " + short(v, 8) + " LBC " + tr("zu haben. Die Order würde abgelehnt (ganz oder gar nicht)."))
        else if (s.fill > 0) (if (s.best > 0) abs(s.avg / s.best - 1) * 100 else 0.0).let { t.add(tr("Durchschnittspreis beim Ausführen") + ": " + px(s.avg) + " (" + (if (it < .05) tr("kaum Abweichung") else num(it, 1) + " % " + tr("schlechter als der beste Preis")) + ")") }
        else t.add("⚠ " + tr("Zu deinem Preis ist nichts zu haben."))
    }
    val ml = Kd.least["LBC"] ?: 0.0
    val mr = Kd.least[rel] ?: 0.0
    if (ml > 0 || mr > 0) {
        t.add(tr("Mindestmenge laut KDF") + ": " + listOf(if (ml > 0) qv(ml) + " LBC" else "", if (mr > 0) (if (mr < .01) px(mr) else qv(mr)) + " $rel" else "").filter { it.isNotEmpty() }.joinToString(" / "))
        if (if (Order.side == "maker_buy") mr > 0 && q * v < mr else ml > 0 && v < ml) t.add("⚠ " + tr("Die Menge liegt unter dem Minimum. KDF wird die Order voraussichtlich ablehnen."))
    }
    val have = Kd.have(pu)
    if (have != null) {
        val left = have - pay * 1.02
        t.add(tr("Verfügbar") + ": " + qv(have) + " $pu · " + tr("danach übrig") + " ≈ " + (if (left >= 0) qv(left) else "0") + " $pu")
        if (left < 0) t.add("⚠ " + tr("Guthaben reicht nicht (Gebühren eingerechnet)."))
    }
    if (t.isNotEmpty()) T(t.joinToString("\n"), 13f, 400, modifier = Modifier.padding(top = 9.dp), raw = true, lh = 19.5f)
    val col = { f: Double -> if (f < .6) UP else if (f < .9) MID else DOWN }
    Kd.trade.dec("max_lbc").let { if (it > 0) Risk("Deine Grenze je Order", v / it, qv(v) + " " + tr("von") + " " + qv(it) + " LBC (kdf_max_lbc)", col(v / it)) }
    val ref = if (buy) Kd.bestAsk else Kd.bestBid
    if (ref > 0) {
        val dev = (q / ref - 1) * 100
        val f = if (Order.side == "maker") max(0.0, 1 - q / ref) / .5 else if (buy) max(0.0, dev) / 10 else max(0.0, -dev) / 10
        Risk(
            "Abstand zur Preisgrenze", f,
            tr("Dein Preis liegt") + " " + num(abs(dev), 1) + " % " + tr(if (dev >= 0) "über" else "unter") + " " + tr(if (buy) "dem besten Angebot" else "dem besten Gebot") + " (" +
                tr(if (Order.side == "maker") "Sperre bei 50 % darunter" else if (buy) "Sperre ab 10 % darüber" else "Sperre ab 10 % darunter") + ")", col(f),
        )
    }
    if (have != null && have > 0) (pay * 1.02 / have).let { Risk("Anteil deines Guthabens", it, "${(it * 100).roundToInt()} % " + tr("von") + " " + qv(have) + " $pu (" + tr("inkl. 2 % Gebühr") + ")", col(it)) }
}

@Composable
private fun Risk(name: String, f: Double, s: String, c: Color) = Row(Modifier.padding(top = 8.dp)) {
    val p = pal
    T(name, 12.5f, 400, p.mut, Modifier.weight(.42f), lh = 17f)
    Column(Modifier.weight(1f).padding(start = 8.dp, top = 5.dp)) {
        Box(Modifier.fillMaxWidth().height(8.dp).clip(CircleShape).background(Color(0x40808080))) { if (f > 0) Box(Modifier.fillMaxHeight().fillMaxWidth(f.toFloat().coerceIn(.01f, 1f)).clip(CircleShape).background(c)) }
        T(s, 11.5f, 400, p.mut, Modifier.padding(top = 4.dp), raw = true, lh = 16f)
    }
}

/* ---- Portfolio ---- */

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.Portfolio() {
    val p = pal
    val ctx = LocalContext.current
    if (!Kd.konto) return Hint("Das Portfolio braucht das Handelskonto (mit Passwort einschalten).", Modifier.padding(top = 14.dp))
    Poll(60_000) { Kd.alarmsPull(); if (Kd.over == null) Kd.overview() }
    Row(Modifier.padding(top = 14.dp), verticalAlignment = Alignment.CenterVertically) {
        T("Portfolio", 14f, 700, modifier = Modifier.weight(1f))
        KBtn("CSV exportieren") {
            val rows = listOf(listOf("zeit_utc", "paar", "richtung", "lbc", "gegenwert", "preis_je_lbc", "swap_id")) + Kd.mine.sortedBy { it.t }.map {
                listOf(Swap.utc(it.t), "LBC/" + it.rel, if (it.buy) "kauf" else "verkauf", java.math.BigDecimal(it.lbc.toString()).toPlainString(), java.math.BigDecimal(it.rl.toString()).toPlainString(), java.math.BigDecimal(it.price.toString()).toPlainString(), it.id)
            }
            saveText(ctx, "lbc-swaps.csv", rows.joinToString("\n") { it.joinToString(",") })
        }
    }
    Kd.bal?.let { l ->
        Column(Modifier.padding(top = 9.dp)) {
            l.filter { it.optString("balance").isNotEmpty() }.chunked(2).forEach { r ->
                Row(Modifier.padding(vertical = 3.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    r.forEach { x ->
                        Row(Modifier.weight(1f)) {
                            T(x.optString("coin"), 13f, 400, p.mut, Modifier.weight(1f))
                            T(Pair2.fmt(x.dec("balance")), 13f, 400, raw = true)
                        }
                    }
                    if (r.size < 2) Box(Modifier.weight(1f))
                }
            }
        }
    }
    val rows = Pair2.of(Kd.mine)
    if (rows.isEmpty()) Hint("Noch keine abgeschlossenen Swaps.", Modifier.padding(top = 10.dp))
    rows.forEach { x ->
        val r = RoundedCornerShape(10.dp)
        Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(r).border(1.dp, p.bd, r).padding(13.dp, 11.dp)) {
            Row(Modifier.padding(bottom = 5.dp)) {
                T("LBC / ${x.rel}", 14f, 700, modifier = Modifier.weight(1f))
                T(tr("Swaps") + ": ${x.n}", 13f, 400, p.mut, raw = true)
            }
            val line = @Composable { a: String, b: String, c: Color ->
                Row(Modifier.padding(vertical = 2.5.dp)) {
                    T(a, 13f, 400, p.mut, Modifier.weight(1f))
                    T(b, 13f, 400, c, raw = true)
                }
            }
            line("Gekauft (LBC)", if (x.bl > 0) Pair2.fmt(x.bl, 2) else "–", p.fg)
            line("Ø Kauf", if (x.bl > 0) Pair2.fmt(x.bc / x.bl) + " ${x.rel}" else "–", p.fg)
            line("Verkauft (LBC)", if (x.sl > 0) Pair2.fmt(x.sl, 2) else "–", p.fg)
            line("Ø Verkauf", if (x.sl > 0) Pair2.fmt(x.sc / x.sl) + " ${x.rel}" else "–", p.fg)
            line("Realisiert", if (x.sl > 0) (if (x.pnl >= 0) "+" else "") + Pair2.fmt(x.pnl) + " ${x.rel}" else "–", if (x.sl <= 0) p.fg else if (x.pnl >= 0) UP else Color(0xffd4483b))
        }
    }
    T("Alarme", 14f, 700, modifier = Modifier.padding(top = 16.dp))
    val open = Kd.alarms.filter { it.optLong("fired") == 0L }
    if (open.isEmpty()) Hint("Keine offenen Alarme. Setze einen mit der Glocke beim Preis.", Modifier.padding(top = 6.dp))
    open.forEach { a ->
        val r = RoundedCornerShape(10.dp)
        Row(Modifier.padding(top = 7.dp).fillMaxWidth().clip(r).border(1.dp, p.bd, r).padding(13.dp, 7.dp), verticalAlignment = Alignment.CenterVertically) {
            T("LBC/" + a.optString("rel") + (if (a.optString("dir") == ">") " ≥ " else " ≤ ") + px(a.dec("price")), 13f, 400, modifier = Modifier.weight(1f))
            KBtn("✕", raw = true) { work { Api.trade("/api/kdf/alarms/del", JSONObject().put("id", a.optString("id"))); Kd.alarmsPull() } }
        }
    }
    if (rows.isNotEmpty()) T("Gerechnet je Paar nach der Durchschnittskosten-Methode, nur aus deinen abgeschlossenen Swaps. Gebühren (KDF, Netz) sind nicht eingerechnet. Das ist keine Steuerberatung.", 12.5f, 400, p.mut, Modifier.padding(top = 10.dp), lh = 18f)
    // Guthaben, Einzahlen, Auszahlen
    val usd = { x: JSONObject -> val n = x.dec("balance"); val c = x.optString("coin"); if (!(Kd.rate > 0)) null else if (c == "LBC") n * Kd.rate else Kd.per(c).let { if (it > 0) n / it * Kd.rate else null } }
    val sum = Kd.bal?.mapNotNull { usd(it) }?.takeIf { it.isNotEmpty() }?.sum()
    T("Gesamtwert", 12f, 400, p.mut, Modifier.padding(top = 18.dp))
    T(sum?.let { "≈ $" + num(it, 2) } ?: "–", 28f, 700, raw = true)
    if (sum != null) T("Schätzung: LBC zum Uniswap-Kurs, andere Coins aus der Mitte des Orderbuchs.", 11.5f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 16f)
    var tab by remember { mutableStateOf("bal") }
    KTabs(listOf("bal" to "Guthaben", "dep" to "Einzahlen", "wd" to "Auszahlen"), tab, Modifier.padding(top = 12.dp)) { tab = it }
    val l = Kd.bal
    when {
        tab == "wd" -> Withdraw()
        l == null -> Hint("Guthaben wird geladen …", Modifier.padding(top = 9.dp))
        tab == "dep" -> Deposit(l)
        else -> Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(INNER).padding(9.dp, 8.dp)) {
            Row {
                T("Guthaben", 13.5f, 700, modifier = Modifier.weight(1f))
                if (sum != null) T("≈ $" + num(sum, 2) + " " + tr("gesamt"), 13f, 400, raw = true)
            }
            l.forEach { x ->
                Line(7.dp)
                Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Coin(x.optString("coin"))
                    T("  " + x.optString("balance").ifEmpty { "?" }, 13.5f, 400, modifier = Modifier.weight(1f), raw = true)
                    usd(x)?.let { T("≈ $" + num(it, 2) + if (x.optString("coin") == "LBC") "" else " *", 13f, 400, p.mut, raw = true) }
                }
                val a = x.optString("address")
                if (a.isNotEmpty()) FlowRow(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    T(tr("Einzahlen an") + ": " + a, 12f, 400, p.mut, Modifier.padding(top = 6.dp), raw = true, lh = 17f)
                    KBtn("Kopieren", pad = 9.dp) { copy(ctx, a, "Kopiert") }
                }
                x.optString("error").let { if (it.isNotEmpty() && it != "null") T("(" + it.take(80) + ")", 12f, 400, p.mut, raw = true) }
            }
            if (l.any { it.optString("coin") != "LBC" && usd(it) != null }) T("* " + tr("Schätzung aus der Mitte von Gebot und Angebot im Orderbuch. Bei dünnem Markt kann der echte Preis stark abweichen."), 12f, 400, p.mut, Modifier.padding(top = 8.dp), raw = true, lh = 17f)
        }
    }
}

@Composable
private fun Deposit(l: List<JSONObject>) {
    val p = pal
    val ctx = LocalContext.current
    var c by remember { mutableStateOf("") }
    val x = l.firstOrNull { it.optString("coin") == c } ?: l.firstOrNull() ?: return
    val n = x.optString("coin")
    val r = RoundedCornerShape(8.dp)
    T("Einzahlen", 13.5f, 700, modifier = Modifier.padding(top = 10.dp))
    Choice(l.map { it.optString("coin") to it.optString("coin") }, n, Modifier.padding(top = 8.dp), raw = true) { c = it }
    Column(Modifier.padding(top = 10.dp).fillMaxWidth().clip(r).border(1.dp, p.bd, r).padding(12.dp)) {
        T(tr("Deine Einzahlungsadresse für") + " $n", 13f, 400, p.mut, raw = true)
        val a = x.optString("address")
        if (a.isNotEmpty()) {
            Mono(a, 15f, Modifier.padding(vertical = 8.dp))
            KBtn("Adresse kopieren") { copy(ctx, a, "Kopiert") }
        } else Hint(x.optString("error").let { if (it.isEmpty() || it == "null") "Keine Adresse verfügbar. Ist das Handelskonto eingeschaltet?" else it.take(100) }, Modifier.padding(top = 6.dp))
        T(tr("Guthaben jetzt") + ": " + x.optString("balance").ifEmpty { "?" } + " $n", 13.5f, 400, modifier = Modifier.padding(top = 9.dp), raw = true)
    }
    T(
        tr("Nur") + " $n " + tr("an diese Adresse senden, nicht ein anderes Coin. Adressen verschiedener Coins sehen sich teils zum Verwechseln ähnlich (zum Beispiel DOGE und DGB). Erst einen kleinen Betrag testen. Das Guthaben erscheint nach den Bestätigungen der Kette, das dauert einige Minuten. Die Adresse gehört zum Handelskonto, nicht zur Wallet des Nodes."),
        13f, 400, p.mut, Modifier.padding(top = 9.dp), raw = true, lh = 19f,
    )
}

@Composable
private fun Withdraw() {
    val p = pal
    val coins = (listOf("LBC") + Kd.partners).let { l -> l + (Kd.bal?.map { it.optString("coin") }?.filter { it !in l } ?: emptyList()) }
    var c by remember { mutableStateOf("LBC") }
    var to by remember { mutableStateOf("") }
    var amt by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var q by remember { mutableStateOf<JSONObject?>(null) }
    var busy by remember { mutableStateOf(false) }
    Hint("Auszahlen zu einer anderen Adresse. Zwei Schritte: erst prüfen, dann senden. Eine gesendete Transaktion lässt sich nicht zurückholen. Adresse genau prüfen, vorher mit einem kleinen Betrag testen.", Modifier.padding(top = 10.dp))
    Choice(coins.map { it to it }, c, Modifier.padding(top = 9.dp), raw = true) { c = it; q = null }
    PlainField(to, "Zieladresse", Modifier.padding(top = 7.dp)) { to = it.trim(); q = null }
    Field(amt, "Betrag", Modifier.padding(top = 7.dp).fillMaxWidth(), number = true) { amt = it; q = null }
    KBtn("Prüfen", Modifier.padding(top = 9.dp), live = !busy) {
        busy = true
        msg = "…"
        q = null
        work {
            try {
                val j = Api.trade("/api/kdf/trade/withdraw_prepare", JSONObject().put("coin", c).put("to", to.trim()).put("amount", amt.trim().replace(',', '.')))
                if (j.optBoolean("ok")) {
                    q = j
                    msg = ""
                } else msg = "✗ " + tr(j.optString("error").ifEmpty { "Fehler" })
            } catch (e: Exception) {
                msg = "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }
    q?.let { j ->
        val k = j.sub("raw").sub("result")
        val f = k.sub("fee_details").let { it.optString("amount").ifEmpty { it.optString("total_fee") } }.ifEmpty { "?" }
        val gold = Color(0xffd9a441)
        val r = RoundedCornerShape(8.dp)
        Column(Modifier.padding(top = 10.dp).fillMaxWidth().clip(r).background(gold.copy(alpha = .12f)).border(1.dp, gold, r).padding(11.dp)) {
            listOf(
                tr("Bitte genau prüfen") + ":", tr("Coin") + ": " + j.optString("coin"), tr("An") + ": " + j.optString("to"), tr("Betrag") + ": " + j.optString("amount"), tr("Netzwerkgebühr") + ": $f",
                tr("Gesamt") + ": " + k.optString("total_amount").ifEmpty { j.optString("amount") },
            ).forEach { T(it, 13.5f, 400, raw = true, lh = 20f) }
            KBtn("Jetzt senden", Modifier.padding(top = 9.dp), live = !busy) {
                Ask.open(tr("Auszahlung wirklich senden? Sie lässt sich nicht zurückholen.") + "\n\n" + j.optString("amount") + " " + j.optString("coin") + "\n→ " + j.optString("to"), "Jetzt senden") {
                    busy = true
                    msg = "…"
                    q = null
                    work {
                        msg = try {
                            val s = Api.trade("/api/kdf/trade/withdraw_send", JSONObject().put("token", j.optString("token")).put("confirm", true))
                            val e = s.sub("result").optString("error")
                            if (!s.optBoolean("ok")) "✗ " + tr(s.optString("error").ifEmpty { "Fehler" }) else if (e.isNotEmpty() && e != "null") "✗ " + e.take(200) else "✓ " + tr("Gesendet") + s.sub("result").optString("tx_hash").let { if (it.isEmpty()) "" else " · $it" }
                        } catch (e: Exception) {
                            "Unklar, ob gesendet (keine Antwort). Prüfe zuerst dein Guthaben, bevor du es nochmal versuchst."
                        } finally {
                            busy = false
                        }
                        Kd.balances()
                    }
                }
            }
        }
    }
    if (msg.isNotEmpty()) T(msg, 13.5f, 400, p.fg, Modifier.padding(top = 9.dp), lh = 19.5f)
}

/* ---- Konto ---- */

/** Passwort abfragen, wenn ein Schritt es braucht */
object PwAsk {
    var title by mutableStateOf("")
        private set
    var then: (String) -> Unit = {}
        private set

    fun open(t: String, a: (String) -> Unit) {
        then = a
        title = t
    }

    fun close() {
        title = ""
        then = {}
    }
}

@Composable
fun PwDialog() {
    if (PwAsk.title.isEmpty()) return
    var pw by remember { mutableStateOf("") }
    val go: () -> Unit = {
        if (pw.isNotEmpty()) {
            val f = PwAsk.then
            PwAsk.close()
            f(pw)
        }
    }
    Dialog(PwAsk.title, { PwAsk.close() }) {
        PwField(pw, { pw = it }, "Passwort", Modifier.padding(top = 8.dp).fillMaxWidth(), go)
        Btn("Weiter", Modifier.padding(top = 4.dp), main = true, on = go)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.Account() {
    val p = pal
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var bad by remember { mutableStateOf(false) }
    var words by remember { mutableStateOf("") }
    var intro by remember { mutableStateOf("") }
    var brief by remember { mutableStateOf(false) }
    var back by remember { mutableStateOf(false) }
    var old by remember { mutableStateOf("") }
    val say = { s: String, b: Boolean -> msg = s; bad = b }
    val has = Kd.st.optBoolean("account")
    // Passwort aus dem Feld, das danach sofort geleert wird
    val take: (String, (String) -> Unit) -> Unit = { q, f -> if (pw.isNotEmpty()) { val s = pw; pw = ""; f(s) } else PwAsk.open(q, f) }
    LaunchedEffect(words) {
        if (words.isNotEmpty() && brief) {
            delay(120_000)
            words = ""
        }
    }
    KInfo("Handelskonto und Einrichtung", start = true) {
        if (!Kd.files) return@KInfo Hint("Richte zuerst KDF ein (Knopf oben). Danach kannst du ein Handelskonto anlegen.")
        T("Handelskonto", 13.5f, 700)
        T(
            if (!has) "Es gibt kein Handelskonto. Lege eins an: Passwort wählen, dann die 12 Wörter aufschreiben." else if (Kd.konto) "Handelskonto ist eingeschaltet."
            else if (Kd.run) "KDF läuft ohne Konto (nur Ansicht). Mit dem Passwort das Handelskonto einschalten, KDF wird dabei neu gestartet." else "Handelskonto vorhanden. Mit Passwort einschalten.",
            13f, 400, p.fg.copy(alpha = .75f), Modifier.padding(top = 4.dp), lh = 19f,
        )
        PwField(pw, { pw = it }, "Passwort (mind. 12 Zeichen)", Modifier.padding(top = 9.dp).fillMaxWidth()) { }
        if (back) PlainField(old, "Deine 12 Wörter, durch Leerzeichen getrennt", Modifier.padding(top = 8.dp), 3) { old = it }
        FlowRow(Modifier.padding(top = 9.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (!has) {
                KBtn("Konto anlegen") {
                    take(tr("Neues Passwort für das Handelskonto (mind. 12 Zeichen):")) { s ->
                        work {
                            val j = Api.trade("/api/kdf/account/create", JSONObject().put("password", s))
                            if (j.optBoolean("ok")) {
                                intro = tr("Deine 12 Wörter. Jetzt auf Papier aufschreiben. Sie sind der einzige Schlüssel zu deinem Guthaben und werden hier nicht noch einmal automatisch gezeigt:")
                                brief = false
                                words = j.optString("words")
                                say("Konto angelegt", false)
                            } else say(j.optString("error").ifEmpty { "Fehler" }, true)
                            Kd.status()
                        }
                    }
                }
                KBtn(if (back) "Wiederherstellen" else "Aus 12 Wörtern wiederherstellen") {
                    if (!back) back = true else if (old.isBlank()) say("Bitte die 12 Wörter eingeben", true) else take(tr("Neues Passwort für das Handelskonto (mind. 12 Zeichen):")) { s ->
                        val w = old
                        work {
                            val j = Api.trade("/api/kdf/account/restore", JSONObject().put("words", w.trim()).put("password", s))
                            if (j.optBoolean("ok")) {
                                old = ""
                                back = false
                            }
                            say(if (j.optBoolean("ok")) "Konto wiederhergestellt. Jetzt mit Konto einschalten." else j.optString("error").ifEmpty { "Fehler" }, !j.optBoolean("ok"))
                            Kd.status()
                        }
                    }
                }
            } else {
                if (!Kd.konto) KBtn("Handelskonto einschalten") {
                    take(tr("Passwort des Handelskontos:")) { s ->
                        val start: suspend () -> Unit = {
                            delay(800)
                            val j = Api.trade("/api/kdf/start", JSONObject().put("password", s))
                            say(if (j.optBoolean("ok")) "gestartet" else j.optString("error").ifEmpty { "Fehler" }, !j.optBoolean("ok"))
                            delay(1500)
                            Kd.status()
                        }
                        say("…", false)
                        if (Kd.run) Kd.stop("Es läuft ein Swap. Neustart unterbricht ihn. Trotzdem?", { say(it, false) }, start) else work { start() }
                    }
                }
                KBtn("Wörter zeigen") {
                    take(tr("Passwort des Handelskontos:")) { s ->
                        work {
                            val j = Api.trade("/api/kdf/account/words", JSONObject().put("password", s))
                            if (j.optBoolean("ok")) {
                                intro = tr("Deine 12 Wörter (verschwinden nach 2 Minuten):")
                                brief = true
                                words = j.optString("words")
                                say("", false)
                            } else say(j.optString("error").ifEmpty { "Fehler" }, true)
                        }
                    }
                }
                if (!Kd.run) KBtn("Konto verwerfen") {
                    Ask.open("Handelskonto verwerfen? Die Datei wird beiseitegelegt, nicht gelöscht. Ohne die 12 Wörter kommst du an Guthaben darauf NICHT mehr heran. Nur machen, wenn nichts darauf liegt.", "Verwerfen") {
                        take(tr("Passwort des Handelskontos:")) { s ->
                            work {
                                val j = Api.trade("/api/kdf/account/discard", JSONObject().put("password", s))
                                say(if (j.optBoolean("ok")) "Konto beiseitegelegt. Du kannst ein neues anlegen." else j.optString("error").ifEmpty { "Fehler" }, !j.optBoolean("ok"))
                                Kd.status()
                            }
                        }
                    }
                }
            }
        }
        if (msg.isNotEmpty()) T(msg, 13f, 600, if (bad) DOWN else p.fg, Modifier.padding(top = 8.dp), lh = 19f)
        if (words.isNotEmpty()) {
            val gold = Color(0xffd9a441)
            val r = RoundedCornerShape(8.dp)
            Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(r).background(gold.copy(alpha = .12f)).border(1.dp, gold, r).padding(11.dp)) {
                T(intro, 13f, 400, raw = true, lh = 19f)
                Mono(words, 15f, Modifier.padding(vertical = 9.dp))
                KBtn("Ich habe sie aufgeschrieben") { words = "" }
            }
        }
    }
    KInfo("Einrichten") { Hint("KDF steckt schon in der App, du musst kein Programm installieren. „KDF einrichten“ lädt die Coin-Liste (nur LBC und die Partner) und die Adressen der Server von Komodo.") }
    KInfo("Gebühren und Lizenz") {
        Hint("Risiko: Diese Software ist ein Prototyp und nicht unabhängig geprüft. Es gibt keine Garantie, keine Einlagensicherung und keinen Support. Preise können stark schwanken, der Markt für LBC ist dünn, Atomic Swaps können hängen bleiben, und gesendete Transaktionen lassen sich nicht zurückholen. Das ist keine Anlageberatung. Laut den Release-Hinweisen von KDF 3.0 beträgt die Handelsgebühr des Netzes 2 % (1 % bei Zahlung mit GLEEC). Dazu kommen die Netzwerkgebühren der Coins. KDF 3.0.0-beta steckt unverändert als eigenes Programm in der App und steht unter der GPL-3.0. Quelltext: github.com/KomodoPlatform/komodo-defi-framework, Lizenztext: im Projekt LBRY Oxide unter android/kdf.")
    }
}

/* ---- Ankündigen ---- */

private fun since(s: Long) = if (s < 90) tr("gerade eben") else if (s < 5400) "${(s / 60.0).roundToInt()} min" else "${(s / 3600.0).roundToInt()} h"

@Composable
fun ColumnScope.Announce() {
    val p = pal
    Poll(20_000) { Kd.annPull() }
    val j = Kd.ann
    var ask by remember { mutableStateOf(false) }
    Row(Modifier.padding(top = 14.dp)) {
        T("Ankündigungen", 14f, 700)
        T(" (" + tr("anonym, ohne Kanal") + ")", 14f, 700, p.mut, raw = true)
    }
    if (j == null) return Hint("lade …")
    val on = j.optBoolean("enabled")
    if (Kd.konto && on && j.optBoolean("feed")) KBtn("Eine Order ankündigen", Modifier.padding(top = 9.dp)) { ask = !ask }
    if (ask) Pick { ask = false }
    val n = j.optInt("neighbors")
    T(
        if (!on) tr("Aus (Einstellung market_gossip).") else if (!j.optBoolean("feed")) "⚠ " + tr("Der Feed ist aus. Ankündigungen laufen über das Gossip-Netz des Feeds.")
        else tr("Nachbarn im Markt-Thema") + ": $n" + if (n == 0) " · " + tr("noch niemand verbunden") else "",
        12.5f, 400, p.mut, Modifier.padding(top = 8.dp, bottom = 5.dp), raw = true, lh = 18f,
    )
    val l = j.list("items")
    val bad = l.filter { !it.isNull("ok") && it.has("ok") && !it.optBoolean("ok") }
    if (l.isEmpty()) Hint("Noch keine Ankündigungen.")
    val kdf = j.optBoolean("kdf")
    l.filter { it !in bad }.forEach { AnnRow(it, kdf) }
    if (bad.isNotEmpty()) KInfo("${bad.size} " + tr("unbestätigt (nicht im Orderbuch)"), raw = true) { bad.forEach { AnnRow(it, kdf) } }
    T("Eine Ankündigung ist nur ein Hinweis. Gehandelt wird über das Orderbuch. Nicht an deinen Kanal gebunden, aber Nachbarn im Netz sehen die Adresse deines Nodes, und das Orderbuch zeigt den KDF-Schlüssel des Anbieters. Es gibt keine Anonymität.", 11.5f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 17f)
    Tick(on, "Ankündigungen lesen und senden", Modifier.padding(top = 4.dp), 13f) { v ->
        work {
            Cfg.set("market_gossip" to if (v) "1" else "0")?.let { Store.say(it) }
            Kd.annPull()
        }
    }
}

@Composable
private fun AnnRow(x: JSONObject, kdf: Boolean) {
    val p = pal
    val sell = x.optBoolean("sell")
    Line()
    Row(Modifier.padding(vertical = 7.dp)) {
        T(since(x.optLong("age")), 13f, 400, p.mut, Modifier.width(62.dp), raw = true)
        Column(Modifier.weight(1f)) {
            Row {
                T(if (sell) "Verkauf" else "Kauf", 13f, 700, if (sell) DOWN else UP)
                T(" " + qv(x.dec("vol")) + " LBC " + tr("für") + " " + x.optString("rel") + " · " + tr("Preis") + " " + px(x.dec("px")) + if (Kd.rate > 0) " (≈ $" + num(x.dec("vol") * Kd.rate, 2) + ")" else "", 13f, 400, raw = true, lh = 18f)
            }
            Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                val ok = if (!x.has("ok") || x.isNull("ok")) null else x.optBoolean("ok")
                T(if (ok == true) "✓ " + tr("im Orderbuch") else if (ok == false) "? " + tr("unbestätigt") else "– " + tr(if (kdf) "nicht prüfbar" else "KDF aus"), 12f, 400, if (ok == true) UP else p.mut, raw = true)
                if (x.optBoolean("mine")) T("  · " + tr("deine"), 12f, 400, p.mut, raw = true)
                KBtn("Im Markt öffnen", Modifier.padding(start = 10.dp), pad = 9.dp) { Kd.pick(x.optString("rel")); Kd.show("markt") }
            }
        }
    }
}

/** Welche offene Order soll angekündigt werden? */
@Composable
private fun Pick(close: () -> Unit) {
    val p = pal
    var msg by remember { mutableStateOf("") }
    val l = Kd.orders?.filter { it.maker && it.vol > 0 && it.price > 0 && it.coin in setOf("LTC", "KMD", "DOGE", "DGB", "FIRO") } ?: emptyList()
    Column(Modifier.padding(top = 9.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Color(0x1a808080)).padding(11.dp)) {
        T("Welche deiner offenen Orders möchtest du ankündigen?", 13.5f, 400, lh = 19f)
        if (l.isEmpty()) Hint("Du hast keine offene Limit-Order zwischen LBC und einem Partnercoin. Stelle zuerst im Reiter Handeln eine Limit-Order ein.", Modifier.padding(top = 7.dp))
        l.forEach { x ->
            val s = tr(if (x.inv) "Kauf" else "Verkauf") + " " + qv(x.vol) + " LBC " + tr("für") + " ${x.coin}"
            Line(7.dp)
            Row(Modifier.padding(top = 7.dp), verticalAlignment = Alignment.CenterVertically) {
                T(s + " · " + tr("Preis") + " " + px(x.price), 13f, 400, modifier = Modifier.weight(1f), raw = true, lh = 18f)
                KBtn("Ankündigen", Modifier.padding(start = 8.dp), pad = 10.dp) {
                    Ask.open(
                        tr("Ankündigung senden?") + "\n\n" + s + "\n" + tr("Preis") + ": " + px(x.price) + " ${x.coin} " + tr("je LBC") + "\n\n" + tr("Gesendet werden nur diese Angaben, ohne Kanal und ohne Text. Nachbarn im Netz sehen die Adresse deines Nodes. Es wird nichts gehandelt."),
                        "Ankündigen",
                    ) {
                        msg = "…"
                        work {
                            val j = Api.trade("/api/market/announce", JSONObject().put("uuid", x.id).put("confirm", true))
                            msg = if (j.optBoolean("ok")) "✓ " + tr("Ankündigung gesendet") else "✗ " + tr(j.optString("error").ifEmpty { "Fehler" })
                            Kd.annPull()
                        }
                    }
                }
            }
        }
        if (msg.isNotEmpty()) T(msg, 12.5f, 400, p.mut, Modifier.padding(top = 7.dp), raw = true, lh = 18f)
        T("Schließen", 13f, 400, p.mut, Modifier.tap(close).padding(vertical = 8.dp))
    }
}
