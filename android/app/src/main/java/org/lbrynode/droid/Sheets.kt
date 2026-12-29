package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONObject

/** Listen („Später ansehen“ und eigene) und Empfehlungen. Beides liegt auf dem Node. */
object Lists {
    class E(val claim: String, val name: String, val title: String, val author: String, val thumb: String, val t: Long)
    class L(val id: String, val title: String, val items: List<E>) {
        val claims: Set<String> = items.map { it.claim }.toSet()
        val n: Int get() = items.size
    }

    class R(val id: String, val claim: String, val name: String, val title: String, val author: String, val t: Long)

    val all = mutableStateListOf<L>()
    var picks by mutableStateOf<Set<String>>(emptySet())
        private set
    var reposts by mutableStateOf<List<R>>(emptyList())
        private set

    /** Blatt „Listen“ offen, und welche Liste darin */
    var show by mutableStateOf(false)
    var at by mutableStateOf("")

    fun name(l: L) = if (l.id == "later") tr("Später ansehen") else l.title

    private fun q(vararg p: Pair<String, String>) = p.joinToString("&") { it.first + "=" + Api.enc(it.second) }

    private fun take(j: JSONObject) {
        if (!j.optBoolean("ok")) return Store.say(j.optString("error", "Fehler"))
        val a = j.optJSONArray("lists") ?: return
        all.clear()
        for (i in 0 until a.length()) {
            val l = a.optJSONObject(i) ?: continue
            val it = l.optJSONArray("items")
            val c = (0 until (it?.length() ?: 0)).mapNotNull { k -> it?.optJSONObject(k) }.map { e ->
                E(e.optString("claim_id"), e.optString("name"), e.optString("title").ifEmpty { e.optString("name") }, e.optString("author"), e.optString("thumb"), e.optLong("t"))
            }
            all.add(L(l.optString("id"), l.optString("title"), c))
        }
    }

    private fun takePicks(j: JSONObject) {
        if (!j.optBoolean("ok")) return Store.say(j.optString("error", "Fehler"))
        val a = j.optJSONArray("picks")
        val l = (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }
        picks = l.map { it.optString("id") }.toSet()
        reposts = l.filter { it.optString("kind") != "comment" }.map {
            R(it.optString("id"), it.optString("claim_id"), it.optString("name"), it.optString("title").ifEmpty { it.optString("name") }, it.optString("author"), it.optLong("time"))
        }
    }

    private fun run(f: suspend () -> Unit) {
        Store.scope.launch {
            try {
                f()
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
        }
    }

    fun load() = run {
        take(Api.get("/api/lists"))
        takePicks(Api.get("/api/picks"))
    }

    fun has(id: String, x: Item) = all.firstOrNull { it.id == id }?.claims?.contains(x.claim) == true

    fun toggle(id: String, x: Item) = run {
        take(
            Api.post(
                "/api/lists/" + (if (has(id, x)) "del" else "add") + "?" +
                    q("id" to id, "claim" to x.claim, "name" to x.name, "title" to x.head, "author" to x.channel, "thumb" to x.thumb.takeIf { it.startsWith("http") }.orEmpty()),
            ),
        )
    }

    fun remove(id: String, claim: String) = run { take(Api.post("/api/lists/del?" + q("id" to id, "claim" to claim))) }
    fun rename(id: String, t: String) = run { take(Api.post("/api/lists/rename?" + q("id" to id, "title" to t))) }
    fun drop(id: String) = run {
        at = ""
        take(Api.post("/api/lists/drop?" + q("id" to id)))
    }

    fun unpick(id: String) = run { takePicks(Api.post("/api/picks/del?" + q("id" to id))) }

    /** Eintrag öffnen: er steht dann als Treffer auf der Startseite, wie bisher. */
    fun go(name: String, claim: String) {
        show = false
        openArea("abos")
        Feed.search("lbry://$name#$claim")
    }

    fun create(t: String, x: Item?) = run {
        val id = "p" + java.lang.Long.toString(System.currentTimeMillis(), 36)
        val j = Api.post("/api/lists/new?" + q("id" to id, "title" to t))
        take(j)
        if (j.optBoolean("ok") && x != null) toggle(id, x)
    }

    fun pick(x: Item) = run {
        takePicks(
            Api.post(
                if (x.claim in picks) "/api/picks/del?id=" + x.claim
                else "/api/picks/add?" + q("kind" to "stream", "id" to x.claim, "claim_id" to x.claim, "name" to x.name, "author" to x.channel, "title" to x.head, "text" to ""),
            ),
        )
    }
}

/** Blatt von unten, wie die Menüs der Webseite. */
@Composable
fun Sheet(title: String, close: () -> Unit, content: @Composable () -> Unit) {
    val p = pal
    val r = RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)
    BackHandler { close() }
    Box(Modifier.fillMaxSize().background(Color(0x8c000000)).tap(close), Alignment.BottomCenter) {
        Column(
            Modifier.fillMaxWidth().heightIn(max = 560.dp).clip(r).background(p.card).border(1.dp, p.bd, r).tap { }
                .verticalScroll(rememberScrollState()).padding(12.dp, 10.dp, 12.dp, 14.dp),
        ) {
            T(title, 13f, 400, p.mut, Modifier.padding(8.dp, 6.dp, 8.dp, 8.dp), max = 2, raw = true, lh = 18f)
            content()
        }
    }
}

@Composable
fun MenuRow(d: List<String>, s: String, on: Boolean = false, raw: Boolean = false, sub: String = "", act: () -> Unit) {
    val p = pal
    Row(Modifier.fillMaxWidth().height(if (sub.isEmpty()) 46.dp else 58.dp).tap(act).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Ic(d, 22.dp, p.fg, stroke = 1.8f)
        Column(Modifier.weight(1f).padding(start = 12.dp)) {
            T(s, 15f, 500, max = 1, raw = raw)
            if (sub.isNotEmpty()) T(sub, 12.5f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1, raw = true)
        }
        if (on) T("✓", 15f, 600, p.ac)
    }
}

/** „Mehr“ an einem Video. */
@Composable
fun ItemMenu(x: Item) {
    val p = pal
    val ctx = LocalContext.current
    val close = { Store.more = null }
    var pick by remember { mutableStateOf(false) }
    LaunchedEffect(x.claim) { Lists.load() }
    Sheet(if (pick) tr("Zu Liste hinzufügen") else x.head, close) {
        if (pick) {
            Lists.all.filter { it.id != "later" }.forEach { l -> MenuRow(Icons.lines, "${l.title} (${l.n})", Lists.has(l.id, x), true) { Lists.toggle(l.id, x) } }
            var t by remember { mutableStateOf("") }
            val r = RoundedCornerShape(10.dp)
            Row(Modifier.fillMaxWidth().padding(8.dp), verticalAlignment = Alignment.CenterVertically) {
                BasicTextField(
                    t, { t = it.take(80) }, Modifier.weight(1f).clip(r).background(p.soft).border(1.dp, p.bd, r).padding(12.dp, 11.dp), textStyle = look(15f, 400, p.fg), singleLine = true,
                    cursorBrush = SolidColor(p.ac),
                    decorationBox = { inner ->
                        Box {
                            if (t.isEmpty()) T("Neue Liste …", 15f, 400, p.mut)
                            inner()
                        }
                    },
                )
                T("Anlegen", 14f, 500, modifier = Modifier.tap { if (t.isNotBlank()) { Lists.create(t.trim(), x); t = "" } }.padding(12.dp, 10.dp))
            }
            MenuRow(Icons.left, "Zurück") { pick = false }
            return@Sheet
        }
        // In der Rasteransicht hat die Kachel keinen Knopf dafür
        val load = Loads.of[x.sd]
        if (load != null && !load.end && !load.bad) MenuRow(if (load.hold) Icons.load else Icons.pause, if (load.hold) Loads.on else Loads.stop, raw = true) {
            close()
            if (load.hold) Loads.go(x) else Loads.pause(x.sd)
        }
        MenuRow(Icons.repost, "Auf meiner Seite empfehlen", x.claim in Lists.picks) { Lists.pick(x) }
        if (x.sd.isNotEmpty()) MenuRow(Icons.repost, "Reposten (LBRY-Netz) …") {
            close()
            Pay.repost(x)
        }
        MenuRow(Icons.later, "Später ansehen", Lists.has("later", x)) { Lists.toggle("later", x) }
        MenuRow(Icons.add, "Zu Liste hinzufügen …") { pick = true }
        if (x.sd.isNotEmpty()) {
            val on = Lib.all.any { it.sd == x.sd && it.pin }
            MenuRow(Icons.shield + Icons.hook, if (on) "Langfristig gesichert" else "Langfristig sichern", on) {
                close()
                if (on) Pins.drop(x.sd) else Pins.from(x)
            }
        }
        MenuRow(Icons.out, "Teilen") {
            close()
            share(ctx, x)
        }
        if (Acc.mine(x.channelId)) MenuRow(Icons.bin, "Aus dem Netz löschen …") {
            close()
            Gone.open(x)
        }
        MenuRow(Icons.msg, "Diskussion im Feed") {
            close()
            openArea("feed")
            Posts.thread(x)
        }
        if (x.channelId.isNotEmpty()) MenuRow(Icons.search, "Wer hat das noch?") { close(); Who.item = x }
        MenuRow(Icons.lines, "Meine Listen öffnen") { close(); Lists.at = ""; Lists.show = true }
    }
}

/** „Mehr“ an einem Kanal: alle Videos laden. Läuft als Auftrag auf dem Node. */
@Composable
fun ChannelMenu(id: String, name: String, close: () -> Unit) {
    val p = pal
    val g by produceState<JSONObject?>(null) {
        value = try {
            Api.get("/api/getall")
        } catch (e: Exception) {
            JSONObject()
        }
    }
    var sure by remember { mutableStateOf(false) }
    LaunchedEffect(id) { Pins.pull(0) }
    Sheet(if (sure) tr("Alle Videos laden?") else name, close) {
        val run = g?.optBoolean("running") == true
        if (sure) {
            T("Der Node lädt alle Videos dieses Kanals nacheinander im Hintergrund. Du kannst es jederzeit anhalten. Sie gelten als normale Videos. Sollen sie für immer bleiben, nimm „Ganzen Kanal sichern“.", 14f, 400, modifier = Modifier.padding(8.dp, 4.dp, 8.dp, 10.dp), lh = 20f)
            MenuRow(Icons.load, "Jetzt starten") {
                Store.scope.launch {
                    try {
                        val j = Api.post("/api/getall/start?id=$id&name=" + Api.enc(name))
                        if (!j.optBoolean("ok")) Store.say(j.optString("error", "Fehler"))
                    } catch (e: Exception) {
                        Store.say("nicht erreichbar")
                    }
                }
                close()
            }
            MenuRow(Icons.left, "Abbrechen") { sure = false }
            return@Sheet
        }
        when {
            run && g?.optString("id") == id -> {
                T(tr("Lade alle Videos:") + " ${g?.optInt("done")} " + tr("geladen"), 14f, 400, p.mut, Modifier.padding(8.dp, 0.dp, 8.dp, 8.dp))
                MenuRow(Icons.stop, "Laden anhalten") {
                    Store.scope.launch {
                        try {
                            Api.post("/api/getall/stop")
                        } catch (e: Exception) {
                        }
                    }
                    close()
                }
            }
            run -> T("Es läuft schon ein Auftrag für einen anderen Kanal.", 14f, 400, p.mut, Modifier.padding(8.dp, 4.dp, 8.dp, 8.dp))
            // Wird der Kanal gesichert, lädt der Node ohnehin alles daraus
            id !in Pins.chans -> MenuRow(Icons.load, "Alle Videos laden …", sub = tr("Einmal, als normale Videos")) { sure = true }
        }
        val c = Pins.known[id]
        if (id in Pins.chans) MenuRow(Icons.shield + Icons.hook, "Kanal nicht mehr sichern", sub = if (c != null && c.count > 0) tr("Wird gesichert") + ": ${nf(c.have)} " + tr("von") + " ${nf(c.count)}" else "") {
            close()
            Pins.dropChan(id)
        } else MenuRow(Icons.shield + Icons.hook, tr("Ganzen Kanal sichern") + " …", raw = true, sub = tr("Dauerhaft, mit Artikeln und allem Neuen")) {
            close()
            Pins.ask = Pins.Ask(id, name) {}
        }
        MenuRow(Icons.left, "Schließen", act = close)
    }
}
