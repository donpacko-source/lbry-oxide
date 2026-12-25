package org.lbrynode.droid

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import java.math.BigDecimal
import java.math.MathContext
import java.math.RoundingMode
import kotlin.math.abs
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/* ---- Zahlen, geschrieben wie auf der Webseite ---- */

/** KDF liefert Zahlen als Text, als Zahl oder als Objekt mit „decimal“. */
fun dec(v: Any?): Double = when (v) {
    is JSONObject -> dec(v.opt("decimal"))
    is Number -> v.toDouble()
    is String -> v.trim().toDoubleOrNull() ?: 0.0
    else -> 0.0
}.let { if (it.isNaN() || it.isInfinite()) 0.0 else it }

fun JSONObject.dec(vararg k: String): Double = k.firstNotNullOfOrNull { n -> dec(opt(n)).takeIf { it != 0.0 } } ?: 0.0

/** Preis: bis zehn Stellen, ohne Nullen am Ende */
fun px(v: Double): String = if (!(v > 0) || v.isInfinite()) "?" else BigDecimal(v).setScale(10, RoundingMode.HALF_UP).stripTrailingZeros().toPlainString()

/** Menge, kurz */
fun qv(v: Double): String = if (v.isNaN() || v.isInfinite()) "?" else if (v >= 10_000) num(v / 1000, 1) + "k" else if (v >= 100) num(v, 0) else num(v, 2)

/** So viele zählende Stellen */
fun prec(v: Double, n: Int): String {
    if (v == 0.0 || v.isNaN() || v.isInfinite()) return "0"
    val b = BigDecimal(v).round(MathContext(n, RoundingMode.HALF_UP))
    val pad = n - b.precision()
    return (if (pad > 0) b.setScale(b.scale() + pad) else if (b.scale() < 0) b.setScale(0) else b).toPlainString()
}

/** So viele zählende Stellen, ohne Nullen am Ende */
fun short(v: Double, n: Int = 5): String = if (v == 0.0) "0" else if (v >= 1000) nf(v.roundToInt()) else BigDecimal(prec(v, n)).stripTrailingZeros().toPlainString()

/** Stand des Handels (KDF, Orderbuch, eigene Orders). Gehandelt wird nur auf Knopfdruck und nach Rückfrage. */
object Kd {
    class O(val p: Double, val v: Double, val min: Double, val mine: Boolean, val id: String, val who: String)

    /** Messpunkt: Zeit, bestes Gebot, bestes Angebot, Menge Angebot, Menge Gesuch. NaN: nicht gemessen */
    class P(val t: Long, val bid: Double, val ask: Double, val av: Double, val bv: Double) {
        val mid: Double get() = if (bid.isNaN()) ask else if (ask.isNaN()) bid else (bid + ask) / 2
    }

    /** Eigener, abgeschlossener Tausch */
    class Own(val t: Long, val price: Double, val buy: Boolean, val rel: String, val lbc: Double, val rl: Double, val id: String)

    val START = listOf("LTC", "KMD", "DOGE", "DGB", "FIRO", "DASH", "BCH", "QTUM", "BTC")

    var st by mutableStateOf(JSONObject())
        private set
    var msg by mutableStateOf("")
    var rel by mutableStateOf("LTC")
        private set
    var hrs by mutableIntStateOf(24)
    var partners by mutableStateOf(START)
        private set
    var asks by mutableStateOf<List<O>>(emptyList())
        private set
    var bids by mutableStateOf<List<O>>(emptyList())
        private set
    var bmsg by mutableStateOf("lade …")
        private set
    var usd by mutableStateOf<JSONObject?>(null)
        private set
    var pts by mutableStateOf<List<P>>(emptyList())
        private set
    var count by mutableIntStateOf(0)
        private set

    /** So viele Stunden hat der Node für dieses Paar schon gemessen */
    var span by mutableStateOf(0.0)
        private set
    var tab by mutableStateOf("markt")
    var view by mutableStateOf("chart")
    var more by mutableStateOf(false)
    var sheet by mutableStateOf(false)

    /** Meldung unter dem Order-Formular */
    var tmsg by mutableStateOf("")
    var trade by mutableStateOf(JSONObject())
        private set
    var orders by mutableStateOf<List<Ord>?>(null)
        private set
    var swaps by mutableStateOf<List<JSONObject>?>(null)
        private set
    var bal by mutableStateOf<List<JSONObject>?>(null)
        private set
    var over by mutableStateOf<List<JSONObject>?>(null)
        private set
    var charts by mutableStateOf<Map<String, List<Double>>>(emptyMap())
        private set
    var omsg by mutableStateOf("")
        private set
    var mine by mutableStateOf<List<Own>>(emptyList())
        private set
    var alarms by mutableStateOf<List<JSONObject>>(emptyList())
        private set
    var trend by mutableStateOf<JSONObject?>(null)
        private set
    var scan by mutableStateOf<JSONObject?>(null)
        private set
    var ann by mutableStateOf<JSONObject?>(null)
        private set
    var least by mutableStateOf<Map<String, Double>>(emptyMap())
        private set

    /** Nach einem Preissprung kurz grün oder rot: 1, -1, 0 */
    var jump by mutableIntStateOf(0)
    private var before = "" to 0.0

    val run: Boolean get() = st.optBoolean("running")
    val konto: Boolean get() = st.optString("mode") == "konto"
    val files: Boolean get() = st.optBoolean("bin") && st.optBoolean("coins") && st.optBoolean("electrums")
    val open: Boolean get() = trade.optBoolean("unlocked")
    val rate: Double get() = usd?.dec("usd") ?: 0.0
    val bestAsk: Double get() = asks.firstOrNull()?.p ?: 0.0
    val bestBid: Double get() = bids.firstOrNull()?.p ?: 0.0
    val mid: Double get() = pts.lastOrNull { !it.mid.isNaN() }?.mid ?: if (bestAsk > 0 && bestBid > 0) (bestAsk + bestBid) / 2 else max(bestAsk, bestBid)
    fun have(c: String): Double? = bal?.firstOrNull { it.optString("coin") == c }?.optString("balance")?.toDoubleOrNull()

    class Ord(val id: String, val maker: Boolean, val j: JSONObject) {
        val inv = j.optString("rel") == "LBC"
        private val p0 = j.dec("price")
        private val v0 = j.dec("max_base_vol", "base_amount")
        val coin: String = if (inv) j.optString("base") else j.optString("rel")
        val price = if (inv && p0 > 0) 1 / p0 else p0
        val vol = if (inv) v0 * p0 else v0
        val total = if (p0 > 0 && v0 > 0) (if (inv) v0 else v0 * p0) else 0.0
        val left = j.dec("available_amount").let { if (it > 0 && v0 > 0 && it < v0) (it / v0 * 100).roundToInt() else 0 }
        val started = j.optJSONArray("started_swaps")?.length() ?: 0
        val made = j.optLong("created_at").let { if (it > 1_000_000_000_000) it / 1000 else it }
    }

    private suspend fun tryGet(p: String, t: Int = 30_000): JSONObject? = try {
        Api.get(p, t)
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: Exception) {
        null
    }

    private var known = false

    fun init() {
        if (known) return
        known = true
        tab = Store.get("kdTab").ifEmpty { "markt" }
    }

    fun show(t: String) {
        tab = t
        sheet = false
        Store.put("kdTab", t)
    }

    fun pick(r: String) {
        if (r == rel) return
        rel = r
        asks = emptyList()
        bids = emptyList()
        pts = emptyList()
        trend = null
        span = 0.0
        spanAt = 0
        bmsg = "lade …"
        chartAt = 0
        Order.fill(true)
        work { book() }
    }

    suspend fun status() {
        val j = tryGet("/api/kdf/status", 8_000) ?: return
        if (!j.optBoolean("ok")) return
        st = j
        if (!run) {
            bal = null
            trade = JSONObject()
        }
    }

    private fun side(a: JSONArray?, up: Boolean): List<O> = (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }.map {
        O(it.dec("price"), it.dec("base_max_volume", "maxvolume"), it.dec("base_min_volume", "min_volume"), it.optBoolean("is_mine"), it.optString("uuid"), it.optString("pubkey"))
    }.sortedBy { if (up) it.p else -it.p }

    private var chartAt = 0L
    private var spanAt = 0L

    suspend fun book() {
        val r = rel
        val j = tryGet("/api/kdf/orderbook?base=LBC&rel=" + Api.enc(r))
        if (r != rel) return
        if (j == null || !j.optBoolean("ok")) {
            bmsg = j?.optString("error")?.ifEmpty { null } ?: "nicht erreichbar"
            return
        }
        val b = j.optJSONObject("book") ?: JSONObject()
        asks = side(b.optJSONArray("asks"), true)
        bids = side(b.optJSONArray("bids"), false)
        bmsg = ""
        tryGet("/api/price", 8_000)?.let { if (it.optBoolean("ok") && it.dec("usd") > 0) usd = it }
        Order.fill(false)
        if (System.currentTimeMillis() - chartAt > 60_000) chart()
        val m = mid
        if (before.first == r && before.second > 0 && m != before.second) jump = if (m > before.second) 1 else -1
        before = r to m
    }

    suspend fun chart() {
        val r = rel
        chartAt = System.currentTimeMillis()
        if (System.currentTimeMillis() - spanAt > 300_000) {
            spanAt = System.currentTimeMillis()
            tryGet("/api/kdf/chart?rel=${Api.enc(r)}&hours=720")?.optJSONArray("points")?.optJSONArray(0)?.let { if (r == rel) span = (System.currentTimeMillis() / 1000.0 - it.optLong(0)) / 3600 }
            val l = ranges().map { it.first }
            if (hrs !in l) hrs = l.last()
        }
        val h = hrs
        val j = tryGet("/api/kdf/chart?rel=${Api.enc(r)}&hours=$h") ?: return
        if (r != rel || h != hrs) return
        count = j.optInt("count")
        val a = j.optJSONArray("points") ?: JSONArray()
        val v = { q: JSONArray, i: Int -> if (q.isNull(i)) Double.NaN else q.optDouble(i) }
        pts = (0 until a.length()).mapNotNull { a.optJSONArray(it) }.map { P(it.optLong(0), v(it, 1), v(it, 2), v(it, 3), v(it, 4)) }
    }

    /** Zeitknöpfe nur so weit, wie der Node schon misst. Der nächstgrößere heißt „Alles“. */
    fun ranges(): List<Pair<Int, String>> {
        val l = ArrayList<Pair<Int, String>>()
        for ((h, n) in listOf(1 to "1 h", 6 to "6 h", 24 to "24 h", 168 to "7 d", 720 to "30 d")) {
            if (h <= 1 || h <= span * 1.05) l.add(h to n) else {
                l.add(h to (if (german) "Alles" else "All") + " (" + (if (span < 1) "${max(1, (span * 60).roundToInt())} min" else if (span < 48) "${span.roundToInt()} h" else "${(span / 24).roundToInt()} d") + ")")
                break
            }
        }
        return l
    }

    suspend fun partnersPull() {
        val a = tryGet("/api/kdf/partners", 8_000)?.optJSONArray("partners") ?: return
        val l = (0 until a.length()).map { a.optString(it) }.filter { it.isNotEmpty() }
        if (l.isNotEmpty() && l != partners) partners = START.filter { it in l } + l.filter { it !in START }
    }

    suspend fun balances() {
        val j = tryGet("/api/kdf/balances", 60_000) ?: return
        if (j.optBoolean("ok")) bal = j.list("coins")
    }

    suspend fun overview() {
        val j = tryGet("/api/kdf/overview", 60_000)
        if (j == null || !j.optBoolean("ok")) {
            omsg = j?.optString("error")?.ifEmpty { null } ?: "nicht erreichbar"
            return
        }
        omsg = ""
        val l = j.list("rows")
        over = l
        val m = HashMap<String, List<Double>>()
        for (x in l) {
            val r = x.optString("rel")
            val a = tryGet("/api/kdf/chart?rel=${Api.enc(r)}&hours=24")?.optJSONArray("points") ?: continue
            m[r] = (0 until a.length()).mapNotNull { a.optJSONArray(it) }.mapNotNull { q ->
                val b = if (q.isNull(1)) Double.NaN else q.optDouble(1)
                val k = if (q.isNull(2)) Double.NaN else q.optDouble(2)
                (if (b.isNaN()) k else if (k.isNaN()) b else (b + k) / 2).takeIf { !it.isNaN() }
            }
        }
        charts = m
    }

    /** Wert eines Coins je LBC, aus der Mitte des Orderbuchs */
    fun per(c: String): Double = over?.firstOrNull { it.optString("rel") == c }?.let { r ->
        val b = r.dec("bid")
        val a = r.dec("ask")
        if (b > 0 && a > 0) (a + b) / 2 else max(a, b)
    } ?: 0.0

    private var canceled = HashSet<String>()
    private var ids: Set<String>? = null
    private val started = HashMap<String, Int>()

    suspend fun account() {
        tryGet("/api/kdf/trade", 8_000)?.let { trade = it }
        tryGet("/api/kdf/trade/list?kind=orders")?.takeIf { it.optBoolean("ok") }?.let { o ->
            val r = o.sub("result").sub("result")
            val l = listOf("maker_orders", "taker_orders").flatMap { k -> r.sub(k).let { m -> m.keys().asSequence().mapNotNull { i -> m.optJSONObject(i)?.let { Ord(i, k == "maker_orders", it.optJSONObject("order") ?: it) } }.toList() } }
            val now = l.map { it.id }.toSet()
            ids?.forEach { if (it !in now && it !in canceled) note("✓ " + tr("Order") + " " + it.take(8) + " " + tr("ist nicht mehr offen (ausgeführt oder abgebrochen). Siehe Swaps."), "o:$it") }
            ids = now
            l.forEach { x ->
                started[x.id]?.let { if (x.started > it) note("🔔 " + tr("Jemand hat deine Order angenommen. Ein Swap läuft, Node und KDF online lassen."), "s:${x.id}:${x.started}") }
                started[x.id] = x.started
            }
            orders = l
        }
        tryGet("/api/kdf/trade/list?kind=swaps")?.takeIf { it.optBoolean("ok") }?.let { w ->
            val l = w.sub("result").sub("result").list("swaps")
            ended(l)
            swaps = l
        }
    }

    suspend fun allSwaps(): List<JSONObject> = tryGet("/api/kdf/trade/list?kind=swaps_all", 60_000)?.sub("result")?.sub("result")?.list("swaps") ?: emptyList()

    suspend fun own() {
        if (!konto) {
            mine = emptyList()
            return
        }
        mine = allSwaps().filter { it.optBoolean("is_finished") && !Swap.bad(it) }.mapNotNull {
            val i = it.sub("my_info")
            val buy = i.optString("other_coin") == "LBC"
            val lbc = if (buy) i.dec("other_amount") else i.dec("my_amount")
            val rl = if (buy) i.dec("my_amount") else i.dec("other_amount")
            val c = (if (buy) i.optString("my_coin") else i.optString("other_coin")).substringBefore('-')
            if (lbc > 0 && rl > 0) Own(i.optLong("started_at"), rl / lbc, buy, c, lbc, rl, it.optString("uuid")) else null
        }
    }

    /** Beendete Swaps genau einmal melden */
    private fun ended(l: List<JSONObject>) {
        val old = Store.get("kdSwSeen")
        val seen = LinkedHashSet<String>()
        if (old.isNotEmpty()) JSONArray(old).let { a -> for (i in 0 until a.length()) seen.add(a.optString(i)) }
        val fresh = l.filter { it.optBoolean("is_finished") && it.optString("uuid") !in seen }
        if (fresh.isEmpty() && old.isNotEmpty()) return
        fresh.forEach {
            seen.add(it.optString("uuid"))
            val i = it.sub("my_info")
            if (old.isNotEmpty()) note(
                (if (Swap.bad(it)) "✗ " else "✓ ") + tr("Swap beendet") + ": " + i.optString("my_amount", "?") + " " + i.optString("my_coin") + " → " + i.optString("other_amount", "?") + " " + i.optString("other_coin"),
                it.optString("uuid"),
            )
        }
        Store.put("kdSwSeen", JSONArray(seen.toList().takeLast(300)).toString())
    }

    /** Meldung im Formular, unten am Bildschirm und in der Glocke */
    fun note(s: String, id: String) {
        tmsg = s
        Store.say(s)
        Bell.push(Bell.N("kd:$id", System.currentTimeMillis() / 1000, "", "Swap", s, "", "swap"))
    }

    suspend fun alarmsPull() {
        val l = tryGet("/api/kdf/alarms", 8_000)?.takeIf { it.optBoolean("ok") }?.list("alarms") ?: return
        alarms = l
        val old = Store.get("kdAlSeen")
        val seen = LinkedHashSet<String>()
        if (old.isNotEmpty()) JSONArray(old).let { a -> for (i in 0 until a.length()) seen.add(a.optString(i)) }
        l.filter { it.optLong("fired") > 0 }.forEach {
            val k = it.optString("id") + ":" + it.optLong("fired")
            if (seen.add(k)) note("🔔 LBC/" + it.optString("rel") + (if (it.optString("dir") == ">") " ≥ " else " ≤ ") + px(it.dec("price")) + " (" + tr("jetzt") + " " + prec(it.dec("fired_px"), 4) + ")", k)
        }
        Store.put("kdAlSeen", JSONArray(seen.toList().takeLast(100)).toString())
    }

    suspend fun trendPull() {
        val r = rel
        tryGet("/api/kdf/trend?rel=" + Api.enc(r))?.let { if (it.optBoolean("ok") && r == rel) trend = it }
    }

    suspend fun scanPull() {
        tryGet("/api/kdf/scan")?.let { if (it.optBoolean("ok")) scan = it }
    }

    suspend fun annPull() {
        tryGet("/api/market/list", 8_000)?.let { if (it.optBoolean("ok")) ann = it }
    }

    /** Mindestmengen laut KDF, einmal je Coin */
    private val asked = HashSet<String>()
    fun need(c: String) {
        if (!asked.add(c)) return
        work {
            val j = tryGet("/api/kdf/minvol?coin=" + Api.enc(c))
            if (j?.optBoolean("ok") != true) asked.remove(c) else least = least + (c to dec(j.sub("raw").sub("result").opt("volume")))
        }
    }

    fun cancel(o: Ord) = work {
        canceled.add(o.id)
        val j = Api.trade("/api/kdf/trade/cancel", JSONObject().put("uuid", o.id))
        tmsg = if (j.optBoolean("ok")) "Abgebrochen" else j.optString("error").ifEmpty { "Fehler" }
        account()
    }

    fun act(path: String, ok: String, body: JSONObject = JSONObject()) = work {
        msg = "…"
        msg = try {
            val j = Api.trade(path, body)
            if (j.optBoolean("ok")) ok else j.optString("error").ifEmpty { "Fehler" }
        } catch (e: Exception) {
            "nicht erreichbar"
        }
        delay(1200)
        status()
    }

    /** Beendet KDF. Läuft ein Swap, wird erst gefragt. then: danach, nur wenn KDF wirklich aus ist. */
    fun stop(question: String, tell: (String) -> Unit, then: suspend () -> Unit) {
        val go: (Boolean) -> Unit = { force ->
            work {
                tell("…")
                try {
                    val j = Api.trade("/api/kdf/stop", JSONObject().put("force", force))
                    if (j.optBoolean("ok")) then() else if (!force && j.optInt("swap_active") > 0) {
                        tell("")
                        Ask.open(question, "Trotzdem beenden") { goForce(tell, then) }
                    } else tell(j.optString("error").ifEmpty { "Fehler" })
                } catch (e: Exception) {
                    tell("nicht erreichbar")
                }
                delay(1200)
                status()
            }
        }
        go(false)
    }

    private fun goForce(tell: (String) -> Unit, then: suspend () -> Unit) = work {
        tell("…")
        try {
            val j = Api.trade("/api/kdf/stop", JSONObject().put("force", true))
            if (j.optBoolean("ok")) then() else tell(j.optString("error").ifEmpty { "Fehler" })
        } catch (e: Exception) {
            tell("nicht erreichbar")
        }
        delay(1200)
        status()
    }

    /** Läuft im Hintergrund weiter, solange die App offen ist: beendete Swaps und ausgelöste Alarme melden. */
    private var watching = false

    /** Auch wenn die Handelsseite noch nicht offen war: Der Handel läuft im Node weiter */
    suspend fun round() {
        status()
        if (konto) {
            account()
            alarmsPull()
        }
    }

    fun watch() {
        if (watching) return
        watching = true
        Store.scope.launch {
            while (true) {
                delay(60_000)
                // Ist die App nicht zu sehen, fragt die Glocke mit, seltener
                if (!Store.visible || !konto || Store.area == "wallet" && Wal.tab == "trade") continue
                try {
                    round()
                } catch (e: kotlinx.coroutines.CancellationException) {
                    throw e
                } catch (e: Exception) {
                }
            }
        }
    }
}

/** Das Order-Formular. buy/limit bestimmen, was KDF macht. */
object Order {
    var buy by mutableStateOf(true)
        private set
    var limit by mutableStateOf(true)
        private set
    var price by mutableStateOf("")
    var vol by mutableStateOf("")
    var least by mutableStateOf("")
    var rest by mutableStateOf(false)
    var pct by mutableIntStateOf(0)
    var busy by mutableStateOf(false)
        private set

    /** maker_buy: Kauf-Limit, maker: Verkaufs-Limit, buy und sell: sofort */
    val side: String get() = if (buy) (if (limit) "maker_buy" else "buy") else if (limit) "maker" else "sell"
    fun d(s: String): Double = s.trim().replace(',', '.').toDoubleOrNull()?.takeIf { it > 0 } ?: 0.0
    val p: Double get() = d(price)
    val v: Double get() = d(vol)

    fun side(b: Boolean) {
        buy = b
        fill(true)
    }

    fun type(l: Boolean) {
        limit = l
        fill(true)
    }

    /** Preis vorschlagen: bestes Gebot oder bestes Angebot */
    fun fill(force: Boolean) {
        if (!force && price.isNotEmpty()) return
        val b = if (side == "sell" || side == "maker_buy") Kd.bestBid else Kd.bestAsk
        if (b > 0) price = px(b) else if (force) price = ""
    }

    private fun cut(x: Double): String = BigDecimal(floor(x * 1e4) / 1e4).setScale(4, RoundingMode.HALF_UP).stripTrailingZeros().toPlainString()
    private var seq = 0

    /** Anteil des Guthabens einsetzen. Bei „Max“ kennt KDF den genauen Wert nach Gebühren. */
    fun part(f: Float) {
        val rel = Kd.rel
        val cap = Kd.trade.dec("max_lbc").let { if (it > 0) it else Double.MAX_VALUE }
        val fee = if (f >= 1f) .97 else 1.0
        val me = ++seq
        val x = if (buy) {
            val b = Kd.have(rel) ?: 0.0
            if (!(b > 0) || !(p > 0)) return none()
            if (f >= 1f && limit.not()) work {
                val m = found(Api.get("/api/kdf/trade/maxvol?coin=" + Api.enc(rel)).opt("result"), 0)
                val l = min(m / p, cap)
                if (me == seq && m > 0 && l > 0) {
                    vol = cut(l)
                    Kd.tmsg = "Höchstmenge laut KDF (Gebühren schon abgezogen)."
                }
            }
            b / p * f * fee
        } else {
            val b = Kd.have("LBC") ?: 0.0
            if (!(b > 0)) return none()
            b * f * fee
        }
        vol = cut(min(x, cap))
    }

    private fun none() {
        Kd.tmsg = "Guthaben unbekannt oder 0. Unter „Guthaben“ nachsehen."
    }

    /** KDF liefert die Menge je nach Version als Text, als Bruch (numer/denom) oder verschachtelt */
    private fun found(o: Any?, d: Int): Double {
        if (o == null || d > 4) return 0.0
        if (o !is JSONObject) return dec(o)
        dec(o.opt("decimal")).let { if (it > 0) return it }
        val a = dec(o.opt("numer"))
        val b = dec(o.opt("denom"))
        if (a > 0 && b > 0) return a / b
        return found(o.opt("result"), d + 1)
    }

    /** Was die Menge zum eingetragenen Preis im Orderbuch wirklich kosten würde */
    class Slip(val fill: Double, val avg: Double, val best: Double)

    fun slip(): Slip? {
        if (!(p > 0 && v > 0)) return null
        val l = if (buy) Kd.asks else Kd.bids
        var rem = v
        var cost = 0.0
        var fill = 0.0
        for (x in l) {
            if (if (buy) x.p > p else x.p < p) break
            val t = min(rem, x.v)
            cost += t * x.p
            fill += t
            rem -= t
            if (rem <= 1e-12) break
        }
        return Slip(fill, if (fill > 0) cost / fill else 0.0, l.firstOrNull()?.p ?: 0.0)
    }

    fun send() {
        val rel = Kd.rel
        val s = side
        if (!(p > 0 && v > 0)) {
            Kd.tmsg = "Preis und Menge eintragen"
            return
        }
        val pr = price.trim().replace(',', '.')
        val vo = vol.trim().replace(',', '.')
        val gtc = !limit && rest
        val mv = if (limit) least.trim().replace(',', '.') else ""
        val what = tr(when (s) { "buy" -> "KAUFEN"; "sell" -> "VERKAUFEN"; "maker" -> "VERKAUFS-LIMIT EINSTELLEN"; else -> "KAUF-LIMIT EINSTELLEN" })
        val q = what + "\n\n" + short(v, 8) + " LBC  ↔  " + rel + "\n" + tr("Preis") + ": " + pr + " " + rel + " " + tr("je LBC") + "\n" + tr("Summe") + ": ≈ " + prec(p * v, 6) + " " + rel +
            (if (Kd.rate > 0) "\nLBC ≈ $" + num(v * Kd.rate, 2) else "") + (if (gtc) "\n" + tr("Ein nicht erfüllter Rest bleibt als Angebot stehen.") else "") + (if (mv.isNotEmpty()) "\n" + tr("Mindestmenge") + ": " + mv + " LBC" else "") +
            "\n\n" + tr("KDF-Gebühr 2 %. Atomic Swaps sind nicht rückgängig zu machen.") + "\n" + tr("Wirklich senden?")
        Ask.open(q, "Jetzt senden") {
            busy = true
            Kd.tmsg = "…"
            work {
                try {
                    val j = Api.trade("/api/kdf/trade/order", JSONObject().put("side", s).put("rel", rel).put("price", pr).put("volume", vo).put("gtc", gtc).put("min_volume", mv).put("confirm", true))
                    Kd.tmsg = answer(j)
                } catch (e: Exception) {
                    Kd.tmsg = "nicht erreichbar"
                } finally {
                    busy = false
                }
                delay(1500)
                Kd.account()
            }
        }
    }

    private fun answer(j: JSONObject): String {
        j.optString("error").let { if (it.isNotEmpty()) return "✗ " + tr(it) }
        val r = j.sub("result")
        r.optString("error").let { if (it.isNotEmpty()) return "✗ " + it.take(300) }
        val u = r.sub("result").optString("uuid")
        return "✓ " + tr("Order gesendet") + if (u.isNotEmpty()) " · $u" else ""
    }
}

/** Alles, was sich aus den Angaben von KDF zu einem Swap lesen lässt. */
object Swap {
    class Step(val name: String, val done: Boolean, val skip: Boolean, val t: Long)
    class State(val steps: List<Step>, val cur: Int, val bad: Boolean, val fin: Boolean, val note: String) {
        val done: Int get() = steps.count { it.done }
    }

    private fun events(x: JSONObject): List<Pair<String, Long>> = x.list("events").map { e -> e.sub("event").optString("type") to e.optLong("timestamp").let { if (it > 1_000_000_000_000) it else it * 1000 } }

    /** Fehlgeschlagen nur, wenn ein Fehler-Ereignis wirklich vorkam. „error_events“ ist KDFs Liste aller möglichen Fehler, nicht der aufgetretenen. */
    fun bad(x: JSONObject): Boolean {
        val a = x.optJSONArray("error_events") ?: return false
        val e = (0 until a.length()).map { a.optString(it) }.toSet()
        return events(x).any { it.first in e }
    }

    fun role(x: JSONObject): String {
        x.optString("type").lowercase().let { if (it == "maker" || it == "taker") return it }
        val n = events(x).map { it.first }
        val m = listOf("TakerFeeValidated", "TakerPaymentReceived", "MakerPaymentSent", "WaitingForTakerFunding", "TakerFundingReceived")
        val t = listOf("TakerFeeSent", "MakerPaymentReceived", "TakerFundingSent")
        return if (n.any { v -> m.any { v.startsWith(it) } }) "maker" else if (n.any { v -> t.any { v.startsWith(it) } }) "taker" else ""
    }

    private fun defs(role: String): List<Pair<String, List<String>>> = when (role) {
        "maker" -> listOf(
            "Gestartet" to listOf("Started"), "Ausgehandelt" to listOf("Negotiated"), "Gebühr des Partners" to listOf("TakerFeeValidated"), "Du zahlst" to listOf("MakerPaymentSent"),
            "Partner zahlt" to listOf("TakerPaymentReceived"), "Bestätigt" to listOf("TakerPaymentValidatedAndConfirmed"), "Einlösung" to listOf("TakerPaymentSpent", "TakerPaymentSpendConfirmed"), "Fertig" to listOf("Finished"),
        )
        "taker" -> listOf(
            "Gestartet" to listOf("Started"), "Ausgehandelt" to listOf("Negotiated"), "Gebühr gesendet" to listOf("TakerFeeSent"), "Partner zahlt" to listOf("MakerPaymentReceived", "MakerPaymentSent"),
            "Bestätigt" to listOf("MakerPaymentValidatedAndConfirmed"), "Du zahlst" to listOf("TakerPaymentSent"), "Einlösung" to listOf("MakerPaymentSpent", "MakerPaymentSpendConfirmed"), "Fertig" to listOf("Finished"),
        )
        else -> listOf(
            "Gestartet" to listOf("Started"), "Ausgehandelt" to listOf("Negotiated"),
            "Zahlungen" to listOf("TakerFeeSent", "TakerFeeValidated", "MakerPaymentSent", "TakerPaymentSent", "MakerPaymentReceived", "TakerPaymentReceived"), "Fertig" to listOf("Finished"),
        )
    }

    fun state(x: JSONObject): State {
        val ev = events(x)
        val first = HashMap<String, Long>()
        ev.forEach { (n, t) -> if (n !in first) first[n] = t }
        val fin = x.optBoolean("is_finished")
        val bad = bad(x)
        var l = defs(role(x)).map { (n, e) -> e.firstOrNull { it in first }.let { Step(n, it != null, false, it?.let { k -> first[k] } ?: 0) } }
        var cur = l.indexOfFirst { !it.done }
        if (fin && !bad) {
            l = l.map { if (it.done) it else Step(it.name, true, true, 0) }
            cur = -1
        }
        if (fin && bad) l = l.dropLast(1) + Step(l.last().name, false, false, 0)
        val err = Regex("Fail|Refund|Aborted|Error", RegexOption.IGNORE_CASE)
        return State(l, cur, bad, fin, if (bad) ev.firstOrNull { err.containsMatchIn(it.first) }?.first ?: "" else "")
    }

    private val BOTH = mapOf(
        "Started" to "Gestartet", "Negotiated" to "Bedingungen ausgehandelt", "Finished" to "Fertig", "MakerPaymentInstructionsReceived" to "Zahlungsangaben erhalten",
        "TakerPaymentInstructionsReceived" to "Zahlungsangaben erhalten",
    )
    private val MAKER = mapOf(
        "TakerFeeValidated" to "Gebühr des Partners geprüft", "MakerPaymentSent" to "Deine Zahlung gesendet", "TakerPaymentReceived" to "Zahlung des Partners gesehen",
        "TakerPaymentWaitConfirmStarted" to "Warte auf Bestätigungen (Partner)", "TakerPaymentValidatedAndConfirmed" to "Zahlung des Partners bestätigt",
        "TakerPaymentSpent" to "Zahlung des Partners eingelöst (du hast deine Coins)", "TakerPaymentSpendConfirmStarted" to "Warte auf Bestätigung der Einlösung", "TakerPaymentSpendConfirmed" to "Einlösung bestätigt",
    )
    private val TAKER = mapOf(
        "TakerFeeSent" to "Gebühr gesendet", "TakerFeeValidated" to "Gebühr geprüft", "MakerPaymentSent" to "Zahlung des Partners gesendet", "MakerPaymentReceived" to "Zahlung des Partners erhalten",
        "MakerPaymentWaitConfirmStarted" to "Warte auf Bestätigungen (Partner)", "MakerPaymentValidatedAndConfirmed" to "Zahlung des Partners bestätigt", "TakerPaymentSent" to "Deine Zahlung gesendet",
        "TakerPaymentSpent" to "Deine Zahlung wurde vom Partner eingelöst", "MakerPaymentSpent" to "Zahlung des Partners eingelöst (du hast deine Coins)",
        "MakerPaymentSpendConfirmStarted" to "Warte auf Bestätigung der Einlösung", "MakerPaymentSpendConfirmed" to "Einlösung bestätigt",
    )

    fun name(t: String, role: String): String = (BOTH[t] ?: (if (role == "maker") MAKER else TAKER)[t])?.let { tr(it) }
        ?: if (Regex("Fail|Refund|Aborted|Error", RegexOption.IGNORE_CASE).containsMatchIn(t)) "⚠ $t" else t

    fun clock(ms: Long): String = java.text.SimpleDateFormat("HH:mm", Fmt.loc).format(java.util.Date(ms))
    private fun clock2(ms: Long): String = java.text.SimpleDateFormat("HH:mm:ss", Fmt.loc).format(java.util.Date(ms))
    fun last(x: JSONObject): String = events(x).lastOrNull()?.first ?: ""
    fun minutes(x: JSONObject): Int {
        val s = x.sub("my_info").optLong("started_at")
        val e = events(x).lastOrNull()?.second ?: 0
        return if (x.optBoolean("is_finished") && s > 0 && e > 0) ((e - s * 1000) / 60000.0).roundToInt() else 0
    }

    fun lines(x: JSONObject): List<String> = role(x).let { r -> events(x).map { (n, t) -> (if (t > 0) clock2(t) + " " else "") + name(n, r) } }

    /** Alle einfachen Werte mit ihrem Namen durchgehen */
    private fun walk(o: Any?, k: String, f: (String, Any) -> Unit) {
        when (o) {
            is JSONObject -> o.keys().forEach { walk(o.opt(it), it, f) }
            is JSONArray -> for (i in 0 until o.length()) walk(o.opt(i), k, f)
            null, JSONObject.NULL -> {}
            else -> f(k, o)
        }
    }

    fun fees(x: JSONObject): List<String> {
        val l = ArrayList<String>()
        walk(x.optJSONArray("events"), "") { k, v -> if (l.size < 6 && k.contains("fee", true) && v !is Boolean && v.toString().length < 40) l.add("$k: $v") }
        return l
    }

    fun txs(x: JSONObject): List<String> {
        val l = ArrayList<String>()
        val seen = HashSet<String>()
        x.list("events").forEach { e ->
            val ev = e.sub("event")
            walk(ev.opt("data"), "") { k, v ->
                val s = v.toString()
                if (l.size < 12 && k.contains("tx_hash", true) && Regex("[0-9a-fA-F]{64}").matches(s) && seen.add(s)) l.add(name(ev.optString("type"), role(x)) + ": " + s.take(12) + "…" + s.takeLast(6))
            }
        }
        return l
    }

    /** Ab dann kann die eigene Einzahlung zurückgeholt werden, falls KDF es im Start-Ereignis nennt */
    fun lock(x: JSONObject): Long {
        val r = role(x).ifEmpty { return 0 }
        val want = Regex(if (r == "maker") "maker_payment_lock|maker.*lock" else "taker_payment_lock|taker.*lock", RegexOption.IGNORE_CASE)
        var out = 0L
        x.list("events").take(3).forEach { e -> walk(e.sub("event").opt("data"), "") { k, v -> dec(v).let { if (out == 0L && want.containsMatchIn(k) && it > 1.6e9 && it < 4e9) out = it.toLong() * 1000 } } }
        return out
    }

    /** Alle Angaben als Text, ohne alles, was nach Schlüssel oder Geheimnis aussieht */
    fun raw(x: JSONObject): String {
        val no = Regex("^secret$|priv|seed|passphrase|mnemonic|password|^s?key$", RegexOption.IGNORE_CASE)
        fun red(o: Any?): Any? = when (o) {
            is JSONObject -> JSONObject().also { r -> o.keys().forEach { k -> r.put(k, if (no.containsMatchIn(k)) "[entfernt]" else red(o.opt(k))) } }
            is JSONArray -> JSONArray().also { r -> for (i in 0 until o.length()) r.put(red(o.opt(i))) }
            else -> o
        }
        return (red(x) as JSONObject).toString(1)
    }

    private fun q(v: String) = "\"" + v.replace("\"", "\"\"") + "\""
    fun utc(s: Long): String = java.text.SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss.SSS'Z'", java.util.Locale.US).apply { timeZone = java.util.TimeZone.getTimeZone("UTC") }.format(java.util.Date(s * 1000))

    fun csv(l: List<JSONObject>): String = (
        listOf(listOf("uuid", "gestartet", "mein_coin", "meine_menge", "anderer_coin", "andere_menge", "fertig", "fehler")) + l.map {
            val i = it.sub("my_info")
            listOf(
                it.optString("uuid"), i.optLong("started_at").let { t -> if (t > 0) utc(t) else "" }, i.optString("my_coin"), i.optString("my_amount"), i.optString("other_coin"), i.optString("other_amount"),
                if (it.optBoolean("is_finished")) "ja" else "nein", if (bad(it)) "ja" else "nein",
            )
        }
        ).joinToString("\n") { r -> r.joinToString(",") { q(it) } }
}

/** Einstand und Gewinn je Paar nach der Durchschnittskosten-Methode, nur aus abgeschlossenen Swaps. */
class Pair2(val rel: String) {
    var n = 0
    var bl = 0.0
    var bc = 0.0
    var sl = 0.0
    var sc = 0.0
    var pnl = 0.0
    private var qty = 0.0
    private var cost = 0.0

    fun add(x: Kd.Own) {
        n++
        if (x.buy) {
            bl += x.lbc
            bc += x.lbc * x.price
            qty += x.lbc
            cost += x.lbc * x.price
        } else {
            sl += x.lbc
            sc += x.lbc * x.price
            if (qty > 0) {
                val avg = cost / qty
                val q = min(x.lbc, qty)
                pnl += q * (x.price - avg)
                qty -= q
                cost -= q * avg
            }
        }
    }

    companion object {
        fun of(l: List<Kd.Own>): List<Pair2> {
            val m = LinkedHashMap<String, Pair2>()
            l.sortedBy { it.t }.forEach { m.getOrPut(it.rel) { Pair2(it.rel) }.add(it) }
            return m.values.sortedByDescending { it.n }
        }

        fun fmt(v: Double, d: Int = -1): String = num(v, if (d >= 0) d else abs(v).let { if (it >= 100) 2 else if (it >= 1) 4 else 8 })
    }
}
