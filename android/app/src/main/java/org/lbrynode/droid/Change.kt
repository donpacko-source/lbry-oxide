package org.lbrynode.droid

import android.content.Context
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONObject
import java.io.File

/** Einen eigenen Eintrag ändern: Texte, Preis, Lizenz, Vorschaubild und Datei. Erst Kosten prüfen, dann mit Passwort senden. */
object Edit {
    /** Eine Datei, die schon zerlegt auf dem Node liegt. Maße und Länge gibt es nur bei Videos. */
    class N(val sd: String, val name: String, val size: Long, val dim: Dim? = null)

    var c by mutableStateOf<Own.C?>(null)
        private set
    var title by mutableStateOf("")
    var desc by mutableStateOf("")
    var tags by mutableStateOf("")

    /** leer: kostenlos, lbc, alt: bisheriger Preis in anderer Währung bleibt stehen */
    var cur by mutableStateOf("")
    var amt by mutableStateOf("")

    /** Schlüssel der Lizenz. alt: Die bisherige steht in eigenen Worten im Eintrag und bleibt */
    var lic by mutableStateOf("")
    var thumb by mutableStateOf("")

    /** Die neue Datei. null: Die bisherige bleibt */
    var file by mutableStateOf<N?>(null)
        private set
    private var up = false

    /** Der Text eines Beitrags, sobald er zum Ändern offen ist, und wie er zuletzt gespeichert wurde */
    var text by mutableStateOf<String?>(null)
    private var was = ""

    /** Vorbereitete Dateien, die noch nirgends veröffentlicht sind */
    var ready by mutableStateOf<List<N>>(emptyList())
        private set
    var quote by mutableStateOf<JSONObject?>(null)
    var pw by mutableStateOf("")
    var msg by mutableStateOf("")

    /** Meldungen beim Bild und bei der Datei */
    var tmsg by mutableStateOf("")
        private set
    var fmsg by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set
    var sent by mutableStateOf("")
        private set
    private var load: Job? = null

    /** Zählt, wie oft das Formular neu geöffnet wurde. Was danach noch ankommt, gehört zu einem anderen Eintrag */
    private var run = 0

    fun start(x: Own.C) {
        close()
        c = x
        title = x.title
        desc = x.desc
        tags = x.tags
        val f = x.fee
        cur = if (f == null) "" else if (f.optString("cur") == "LBC") "lbc" else "alt"
        amt = if (cur == "lbc") java.math.BigDecimal(f!!.optLong("amount")).movePointLeft(8).stripTrailingZeros().toPlainString() else ""
        lic = if (x.lic.isEmpty() && x.license.isNotEmpty()) "alt" else x.lic
        thumb = x.thumb
        ready = emptyList()
        step({ }) { here ->
            val l = Api.get("/api/upload", 10_000).list("mine").filter { it.optBoolean("publishable") && !it.optBoolean("pub") && !it.optBoolean("queued") }
            if (here()) ready = l.map { N(it.optString("sd_hash"), it.optString("name"), it.optLong("size")) }
        }
    }

    /** Formular schließen. Eine schon geladene neue Datei bleibt auf dem Node. */
    fun close() {
        if (up && file != null) Store.say("Die neue Datei liegt unter „Vorbereitet“.")
        run++
        load?.cancel()
        c = null
        file = null
        up = false
        text = null
        was = ""
        tmsg = ""
        fmsg = ""
        busy = false
        sent = ""
        dirty()
        msg = ""
    }

    /** Nach jeder Änderung gelten die geprüften Kosten nicht mehr */
    fun dirty() {
        quote = null
        pw = ""
    }

    private fun step(say: (String) -> Unit, f: suspend (here: () -> Boolean) -> Unit): Job {
        val me = run
        val here = { me == run }
        return Store.scope.launch {
            try {
                f(here)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (here()) say(if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar")
            }
        }
    }

    /** Wie `step`, nur dass solange nichts anderes geht */
    private fun hold(say: (String) -> Unit, f: suspend (here: () -> Boolean) -> Unit): Job {
        busy = true
        return step(say) { here ->
            try {
                f(here)
            } finally {
                if (here()) busy = false
            }
        }
    }

    // ---- Vorschaubild ----

    fun picture(c0: Context, u: Uri) {
        if (busy) return
        tmsg = "lade hoch …"
        hold({ tmsg = it }) { here ->
            val b = PicHost.read(c0.applicationContext, u, 1280)
            val (a, m) = PicHost.send(withContext(Dispatchers.Default) { PicHost.small(b) })
            if (here()) {
                thumb = a
                dirty()
                tmsg = m
            }
        }
    }

    fun noPicture() {
        thumb = ""
        tmsg = ""
        dirty()
    }

    // ---- Datei ----

    /** Eine andere Datei vom Handy: kopieren, zerlegen und übernehmen */
    fun bring(c0: Context, u: Uri) {
        if (busy) return
        val ctx = c0.applicationContext
        fmsg = "lade hoch …"
        load = hold({ fmsg = it }) { here ->
            val (n, size) = withContext(Dispatchers.IO) { Up.meta(ctx, u) }
            val lim = Api.get("/api/upload", 10_000).optLong("max_bytes")
            if (lim > 0 && size > lim) throw Failed("Die Datei ist größer als erlaubt. Die Grenze stellst du unter „Hochladen“ bei „Große Dateien“ ein.")
            if (Studio.dir.apply { mkdirs() }.usableSpace < size + (100L shl 20)) throw Failed("Auf dem Handy ist nicht genug Platz.")
            var sum = 0L
            var said = -1L
            val f = Up.copy(ctx, u, n) { k ->
                sum += k
                val p = if (size > 0) 100 * sum / size else 0
                if (p != said) {
                    said = p
                    withContext(Dispatchers.Main) { if (here()) fmsg = tr("lade hoch …") + " $p %" }
                }
            }
            cut(f, here)
            if (here()) text = null
        }
    }

    /** Zerlegt eine Datei aus dem Ordner des Nodes und nimmt sie als neue */
    private suspend fun cut(n: String, here: () -> Boolean) {
        val f = File(Studio.dir, n)
        val size = f.length()
        val d = if (Up.isVideo(n)) dim { it.setDataSource(f.path) } else null
        val sd = Box1.prepare(n, true) { p, _ -> if (here()) fmsg = tr("bereite vor …") + " ${(p * 100).toInt()} %" }
        if (Box1.parts(n) > 1) throw Failed("Diese Datei ist so groß, dass sie in Teile zerlegt wurde. Ein Eintrag kann nur eine Datei haben. Veröffentliche die Teile unter „Vorbereitet“.")
        if (!here()) return
        take(N(sd, n, size, d))
        up = true
    }

    private fun take(n: N) {
        file = n
        dirty()
        fmsg = "Die alte Datei bleibt auf deinem Node, bis du sie in der Bibliothek löschst. Wer sie schon geladen hat, behält seine Kopie."
    }

    /** Eine Datei, die schon vorbereitet auf dem Node liegt */
    fun choose(n: N) {
        if (busy) return
        take(n)
        if (Up.isVideo(n.name)) hold({ }) { here ->
            val u = Api.BASE + "/file/" + n.sd + "?live=1&size=" + n.size
            // Fehlt ein Stück der Datei, wartet das Lesen auf andere Nodes. Das Formular soll daran nicht hängen
            val d = Store.scope.async { dim { it.setDataSource(u, Api.auth(u)) } }
            val m = withTimeoutOrNull(10_000) { d.await() }
            if (here()) file = N(n.sd, n.name, n.size, m)
        }
    }

    fun keep() {
        file = null
        up = false
        text = null
        fmsg = ""
        dirty()
    }

    // ---- Beitrag: Der Text ist die Datei ----

    val isText: Boolean get() = c?.let { Regex("^text/(markdown|plain)").containsMatchIn(it.media) && it.size < 300_000 && Own.info[it.claim]?.sd.orEmpty().isNotEmpty() } == true

    fun open(ctx: Context) {
        val x = c ?: return
        val i = Own.info[x.claim] ?: return
        if (busy) return
        fmsg = "lade …"
        hold({ fmsg = "Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal." }) { here ->
            val f = Files.get(ctx.applicationContext, i.copy(local = Own.here(x) == true), 1_000_000)
            val t = withContext(Dispatchers.IO) { f.readText() }
            if (here()) {
                was = t
                text = t
                fmsg = ""
            }
        }
    }

    /** Der geänderte Text wird erst beim Prüfen der Kosten neu gespeichert */
    private suspend fun store(here: () -> Boolean) {
        val x = c ?: return
        val t = text ?: return
        if (t == was) return
        if (t.isBlank()) throw Failed("Bitte einen Text schreiben")
        // Kurze Beiträge tragen ihren Text auch als Beschreibung, sie wird mitgenommen
        if (desc.trim() == was.trim().take(1500).trim()) desc = t.take(1500)
        val n = Studio.clean(Own.info[x.claim]?.file.orEmpty()).substringBeforeLast('.').ifEmpty { x.name } + "-" + java.lang.Long.toString(System.currentTimeMillis(), 36).takeLast(4) + ".md"
        withContext(Dispatchers.IO) { File(Studio.dir.apply { mkdirs() }, n).writeText(t) }
        cut(n, here)
        if (here()) was = t
    }

    // ---- Senden ----

    /** Preis nur mitschicken, wenn er sich geändert hat */
    private fun fee(o: JSONObject): Boolean {
        val f = c?.fee
        if (cur == "alt") return false
        val a = amt.trim().replace(',', '.')
        if (f == null && cur.isEmpty() || f != null && f.optString("cur") == "LBC" && cur == "lbc" && a.toDoubleOrNull() == f.optLong("amount") / 1e8) return false
        o.put("fee_cur", cur).put("fee_amt", if (cur.isEmpty()) "" else a)
        return true
    }

    private fun body(x: Own.C): JSONObject {
        val o = JSONObject().put("txid", x.txid).put("vout", x.vout).put("title", title).put("description", desc).put("tags", tags)
        fee(o)
        if (lic != "alt" && lic != x.lic) o.put("license", lic)
        if (thumb.trim() != x.thumb) o.put("thumb", thumb.trim())
        file?.let { o.put("sd_hash", it.sd).put("w", it.dim?.w ?: 0).put("h", it.dim?.h ?: 0).put("dur", it.dim?.dur ?: 0) }
        return o
    }

    /** Was sich ändert, für die Übersicht vor dem Senden. Der dritte Teil sagt, ob der Wert ein Name ist und nicht übersetzt wird */
    fun news(): List<Triple<String, String, Boolean>> {
        val x = c ?: return emptyList()
        val o = body(x)
        val l = ArrayList<Triple<String, String, Boolean>>()
        if (o.has("fee_cur")) l.add(Triple("Neuer Preis", o.optString("fee_amt").ifEmpty { null }?.let { "$it LBC" } ?: "Kostenlos", o.optString("fee_amt").isNotEmpty()))
        if (o.has("license")) l.add(Triple("Neue Lizenz", if (lic.isEmpty()) "Keine Angabe" else Pub.LICENCES.firstOrNull { it.first == lic }?.second.orEmpty(), false))
        if (o.has("thumb")) l.add(Triple("Vorschaubild", if (thumb.isBlank()) "wird entfernt" else "wird ausgetauscht", false))
        file?.let { l.add(Triple("Neue Datei", it.name + " · " + Fmt.size(it.size), true)) }
        return l
    }

    fun go() {
        val x = c ?: return
        if (busy) return
        if (title.isBlank()) {
            msg = "Bitte einen Titel angeben"
            return
        }
        val q = quote
        if (q == null) {
            msg = "prüfe …"
            hold({ msg = it }) { here ->
                store(here)
                if (!here()) return@hold
                val j = ask("/api/update/preview", body(x))
                if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
                if (here()) {
                    quote = j
                    msg = ""
                }
            }
            return
        }
        if (pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return
        }
        msg = "signiere und sende …"
        val o = body(x).put("pw", pw).put("expect_fee", q.optLong("fee"))
        pw = ""
        hold({ msg = if (it == "nicht erreichbar") LOST else it }) { here ->
            val j = ask("/api/update/send", o)
            if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
            if (here()) {
                sent = j.optString("txid")
                up = false
                quote = null
                msg = ""
            }
            Own.touched()
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun EditForm(close: () -> Unit) = Card(Modifier.padding(bottom = 14.dp), 13.dp) {
    val p = pal
    val ctx = LocalContext.current
    val e = Edit
    val x = e.c ?: return@Card
    if (e.sent.isNotEmpty()) return@Card Sent("Gesendet. Transaktion", e.sent, "Die Änderung erscheint nach der Bestätigung.")
    val wide = Modifier.padding(top = 9.dp).fillMaxWidth()
    T(if (german) "„${x.head}“ ändern" else "Edit “${x.head}”", 15f, 600, lh = 20f, raw = true)
    // Anderswo dürfen Texte länger sein: So lang wie bisher dürfen sie bleiben
    Field(e.title, "Titel", wide) { e.title = it.take(maxOf(200, x.title.length)); e.dirty() }
    Field(e.desc, "Beschreibung", wide.heightIn(min = 96.dp), single = false) { e.desc = it.take(maxOf(1500, x.desc.length)); e.dirty() }
    Field(e.tags, "Tags, durch Komma getrennt (höchstens 5)", wide) { e.tags = it; e.dirty() }
    Price(e.cur, e.amt, x.fee?.let { it.optString("cur") != "LBC" } == true) { c, a -> e.cur = c; e.amt = a; e.dirty() }
    val alt = if (x.lic.isEmpty() && x.license.isNotEmpty()) listOf("alt" to tr("Bisherige Lizenz") + ": " + x.license) else emptyList()
    Select(alt + Pub.LICENCES.map { (k, n) -> k to tr(n) }, e.lic, wide, raw = true) { e.lic = it; e.dirty() }

    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { u -> if (u != null) e.picture(ctx, u) }
    val r = RoundedCornerShape(12.dp)
    Row(Modifier.padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.width(150.dp).aspectRatio(16 / 9f).clip(r).background(p.soft).border(1.dp, p.bd, r), Alignment.Center) {
            T("Kein Bild", 12.5f, 400, p.mut)
            if (e.thumb.isNotBlank()) AsyncImage(thumbUrl(e.thumb) ?: e.thumb, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        }
        Column(Modifier.padding(start = 12.dp)) {
            Btn("Bild wählen …", live = !e.busy) { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }
            if (e.thumb.isNotBlank()) Btn("Entfernen", live = !e.busy) { e.noPicture() }
        }
    }
    if (e.tmsg.isNotEmpty()) Hint(e.tmsg, Modifier.padding(top = 4.dp))
    var hand by remember(x.claim) { mutableStateOf(false) }
    T((if (hand) "▾ " else "▸ ") + tr("Oder eine Bild-Adresse eintragen"), 13.5f, 400, p.mut, Modifier.tap { hand = !hand }.padding(vertical = 8.dp), raw = true)
    if (hand) PlainField(e.thumb, "Vorschaubild-Adresse (optional, https://…)", Modifier.fillMaxWidth().padding(bottom = 4.dp)) { e.thumb = it.trim(); e.dirty() }

    val bring = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { u -> if (u != null) e.bring(ctx, u) }
    val new = e.file
    FlowRow(Modifier.padding(top = 6.dp)) {
        T(tr("Datei") + "  ", 13.5f, 600, raw = true)
        T(if (new != null) new.name + " · " + Fmt.size(new.size) else Own.info[x.claim]?.file.orEmpty().let { if (it.isEmpty()) "" else "$it · " } + Fmt.size(x.size), 13.5f, 400, p.mut, raw = true)
    }
    FlowRow {
        if (new == null && e.text == null && e.isText) Btn("Text ändern", live = !e.busy) { e.open(ctx) }
        Btn("Datei austauschen …", live = !e.busy) { bring.launch("*/*") }
        if (new != null) Btn("Alte Datei behalten", live = !e.busy) { e.keep() }
    }
    if (new == null && e.ready.isNotEmpty()) Select(listOf("" to tr("Oder eine vorbereitete Datei nehmen")) + e.ready.map { it.sd to it.name + " · " + Fmt.size(it.size) }, "", Modifier.padding(top = 4.dp), raw = true) { sd -> e.ready.firstOrNull { it.sd == sd }?.let { e.choose(it) } }
    e.text?.let { t -> Field(t, "Text", wide.heightIn(min = 220.dp), single = false) { e.text = it; e.dirty() } }
    if (e.fmsg.isNotEmpty()) Hint(e.fmsg, Modifier.padding(top = 4.dp))

    e.quote?.let { q ->
        Column(Modifier.padding(top = 9.dp)) {
            Say("Adresse", q.optString("name"))
            e.news().forEach { (k, v, raw) -> Say(k, if (raw) v else tr(v)) }
            Say("Gebühr", feeLine(q))
            Say("Einsatz", tr("bleibt unverändert") + " (" + Fmt.lbc(q.optLong("bid")) + ")")
            Hint("Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.", Modifier.padding(top = 4.dp))
        }
        PwField(e.pw, { e.pw = it }, "Passwort zur Bestätigung", wide) { e.go() }
    }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn(if (e.quote == null) "Kosten prüfen" else "Änderung senden", main = true, live = !e.busy) { e.go() }
        Btn("Abbrechen", Modifier.padding(start = 8.dp)) {
            e.close()
            close()
        }
    }
    if (e.msg.isNotEmpty()) Hint(e.msg, Modifier.padding(top = 2.dp, bottom = 4.dp))
}
