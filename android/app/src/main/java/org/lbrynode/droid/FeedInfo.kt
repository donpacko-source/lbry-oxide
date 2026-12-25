package org.lbrynode.droid

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

/** Kleines Netz zum Ausprobieren: Beitrag senden, Nodes ausschalten, neuer Node kommt dazu. */
private class Demo {
    class N(val x: Float, val y: Float, val t: String, var on: Boolean = true, var got: Boolean = false)

    var nodes = LinkedHashMap<String, N>()
    private var edges = ArrayList<Pair<String, String>>()
    var tick by mutableIntStateOf(0)
    var say by mutableStateOf("")
    var hot: List<Pair<String, String>> = emptyList()
    var job: Job? = null

    init {
        reset()
    }

    fun reset() {
        job?.cancel()
        nodes = linkedMapOf(
            "du" to N(40f, 120f, "Du"), "a" to N(118f, 48f, ""), "b" to N(118f, 190f, ""), "ein" to N(195f, 58f, "Einstieg"), "c" to N(195f, 140f, ""), "d" to N(270f, 72f, ""), "f" to N(270f, 195f, ""),
        )
        edges = arrayListOf("du" to "a", "du" to "b", "a" to "ein", "a" to "c", "b" to "c", "ein" to "d", "c" to "d", "c" to "f", "b" to "f")
        paint()
        say = tr("Tippe auf „Beitrag senden“. Oder tippe einen Node an, um ihn auszuschalten.")
    }

    fun lines() = edges.filter { nodes[it.first]!!.on && nodes[it.second]!!.on }
    private fun near(k: String) = lines().filter { it.first == k || it.second == k }.map { if (it.first == k) it.second else it.first }
    private fun link(a: String, b: String) {
        if (edges.none { it == a to b || it == b to a }) edges.add(a to b)
    }

    private fun wipe() {
        job?.cancel()
        nodes.values.forEach { it.got = false }
    }

    private fun paint(l: List<Pair<String, String>> = emptyList()) {
        hot = l
        tick++
    }

    fun flip(k: String) {
        if (k == "du") return
        wipe()
        val p = nodes[k]!!
        val old = near(k)
        p.on = !p.on
        say = tr(
            if (!p.on) {
                for (i in 1 until old.size) link(old[i - 1], old[i])
                if (k == "ein") "Der Einstieg ist aus. Wer schon verbunden ist, bleibt verbunden. Sende jetzt einen Beitrag oder lass einen neuen Node dazukommen." else "Ein Node ist weg. Seine Nachbarn verbinden sich neu, das Netz bleibt zusammen."
            } else if (k == "ein") "Der Einstieg ist wieder da." else "Der Node ist wieder da.",
        )
        paint()
    }

    fun send() {
        wipe()
        nodes["du"]!!.got = true
        paint()
        say = tr("Du sendest an deine Nachbarn …")
        job = Store.scope.launch {
            var wave = listOf("du")
            var n = 0
            while (true) {
                delay(700)
                val l = ArrayList<Pair<String, String>>()
                val next = ArrayList<String>()
                wave.forEach { k ->
                    near(k).forEach { q ->
                        if (!nodes[q]!!.got) {
                            nodes[q]!!.got = true
                            next.add(q)
                            edges.filterTo(l) { it == k to q || it == q to k }
                        }
                    }
                }
                if (next.isEmpty()) {
                    paint()
                    say = tr(
                        if (nodes.values.any { it.on && !it.got }) "Fertig nach {n} Schritten. Ein Node hat nichts bekommen, weil er keinen Nachbarn hat."
                        else if (nodes["ein"]!!.on) "Fertig nach {n} Schritten: Alle Nodes haben den Beitrag." else "Fertig nach {n} Schritten: Alle Nodes haben den Beitrag, auch ohne den Einstieg.",
                    ).replace("{n}", "$n")
                    return@launch
                }
                n++
                wave = next
                paint(l)
            }
        }
    }

    fun join() {
        wipe()
        val p = nodes.getOrPut("neu") { N(345f, 135f, "Neu") }
        p.on = true
        if (near("neu").isNotEmpty()) {
            paint()
            say = tr("Der neue Node ist schon verbunden.")
            return
        }
        if (!nodes["ein"]!!.on) {
            paint()
            say = tr("Der neue Node kennt niemanden und bleibt allein. Er braucht jetzt einen Einstieg, egal von wem.")
            return
        }
        link("ein", "neu")
        paint()
        say = tr("Der neue Node fragt den Einstieg …")
        job = Store.scope.launch {
            delay(1_000)
            listOf("d", "c", "f").firstOrNull { nodes[it]!!.on }?.let { link(it, "neu") }
            paint()
            say = tr("Über den Einstieg lernt er weitere Nachbarn kennen. Ab jetzt kommt er auch ohne den Einstieg aus.")
        }
    }
}

private fun DrawScope.name(m: TextMeasurer, s: String, x: Float, y: Float, size: Float, c: Color) {
    if (s.isEmpty()) return
    val r = m.measure(s, look(size, 400, c))
    drawText(r, topLeft = Offset(x - r.size.width / 2f, y - r.size.height / 2f))
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DemoMap() {
    val p = pal
    val d = remember { Demo() }
    val m = rememberTextMeasurer(16)
    DisposableEffect(Unit) { onDispose { d.job?.cancel() } }
    Canvas(
        Modifier.widthIn(max = 440.dp).fillMaxWidth().aspectRatio(380f / 240f).pointerInput(Unit) {
            detectTapGestures { o ->
                val k = 380f / size.width
                d.nodes.entries.minByOrNull { (_, n) -> hypot(n.x - o.x * k, n.y - o.y * k) }?.takeIf { (_, n) -> hypot(n.x - o.x * k, n.y - o.y * k) < 30 }?.let { d.flip(it.key) }
            }
        },
    ) {
        d.tick
        val k = size.width / 380f
        d.lines().forEach { l ->
            val a = d.nodes[l.first]!!
            val b = d.nodes[l.second]!!
            val on = l in d.hot
            drawLine(if (on) p.ac else p.mut.copy(alpha = .5f), Offset(a.x * k, a.y * k), Offset(b.x * k, b.y * k), (if (on) 3f else 1.4f) * k)
        }
        d.nodes.forEach { (id, n) ->
            val r = (if (id == "du") 14f else 11f) * k
            val o = Offset(n.x * k, n.y * k)
            val a = if (n.on) 1f else .35f
            drawCircle(if (n.got) p.ac else p.card, r, o, a)
            drawCircle(if (n.got) p.ac else p.mut, r, o, a, Stroke(1.6f * k, pathEffect = if (n.on) null else PathEffect.dashPathEffect(floatArrayOf(3f * k, 3f * k))))
            name(m, tr(n.t), o.x, o.y + (if (id == "ein") -24f else 27f) * k, 12f, p.fg.copy(alpha = a))
        }
    }
    T(d.say, 13.5f, 400, modifier = Modifier.padding(top = 4.dp).heightIn(min = 60.dp), lh = 20f, raw = true)
    FlowRow {
        d.tick
        Btn("Beitrag senden", c = p.fg) { d.send() }
        Btn(if (d.nodes["ein"]!!.on) "Einstieg ausschalten" else "Einstieg einschalten") { d.flip("ein") }
        Btn("Neuer Node kommt dazu") { d.join() }
        Btn("Zurücksetzen") { d.reset() }
    }
}

/** Die echten Nachbarn, so wie der Node sie meldet */
@Composable
private fun MyMap() {
    val p = pal
    val m = rememberTextMeasurer(24)
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var bad by remember { mutableStateOf(false) }
    Poll(5_000) {
        bad = true
        j = Api.get("/api/feed/status", 8_000)
        bad = false
    }
    val nb = j?.optJSONArray("nb")?.let { a -> (0 until a.length()).map { a.optString(it) } }.orEmpty()
    val c by animateColorAsState(if (nb.isEmpty()) p.mut else p.ac, label = "du")
    val you = tr("Du")
    Canvas(Modifier.widthIn(max = 440.dp).fillMaxWidth().aspectRatio(380f / 240f)) {
        val k = size.width / 380f
        val n = minOf(nb.size, 12)
        val o = Offset(190 * k, 112 * k)
        for (i in 0 until n) {
            val a = -PI / 2 + 2 * PI * i / n
            val q = Offset(o.x + (138 * cos(a) * k).toFloat(), o.y + ((if (n < 3) 70 else 84) * sin(a) * k).toFloat())
            drawLine(p.mut.copy(alpha = .5f), o, q, 1.4f * k)
            drawCircle(p.card, 11 * k, q)
            drawCircle(p.mut, 11 * k, q, style = Stroke(1.6f * k))
            name(m, nb[i], q.x, q.y + (if (q.y < o.y - 5) -21 else 21) * k, 11f, p.mut)
        }
        drawCircle(c, 15 * k, o)
        name(m, you, o.x, o.y + 28 * k, 12f, p.fg)
    }
    val x = j
    val s = when {
        bad && x == null || x != null && !x.optBoolean("ok") -> tr("Der Node ist nicht erreichbar")
        x == null -> tr("Lädt") + " …"
        !x.optBoolean("enabled") || !x.optBoolean("running") -> tr("Der Feed ist aus. Schalte ihn ein, dann sucht dein Node Nachbarn.")
        else -> {
            val t = (x.optJSONArray("topics")?.length() ?: 0) + (x.optJSONArray("videos")?.length() ?: 0)
            tr("Nachbarn").replaceFirstChar { it.uppercase() } + ": ${x.optInt("nb_total")} · " + tr("Themen") + ": $t. " +
                tr(if (nb.isNotEmpty()) "Mit diesen Nodes bist du gerade direkt verbunden. Gezeigt wird der Anfang ihrer ID." else if (t > 0) "Noch keine Nachbarn. Dein Node sucht von selbst weiter." else "Folge einem Kanal, dann tritt dein Node dessen Thema bei und sucht Nachbarn.") +
                (if (nb.size > 12) " (+${nb.size - 12})" else "") + " " + tr("Gefundene Einstiege") + ": ${x.optInt("entries")}. " +
                tr(if (x.optBoolean("listed")) "Dein Node hilft selbst als Einstieg." else "Dein Node ist selbst kein Einstieg, dafür muss er von außen erreichbar sein.")
        }
    }
    T(s, 13.5f, 400, modifier = Modifier.padding(top = 4.dp).heightIn(min = 60.dp), lh = 20f, raw = true)
}

/** „So funktioniert der Feed“ */
@Composable
fun FeedInfo(close: () -> Unit) {
    val c = LocalContext.current
    val p = pal
    var me by remember { mutableStateOf(false) }
    val l = remember(german) {
        try {
            JSONObject(c.assets.open("feedinfo.json").bufferedReader().use { it.readText() }).optJSONArray(if (german) "de" else "en")!!.let { a -> (0 until a.length()).map { i -> a.getJSONArray(i).let { it.getString(0) to it.getString(1) } } }
        } catch (e: Exception) {
            emptyList()
        }
    }
    Sheet(tr("So funktioniert der Feed"), close) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            Tabs(listOf("b" to "Beispiel", "i" to "Dein Node"), if (me) "i" else "b") { me = it == "i" }
            if (me) MyMap() else DemoMap()
            l.forEachIndexed { i, (h, t) ->
                var open by remember(h) { mutableStateOf(i == 0) }
                Line()
                Row(Modifier.fillMaxWidth().tap { open = !open }.padding(vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                    T(h, 14.5f, 600, modifier = Modifier.weight(1f), raw = true)
                    Ic(Icons.down, 13.dp, p.mut, stroke = 2f)
                }
                if (open) Hint(t, Modifier.padding(bottom = 12.dp), raw = true)
            }
        }
    }
}

/** „Sperren und Melden“: was fremde Kanäle hier dürfen, die eigene Leitung für Live, gesperrte Kanäle und Moderatoren */
object Mod {
    var show by mutableStateOf("")
    var set by mutableStateOf<Map<String, String>>(emptyMap())
        private set
    var blocked by mutableStateOf<List<JSONObject>>(emptyList())
        private set
    var mods by mutableStateOf("")
    var line by mutableStateOf(JSONObject())
        private set

    suspend fun pull() {
        set = Api.get("/api/settings").list("settings").associate { it.optString("key") to it.optString("value").ifEmpty { it.optString("default") } }
        cap()
        val j = Api.get("/api/mod/list")
        blocked = j.list("items")
        mods = j.optString("mods")
    }

    suspend fun cap() {
        line = Api.get("/api/lcap")
    }

    fun put(k: String, v: String, then: (String) -> Unit = {}) = work {
        val j = Api.post("/api/settings", JSONObject().put(k, v).toString())
        if (j.optBoolean("ok")) set = set + (k to v)
        then(if (j.optBoolean("ok")) "gespeichert" else j.optString("error").ifEmpty { "Fehler" })
        if (k == "live_unknown") Posts.strangers = v == "1"
    }

    fun mbit(x: Double): String = num(Math.round(x * 10) / 10.0, 1).removeSuffix(".0").let { if (german) it.replace('.', ',') else it }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MyLine() {
    val c = Mod.line
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val src = c.optString("source")
    val known = src.isNotEmpty() && src != "unknown"
    Card(Modifier.padding(vertical = 10.dp), 13.dp) {
        T("Meine Leitung", 14.5f, 600)
        if (!known) T("Noch keine Messung. Drücke „Jetzt messen“ oder trage deinen Upload von Hand ein.", 13.5f, 400, modifier = Modifier.padding(top = 4.dp), lh = 19.5f) else {
            val from = mapOf("manual" to "von Hand eingetragen", "measured" to "gemessen", "delivered" to "bisher geliefert (Untergrenze)")[src] ?: ""
            val age = c.optLong("measured_age").takeIf { src == "measured" && it > 0 }?.let { Math.round(it / 60.0) }
            T(
                tr("Upload") + ": " + Mod.mbit(c.optDouble("up", 0.0)) + " Mbit/s (" + tr(from) + ")" + (if (age == null) "" else ", " + if (german) "vor " + (if (age < 90) "$age min" else "${Math.round(age / 60.0)} h") else (if (age < 90) "$age min" else "${Math.round(age / 60.0)} h") + " ago") +
                    ". " + tr("Für Streams nutzbar") + ": " + Mod.mbit(c.optDouble("usable", 0.0)) + " Mbit/s (${c.optInt("share")} %).",
                13.5f, 400, modifier = Modifier.padding(top = 4.dp), lh = 19.5f, raw = true,
            )
            c.list("tiers").forEach { x ->
                Hint(tr(if (x.optString("name") == "sparsam") "Sparsam" else if (x.optString("name") == "normal") "Normal" else "Hoch") + " (" + Mod.mbit(x.optDouble("mbit", 0.0)) + " Mbit/s): " + tr("bis") + " ${x.optInt("viewers")} " + tr("Zuschauer direkt"), Modifier.padding(top = 2.dp), raw = true)
            }
        }
        FlowRow {
            Btn("Jetzt messen", c = pal.fg, live = !busy) {
                Ask.open(tr("Die Messung sendet bis zu 12 MB an einen anderen Node (Handy: Datenvolumen beachten) und dauert etwa 10 Sekunden. Jetzt messen?"), "Jetzt messen") {
                    busy = true
                    msg = "Messe …"
                    work {
                        try {
                            val r = Api.post("/api/lcap/measure", "{}")
                            msg = if (r.optBoolean("ok")) "" else r.optString("error").ifEmpty { "Fehler" }
                            Mod.cap()
                        } finally {
                            busy = false
                        }
                    }
                }
            }
            val d = c.optInt("recommend_direct")
            if (d > 0) Btn(tr("Empfehlung übernehmen") + " ($d / ${c.optInt("recommend_relay")})") {
                Mod.put("live_direct", d.coerceIn(5, 100).toString()) { msg = it }
                Mod.put("live_relay", c.optInt("recommend_relay").toString())
            }
        }
        if (msg.isNotEmpty()) Hint(msg)
        Tick(c.optBoolean("auto"), "Plätze automatisch an die Messung anpassen") { on -> Mod.put("up_auto", if (on) "1" else "0") { work { Mod.cap() } } }
        Lab("Upload von Hand (Mbit/s, 0 = aus)") { Num1(Mod.set["up_manual"]?.ifEmpty { "0" } ?: "0") { Mod.put("up_manual", it.replace(',', '.').ifEmpty { "0" }) { e -> msg = e; work { Mod.cap() } } } }
        Lab("Messpartner (Node-ID, zum Beispiel dein VPS, leer = automatisch)") { Num1(Mod.set["speed_peer"].orEmpty(), false) { Mod.put("speed_peer", it) { e -> msg = e } } }
        Hint("Die Messung ist eine Momentaufnahme. „Bisher geliefert“ zeigt nur, was Zuschauer tatsächlich abgeholt haben, nicht dein Maximum. Rechnung: etwa 1 Mbit/s je direktem Zuschauer, nutzbar ist nur der eingestellte Anteil deines Uploads.", Modifier.padding(top = 6.dp))
    }
}

/** Feld mit „Speichern“ daneben */
@Composable
private fun Num1(v0: String, number: Boolean = true, save: (String) -> Unit) {
    var v by remember(v0) { mutableStateOf(v0) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Field(v, "", Modifier.weight(1f), number = number, done = { save(v.trim()) }) { v = it.take(if (number) 8 else 100) }
        if (v != v0) Btn("Speichern", c = pal.fg) { save(v.trim()) }
    }
}

@Composable
fun ModSheet(close: () -> Unit) {
    val s = Mod.set
    LaunchedEffect(Unit) {
        try {
            Mod.pull()
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    Sheet(tr("Sperren und Melden"), close) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            if (s.isEmpty()) return@Column Hint(tr("Lädt") + " …", raw = true)
            Tick(s["live_unknown"] == "1", "Streams von Kanälen anzeigen, denen ich nicht folge") { Mod.put("live_unknown", if (it) "1" else "0") }
            MyLine()
            val n = listOf(1, 2, 3, 5, 10, 20, 50)
            Lab("Live-Streams an andere Zuschauer weitergeben") { Select(listOf("0" to tr("aus")) + n.map { "$it" to "$it " + tr(if (it == 1) "Platz" else "Plätze") }, s["live_relay"]?.ifEmpty { "2" } ?: "2", raw = true) { Mod.put("live_relay", it) } }
            Lab("Als Helfer Streams weiterreichen, auch ohne zuzuschauen") { Select(listOf("0" to tr("aus"), "1" to "1 Stream", "2" to "2 Streams", "3" to "3 Streams"), s["live_helper"]?.ifEmpty { "0" } ?: "0", raw = true) { Mod.put("live_helper", it) } }
            Hint("Dein Node holt dann von sich aus laufende Streams und gibt sie an Zuschauer weiter. Er braucht dafür Platz zum Weitergeben (oben) und Upload. Die Sender und deine Zuschauer sehen deine IP-Adresse. Streams ab 18 und gesperrte Kanäle werden nie geholt.", Modifier.padding(top = 5.dp))
            Lab("Direkte Zuschauer, wenn du selbst sendest") { Num1(s["live_direct"]?.ifEmpty { "5" } ?: "5") { Mod.put("live_direct", (it.toIntOrNull() ?: 5).coerceIn(1, 100).toString()) } }
            Hint("Wenn du einen Stream schaust, kann dein Node die Stücke an andere Zuschauer weitergeben. So trägt ein Stream mehr Zuschauer, als der Sender allein bedienen kann. Jedes Kind braucht so viel Upload wie der Stream (etwa 2 Mbit/s). Dabei sehen sich Eltern und Kinder gegenseitig die IP-Adresse. Wirkt sofort.", Modifier.padding(top = 5.dp))
            T("Gesperrte Kanäle", 14.5f, 600, modifier = Modifier.padding(top = 16.dp, bottom = 4.dp))
            if (Mod.blocked.isEmpty()) Hint("Keine.")
            Mod.blocked.forEach { x ->
                val who = x.optString("source")
                Entry2(x.optString("name").ifEmpty { x.optString("ch").take(10) + "…" }, listOf(x.optString("reason"), if (who == "me") "" else tr("Moderator") + " " + who.take(8) + "…").filter { it.isNotEmpty() }.joinToString(" · ")) {
                    Btn("Freigeben") { work { Api.post("/api/mod/unblock", JSONObject().put("ch", x.optString("ch")).toString()); Mod.pull() } }
                }
            }
            T("Moderator-Kanäle (Sperrlisten übernehmen)", 14.5f, 600, modifier = Modifier.padding(top = 16.dp, bottom = 6.dp), lh = 19f)
            var msg by remember { mutableStateOf("") }
            Field(Mod.mods, "Kanal-IDs (40 Hex-Zeichen), durch Komma getrennt", Modifier.fillMaxWidth()) { Mod.mods = it }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Btn("Speichern", c = pal.fg) { Mod.put("mod_follow", Mod.mods.trim()) { msg = it } }
                if (msg.isNotEmpty()) Hint(msg)
            }
            Hint(
                "Ein Moderator-Kanal veröffentlicht Sperren als normalen, signierten Feed-Beitrag („#sperre Kanal-ID Grund“). Sie gelten bei dir nur, wenn du den Kanal hier eingetragen hast. Was du selbst freigibst, sperrt ein Moderator nicht wieder. Einen Moderator zu wählen heißt, seinem Urteil zu vertrauen: Du kannst seine Sperren jederzeit einzeln freigeben oder ihn austragen.",
                Modifier.padding(top = 4.dp, bottom = 8.dp),
            )
        }
    }
}
