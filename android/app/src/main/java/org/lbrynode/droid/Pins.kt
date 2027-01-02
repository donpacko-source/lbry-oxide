package org.lbrynode.droid

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

private fun <A> JSONObject.each(k: String, f: (JSONObject) -> A): List<A> = optJSONArray(k).let { a -> (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }.map(f) }

fun entries(n: Int): String = nf(n) + if (german) (if (n == 1) " Eintrag" else " Einträge") else if (n == 1) " entry" else " entries"

/** Langfristig sichern: Der Node löscht ein Video nie von selbst, prüft es und zählt, wie viele andere es noch haben (pins.rs). */
object Pins {
    class P(j: JSONObject) {
        val sd: String = j.optString("sd")
        val chan = j.optBoolean("chan")
        val done = j.optBoolean("done")
        val have = j.optInt("have")
        val total = j.optInt("total")
        val size = j.optLong("size")
        val claim: String = j.optString("claim")
        val ch: String = Item.clean(j.optString("ch"))
        val title: String = j.optString("title")
        val checked = j.optLong("checked")
        val others = j.optInt("others", -1)
        val tries = j.optInt("tries")
        val next = j.optLong("next")
        val part: Float get() = if (total > 0) have.toFloat() / total else 0f
        fun state(): String = if (total > 0) "${100 * have / total} %" else tr("wird gesucht")
    }

    class C(j: JSONObject) {
        val id: String = j.optString("id")
        val name: String = Item.clean(j.optString("name")).ifEmpty { id.take(8) }
        val looked = j.optLong("looked")
        val wait = j.optLong("wait")
        val count = j.optInt("count")
        val bytes = j.optLong("bytes")
        val have = j.optInt("have")
        val held = j.optLong("have_bytes")
    }

    class L(j: JSONObject) {
        val now = j.optLong("now")
        val count = j.optInt("count")
        val bytes = j.optLong("bytes")
        val open = j.optInt("open")
        val left = j.optLong("open_bytes")
        val wait: String = j.optString("wait")
        val viewer = j.optBoolean("viewer")
        val chans = j.each("channels", ::C)
        val loading = j.each("loading", ::P)
        val items = j.each("items", ::P)
    }

    var list by mutableStateOf<L?>(null)
        private set
    var chans by mutableStateOf<Set<String>>(emptySet())
        private set

    /** Gesicherte Kanäle mit ihrem Stand */
    var known by mutableStateOf<Map<String, C>>(emptyMap())
        private set
    var max by mutableIntStateOf(30)

    /** Das Video im Player, wenn es gesichert ist, und worauf das Laden wartet */
    var here by mutableStateOf<P?>(null)
        private set
    var wait by mutableStateOf("")
        private set

    /** Blatt „Welchen Kanal sichern?“ und die Rückfrage zu einem Kanal */
    var pick by mutableStateOf(false)

    class Ask(val id: String, val name: String, val then: () -> Unit)

    var ask by mutableStateOf<Ask?>(null)

    suspend fun look(sd: String) {
        try {
            val j = Api.get("/api/pins/one?sd=$sd", 10_000)
            if (!j.optBoolean("ok")) return
            wait = j.optString("wait")
            here = if (j.optBoolean("pin")) P(j) else null
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    suspend fun pull(n: Int = max) {
        try {
            val j = Api.get("/api/pins?n=$n", 20_000)
            if (!j.optBoolean("ok")) return
            val l = L(j)
            if (n > 0) list = l
            chans = l.chans.map { it.id }.toSet()
            known = l.chans.associateBy { it.id }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    private fun send(path: String, body: String = "", then: suspend () -> Unit) {
        Store.scope.launch {
            try {
                val j = Api.post("/api/pins/$path", body)
                if (!j.optBoolean("ok")) return@launch Store.say(j.optString("error", "Fehler"))
                then()
                Play.item?.let { look(it.sd) }
                pull()
                Lib.fresh()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Store.say("Node nicht erreichbar")
            }
        }
    }

    /** Sichern. Was noch fehlt, lädt der Node gleich dazu. */
    fun add(l: List<Item>, then: () -> Unit = {}) {
        l.forEach { Lib.know(it) }
        val a = JSONArray()
        l.forEach { a.put(JSONObject().put("sd", it.sd).put("size", it.size).put("claim", it.claim).put("cid", it.channelId).put("ch", it.channel).put("title", it.head).put("rt", it.release)) }
        send("add", JSONObject().put("items", a).toString()) { then() }
    }

    /** Aus einem Menü: Kostet das Video etwas, wird erst gekauft. */
    fun from(x: Item) {
        val go = { add(listOf(x)) { Store.say("Wird gesichert. Du findest es in der Bibliothek unter „Gesichert“.") } }
        if (!Pay.gate(x) { go() }) go()
    }

    fun drop(sd: String) = org.lbrynode.droid.Ask.open(
        tr("Nicht mehr sichern?") + "\n" + tr("Das Video bleibt liegen. Es gilt dann wieder als normales Video und kann bei vollem Speicher gelöscht werden."), "Nicht mehr sichern",
    ) { send("del?sd=$sd") {} }

    fun addChan(x: Ask) = send("channel/add?id=" + x.id + "&name=" + Api.enc(x.name)) {
        Store.say("Der Kanal wird gesichert. Du findest ihn in der Bibliothek unter „Gesichert“.")
        x.then()
    }

    fun dropChan(id: String, then: () -> Unit = {}) = org.lbrynode.droid.Ask.open(
        tr("Den Kanal nicht mehr sichern?") + "\n" + tr("Die Videos bleiben liegen, gelten dann aber wieder als normale Videos. Einzeln Gesichertes bleibt gesichert."), "Nicht mehr sichern",
    ) { send("channel/del?id=$id") { then() } }

    /** Warum es gerade nicht weitergeht, sonst leer */
    fun why(p: P?, wait: String): String = when {
        wait == "space" -> tr("Dafür reicht der Platz gerade nicht. Erhöhe das Speicher-Limit oder lösche etwas, dann lädt der Node von selbst weiter.")
        wait == "wifi" -> tr("Lädt von selbst weiter, sobald du WLAN hast.")
        wait == "off" -> tr("Dein Node ist ausgeschaltet. Er lädt weiter, sobald er wieder läuft.")
        p != null && p.tries > 0 && p.next > System.currentTimeMillis() / 1000 -> tr("Ein Teil ist gerade nirgends zu finden. Nächster Versuch:") + " " + Fmt.day(p.next)
        else -> ""
    }
}

/** Das Schild: leer oder, wenn gesichert, mit Haken */
@Composable
fun Shield(on: Boolean, size: Dp, modifier: Modifier = Modifier) {
    val p = pal
    Box(modifier.size(size)) {
        if (on) Ic(Icons.shield, size, p.ac.copy(alpha = .18f), fill = true)
        Ic(if (on) Icons.shield + Icons.hook else Icons.shield, size, if (on) p.ac else p.mut, stroke = 1.8f)
    }
}

/** Knopf unter dem Video. */
@Composable
fun PinButton(x: Item) {
    val on = Pins.here?.sd == x.sd
    val n = tr(if (on) "Langfristig gesichert" else "Langfristig sichern")
    LaunchedEffect(x.sd, on) {
        while (x.sd.isNotEmpty()) {
            if (Store.visible && Store.ready) Pins.look(x.sd)
            val j = Pins.here?.takeIf { it.sd == x.sd } ?: break
            delay(if (!j.done) 2_000 else if (j.others < 0) 5_000 else 60_000)
        }
    }
    Box(Modifier.size(40.dp, 36.dp).tap { if (!on) Pins.add(listOf(x)) }.semantics { contentDescription = n }, Alignment.Center) { Shield(on, 20.dp) }
}

/** Gelb für Seltenes und Hinweise, auf hellem Grund dunkler, damit es lesbar bleibt */
private val amber: Color @Composable get() = if (pal.dark) WARN else Color(0xff9a6200)

/** So viele andere haben es: fünf Punkte und ein Satz. Bis einer ist es selten. */
@Composable
private fun Others(j: Pins.P, size: Float, modifier: Modifier = Modifier) {
    val p = pal
    val n = j.others
    val low = n in 0..1
    Row(modifier, verticalAlignment = Alignment.CenterVertically) {
        if (n >= 0) Row(Modifier.padding(end = 8.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) { repeat(5) { Dot(if (it >= n) p.bd else if (low) amber else p.ac) } }
        T(
            when {
                n < 0 -> tr(if (Store.dht == "bad") "Das LBRY-Netz ist gerade nicht erreichbar" else "Zählt gerade, wer es noch hat")
                n == 0 -> tr("Im LBRY-Netz nur bei dir")
                else -> "$n " + tr(if (n == 1) "anderer Node hat es auch" else "andere Nodes haben es auch")
            },
            size, 400, if (low) amber else p.fg, max = 1, raw = true,
        )
    }
}

/** Karte unter dem Video, solange es gesichert ist. */
@Composable
fun PinCard(x: Item) {
    val j = Pins.here?.takeIf { it.sd == x.sd } ?: return
    val p = pal
    val r = RoundedCornerShape(14.dp)
    val why = if (j.done) "" else Pins.why(j, Pins.wait)
    val sub = @Composable { s: String -> T(s, 13f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 19f, raw = true) }
    Column(Modifier.padding(top = 6.dp, bottom = 6.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).padding(14.dp)) {
        Row {
            Shield(true, 30.dp)
            Column(Modifier.padding(start = 12.dp).weight(1f)) {
                T(if (j.done) "Langfristig gesichert" else "Wird gesichert", 15.5f, 700)
                if (j.done) sub(tr("Liegt ganz bei dir") + " (${Fmt.size(j.size)}) " + tr("und wird nie von selbst gelöscht."))
                else {
                    if (why.isNotEmpty()) sub(why)
                    if (why.isEmpty() || j.total > 0) sub(listOf(j.state(), Fmt.size(j.size)).filter { it.isNotEmpty() }.joinToString(" · "))
                }
                if (j.chan && j.ch.isNotEmpty()) sub(tr("Gesichert mit dem Kanal") + " @" + j.ch)
            }
        }
        if (!j.done) Bar(j.part, modifier = Modifier.padding(top = 10.dp))
        Line(12.dp)
        Others(j, 13.5f, Modifier.padding(top = 12.dp))
        Row(Modifier.fillMaxWidth().padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            T(if (j.done && j.checked > 0) tr("Zuletzt geprüft") + ": " + Fmt.day(j.checked) else "", 12.5f, 400, p.mut, Modifier.weight(1f), raw = true)
            T("Aufheben", 12.5f, 600, p.ac, Modifier.tap { Pins.drop(j.sd) }.padding(vertical = 4.dp))
        }
    }
}

@Composable
private fun PinHead(a: String, b: String = "") {
    val p = pal
    Row(Modifier.padding(Side, 14.dp, Side, 2.dp).fillMaxWidth()) {
        T(a, 13f, 600, p.fg, Modifier.weight(1f), raw = true)
        if (b.isNotEmpty()) T(b, 13f, 400, p.mut)
    }
}

@Composable
private fun PinRow(j: Pins.P, wait: String) {
    val p = pal
    val s = remember(Lib.all, j.sd) { Lib.all.firstOrNull { it.sd == j.sd } } ?: Lib.S(j.sd, j.title, j.size, j.have, j.total, j.done, true, true)
    val m = Lib.meta[j.sd]
    val title = m?.t.orEmpty().ifBlank { j.title }.ifBlank { Lib.title(s) }
    val ch = m?.ch.orEmpty().ifEmpty { j.ch }
    val r = RoundedCornerShape(10.dp)
    Column(Modifier.padding(horizontal = Side)) {
        Row(Modifier.fillMaxWidth().tap { Lib.open(s) }.padding(vertical = 10.dp)) {
            LibPic(s, Modifier.size(112.dp, 63.dp).clip(r).background(p.soft).border(1.dp, p.bd, r), 18f)
            Column(Modifier.weight(1f).padding(start = 12.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    T(title, 14.5f, 600, modifier = Modifier.weight(1f), max = 1, raw = true)
                    MenuButton(true) {
                        listOf(
                            Pop.I(if (s.complete) "Abspielen" else "Fehlende Blobs nachladen") { Lib.open(s) },
                            Pop.I("Nicht mehr sichern") { Pins.drop(j.sd) },
                            Pop.I("Löschen", danger = true) { Lib.delete(listOf(s)) },
                        )
                    }
                }
                T(listOf(if (ch.isEmpty()) "" else "@$ch", Fmt.size(j.size), if (j.done) "" else j.state()).filter { it.isNotEmpty() }.joinToString(" · "), 12.5f, 400, p.mut, Modifier.padding(bottom = 3.dp), max = 1, raw = true)
                if (j.done) Others(j, 12.5f) else {
                    val y = if (wait.isEmpty()) Pins.why(j, "") else ""
                    if (y.isNotEmpty()) T(y, 12f, 400, p.mut, lh = 16f, raw = true)
                    Bar(j.part, modifier = Modifier.padding(top = 4.dp))
                }
            }
        }
        Line()
    }
}

@Composable
private fun ChanRow(c: Pins.C, now: Long) {
    val p = pal
    LaunchedEffect(c.id) { Chans.want(c.id, c.name) }
    Column(Modifier.padding(horizontal = Side)) {
        Row(Modifier.fillMaxWidth().tap { Store.channel(c.id, c.name) }.padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Avatar(c.name, 44.dp, Chans.img[c.id])
            Column(Modifier.weight(1f).padding(start = 12.dp)) {
                T(c.name, 14.5f, 600, max = 1, raw = true)
                val of = tr("von")
                T(
                    if (c.looked == 0L && c.wait > now) tr("Der Suchserver antwortet nicht") else if (c.looked == 0L && c.count == 0) tr("wird durchgesehen …")
                    else "${nf(c.have)} $of ${nf(c.count)} · " + Fmt.size(c.held).ifEmpty { "0 B" } + if (c.have < c.count) " $of " + Fmt.size(c.bytes) else "",
                    12.5f, 400, p.mut, Modifier.padding(top = 3.dp), max = 1, raw = true,
                )
                if (c.have < c.count) Bar(if (c.bytes > 0) c.held.toFloat() / c.bytes else 0f, modifier = Modifier.padding(top = 6.dp))
            }
            MenuButton(true) { listOf(Pop.I("Kanal öffnen") { Store.channel(c.id, c.name) }, Pop.I("Nicht mehr sichern") { Pins.dropChan(c.id) }) }
        }
        Line()
    }
}

/** Fragt den Stand ab, solange der Reiter offen ist. */
@Composable
fun PinWatch() = LaunchedEffect(Pins.max) {
    while (true) {
        if (Store.visible && Store.ready) Pins.pull()
        val l = Pins.list
        delay(if (l == null) 1_000 else if (l.open > 0 && l.wait.isEmpty()) 4_000 else if (l.items.any { it.others < 0 } || l.chans.any { it.looked == 0L }) 6_000 else 30_000)
    }
}

/** Reiter „Gesichert“ in der Bibliothek: erst was noch lädt, dann das Seltenste zuerst, dann die Kanäle. */
fun LazyListScope.pinned() {
    val l = Pins.list ?: return item("pt") { T("lade …", 13f, 400, pal.mut, Modifier.padding(Side, 14.dp)) }
    if (l.open > 0) {
        item("po") {
            Column {
                PinHead(tr("Noch zu laden") + ": " + nf(l.open) + " · " + Fmt.size(l.left))
                val y = Pins.why(null, l.wait)
                if (y.isNotEmpty()) T(y, 12.5f, 400, amber, Modifier.padding(horizontal = Side), lh = 18f, raw = true)
            }
        }
        items(l.loading, key = { "l" + it.sd }) { PinRow(it, l.wait) }
        if (l.open > l.loading.size) item("pw") { T(tr("und") + " " + nf(l.open - l.loading.size) + " " + tr("weitere"), 13f, 400, pal.mut, Modifier.padding(Side, 8.dp), raw = true) }
    }
    if (l.count > 0) {
        item("ph") { PinHead(entries(l.count) + " · " + Fmt.size(l.bytes), "Seltenste zuerst") }
        items(l.items, key = { "g" + it.sd }) { PinRow(it, "") }
        if (l.count > l.items.size && Pins.max < 1000) item("pm") {
            T(tr("Mehr anzeigen") + " (" + nf(l.count - l.items.size) + ")", 14f, 500, pal.ac, Modifier.tap { Pins.max = minOf(1000, Pins.max + 60) }.padding(Side, 12.dp), raw = true)
        }
        item("pn") { T("Gezählt sind Nodes, die sich im LBRY-Netz melden. Server wie die von Odysee fehlen.", 12f, 400, pal.mut, Modifier.padding(Side, 12.dp, Side, 0.dp), lh = 18f) }
    }
    if (l.count == 0 && l.open == 0 && l.chans.isEmpty()) item("pe") {
        Row(Modifier.padding(Side, 16.dp, Side, 0.dp)) {
            Shield(false, 32.dp)
            T(
                "Tippe bei einem Video auf das Schild, dann behält dein Node es dauerhaft: Er löscht es nie von selbst und zeigt dir, wie viele andere es noch haben.",
                13f, 400, pal.mut, Modifier.weight(1f).padding(start = 14.dp), lh = 19f,
            )
        }
    }
    if (l.chans.isNotEmpty()) {
        item("pc") { T("Gesicherte Kanäle", 16f, 700, modifier = Modifier.padding(Side, 20.dp, Side, 4.dp)) }
        items(l.chans, key = { "k" + it.id }) { ChanRow(it, l.now) }
    }
    if (!l.viewer) item("pa") {
        val p = pal
        val r = RoundedCornerShape(14.dp)
        Row(Modifier.padding(Side, 16.dp, Side, 0.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { Pins.pick = true }.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
            Ic(Icons.shield, 28.dp, p.ac, stroke = 1.8f)
            Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
                T("Ganzen Kanal sichern", 14.5f, 700)
                T("Alle Videos eines Kanals, auch neue. Du siehst vorher, wie viel Platz das braucht.", 12.5f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 18f)
            }
            T("›", 20f, 400, p.ac, raw = true)
        }
    }
}

/** Auswahl: gefolgte Kanäle und solche aus der Bibliothek. */
@Composable
fun PinPick() {
    val p = pal
    val close = { Pins.pick = false }
    val size = remember { mutableStateMapOf<String, String>() }
    LaunchedEffect(Unit) {
        Subs.pull()
        Lib.pull()
    }
    val l = remember(Subs.all, Lib.all, Lib.meta, Pins.chans) {
        (Subs.all.map { it.id to it.title } + Lib.chans().map { it.id to it.name }).filter { it.first.isNotEmpty() && it.first !in Pins.chans }.distinctBy { it.first }.sortedBy { it.second.lowercase() }
    }
    LaunchedEffect(l) {
        for (part in l.chunked(100)) try {
            val s = Api.get("/api/chansize?ids=" + part.joinToString(",") { it.first }).optJSONObject("sizes") ?: continue
            for (k in s.keys()) s.optJSONObject(k)?.takeIf { it.optInt("cnt") > 0 }?.let { size[k] = entries(it.optInt("cnt")) + " · " + Fmt.size(it.optLong("bytes")) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    Sheet(tr("Welchen Kanal sichern?"), close) {
        if (l.isEmpty()) T("Folge zuerst einem Kanal oder lade ein Video von ihm. Auf jeder Kanalseite geht es auch direkt über das Menü mit den drei Punkten.", 14f, 400, p.mut, Modifier.padding(8.dp, 4.dp, 8.dp, 12.dp), lh = 20f)
        l.forEach { (id, n) ->
            LaunchedEffect(id) { Chans.want(id, n) }
            Row(Modifier.fillMaxWidth().tap { close(); Pins.ask = Pins.Ask(id, n) {} }.padding(8.dp, 7.dp), verticalAlignment = Alignment.CenterVertically) {
                Avatar(n, 36.dp, Chans.img[id])
                Column(Modifier.padding(start = 12.dp)) {
                    T(n, 14.5f, 600, max = 1, raw = true)
                    size[id]?.let { T(it, 12.5f, 400, p.mut, Modifier.padding(top = 3.dp), max = 1, raw = true) }
                }
            }
        }
        MenuRow(Icons.left, "Schließen", act = close)
    }
}

/** Vorher zeigen, wie viel Platz ein ganzer Kanal braucht. */
@Composable
fun PinAsk(x: Pins.Ask) {
    val p = pal
    val close = { Pins.ask = null }
    var cnt by remember(x.id) { mutableIntStateOf(0) }
    var sure by remember(x.id) { mutableStateOf(false) }
    var bytes by remember(x.id) { mutableStateOf(0L) }
    var local by remember(x.id) { mutableStateOf(0L) }
    var free by remember(x.id) { mutableStateOf(-1L) }
    LaunchedEffect(x.id) {
        while (!sure) {
            try {
                val s = Api.get("/api/chansize?ids=" + x.id + "&want=1").optJSONObject("sizes")?.optJSONObject(x.id)
                val g = if ((s?.optInt("cnt") ?: 0) > 0) s else s?.optJSONObject("part")
                if (g != null) {
                    cnt = g.optInt("cnt")
                    bytes = g.optLong("bytes")
                    local = g.optLong("local")
                    sure = g === s
                }
                val st = Api.get("/api/status")
                if (st.has("limit_bytes")) free = maxOf(0L, st.optLong("limit_bytes") - st.optLong("used_bytes"))
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
            if (!sure) delay(3_000)
        }
    }
    val sz = { n: Long -> Fmt.size(n).ifEmpty { "0 B" } }
    Sheet(tr("Ganzen Kanal sichern"), close) {
        Column(Modifier.padding(8.dp, 2.dp, 8.dp, 10.dp)) {
            T("@" + x.name, 14.5f, 700, max = 1, raw = true)
            T("Dein Node lädt alles aus diesem Kanal, auch was neu dazukommt, und löscht es nie von selbst.", 14f, 400, modifier = Modifier.padding(top = 6.dp, bottom = 8.dp), lh = 20f)
            if (cnt == 0) T("wird gezählt …", 13.5f, 400, p.mut, Modifier.padding(vertical = 8.dp)) else {
                Kv("Kanal", (if (sure) "" else "≥ ") + entries(cnt) + ", " + sz(bytes), line = true)
                if (local > 0) Kv("Schon auf deinem Node", sz(local), line = true)
                if (free >= 0) Kv("Frei bis zum Speicher-Limit", sz(free), line = true)
                if (free >= 0 && bytes - local > free) T("Alles passt gerade nicht. Der Node beginnt mit dem Neuesten, lädt, solange Platz ist, und löscht dafür nichts anderes.", 12.5f, 400, amber, Modifier.padding(top = 8.dp), lh = 18f)
            }
        }
        MenuRow(Icons.shield + Icons.hook, "Kanal sichern") {
            close()
            Pins.addChan(x)
        }
        MenuRow(Icons.left, "Abbrechen", act = close)
    }
}
