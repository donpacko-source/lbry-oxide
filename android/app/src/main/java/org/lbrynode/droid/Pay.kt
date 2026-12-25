package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/** Kaufen und Reposten im LBRY-Netz: Angaben, Kosten prüfen, Passwort, senden. */
object Pay {
    var item by mutableStateOf<Item?>(null)
        private set
    var buy = false
        private set
    private var then: (() -> Unit)? = null
    private var bought: Set<String>? = null

    /** Repost: Kanal, Name in der Adresse und Einsatz */
    var ch by mutableStateOf("")
    var name by mutableStateOf("")
    var bid by mutableStateOf("0.001")
    var fee by mutableStateOf<JSONObject?>(null)
        private set
    var quote by mutableStateOf<JSONObject?>(null)
        private set
    var pw by mutableStateOf("")
    var msg by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set
    var sent by mutableStateOf("")
        private set

    fun close() {
        if (busy) return
        item = null
        then = null
        quote = null
        pw = ""
        msg = ""
    }

    fun dirty() {
        quote = null
        pw = ""
        msg = ""
    }

    private fun start(x: Item, b: Boolean, t: (() -> Unit)?) {
        buy = b
        then = t
        sent = ""
        fee = null
        dirty()
        item = x
        if (b) work {
            // Der Preis steht im Eintrag
            fee = Api.get("/api/claims?ids=" + x.claim).list("items").firstOrNull()?.optJSONObject("fee")
        }
    }

    fun repost(x: Item) {
        ch = (Acc.channel ?: Acc.chans.firstOrNull())?.name.orEmpty()
        name = x.name
        bid = "0.001"
        start(x, false, null)
        if (Acc.chans.isEmpty()) msg = "Zum Reposten brauchst du einen eigenen Kanal."
    }

    /** Kostet der Eintrag etwas und ist er weder gekauft, eigen noch schon hier? Dann erst kaufen. Liefert true, wenn etwas gefragt wird. */
    fun gate(x: Item, t: () -> Unit): Boolean {
        if (!x.fee || x.local || Acc.mine(x.channelId) || Lib.all.any { it.sd == x.sd && it.complete }) return false
        val b = bought
        if (b != null) {
            if (x.claim in b) return false
            start(x, true, t)
            return true
        }
        work {
            try {
                val j = Api.get("/api/buys", 10_000)
                if (j.optBoolean("ok")) bought = j.list("buys").map { it.optString("claim_id") }.toSet()
            } catch (e: Exception) {
            }
            if (x.claim in bought.orEmpty()) t() else start(x, true, t)
        }
        return true
    }

    fun next() {
        val t = then
        close()
        t?.invoke()
    }

    fun more(): Boolean = then != null

    private fun body(x: Item) = if (buy) JSONObject().put("claim_id", x.claim).put("name", x.name)
    else JSONObject().put("claim_id", x.claim).put("channel", ch).put("name", name.trim()).put("bid", bid.trim().replace(',', '.'))

    fun go() {
        val x = item ?: return
        val q = quote
        val api = if (buy) "/api/buy/" else "/api/repost/"
        if (busy) return
        if (q != null && pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return
        }
        busy = true
        msg = if (q == null) "prüfe …" else "signiere und sende …"
        work {
            try {
                if (q == null) {
                    val j = ask(api + "preview", body(x))
                    if (j.optBoolean("ok")) {
                        quote = j
                        msg = ""
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } else {
                    val j = ask(api + "send", body(x).put("pw", pw).put("expect_amount", q.optLong("amount")).put("expect_fee", q.optLong("fee")))
                    pw = ""
                    if (j.optBoolean("ok")) {
                        sent = j.optString("txid")
                        quote = null
                        msg = ""
                        if (buy) bought = bought.orEmpty() + x.claim else Own.touched()
                        Wal.fresh()
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                }
            } catch (e: Exception) {
                msg = if (q == null) "nicht erreichbar" else LOST
            } finally {
                busy = false
            }
        }
    }
}

@Composable
fun PayDialog(x: Item) {
    val p = pal
    val y = Pay
    val r = RoundedCornerShape(16.dp)
    BackHandler { y.close() }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { y.close() }, Alignment.Center) {
        Column(Modifier.padding(20.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.verticalScroll(rememberScrollState()).padding(16.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                T(if (y.buy) "Beitrag kaufen" else "Im LBRY-Netz reposten", 16f, 600, modifier = Modifier.weight(1f))
                Btn("Schließen") { y.close() }
            }
            T(x.head + if (y.fee != null) " · " + price(y.fee) else "", 13.5f, 400, p.mut, lh = 19f, raw = true)
            if (y.sent.isNotEmpty()) {
                Sent("Gesendet. Transaktion", y.sent)
                if (y.more()) Btn("Weiter", Modifier.padding(top = 6.dp), main = true) { y.next() }
            } else {
                val f = Modifier.padding(top = 8.dp).fillMaxWidth()
                if (!y.buy && Acc.chans.isNotEmpty()) {
                    Select(Acc.chans.map { it.name to it.name }, y.ch, f, raw = true) { y.ch = it; y.dirty() }
                    Field(y.name, "Name in der Adresse", f) { y.name = it; y.dirty() }
                    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Field(y.bid, "0.001", Modifier.width(110.dp), number = true) { y.bid = it; y.dirty() }
                        T("LBC Einsatz", 13.5f, 400, p.mut, Modifier.padding(start = 10.dp))
                    }
                }
                y.quote?.let { q ->
                    Column(Modifier.padding(top = 10.dp)) {
                        if (y.buy) {
                            val c = q.optJSONObject("price")
                            Say("Preis", price(c), true)
                            if (c != null && c.optString("cur") != "LBC") Say("In LBC zum aktuellen Kurs", f8(q.optLong("amount")), true)
                            Say("Empfänger", q.optString("to"), true)
                        } else {
                            Say("Adresse", q.optString("url"), true)
                            Say("Einsatz", f8(q.optLong("amount")), true)
                        }
                        Say("Gebühr", f8(q.optLong("fee")), true)
                        Say("Gesamt", f8(q.optLong("amount") + q.optLong("fee")), true)
                    }
                    PwField(y.pw, { y.pw = it }, "Passwort zur Bestätigung", f) { y.go() }
                }
                if (y.buy || Acc.chans.isNotEmpty()) Btn(if (y.quote == null) "Kosten prüfen" else if (y.buy) "Jetzt kaufen" else "Jetzt reposten", Modifier.padding(top = 10.dp), main = true, live = !y.busy) { y.go() }
                if (y.msg.isNotEmpty()) Hint(y.msg, Modifier.padding(top = 4.dp))
            }
            Hint(
                if (y.buy) "Der Betrag geht direkt an den Anbieter und lässt sich nicht zurückholen. Der Kauf steht öffentlich auf der Blockchain."
                else "Der Repost erscheint in deinem Kanal, auch auf Odysee und in LBRY Desktop. Der Einsatz bleibt deins: Du bekommst ihn zurück, wenn du den Repost unter „Meine Inhalte“ löschst.",
                Modifier.padding(top = 12.dp),
            )
        }
    }
}

/** Eintrag des eigenen Kanals aus dem Netz löschen, aus dem Menü eines Videos heraus. */
object Gone {
    var item by mutableStateOf<Item?>(null)
    var msg by mutableStateOf("")

    fun open(x: Item) {
        item = x
        msg = "lade …"
        work {
            msg = try {
                val c = (Own.list + Own.reposts).firstOrNull { it.claim == x.claim && !it.waits } ?: Own.all(true).firstOrNull { it.claim == x.claim }
                if (c == null) "Der Eintrag steht nicht in deiner Wallet oder ist noch nicht bestätigt." else {
                    Del.start(c)
                    ""
                }
            } catch (e: Exception) {
                if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
            }
        }
    }
}

@Composable
fun GoneDialog() {
    val p = pal
    val r = RoundedCornerShape(16.dp)
    val close = { if (!Del.busy) Gone.item = null }
    BackHandler { close() }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { close() }, Alignment.Center) {
        Column(Modifier.padding(20.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.padding(16.dp)) {
            if (Gone.msg.isNotEmpty()) Hint(Gone.msg) else DelBody { close() }
            if (Gone.msg.isNotEmpty() || Del.quote == null) Btn("Schließen", Modifier.padding(top = 6.dp)) { close() }
        }
    }
}
