package org.lbrynode.droid

import android.content.Context
import android.net.Uri
import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.abs
import kotlin.math.ceil

/** Stand der Wallet. Alles Rechnen und Unterschreiben macht der Node, hier wird nur angezeigt und gefragt. */
object Wal {
    var st by mutableStateOf(JSONObject())
        private set
    var tab by mutableStateOf("ov")

    /** Guthaben und Adressen */
    var view by mutableStateOf<JSONObject?>(null)
        private set
    var vmsg by mutableStateOf("")
        private set
    var hist by mutableStateOf<List<JSONObject>?>(null)
        private set
    var hmsg by mutableStateOf("")
        private set
    var sent by mutableStateOf<List<JSONObject>>(emptyList())
        private set
    var spv by mutableStateOf<JSONObject?>(null)
        private set

    /** Die zwölf Wörter, nur direkt nach dem Anlegen und nur, bis man sie bestätigt hat */
    var words by mutableStateOf<List<String>>(emptyList())

    /** Gebundene Unterstützungen, erst auf Wunsch geladen. back: die, die gerade zurückgeholt wird */
    var sup by mutableStateOf<List<JSONObject>>(emptyList())
        private set
    var smsg by mutableStateOf("")
        private set
    var back by mutableStateOf<JSONObject?>(null)

    fun supports() = work {
        smsg = "lade …"
        smsg = try {
            val j = Api.get("/api/supports", 120_000)
            if (j.optBoolean("ok")) {
                sup = j.list("supports")
                if (sup.isEmpty()) "keine gefunden" else ""
            } else j.optString("error").ifEmpty { "Fehler" }
        } catch (e: Exception) {
            "nicht erreichbar"
        }
    }

    /** Offenes Fenster: key (Datei oder Schlüssel) oder find (Kanäle suchen) */
    var dlg by mutableStateOf("")
    private var shown = ""

    /** Wann der Node wieder nach dem Guthaben sieht, solange die Seite offen ist: Eine Einzahlung muss erscheinen, ohne dass man die App neu startet */
    private var next = 0L

    /** Ein weiteres Wallet anlegen: dieselben Formulare wie beim ersten, das bisherige bleibt unberührt */
    var more by mutableStateOf(false)

    val exists: Boolean get() = st.optBoolean("exists")
    val open: Boolean get() = st.optBoolean("unlocked")
    fun tx(id: String) = st.optString("explorer").ifEmpty { "https://explorer.lbry.com" } + "/tx/" + Api.enc(id)
    fun adr(a: String) = st.optString("explorer").ifEmpty { "https://explorer.lbry.com" } + "/address/" + Api.enc(a)

    suspend fun pull(again: Boolean = false) {
        val j = Api.get("/api/wallet/state", 8_000)
        if (!j.optBoolean("ok")) return
        val had = exists
        st = j
        if (had != exists) Acc.pull()
        if (!exists || words.isNotEmpty()) return
        spv = Api.get("/api/spv", 8_000)
        val x = j.optString("xpub")
        if (x.isEmpty()) return
        if (x == shown && !again) {
            if (SystemClock.elapsedRealtime() >= next) work { money(x, true) }
            return
        }
        if (x != shown) {
            view = null
            hist = null
        }
        shown = x
        work { money(x) }
        history()
        work { sent = Api.get("/api/wallet/sent").list("sent") }
    }

    private fun seen(v: JSONObject?) = listOf("confirmed", "unconfirmed", "next_receive", "addresses").map { v?.opt(it)?.toString() }

    /** `still`: nebenher nachsehen. Jede Abfrage geht an einen öffentlichen Server, bei vielen Adressen deshalb seltener */
    private suspend fun money(x: String, still: Boolean = false) {
        next = Long.MAX_VALUE
        if (!still) vmsg = "frage Server … (kann eine halbe Minute dauern)"
        var secs = 30
        val bad = try {
            val j = Api.get("/api/wallet/view?xpub=" + Api.enc(x), 120_000)
            if (j.optBoolean("ok")) {
                secs = (j.optInt("scanned") / 4).coerceIn(30, 600)
                if (x == shown) {
                    val new = seen(j) != seen(view)
                    view = j
                    if (still && new) history(top = true)
                }
                ""
            } else j.optString("error").ifEmpty { "Fehler" }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            secs = 10
            "nicht erreichbar"
        }
        // Inzwischen auf ein anderes Wallet umgeschaltet: Dort läuft schon die eigene Abfrage
        if (x == shown) {
            vmsg = bad
            next = SystemClock.elapsedRealtime() + secs * 1000L
        }
    }

    /** Zahlungen insgesamt. Der Node gibt immer 100 auf einmal her */
    var total by mutableIntStateOf(0)
        private set
    private var hbusy = ""
    private var late = false

    private suspend fun page(xpub: String, from: Int): JSONObject {
        val j = Api.get("/api/wallet/history?xpub=" + Api.enc(xpub) + "&from=$from", 120_000)
        if (!j.optBoolean("ok")) throw IllegalStateException(j.optString("error").ifEmpty { "Fehler" })
        return j
    }

    /** `f` bekommt den öffentlichen Schlüssel des Kontos, für das gerade geladen wird */
    private fun pays(f: suspend (String) -> Unit) = work {
        val x = st.optString("xpub")
        if (x.isEmpty() || hbusy == x) return@work
        hbusy = x
        val bad = try {
            f(x)
            ""
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: IllegalStateException) {
            e.message ?: "Fehler"
        } catch (e: Exception) {
            "nicht erreichbar"
        }
        // Inzwischen auf ein anderes Konto umgeschaltet: Dort läuft schon die eigene Abfrage
        if (hbusy == x) {
            hbusy = ""
            hmsg = bad
            if (late) history(top = true)
        }
    }

    /** Von vorn, mit `more` ältere dazu, mit `top` nur Neues oben dazu: Was schon geladen ist, bleibt stehen */
    fun history(more: Boolean = false, top: Boolean = false) {
        // Lädt gerade etwas, kommt das Neue gleich danach
        late = top && hbusy.isNotEmpty()
        if (!late) load(more, top)
    }

    private fun load(more: Boolean, top: Boolean) = pays { x ->
        if (!top) hmsg = "lade … (kann etwas dauern)"
        val old = if (more || top) hist ?: emptyList() else emptyList()
        val j = page(x, if (top) 0 else old.size)
        if (x != st.optString("xpub")) return@pays
        total = j.optInt("total")
        val new = j.list("items")
        val ids = new.map { it.optString("txid") }.toSet()
        // Kam zwischendurch eine neue Zahlung dazu, steht keine doppelt da
        hist = if (!top) (old + new).distinctBy { it.optString("txid") } else old.filter { it.optString("txid") !in ids }.let { if (it.size < old.size) new + it else new }
    }

    /** Alle Zahlungen als Tabelle, die älteste zuerst, mit dem freien Guthaben danach */
    fun table(c: android.content.Context) = pays { xpub ->
        val l = ArrayList<JSONObject>()
        var n = 1
        while (l.size < n) {
            hmsg = tr("hole alle Zahlungen") + " …" + if (l.isEmpty()) "" else " ${l.size} " + tr("von") + " $n"
            val j = page(xpub, l.size)
            n = j.optInt("total")
            if (!l.addAll(j.list("items"))) break
        }
        // Im selben Block zuerst, was hereinkommt, sonst sähe das Guthaben dazwischen negativ aus
        val rows = l.distinctBy { it.optString("txid") }.sortedWith(compareBy({ it.optLong("height").let { h -> if (h > 0) h else Long.MAX_VALUE } }, { -it.optLong("net") }))
        // Trennzeichen und Komma so, wie Excel und LibreOffice sie in der Sprache erwarten
        val g = german
        // Namen kommen von anderen: Was wie eine Formel aussieht, soll Text bleiben
        val q = { s: String -> "\"" + (if (Regex("^([=+-]|@.*[(|!])").containsMatchIn(s)) "'" else "") + s.replace("\"", "\"\"") + "\"" }
        val z = { v: Long -> (if (v < 0) "-" else "") + "${Math.abs(v) / 100_000_000}" + (if (g) "," else ".") + "%08d".format(java.util.Locale.ROOT, Math.abs(v) % 100_000_000) }
        val head = if (g) listOf("Datum", "Uhrzeit", "Art", "Betrag (LBC)", "Gebühr (LBC)", "Gebundenes Trinkgeld (LBC)", "Freies Guthaben danach (LBC)", "Eintrag", "Claim-ID", "Block", "Transaktion")
        else listOf("Date", "Time", "Type", "Amount (LBC)", "Fee (LBC)", "Tied tip (LBC)", "Free balance afterwards (LBC)", "Entry", "Claim ID", "Block", "Transaction")
        val day = java.text.SimpleDateFormat("yyyy-MM-dd", java.util.Locale.ROOT)
        val clock = java.text.SimpleDateFormat("HH:mm:ss", java.util.Locale.ROOT)
        var free = 0L
        val s = StringBuilder("\uFEFF")
        val line = { x: List<String> -> s.append(x.joinToString(if (g) ";" else ",")).append("\r\n") }
        line(head.map(q))
        rows.forEach { x ->
            val net = x.optLong("net")
            free += net
            val d = x.optLong("time").takeIf { it > 0 }?.let { java.util.Date(it * 1000) }
            line(
                listOf(
                    d?.let { day.format(it) } ?: "", d?.let { clock.format(it) } ?: "", q(payKind(x.optString("kind"))), z(net), if (!x.isNull("fee") && net < 0) z(x.optLong("fee")) else "",
                    x.optLong("tip").let { if (it > 0) z(it) else "" }, z(free), q(x.optString("name")), x.optString("claim"), x.optLong("height").let { if (it > 0) "$it" else "" }, x.optString("txid"),
                ),
            )
        }
        saveText(c, (if (g) "lbc-zahlungen-" else "lbc-payments-") + day.format(java.util.Date()) + ".csv", s.toString())
    }

    /** Art einer Zahlung, der Node nennt sie auf Deutsch */
    fun payKind(k: String) = if (german) k else mapOf(
        "Empfangen" to "Received", "Gesendet" to "Sent", "Verkauf" to "Sale", "Kauf" to "Purchase", "Trinkgeld" to "Tip", "Zurückgeholt" to "Taken back", "Intern" to "Internal", "Claim-Update" to "Claim update",
    )[k] ?: k

    /** Nach einer Zahlung oder einem Wechsel alles neu holen */
    fun fresh() = work { pull(true) }

    fun gone() {
        swap()
        words = emptyList()
    }

    /** Anderes Wallet: Guthaben und Verlauf gehören nicht mehr hierher. Die zwölf Wörter eines gerade angelegten bleiben stehen */
    fun swap() {
        view = null
        hist = null
        sent = emptyList()
        sup = emptyList()
        smsg = ""
        shown = ""
        back = null
        tab = "ov"
    }

    /** Antwort der Kanalsuche in einem Satz */
    fun found(j: JSONObject): String {
        if (!j.optBoolean("ok")) return tr(j.optString("error").ifEmpty { "Fehler" })
        fun names(k: String) = j.optJSONArray(k)?.let { a -> (0 until a.length()).joinToString(", ") { a.optString(it) } } ?: ""
        val l = ArrayList<String>()
        names("added").let { if (it.isNotEmpty()) l.add(tr("Gefunden") + ": " + it) }
        names("missing").let { if (it.isNotEmpty()) l.add(tr("Schlüssel fehlt") + ": " + it + ". " + tr("Dafür brauchst du die alte Wallet-Datei.")) }
        names("confirmed").let { if (it.isNotEmpty()) l.add(tr("Schon da und bestätigt") + ": " + it) }
        if (l.isEmpty()) l.add(tr(if (j.optInt("known") > 0 || j.optBoolean("known")) "Alle Kanäle sind schon da." else "In dieser Wallet wurde kein Kanal gefunden."))
        return l.joinToString(" · ")
    }

    suspend fun find(): String = try {
        val j = Api.post("/api/wallet/channels/find")
        Acc.pull()
        found(j)
    } catch (e: Exception) {
        tr("nicht erreichbar")
    }

    /** Wallet-Datei lesen. Nur die Konten gehen an den Node, die Einstellungen der alten App bleiben draußen. */
    suspend fun file(c: Context, u: Uri): String = withContext(Dispatchers.IO) {
        val t = c.contentResolver.openInputStream(u)?.use { s ->
            val b = s.readNBytesMax(16 shl 20)
            String(b)
        } ?: ""
        try {
            JSONObject().put("accounts", JSONObject(t).optJSONArray("accounts") ?: JSONArray()).toString()
        } catch (e: Exception) {
            t
        }
    }

    private fun java.io.InputStream.readNBytesMax(n: Int): ByteArray {
        val o = java.io.ByteArrayOutputStream()
        val b = ByteArray(65536)
        while (o.size() < n) {
            val k = read(b)
            if (k < 0) break
            o.write(b, 0, k)
        }
        return o.toByteArray()
    }
}

/** Betrag mit allen acht Stellen */
fun f8(n: Long): String = (if (n < 0) "-" else "") + abs(n).let { String.format(java.util.Locale.US, "%d.%08d LBC", it / 100_000_000, it % 100_000_000) }

/** Text aus Teilen, jeder zweite Teil fett. Jeder Teil wird einzeln übersetzt, so wie auf der Webseite. */
@Composable
fun Bolds(vararg part: String, modifier: Modifier = Modifier, size: Float = 14f, c: Color = pal.fg) = BasicText(
    buildAnnotatedString {
        part.forEachIndexed { i, s ->
            val t = (if (s.startsWith(" ")) " " else "") + tr(s.trim()) + if (s.endsWith(" ")) " " else ""
            if (i % 2 == 1) withStyle(SpanStyle(fontWeight = FontWeight.W700)) { append(t) } else append(t)
        }
    },
    modifier, style = look(size, 400, c, lh = size * 1.45f),
)

/** Eingabe für Wörter, Schlüssel und Adressen: ohne Vorschläge und ohne dass die Tastatur etwas lernt. */
@Composable
fun PlainField(v: String, hint: String, modifier: Modifier = Modifier, lines: Int = 1, set: (String) -> Unit) {
    val p = pal
    val r = RoundedCornerShape(12.dp)
    BasicTextField(
        v, set, modifier.fillMaxWidth().heightIn(min = if (lines > 1) (lines * 24 + 10).dp else 0.dp).clip(r).background(p.soft).border(1.dp, p.bd, r).padding(13.dp, 12.dp),
        textStyle = look(15f, 400, p.fg, lh = if (lines > 1) 21f else 0f), singleLine = lines == 1, maxLines = if (lines > 1) 8 else 1, cursorBrush = SolidColor(p.ac),
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.None, false, KeyboardType.Password, if (lines > 1) ImeAction.Default else ImeAction.Done),
        decorationBox = { inner ->
            Box {
                if (v.isEmpty()) T(hint, 15f, 400, p.mut, lh = if (lines > 1) 21f else 0f, max = if (lines > 1) 6 else 1, coin = false)
                inner()
            }
        },
    )
}

@Composable
private fun Framed(s: String, on: () -> Unit) {
    val r = RoundedCornerShape(10.dp)
    T(s, 14f, 400, pal.mut, Modifier.clip(r).border(1.dp, pal.bd, r).tap(on).padding(12.dp, 11.dp))
}

@Composable
fun Mono(s: String, size: Float = 14f, modifier: Modifier = Modifier, c: Color = pal.fg) =
    BasicText(s, modifier, style = TextStyle(color = c, fontSize = size.sp, lineHeight = (size * 1.4f).sp, fontFamily = FontFamily.Monospace))

@Composable
fun WalletScreen() {
    Poll(10_000, Wal.words.isEmpty()) {
        Wal.pull()
        Acc.pull()
    }
    BackHandler { if (Wal.more) Wal.more = false else if (Wal.tab != "ov") Wal.tab = "ov" else openArea("abos") }
    Box(Modifier.fillMaxSize()) {
        Body()
        if (Wal.exists && Wal.words.isEmpty()) TradeSheet()
    }
}

@Composable
private fun Body() {
    Page {
        when {
            Wal.words.isNotEmpty() -> Words()
            Wal.st.length() == 0 -> T("lade …", 14f, 400, pal.mut, Modifier.padding(top = 12.dp))
            Wal.exists && Wal.more -> {
                Sec("Weiteres Wallet", 8.dp)
                T("Dein bisheriges Wallet bleibt, wie es ist. Das neue bekommt ein eigenes Passwort, eigenes Guthaben und eigene Kanäle. Danach ist es aktiv, umschalten kannst du oben am Namen.", 14f, 400, lh = 20.5f)
                Btn("Abbrechen", Modifier.padding(top = 6.dp)) { Wal.more = false }
                Line(12.dp)
                Create()
                Line(20.dp)
                Restore()
            }
            !Wal.exists -> {
                Create()
                Line(20.dp)
                Restore()
                Chain()
                Look1()
            }
            else -> {
                Tabs(
                    listOf("ov" to "Übersicht", "send" to "Senden", "recv" to "Empfangen", "hist" to "Verlauf", "trade" to "Handel", "more" to "Mehr"), Wal.tab,
                ) { Wal.tab = it }
                when (Wal.tab) {
                    "send" -> {
                        State(false)
                        Send()
                    }
                    "recv" -> Receive()
                    "hist" -> History()
                    "trade" -> TradePage()
                    "more" -> {
                        State(false)
                        Chain()
                        Safe()
                        Look1()
                        Remove()
                    }
                    else -> {
                        Find()
                        Sec("Dein Wallet")
                        State(true)
                        Wallets()
                        Supports()
                    }
                }
            }
        }
    }
}

/** Fenster der Wallet, sie liegen über der ganzen App. */
@Composable
fun WalletLayer() {
    if (Wal.dlg == "key") KeyDialog()
    if (Wal.dlg == "find") FindDialog()
    Wal.back?.let { UnDialog(it) }
    PwDialog()
}

/* ---- Anlegen und wiederherstellen ---- */

@Composable
private fun ColumnScope.Create() {
    var a by remember { mutableStateOf("") }
    var b by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    Sec("Neues Wallet anlegen", 8.dp)
    Bolds(
        "Ein kleines Wallet für den Betrieb dieses Nodes. Die Wörter werden hier auf dem Server erzeugt und mit deinem Passwort verschlüsselt gespeichert. Lege ", "nur Kleingeld",
        " darauf, nie dein Haupt-Guthaben.",
    )
    val go: () -> Unit = {
        if (busy) Unit else if (a.length < 12) msg = "Mindestens 12 Zeichen" else if (a != b) msg = "Die Passwörter sind nicht gleich" else {
            busy = true
            msg = "erzeuge … (dauert einen Moment)"
            work {
                try {
                    val j = Api.post("/api/wallet/create", JSONObject().put("pw", a).also { if (Wal.more) it.put("more", 1) }.toString())
                    if (j.optBoolean("ok")) {
                        a = ""
                        b = ""
                        msg = ""
                        Wal.words = j.optString("phrase").split(' ').filter { it.isNotEmpty() }
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    val w = Modifier.padding(top = 8.dp).fillMaxWidth()
    PwField(a, { a = it }, "Passwort (mindestens 12 Zeichen)", w) { }
    PwField(b, { b = it }, "Passwort wiederholen", w, go)
    Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Wallet anlegen", main = true, live = !busy, on = go)
        if (msg.isNotEmpty()) Hint(msg, Modifier.padding(start = 12.dp))
    }
}

/** Die zwölf Wörter, ein einziges Mal. */
@Composable
private fun ColumnScope.Words() {
    var ok by remember { mutableStateOf(false) }
    BackHandler { }
    Sec("Deine Wörter – jetzt aufschreiben", 8.dp)
    T("Diese 12 Wörter sind der einzige Weg, dein Wallet wiederherzustellen. Schreib sie auf Papier, in dieser Reihenfolge. Sie werden dir nur dieses eine Mal gezeigt. Wer sie kennt, hat das Geld.", 14f, 400, lh = 20.5f)
    Column(Modifier.padding(vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Wal.words.chunked(2).forEachIndexed { i, l ->
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                l.forEachIndexed { k, s -> Mono("${i * 2 + k + 1}. $s", 15f, Modifier.weight(1f).clip(RoundedCornerShape(8.dp)).background(pal.soft).padding(9.dp, 8.dp)) }
            }
        }
    }
    Tick(ok, "Ich habe die Wörter auf Papier notiert") { ok = it }
    Btn("Weiter", main = true, live = ok) {
        Wal.words = emptyList()
        Wal.more = false
        work { Acc.pull() }
        Wal.fresh()
    }
}

@Composable
private fun ColumnScope.Restore() {
    val ctx = LocalContext.current
    var open by remember { mutableStateOf(false) }
    var file by remember { mutableStateOf<Uri?>(null) }
    var src by remember { mutableStateOf("") }
    var old by remember { mutableStateOf("") }
    var a by remember { mutableStateOf("") }
    var b by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val clear = {
        file = null
        src = ""
        old = ""
        a = ""
        b = ""
    }
    if (!open) return Btn("Ich habe schon ein Wallet – wiederherstellen", Modifier.padding(top = 8.dp)) { open = true }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { if (it != null) file = it }
    Sec("Altes Wallet wiederherstellen")
    Bolds(
        "Für alle, die schon ein LBRY-Wallet haben (z. B. aus der LBRY-Desktop-App): Füge die ", "12 Wörter", " ein oder den Inhalt deiner ", "Wallet-Datei",
        " (default_wallet). Du bekommst dieselben Adressen und dasselbe Guthaben. Danach sucht der Node deine Kanäle.",
    )
    Hint("Ältere Kanäle brauchen die Wallet-Datei: ihr Schlüssel steckt nicht in den Wörtern. Gib die Datei nie weiter, die Kanal-Schlüssel stehen darin unverschlüsselt.", Modifier.padding(top = 6.dp))
    PickRow(file, Modifier.padding(top = 8.dp)) { pick.launch("*/*") }
    PlainField(src, "12 Wörter, durch Leerzeichen getrennt – oder Inhalt der Wallet-Datei", Modifier.padding(top = 8.dp), 4) { src = it }
    val go: () -> Unit = {
        if (busy) Unit else if (file == null && src.isBlank()) msg = "Bitte Wörter oder Dateiinhalt einfügen" else if (a.length < 12) msg = "Passwort: mindestens 12 Zeichen"
        else if (a != b) msg = "Die Passwörter sind nicht gleich" else {
            busy = true
            msg = "stelle her … (dauert einen Moment)"
            work {
                try {
                    val t = file?.let { Wal.file(ctx, it) } ?: src
                    val j = Api.post("/api/wallet/restore", JSONObject().put("pw", a).put("src", t).put("oldpw", old).also { if (Wal.more) it.put("more", 1) }.toString())
                    if (j.optBoolean("ok")) {
                        clear()
                        msg = "suche Kanäle …"
                        val n = j.optJSONArray("notes")
                        val add = (0 until (n?.length() ?: 0)).joinToString("") { " · " + tr(n!!.optString(it)) }
                        Store.say(tr("Wallet übernommen.") + " " + Wal.find() + add)
                        Wal.more = false
                        Wal.pull(true)
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    val w = Modifier.padding(top = 8.dp).fillMaxWidth()
    PwField(old, { old = it }, "Passwort der alten Wallet (nur wenn sie verschlüsselt ist)", w) { }
    PwField(a, { a = it }, "Neues Passwort für diesen Node (mindestens 12 Zeichen)", w) { }
    PwField(b, { b = it }, "Passwort wiederholen", w, go)
    Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Wiederherstellen", main = true, live = !busy, on = go)
        Btn("Abbrechen", Modifier.padding(start = 10.dp)) {
            clear()
            msg = ""
            open = false
        }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 4.dp))
}

@Composable
private fun PickRow(u: Uri?, modifier: Modifier = Modifier, pick: () -> Unit) = Row(modifier, verticalAlignment = Alignment.CenterVertically) {
    Framed("Datei wählen", pick)
    T(if (u == null) tr("Keine Datei gewählt") else u.lastPathSegment?.substringAfterLast('/')?.substringAfterLast(':') ?: "✓", 13f, 400, pal.mut, Modifier.padding(start = 12.dp), max = 1, raw = true)
}

/* ---- Übersicht ---- */

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Find() = FlowRow(Modifier.padding(top = 14.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
    Framed("Datei oder Schlüssel einlesen") { Wal.dlg = "key" }
    Framed("Meine Kanäle suchen") { Wal.dlg = "find" }
}

@Composable
private fun ColumnScope.State(full: Boolean) {
    val p = pal
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    Row(Modifier.padding(top = if (full) 2.dp else 24.dp), verticalAlignment = Alignment.CenterVertically) {
        T(
            if (Wal.open) "entsperrt" else "gesperrt", 12f, 600, if (!Wal.open) p.fg else if (p.dark) Color(0xff06110e) else Color.White,
            Modifier.clip(CircleShape).background(if (Wal.open) p.ac else p.soft).border(1.dp, if (Wal.open) Color.Transparent else p.bd, CircleShape).padding(10.dp, 4.dp),
        )
        val e = Wal.st.optDouble("expires", 0.0)
        if (full && Wal.open) T(
            if (e > 86400.0 * 365) tr("bleibt offen bis zum Neustart oder Sperren") else tr("sperrt automatisch in") + " ${ceil(e / 60).toInt()} min", 14f, 400, p.mut, Modifier.padding(start = 10.dp), raw = true,
        )
    }
    if (full) Wal.view?.let { v ->
        Card(Modifier.padding(top = 10.dp)) {
            T(f8(v.optLong("confirmed")), 17f, 600, raw = true)
            val u = v.optLong("unconfirmed")
            T(tr("Guthaben") + if (u != 0L) " (" + tr("unbestätigt") + " " + f8(u) + ")" else "", 14f, 400, p.mut, Modifier.padding(top = 6.dp), raw = true)
        }
    }
    val go: () -> Unit = {
        msg = "prüfe …"
        val s = pw
        pw = ""
        work {
            msg = Acc.unlock(s) ?: ""
            Wal.pull()
            Acc.pull()
        }
    }
    if (Wal.open) Btn("Wallet sperren", Modifier.padding(top = 4.dp)) {
        work {
            Api.post("/api/wallet/lock", "{}")
            Wal.pull()
            Acc.pull()
        }
    } else {
        PwField(pw, { pw = it }, "Passwort", Modifier.padding(top = 10.dp).fillMaxWidth(), go)
        Btn("Entsperren", Modifier.padding(top = 6.dp), main = true, on = go)
    }
    val s = msg.ifEmpty { if (full) Wal.vmsg else "" }
    if (s.isNotEmpty()) Hint(s, Modifier.padding(top = 4.dp))
    Line(16.dp)
}

/** Alle Wallets dieses Nodes: umbenennen, umschalten, ein weiteres dazu */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Wallets() {
    val p = pal
    var nr by remember { mutableIntStateOf(0) }
    var name by remember { mutableStateOf("") }
    Sec("Wallets auf diesem Node", 8.dp)
    Hint("Immer eins ist aktiv. Es bestimmt Guthaben, Kanäle und womit du zahlst.", Modifier.padding(bottom = 4.dp))
    Acc.wallets.forEach { w ->
        Column(Modifier.padding(vertical = 6.dp)) {
            val n = Item.clean(w.name)
            val save = {
                nr = 0
                work { Acc.rename(w, name) }
            }
            if (nr == w.nr) Field(name, n, Modifier.fillMaxWidth(), done = save) { name = it.take(40) } else {
                T(n, 15f, 600, lh = 20f, raw = true)
                T(
                    (listOf(tr(if (w.on) "aktiv" else if (w.open) "entsperrt" else "gesperrt")) + w.chans.map { Item.clean(it) }.filter { it != n }.joinToString(", ")).filter { it.isNotEmpty() }.joinToString(" · "),
                    13f, 400, p.mut, Modifier.padding(top = 2.dp), lh = 18f, raw = true,
                )
            }
            FlowRow {
                if (nr == w.nr) Btn("Speichern", c = p.fg, on = save) else {
                    Btn("Umbenennen") {
                        name = w.own
                        nr = w.nr
                    }
                    if (!w.on) Btn("Umschalten", c = p.fg) { Acc.switch(w) }
                }
            }
        }
        Line()
    }
    Btn("Weiteres Wallet hinzufügen", Modifier.padding(top = 6.dp)) { Wal.more = true }
    Line(16.dp)
}

@Composable
private fun ColumnScope.Supports() {
    Sec("Meine Unterstützungen")
    Hint("Beträge, die du als „Unterstützen“ an Videos oder Kanäle gebunden hast. Du kannst sie jederzeit zurückholen.")
    Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Laden") { Wal.supports() }
        if (Wal.smsg.isNotEmpty()) Hint(Wal.smsg, Modifier.padding(start = 10.dp))
    }
    Wal.sup.forEach { s ->
        Entry2(s.optString("name") + " · " + f8(s.optLong("value")), "Claim " + s.optString("claim_id").take(10) + "… · Block " + s.optLong("height")) {
            T("Zurückholen", 14f, 400, pal.mut, Modifier.tap { Wal.back = s }.padding(10.dp, 10.dp))
        }
    }
    Line(14.dp)
}

/** Support zurückholen: erst prüfen, dann mit Passwort senden. */
@Composable
private fun UnDialog(s: JSONObject) {
    val ctx = LocalContext.current
    var q by remember { mutableStateOf<JSONObject?>(null) }
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("prüfe Claim und Münzen … (kann etwas dauern)") }
    var done by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val id = { JSONObject().put("txid", s.optString("txid")).put("vout", s.optInt("vout")) }
    LaunchedEffect(Unit) {
        msg = try {
            val j = Api.post("/api/unsupport/preview", id().toString())
            if (j.optBoolean("ok")) {
                q = j
                ""
            } else j.optString("error").ifEmpty { "Fehler" }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            "nicht erreichbar"
        }
    }
    val go: () -> Unit = {
        val z = q
        if (z == null || busy) Unit else if (pw.isEmpty()) msg = "Bitte das Passwort eingeben" else {
            busy = true
            msg = "signiere und sende …"
            val b = id().put("pw", pw).put("expect_amount", z.optLong("amount")).put("expect_fee", z.optLong("fee")).toString()
            pw = ""
            work {
                try {
                    val j = Api.post("/api/unsupport/send", b)
                    if (j.optBoolean("ok")) {
                        msg = ""
                        q = null
                        done = j.optString("txid")
                        Wal.fresh()
                        Wal.supports()
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    msg = UNSURE
                } finally {
                    busy = false
                }
            }
        }
    }
    Dialog("Support zurückholen", { Wal.back = null }) {
        T(s.optString("name") + " · " + f8(s.optLong("value")), 13.5f, 400, pal.mut, Modifier.padding(bottom = 6.dp), raw = true, lh = 19f)
        q?.let { z ->
            Sum("Von", z.optString("name"))
            Sum("Zurück an", z.optString("to"))
            Sum("Du bekommst", f8(z.optLong("amount")))
            Sum("Gebühr", fee(z))
            PwField(pw, { pw = it }, "Passwort zur Bestätigung", Modifier.padding(top = 10.dp).fillMaxWidth(), go)
            Btn("Jetzt senden", Modifier.padding(top = 4.dp), main = true, live = !busy, on = go)
        }
        if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 6.dp))
        if (done.isNotEmpty()) Tx(done, ctx)
    }
}

private const val UNSURE = "Unklar, ob gesendet (keine Antwort). Prüfe zuerst Verlauf und Guthaben, bevor du es nochmal versuchst."

private fun fee(j: JSONObject) = f8(j.optLong("fee")) + " (" + j.optString("rate") + " Dewies/Byte, " + tr(j.optString("fee_source")) + ")"

@Composable
private fun Tx(id: String, ctx: Context) = Row(Modifier.padding(top = 8.dp)) {
    T(tr("Gesendet. Transaktion") + " ", 13.5f, 400, raw = true)
    T(id.take(10) + "…" + id.takeLast(6), 13.5f, 500, pal.ac, Modifier.tap { link(ctx, Wal.tx(id)) }, raw = true)
}

/** Fenster in der Mitte mit Titel und „Schließen“. */
@Composable
fun Dialog(title: String, close: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    val p = pal
    val r = RoundedCornerShape(18.dp)
    BackHandler(onBack = close)
    Box(Modifier.fillMaxSize().background(Color(0x8c000000)).tap(close).padding(12.dp), Alignment.Center) {
        Column(Modifier.fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.verticalScroll(rememberScrollState()).padding(16.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                T(title, 17f, 700, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap(close).padding(8.dp, 8.dp))
            }
            content()
        }
    }
}

/* ---- Senden ---- */

@Composable
private fun ColumnScope.Send() {
    val p = pal
    val ctx = LocalContext.current
    var to by remember { mutableStateOf("") }
    var amt by remember { mutableStateOf("") }
    var all by remember { mutableStateOf(false) }
    var q by remember { mutableStateOf<JSONObject?>(null) }
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var done by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val sum = if (all) "max" else amt.trim()
    val reset = {
        q = null
        pw = ""
    }
    PlainField(to, "Empfangsadresse (beginnt mit b)", Modifier.padding(top = 22.dp)) { to = it.trim(); reset() }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(if (all) "" else amt, "Betrag in LBC", Modifier.weight(1f), number = true) { if (!all) { amt = it; reset() } }
        Tick(all, "alles senden", Modifier.padding(start = 12.dp)) { all = it; reset() }
    }
    Btn("Prüfen", Modifier.padding(top = 6.dp), main = true, live = !busy) {
        if (busy) return@Btn
        reset()
        done = ""
        if (to.isEmpty() || sum.isEmpty()) msg = "Adresse und Betrag angeben" else {
            busy = true
            msg = "prüfe Münzen beim Server … (kann etwas dauern)"
            val a = to
            val s = sum
            work {
                try {
                    val j = Api.post("/api/wallet/preview", JSONObject().put("to", a).put("amount", s).toString())
                    if (j.optBoolean("ok")) {
                        msg = ""
                        q = j.put("_to", a).put("_amount", s)
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 4.dp))
    q?.let { z ->
        Column(Modifier.padding(top = 8.dp)) {
            Sum("An", z.optString("to"))
            Sum("Betrag", f8(z.optLong("amount")))
            Sum("Gebühr", fee(z))
            Sum("Gesamt", f8(z.optLong("amount") + z.optLong("fee")))
            Sum("Wechselgeld", if (z.optLong("change") > 0) f8(z.optLong("change")) + " " + tr("an") + " " + z.optString("change_address") else tr("keines"))
            Sum("Münzen", z.optString("inputs"))
            val go: () -> Unit = {
                if (busy) Unit else if (pw.isEmpty()) msg = "Bitte das Passwort eingeben" else {
                    busy = true
                    msg = "signiere und sende …"
                    val b = JSONObject().put("pw", pw).put("to", z.optString("_to")).put("amount", z.optString("_amount")).put("expect_amount", z.optLong("amount")).put("expect_fee", z.optLong("fee")).toString()
                    pw = ""
                    work {
                        try {
                            val j = Api.post("/api/wallet/send", b)
                            if (j.optBoolean("ok")) {
                                msg = ""
                                q = null
                                done = j.optString("txid")
                                Wal.fresh()
                            } else msg = j.optString("error").ifEmpty { "Fehler" }
                        } catch (e: Exception) {
                            msg = UNSURE
                        } finally {
                            busy = false
                        }
                    }
                }
            }
            PwField(pw, { pw = it }, "Passwort zur Bestätigung", Modifier.padding(top = 10.dp).fillMaxWidth(), go)
            Row(Modifier.padding(top = 4.dp)) {
                Btn("Jetzt senden", main = true, live = !busy, on = go)
                Btn("Abbrechen", Modifier.padding(start = 10.dp)) { reset(); msg = "" }
            }
        }
    }
    if (done.isNotEmpty()) Tx(done, ctx)
    Hint("Es werden nur bestätigte Münzen ausgegeben. Eine gesendete Zahlung lässt sich nicht zurückholen. Teste zuerst mit einem winzigen Betrag.", Modifier.padding(top = 8.dp))
    if (Wal.sent.isNotEmpty()) {
        T("Zuletzt gesendet", 14f, 400, p.mut, Modifier.padding(top = 12.dp))
        Wal.sent.take(10).forEach { x ->
            T(stamp(x.optLong("time")) + " · " + f8(x.optLong("amount")) + " · " + tr("Gebühr") + " " + f8(x.optLong("fee")), 14f, 400, modifier = Modifier.padding(top = 8.dp), raw = true, lh = 20f)
            T(x.optString("to"), 13f, 400, p.mut, raw = true, lh = 18f)
            val id = x.optString("txid")
            T(id.take(10) + "…" + id.takeLast(6), 13f, 400, p.ac, Modifier.tap { link(ctx, Wal.tx(id)) }.padding(vertical = 4.dp), raw = true)
        }
    }
    Line(14.dp)
}

/* ---- Empfangen ---- */

@Composable
private fun ColumnScope.Receive() {
    val p = pal
    val ctx = LocalContext.current
    val v = Wal.view
    val a = v?.optString("next_receive") ?: ""
    Hint("Deine nächste freie Empfangsadresse. Jede Adresse darf mehrfach benutzt werden, für mehr Privatsphäre nimmst du für jede Zahlung die neue.", Modifier.padding(top = 24.dp))
    Mono(a.ifEmpty { "–" }, 14f, Modifier.padding(top = 8.dp))
    if (a.isNotEmpty()) {
        if (Prefs.get("qr", "recv") != "off") QrBox(a, Modifier.padding(top = 8.dp))
        Btn("Adresse kopieren", Modifier.padding(top = 6.dp)) { copy(ctx, a, "Kopiert") }
    } else if (Wal.vmsg.isNotEmpty()) Hint(Wal.vmsg, Modifier.padding(top = 8.dp))
    Line(10.dp)
    if (v == null) return
    val l = v.list("addresses")
    Sec("Alle Adressen")
    Hint("Eine Zahlung gibt immer ganze Münzen aus. Der Rest kommt als Wechselgeld auf eine neue Adresse deiner Wallet. Ein Explorer zeigt das wie eine Zahlung an jemand Fremden, das Geld gehört aber weiter dir.", Modifier.padding(bottom = 8.dp))
    Hint(
        if (german) "${l.size} benutzte Adressen, ${v.optInt("scanned")} geprüft, Server ${v.optString("server")}"
        else "${l.size} used ${if (l.size == 1) "address" else "addresses"}, ${v.optInt("scanned")} checked, server ${v.optString("server")}",
        raw = true,
    )
    l.forEach { x ->
        Card(Modifier.padding(top = 8.dp), 12.dp) {
            T(tr(if (x.optInt("chain") != 0) "Wechselgeld" else "Empfang") + " " + x.optInt("index") + " · " + f8(x.optLong("confirmed")), 14f, 400, raw = true)
            T(x.optString("address"), 13f, 400, p.mut, Modifier.tap { copy(ctx, x.optString("address"), "Kopiert") }.padding(top = 4.dp), raw = true, lh = 18f)
        }
    }
    Line(14.dp)
}

/* ---- Verlauf ---- */

@Composable
private fun ColumnScope.History() {
    val ctx = LocalContext.current
    Row(Modifier.padding(top = 18.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Btn("Aktualisieren") { Wal.history() }
        if (!Wal.hist.isNullOrEmpty()) Btn("Als Tabelle speichern") { Wal.table(ctx) }
    }
    if (Wal.hmsg.isNotEmpty()) Hint(Wal.hmsg, Modifier.padding(top = 4.dp))
    chainLine()?.let { Hint(it, Modifier.padding(top = 6.dp, bottom = 6.dp), raw = true) }
    Wal.hist?.let {
        Rows(it)
        if (it.size < Wal.total) Btn(tr("Ältere laden") + " (${it.size} " + tr("von") + " ${Wal.total})", Modifier.padding(top = 10.dp)) { Wal.history(true) }
    }
    Hint(
        if (Wal.spv?.optBoolean("enabled") != true) "Beträge und Gebühren rechnet der Node selbst aus den Transaktionen nach. Ob eine Transaktion wirklich in einem Block steht, sagt ihm auf dem Handy nur der Wallet-Server. Um das selbst zu prüfen, müsste die App rund 480 MB laden."
        else "Beträge und Gebühren rechnet der Node selbst aus den Transaktionen nach. Ob eine Transaktion wirklich in einem Block steht, prüft er mit einem Merkle-Beweis gegen seine eigene Header-Kette. Der Server könnte dir aber Transaktionen verschweigen; das lässt sich erst mit einem eigenen Vollknoten ausschließen.",
        Modifier.padding(top = 12.dp),
    )
    Line(16.dp)
}

private fun chainLine(): String? {
    val j = Wal.spv ?: return null
    val h = j.optLong("height", -1)
    if (!j.optBoolean("enabled")) return tr("Eigene Prüfung der Blockkette ist aus.")
    if (j.optBoolean("syncing")) {
        val tip = j.optLong("hub_tip")
        return if (german) "Blockkette wird geprüft: Block ${nf(h.coerceAtLeast(0))}${if (tip > 0) " von " + nf(tip) else ""} (beim ersten Mal dauert das einige Minuten)"
        else "Checking the blockchain: block ${nf(h.coerceAtLeast(0))}${if (tip > 0) " of " + nf(tip) else ""} (this takes a few minutes the first time)"
    }
    j.optString("error").let { if (it.isNotEmpty() && it != "null") return tr("Prüfung der Blockkette") + ": " + tr(it) }
    if (h < 0) return tr("Blockkette noch nicht geladen …")
    val age = j.optLong("tip_age", -1)
    val c = nf(j.optLong("checkpointed_until"))
    val a = if (age < 0) "" else if (german) " (letzter Block vor " + (if (age < 3600) "${Math.round(age / 60.0)} Min." else "${Math.round(age / 3600.0)} Std.") + ")"
    else " (last block " + (if (age < 3600) "${Math.round(age / 60.0)} min" else "${Math.round(age / 3600.0)} h") + " ago)"
    return if (german) "Blockkette selbst geprüft bis Block ${nf(h)}$a. Bis Block $c über Checkpoints, danach Block für Block mit Arbeitsnachweis."
    else "Blockchain checked by your own node up to block ${nf(h)}$a. Up to block $c via checkpoints, then block by block with proof of work."
}

@Composable
private fun Rows(l: List<JSONObject>) {
    val p = pal
    val ctx = LocalContext.current
    if (l.isEmpty()) return Hint("Noch keine Zahlungen.", Modifier.padding(vertical = 8.dp))
    l.forEach { x ->
        val net = x.optLong("net")
        val h = x.optLong("height")
        Column(Modifier.padding(vertical = 11.dp)) {
            // Trinkgeld gehört dir schon, ist aber noch am Eintrag gebunden. Zum freien Guthaben zählt es erst, wenn du es zurückholst
            val tip = x.optLong("tip")
            FlowText(
                Wal.payKind(x.optString("kind")), if (tip > 0) "+" + f8(tip) else (if (net > 0) "+" else "") + f8(net),
                if (tip > 0) tr("noch am Eintrag gebunden") else if (!x.isNull("fee") && net < 0) tr("Gebühr") + " " + f8(x.optLong("fee")) else "",
            )
            if (x.optString("name").isNotEmpty()) T(x.optString("name"), 13.5f, 400, p.mut, Modifier.padding(top = 3.dp), max = 1, raw = true)
            val t = x.optLong("time")
            T(if (h <= 0) tr("unbestätigt") else (if (t > 0) stamp(t) + " · " else "") + "Block $h", 13.5f, 400, p.mut, Modifier.padding(top = 3.dp), raw = true)
            if (h > 0) when (x.optString("proof")) {
                "ok" -> T("✓ " + tr("Beweis geprüft") + ", ${nf(x.optLong("conf"))} " + tr("Bestätigungen"), 13.5f, 400, modifier = Modifier.padding(top = 3.dp), raw = true)
                "fail" -> T("⚠ Beweis passt NICHT zum Block – dieser Eintrag ist nicht vertrauenswürdig", 13.5f, 600, BAD, Modifier.padding(top = 3.dp), lh = 19f)
                "nohdr" -> T("Angabe des Wallet-Servers, auf dem Handy nicht nachgerechnet", 13.5f, 400, p.mut, Modifier.padding(top = 3.dp))
                "none" -> T("kein Beweis vom Server, ungeprüft", 13.5f, 400, p.mut, Modifier.padding(top = 3.dp))
            }
            val id = x.optString("txid")
            T(id, 11.5f, 400, p.ac, Modifier.tap { link(ctx, Wal.tx(id)) }.padding(top = 4.dp), raw = true, lh = 16f)
        }
        Line()
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FlowText(a: String, b: String, c: String) = FlowRow(verticalArrangement = Arrangement.spacedBy(2.dp)) {
    T("$a ", 14.5f, 700, raw = true)
    T(b, 14.5f, 400, raw = true)
    if (c.isNotEmpty()) T(" · $c", 14.5f, 400, pal.mut, raw = true)
}

/* ---- Mehr ---- */

private val QA = listOf(
    "Was bringt mir das?" to "Dein Gerät prüft und verwahrt die ganze LBRY-Blockchain selbst und gibt sie an andere weiter. Im ganzen Netz waren im Dezember 2026 nur 11 solche Geräte erreichbar. Je mehr es sind, desto sicherer bleiben Kanäle, Guthaben und Veröffentlichungen erhalten.",
    "Was macht es nicht?" to "Es ist kein Wallet, enthält keine Videos und verdient kein Geld. Dein Guthaben und die Suche kommen auch danach noch von den Hubs.",
    "Wie groß wird es?" to "Ende November 2026 waren es 247 GB. Es kommt langsam etwas dazu. Eine SSD ist deutlich besser als eine alte Festplatte.",
    "Wie lange dauert es?" to "Auf einem Server mit 8 Kernen hat es 8 Tage gedauert. Auf einem schwächeren Gerät oder mit einer Festplatte dauert es länger. Du kannst jederzeit anhalten und später weitermachen.",
    "Was kostet es?" to "Das Programm ist frei und kostet keine LBC. Du bezahlst nur Strom, Speicherplatz und Internet. Mobiles Internet mit Datenlimit ist dafür nicht geeignet.",
    "Woher kommt das Programm?" to "Von den LBRY-Entwicklern (github.com/lbryio/lbcd, ISC-Lizenz). Der Node prüft die Datei mit einer festen Prüfsumme. Die Fassung ist von November 2022.",
    "Muss ich am Router etwas öffnen?" to "Nein. Wenn andere von dir laden sollen, gib Port 9246 (TCP) frei. Der Node öffnet ihn nicht von selbst.",
)

/** Eigene Blockchain. Auf dem Handy läuft lbcd nicht, hier steht deshalb nur, worum es geht. */
@Composable
private fun ColumnScope.Chain() {
    val p = pal
    Sec("Eigene Blockchain (lbcd)")
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).background(p.soft).padding(16.dp, 14.dp)) {
        T("Worum geht es?", 14f, 700)
        T("Die Blockchain ist das Kassenbuch von LBRY. Darin stehen alle Zahlungen, Kanäle und Veröffentlichungen. lbcd ist das Programm, das eine vollständige Kopie davon auf dein Gerät lädt und prüft.", 14f, 400, modifier = Modifier.padding(top = 6.dp), lh = 21f)
        Bolds("", "Du brauchst es nicht.", " Wallet und Videos laufen auch ohne. Es ist für alle, die dem Netz helfen möchten und Platz übrig haben.", modifier = Modifier.padding(top = 6.dp, bottom = 10.dp))
        QA.forEach { (q, a) ->
            var open by remember(q) { mutableStateOf(false) }
            Line()
            Row(Modifier.fillMaxWidth().tap { open = !open }.padding(vertical = 12.dp)) {
                T(if (open) "▾" else "▸", 14f, 600, raw = true)
                T(q, 14f, 600, modifier = Modifier.padding(start = 8.dp))
            }
            if (open) T(a, 14f, 400, modifier = Modifier.padding(bottom = 12.dp), lh = 21f)
        }
    }
    listOf(
        listOf(Triple("Speicherplatz", tr("etwa") + " 250 GB", "wächst langsam weiter"), Triple("Arbeitsspeicher", tr("etwa") + " 10 GB", "Gerät mit 16 GB empfohlen")),
        listOf(Triple("Dauer beim ersten Mal", tr("etwa 8 Tage"), "Server mit 8 Kernen, sonst länger"), Triple("Kosten", "0 LBC", "nur Strom, Platz und Internet")),
    ).forEach { l ->
        Row(Modifier.padding(top = 8.dp).height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            l.forEach { (a, b, c) ->
                Column(Modifier.weight(1f).fillMaxHeight().clip(RoundedCornerShape(12.dp)).background(p.soft).padding(12.dp, 10.dp)) {
                    T(a, 12f, 400, p.mut)
                    T(b, 16f, 600, modifier = Modifier.padding(vertical = 4.dp), raw = true, coin = false)
                    T(c, 12f, 400, p.mut, lh = 17f)
                }
            }
        }
    }
    Hint("Für dieses Gerät gibt es keine fertige Fassung von lbcd. Es läuft unter Windows und Linux (64 Bit), auch auf dem Raspberry Pi, aber nicht auf dem Handy.", Modifier.padding(top = 14.dp))
    Line(16.dp)
}

@Composable
private fun ColumnScope.Safe() {
    Sec("Sicherheit")
    Bolds(
        "Die 12 Wörter sind der Schlüssel zu allem. Sie wurden dir nur einmal beim Erstellen gezeigt und lassen sich hier ", "nicht mehr anzeigen",
        ", damit sie niemand ausspähen kann. Bewahre deine Notiz sicher auf.",
    )
    Hint("Beim Entsperren liegen die Wörter bis zur automatischen Sperre im Speicher des Servers. Gesendet wird immer nur mit Passwort, auch wenn entsperrt ist. Halte hier nur kleine Beträge.", Modifier.padding(top = 8.dp))
    Line(16.dp)
}

/** Fremde Adresse oder xpub ansehen */
@Composable
private fun ColumnScope.Look1() {
    val p = pal
    val ctx = LocalContext.current
    var x by remember { mutableStateOf(Store.get("xpub")) }
    var msg by remember { mutableStateOf("") }
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var busy by remember { mutableStateOf(false) }
    Sec("Konto oder Adresse ansehen")
    PlainField(x, "Adresse (b…) oder xpub…") { x = it.trim() }
    Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Ansehen", live = !busy) {
            if (busy) return@Btn
            j = null
            val key = x.startsWith("xpub")
            if (x.isEmpty() || key && !Regex("xpub[1-9A-HJ-NP-Za-km-z]{100,120}").matches(x)) {
                msg = "Das sieht weder nach Adresse noch nach xpub aus (xpub beginnt mit „xpub“)."
                return@Btn
            }
            busy = true
            msg = if (key) "frage Server … (kann eine halbe Minute dauern)" else "frage Server …"
            val q = x
            work {
                try {
                    val r = Api.get(if (key) "/api/wallet/view?xpub=" + Api.enc(q) else "/api/wallet/address?addr=" + Api.enc(q), 120_000)
                    if (r.optBoolean("ok")) {
                        msg = ""
                        j = r
                        Store.put("xpub", if (key) q else "")
                    } else msg = r.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
        Btn("Vergessen") {
            x = ""
            j = null
            msg = ""
            Store.put("xpub", "")
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
    j?.let { v ->
        Card(Modifier.padding(top = 10.dp)) {
            T(f8(v.optLong("confirmed")), 17f, 600, raw = true)
            val u = v.optLong("unconfirmed")
            T(tr("Guthaben") + if (u != 0L) " (" + tr("unbestätigt") + " " + f8(u) + ")" else "", 14f, 400, p.mut, Modifier.padding(top = 6.dp), raw = true)
        }
        val a = v.optString("address")
        if (a.isNotEmpty()) {
            T(a, 13.5f, 400, p.ac, Modifier.tap { link(ctx, Wal.adr(a)) }.padding(vertical = 8.dp), raw = true, lh = 19f)
            Rows(v.list("items"))
            Hint("Claims auf dieser Adresse und deren LBC werden hier nicht gezählt.", Modifier.padding(top = 6.dp))
        } else {
            T("Nächste freie Empfangsadresse", 13.5f, 400, p.mut, Modifier.padding(top = 10.dp))
            Mono(v.optString("next_receive"), 13.5f, Modifier.padding(top = 4.dp))
            Btn("Adresse kopieren") { copy(ctx, v.optString("next_receive"), "Kopiert") }
            v.list("addresses").forEach { z ->
                Entry2(tr(if (z.optInt("chain") != 0) "Wechselgeld" else "Empfang") + " " + z.optInt("index") + " · " + f8(z.optLong("confirmed")), z.optString("address"))
            }
        }
    }
    Bolds("Es wird nur der öffentliche Schlüssel verwendet. Damit kann niemand Geld ausgeben, aber der Wallet-Server sieht alle Adressen. Gib hier ", "niemals", " Wörter oder einen xprv ein.", modifier = Modifier.padding(top = 8.dp), size = 13.5f, c = p.mut)
    Line(16.dp)
}

@Composable
private fun ColumnScope.Remove() {
    val r = RoundedCornerShape(10.dp)
    var pw by remember { mutableStateOf("") }
    var ok by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    Sec("Wallet von diesem Node entfernen")
    T("Achtung: Danach kommst du nur mit den 12 Wörtern wieder an Kanal und Guthaben. Ohne gesicherte Wörter sind beide verloren.", 14f, 400, BAD, Modifier.fillMaxWidth().border(1.dp, BAD, r).padding(12.dp, 10.dp), lh = 20f)
    Hint("Die verschlüsselte Wallet-Datei wird nicht gelöscht, sondern auf dem Server beiseite gelegt (Endung .entfernt-…). Der Node läuft weiter und liefert Blobs aus.", Modifier.padding(top = 8.dp))
    PwField(pw, { pw = it }, "Wallet-Passwort", Modifier.padding(top = 8.dp).fillMaxWidth()) { }
    PlainField(ok, "Zur Bestätigung ENTFERNEN eintippen", Modifier.padding(top = 8.dp)) { ok = it }
    Btn("Wallet entfernen", Modifier.padding(top = 4.dp), c = BAD, live = !busy) {
        if (busy) Unit else if (pw.isEmpty()) msg = "Bitte das Passwort eingeben" else if (ok.trim().uppercase() !in setOf("ENTFERNEN", "REMOVE")) msg = "Zur Bestätigung ENTFERNEN eintippen" else {
            busy = true
            msg = "entferne …"
            val b = JSONObject().put("pw", pw).toString()
            pw = ""
            work {
                try {
                    val j = Api.post("/api/wallet/remove", b)
                    if (j.optBoolean("ok")) {
                        Store.say("Wallet entfernt. Neu einrichten geht mit den 12 Wörtern.")
                        Wal.gone()
                        Own.swap()
                        Acc.pull()
                        Wal.pull()
                    } else msg = j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 2.dp))
}

/* ---- Fenster ---- */

/** Alte Kanäle übernehmen: Wallet-Datei oder Kanal-Schlüssel. */
@Composable
private fun KeyDialog() {
    val ctx = LocalContext.current
    var file by remember { mutableStateOf<Uri?>(null) }
    var key by remember { mutableStateOf("") }
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { if (it != null) file = it }
    val go: () -> Unit = {
        val t = key.trim()
        val keys = Regex("-----BEGIN [A-Z ]*PRIVATE KEY-----[\\s\\S]+?-----END [A-Z ]*PRIVATE KEY-----").findAll(t).map { it.value }.toList()
        if (busy) Unit else if (file == null && t.isEmpty()) msg = "Bitte eine Datei wählen oder einen Schlüssel einfügen"
        else if (file == null && keys.isEmpty() && !t.startsWith("{")) msg = "Das ist kein Kanal-Schlüssel. Er beginnt mit -----BEGIN." else if (pw.isEmpty()) msg = "Bitte das Passwort eingeben" else {
            busy = true
            msg = "lese …"
            val s = pw
            work {
                try {
                    val src = file?.let { Wal.file(ctx, it) } ?: if (keys.isEmpty()) t else {
                        val c = JSONObject()
                        keys.forEachIndexed { i, k -> c.put("k$i", k) }
                        JSONObject().put("accounts", JSONArray().put(JSONObject().put("certificates", c))).toString()
                    }
                    val j = Api.post("/api/wallet/channels/import", JSONObject().put("pw", s).put("src", src).toString())
                    msg = Wal.found(j)
                    if (j.optBoolean("ok")) {
                        pw = ""
                        key = ""
                        file = null
                        Acc.pull()
                    }
                } catch (e: Exception) {
                    msg = "nicht erreichbar"
                } finally {
                    busy = false
                }
            }
        }
    }
    Dialog("Datei oder Schlüssel einlesen", { Wal.dlg = "" }) {
        Hint("Übernimmt alte Kanäle aus LBRY Desktop in diese Wallet. Wähle die Wallet-Datei (default_wallet) oder füge den Kanal-Schlüssel ein.", Modifier.padding(top = 6.dp))
        PickRow(file, Modifier.padding(top = 10.dp)) { pick.launch("*/*") }
        PlainField(key, tr("Oder Schlüssel einfügen") + " (-----BEGIN …)", Modifier.padding(top = 8.dp), 3) { key = it }
        PwField(pw, { pw = it }, "Wallet-Passwort dieses Nodes", Modifier.padding(top = 8.dp).fillMaxWidth(), go)
        Btn("Schlüssel übernehmen", Modifier.padding(top = 6.dp), main = true, live = !busy, on = go)
        if (msg.isNotEmpty()) T(msg, 13.5f, 400, modifier = Modifier.padding(top = 6.dp), lh = 19.5f)
        Hint("Übernommen werden nur Kanal-Schlüssel, nicht das Guthaben. LBC aus einer anderen Wallet sendest du einfach an deine Adresse unter „Empfangen“.", Modifier.padding(top = 10.dp))
    }
}

@Composable
fun FindDialog() {
    var msg by remember { mutableStateOf("suche Kanäle …") }
    LaunchedEffect(Unit) { msg = Wal.find() }
    Dialog("Meine Kanäle suchen", { Wal.dlg = "" }) {
        T(msg, 14f, 400, modifier = Modifier.padding(top = 12.dp), lh = 21f)
        Hint("Durchsucht die Blockchain nach Kanälen, die zu deiner Wallet gehören. Das kostet nichts und ändert nichts auf der Blockchain.", Modifier.padding(top = 14.dp))
    }
}
