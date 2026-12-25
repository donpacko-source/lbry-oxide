package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONObject

/** Konto auf diesem Gerät: Gibt es eine Wallet, welche Kanäle gehören dazu, ist man hier angemeldet? */
object Acc {
    class Ch(val id: String, val name: String)

    /** null: noch nicht gefragt. false: Der Node läuft ohne Konto, dann ist auch niemand angemeldet. */
    var exists by mutableStateOf<Boolean?>(null)
        private set
    val chans = mutableStateListOf<Ch>()
    private var active by mutableStateOf("")

    /** In dieser App abgemeldet. Der Node läuft weiter. */
    private var lo by mutableStateOf(false)
    var menu by mutableStateOf(false)
    var login by mutableStateOf(false)

    private var hideOf = ""
    private var hideTags = emptySet<String>()
    private var hideChans = emptySet<String>()

    /** Shorts im Voraus laden: hour, live oder aus */
    val shPre: String get() = Prefs.get("shpre", "hour")

    val on: Boolean get() = exists == true && !lo
    val channel: Ch? get() = if (!on) null else chans.firstOrNull { it.id == active } ?: chans.firstOrNull()
    fun mine(id: String) = on && chans.any { it.id == id }

    suspend fun pull() {
        try {
            exists = Api.get("/api/wallet/state", 8_000).optBoolean("exists")
            val a = Api.get("/api/channel/list", 8_000).optJSONArray("channels")
            val l = (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }.map { Ch(it.optString("claim_id"), it.optString("name")) }
            if (l.map { it.id } != chans.map { it.id }) {
                chans.clear()
                chans.addAll(l)
            }
        } catch (e: Exception) {
        }
    }

    fun pick(c: Ch) {
        active = c.id
        changed()
    }

    fun logout() {
        menu = false
        Store.scope.launch {
            try {
                Api.post("/api/wallet/lock", "{}")
            } catch (e: Exception) {
            }
            lo = true
            changed()
        }
    }

    /** Liefert null, wenn es geklappt hat, sonst die Meldung. */
    suspend fun unlock(pw: String): String? {
        val j = try {
            Api.post("/api/wallet/unlock", JSONObject().put("pw", pw).toString())
        } catch (e: Exception) {
            return "nicht erreichbar"
        }
        if (!j.optBoolean("ok")) return j.optString("error", "Fehler")
        if (lo) {
            lo = false
            changed()
        }
        return null
    }

    private fun changed() = Store.put(
        "acc",
        JSONObject().put("lo", if (lo) "1" else "0").put("ch", active).toString(),
    )

    fun load(s: String) {
        val j = try {
            JSONObject(s)
        } catch (e: Exception) {
            return
        }
        lo = j.optString("lo") == "1"
        active = j.optString("ch")
        // Frühere Probe: Diese beiden standen noch beim Konto
        for (k in listOf("hide", "shpre")) j.optString(k).let { if (it.isNotEmpty() && Prefs.get(k).isEmpty()) Prefs.set(k, it) }
    }

    /** Ausgeblendete Themen und Kanäle aus den Einstellungen. */
    fun hidden(x: Item): Boolean {
        val s = Prefs.get("hide")
        if (s != hideOf) {
            hideOf = s
            val h = s.split(',').map { it.trim().lowercase() }.filter { it.isNotEmpty() }
            hideTags = h.filter { it[0] != '@' }.toSet()
            hideChans = h.filter { it[0] == '@' }.map { Item.clean(it) }.toSet()
        }
        return (hideTags.isNotEmpty() || hideChans.isNotEmpty()) && (x.tags.any { it.lowercase() in hideTags } || Item.clean(x.channel).lowercase() in hideChans)
    }
}

/** Menü am Namen oben, wie auf der Webseite. */
@Composable
fun AccMenu(modifier: Modifier = Modifier) {
    val p = pal
    LaunchedEffect(Unit) { Acc.pull() }
    BackHandler { Acc.menu = false }
    Box(modifier.fillMaxSize().tap { Acc.menu = false }) {
        Column(
            Modifier.padding(start = 12.dp, top = 2.dp).width(236.dp).clip(RoundedCornerShape(16.dp)).background(p.card)
                .border(1.dp, p.bd, RoundedCornerShape(16.dp)).tap { }.padding(6.dp),
        ) {
            if (Acc.on && Acc.chans.size > 1) {
                Hd("Kanal wechseln")
                Acc.chans.forEach { c ->
                    Row(Modifier.fillMaxWidth().tap { Acc.pick(c); Acc.menu = false }.padding(10.dp, 8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Avatar(c.name, 28.dp, Chans.img[c.id])
                        T(Item.clean(c.name), 14f, 600, modifier = Modifier.weight(1f).padding(start = 10.dp), max = 1, raw = true)
                        if (c.id == Acc.channel?.id) T("✓", 14f, 600, p.ac)
                    }
                }
            }
            Hd("Konto")
            when {
                Acc.exists == null -> T("lade …", 14f, 400, p.mut, Modifier.padding(10.dp, 8.dp))
                !Acc.on -> It("Anmelden") { Acc.login = true }
                else -> {
                    It("Abmelden") { Acc.logout() }
                    It("Wallet verwalten") { openArea("wallet") }
                    It("Meine Kanäle suchen") { Wal.dlg = "find" }
                }
            }
        }
    }
}

@Composable
private fun Hd(s: String) = T(tr(s).uppercase(), 10f, 700, pal.mut, Modifier.padding(10.dp, 6.dp, 10.dp, 4.dp), ls = .14f)

@Composable
private fun It(s: String, on: () -> Unit) = T(
    s, 14f, 600,
    modifier = Modifier.fillMaxWidth().tap {
        Acc.menu = false
        on()
    }.padding(10.dp, 9.dp),
)

@Composable
fun PwField(v: String, set: (String) -> Unit, hint: String, modifier: Modifier = Modifier, done: () -> Unit) {
    val p = pal
    val say = tr(hint)
    val r = RoundedCornerShape(10.dp)
    BasicTextField(
        v, set, modifier.clip(r).background(p.soft).border(1.dp, p.bd, r).padding(12.dp, 12.dp).semantics { contentDescription = say },
        textStyle = look(15f, 400, p.fg), cursorBrush = SolidColor(p.ac), singleLine = true, visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Go), keyboardActions = KeyboardActions(onAny = { done() }),
        decorationBox = { inner ->
            Box {
                if (v.isEmpty()) T(hint, 15f, 400, p.mut)
                inner()
            }
        },
    )
}

/** Anmelden. Ohne Wallet: neues Konto oder altes zurückholen. */
@Composable
fun LoginDialog() {
    val p = pal
    var pw by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    BackHandler { Acc.login = false }
    val wallet = {
        Acc.login = false
        openArea("wallet")
    }
    var reset by remember { mutableStateOf(false) }
    val go: () -> Unit = {
        if (pw.isEmpty()) msg = "Bitte das Passwort eingeben" else {
            msg = "prüfe …"
            val s = pw
            pw = ""
            Store.scope.launch {
                msg = Acc.unlock(s) ?: ""
                if (msg.isEmpty()) Acc.login = false
            }
        }
    }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { Acc.login = false }.padding(16.dp), Alignment.Center) {
        Column(
            Modifier.widthIn(max = 360.dp).fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(p.card).border(1.dp, p.bd, RoundedCornerShape(18.dp)).tap { }.padding(18.dp),
        ) {
            val wide = Modifier.fillMaxWidth()
            if (Acc.exists != true) {
                T(tr("Noch kein Konto").uppercase(), 12f, 500, p.mut, ls = .12f)
                T("Zum Ansehen brauchst du kein Konto. Für Veröffentlichen, Trinkgeld und Kanäle erstellst du eines oder holst dein altes zurück.", 14f, 400, p.mut, Modifier.padding(top = 12.dp), lh = 20f)
                T("Neues Konto erstellen", 14f, 500, modifier = wide.padding(top = 10.dp).tap(wallet).padding(10.dp), align = TextAlign.Center)
                T("Ich habe schon ein Wallet (12 Wörter)", 14f, 500, modifier = wide.padding(top = 6.dp).tap(wallet).padding(10.dp), align = TextAlign.Center)
                T("Abbrechen", 14f, 400, p.mut, wide.padding(top = 6.dp).tap { Acc.login = false }.padding(10.dp), align = TextAlign.Center)
            } else if (reset) Reset() else {
                T(tr("Anmelden").uppercase(), 12f, 500, p.mut, ls = .12f)
                T("Gib das Passwort deines Wallets ein.", 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 10.dp), lh = 20f)
                PwField(pw, { pw = it }, "Wallet-Passwort", wide, go)
                T(msg, 14f, 400, p.mut, Modifier.padding(top = 8.dp))
                Row(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    T("Anmelden", 14f, 500, modifier = Modifier.tap(go).padding(10.dp))
                    T("Abbrechen", 14f, 400, p.mut, Modifier.tap { Acc.login = false }.padding(10.dp))
                }
                T("Passwort vergessen? Mit den 12 Wörtern wiederherstellen", 14f, 400, p.mut, wide.padding(top = 6.dp).tap { reset = true }.padding(10.dp), align = TextAlign.Center, lh = 19f)
            }
        }
    }
}

/** Passwort vergessen: mit den 12 Wörtern ein neues setzen. Der Node prüft, ob die Wörter zu diesem Wallet gehören. */
@Composable
private fun Reset() {
    val p = pal
    var words by remember { mutableStateOf("") }
    var a by remember { mutableStateOf("") }
    var b by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    val go: () -> Unit = {
        if (busy) Unit else if (words.isBlank()) msg = "Bitte die 12 Wörter eingeben" else if (a.length < 12) msg = "Passwort: mindestens 12 Zeichen"
        else if (a != b) msg = "Die Passwörter sind nicht gleich" else {
            busy = true
            msg = "prüfe …"
            Store.scope.launch {
                msg = try {
                    val j = Api.post("/api/wallet/reset", JSONObject().put("pw", a).put("src", words).toString())
                    if (j.optBoolean("ok")) {
                        val n = a
                        words = ""
                        a = ""
                        b = ""
                        val e = Acc.unlock(n)
                        if (e == null) Acc.login = false
                        e ?: ""
                    } else j.optString("error").ifEmpty { "Fehler" }
                } catch (e: Exception) {
                    "nicht erreichbar"
                }
                busy = false
            }
        }
    }
    val w = Modifier.padding(top = 8.dp).fillMaxWidth()
    T(tr("Neues Passwort setzen").uppercase(), 12f, 500, p.mut, ls = .12f)
    T("Gib deine 12 Wörter ein und wähle ein neues Passwort. Gehören die Wörter nicht zu diesem Wallet, ändert sich nichts.", 14f, 400, p.mut, Modifier.padding(top = 12.dp), lh = 20f)
    PlainField(words, "12 Wörter, durch Leerzeichen getrennt", Modifier.padding(top = 10.dp), 3) { words = it }
    PwField(a, { a = it }, "Neues Passwort (mindestens 12 Zeichen)", w) { }
    PwField(b, { b = it }, "Neues Passwort wiederholen", w, go)
    T(msg, 14f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 19f)
    Row(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        T("Passwort setzen", 14f, 500, modifier = Modifier.tap(go).padding(10.dp))
        T("Abbrechen", 14f, 400, p.mut, Modifier.tap { Acc.login = false }.padding(10.dp))
    }
}
