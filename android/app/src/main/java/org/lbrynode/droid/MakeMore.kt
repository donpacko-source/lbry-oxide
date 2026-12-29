package org.lbrynode.droid

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import java.text.DateFormat
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date

private val HEX40 = Regex("[0-9a-f]{40}", RegexOption.IGNORE_CASE)
private val LEAF = Color(0xff2f9e6b)

/* ---- Statistik ---- */

/** Abrufe der eigenen Videos von diesem Node */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.StatPage() {
    val p = pal
    var v by remember { mutableStateOf<JSONObject?>(null) }
    var mine by remember { mutableStateOf<List<Own.C>?>(null) }
    var err by remember { mutableStateOf("") }
    var pub by remember { mutableStateOf(false) }
    var msg by remember { mutableStateOf("") }
    var other by remember { mutableStateOf(false) }
    Lead("Statistik", "So oft wurden deine Videos von diesem Node abgerufen.")
    Poll(20_000) {
        Lib.pull()
        Api.get("/api/views").let {
            if (it.optBoolean("ok")) {
                v = it
                pub = it.optBoolean("public")
            }
        }
        try {
            mine = Own.all()
            Own.known()
            err = ""
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            err = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
        }
    }
    val j = v ?: return Hint("lade …")
    val items = j.sub("items")
    val own = HashMap<String, Own.C>()
    var unk = 0
    mine?.forEach { c -> Own.info[c.claim]?.sd.orEmpty().let { if (it.isEmpty()) unk++ else own[it] = c } }
    val all = items.keys().asSequence().toList().sortedByDescending { items.sub(it).optLong("t") }
    val me = all.filter { it in own }
    val oth = all.filter { it !in own }
    fun add(l: List<String>, k: String) = l.sumOf { items.sub(it).optLong(k) }
    if (mine != null) {
        Row(Modifier.padding(vertical = 10.dp), horizontalArrangement = Arrangement.spacedBy(30.dp)) {
            listOf("7 Tage" to "d7", "30 Tage" to "d30", "Gesamt" to "t").forEach { (n, k) ->
                Column {
                    T(nf(add(me, k)), 24f, 700, raw = true)
                    T(n, 13f, 400, p.mut, Modifier.padding(top = 2.dp))
                }
            }
        }
        me.forEach { sd ->
            val x = items.sub(sd)
            Line()
            Row(Modifier.fillMaxWidth().padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                Row(Modifier.weight(1f).tap { Own.info[own[sd]!!.claim]?.let { Play.open(it.copy(local = Own.here(own[sd]!!) == true)) } }, verticalAlignment = Alignment.CenterVertically) {
                    Ic(Icons.play, 10.dp, LEAF, fill = true)
                    T(own[sd]!!.head, 15f, 600, modifier = Modifier.padding(start = 8.dp), max = 1, raw = true)
                }
                T(nf(x.optLong("t")), 15f, 700, modifier = Modifier.padding(start = 10.dp), raw = true)
            }
            val s = x.optJSONArray("s")?.let { a -> (0 until a.length()).map { a.optLong(it) } }.orEmpty()
            val mx = maxOf(1L, s.maxOrNull() ?: 1)
            Row(Modifier.fillMaxWidth().height(34.dp).padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.Bottom) {
                s.forEach { n -> Box(Modifier.weight(1f).height(if (n > 0) maxOf(3f, 26f * n / mx).dp else 2.dp).clip(RoundedCornerShape(2.dp)).background(LEAF.copy(alpha = if (n > 0) 1f else .25f))) }
            }
            Row(Modifier.fillMaxWidth().padding(top = 4.dp, bottom = 12.dp), Arrangement.SpaceBetween) {
                Hint("vor 14 Tagen")
                Hint("+" + nf(x.optLong("d7")) + " " + tr("in 7 Tagen"), raw = true)
                Hint("heute")
            }
        }
        if (unk > 0) Hint(tr("Nicht zugeordnet") + ": $unk", Modifier.padding(top = 6.dp), raw = true)
        val zero = own.keys.count { !items.has(it) }
        if (mine!!.isEmpty()) Hint("Du hast noch nichts veröffentlicht.")
        else if (zero > 0) Hint(if (me.isNotEmpty()) tr("Noch ohne Abruf") + ": $zero" else tr("Deine Videos wurden von diesem Node noch nicht abgerufen."), Modifier.padding(top = 6.dp), raw = true)
    } else if (err.isNotEmpty()) T(tr("Deine Videos lassen sich gerade nicht laden") + ": " + tr(err), 13.5f, 400, modifier = Modifier.padding(vertical = 8.dp), lh = 19.5f, raw = true)
    else Hint("lade …", Modifier.padding(vertical = 8.dp))
    if (oth.isNotEmpty()) {
        T((if (other) "▾ " else "▸ ") + tr(if (mine != null) "Andere Videos auf deinem Node" else "Alle Videos auf deinem Node") + ": " + nf(add(oth, "t")) + " " + tr("Abrufe"), 13.5f, 400, modifier = Modifier.padding(top = 12.dp).tap { other = !other }.padding(vertical = 6.dp), raw = true)
        if (other) {
            val file = Lib.all.associateBy { it.sd }
            if (oth.any { it !in file }) Hint("Graue Einträge liegen nicht mehr auf deinem Node.")
            oth.take(30).forEach { sd ->
                val f = file[sd]
                Row(Modifier.fillMaxWidth().tap { if (f != null) Play.open(Lib.item(f)) }.padding(vertical = 7.dp)) {
                    T(if (f != null) Lib.title(f) else Lib.meta[sd]?.t.orEmpty().ifEmpty { sd.take(12) + "…" }, 14f, 400, if (f != null) p.fg else p.mut, Modifier.weight(1f), max = 1, raw = true)
                    T(nf(items.sub(sd).optLong("t")), 14f, 400, p.mut, raw = true)
                }
            }
        }
    }
    Tick(pub, "Zahlen unter meinen Videos für alle anzeigen", Modifier.padding(top = 12.dp)) { on ->
        pub = on
        msg = "…"
        work {
            msg = try {
                val r = Api.post("/api/settings", JSONObject().put("views_public", if (on) "1" else "0").toString())
                if (r.optBoolean("ok")) "Gespeichert" else {
                    pub = !on
                    r.optString("error").ifEmpty { "Fehler" }
                }
            } catch (e: Exception) {
                pub = !on
                "Fehler"
            }
            delay(3_000)
            msg = ""
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
    Info("Was wird gezählt?") {
        Hint("Jeder Abruf vom Anfang eines Videos, auch durch andere Nodes. Ein Abruf ist deshalb nicht immer ein Zuschauer. Wer das Video über Odysee oder einen anderen Node ansieht, fehlt hier.")
        if (j.optLong("since") > 0) Hint(tr("Gezählt seit") + " " + day(j.optLong("since")), Modifier.padding(top = 6.dp), raw = true)
    }
}

/* ---- Planung ---- */

/** Eigene Notizen im Kalender, nur auf diesem Handy */
object Plan {
    class N(val id: String, val day: String, val text: String)

    val notes = mutableStateListOf<N>()

    init {
        try {
            val a = JSONArray(Store.get("plan").ifEmpty { "[]" })
            for (i in 0 until a.length()) a.getJSONObject(i).let { notes.add(N(it.optString("id"), it.optString("d"), it.optString("t"))) }
        } catch (e: Exception) {
        }
    }

    private fun save() = Store.put("plan", JSONArray().also { a -> notes.takeLast(500).forEach { a.put(JSONObject().put("id", it.id).put("d", it.day).put("t", it.text)) } }.toString())
    fun add(d: String, t: String) {
        notes.add(N(System.currentTimeMillis().toString(), d, t.take(140)))
        save()
    }

    fun del(n: N) {
        notes.remove(n)
        save()
    }

    fun key(c: Calendar): String = String.format(java.util.Locale.US, "%04d-%02d-%02d", c.get(Calendar.YEAR), c.get(Calendar.MONTH) + 1, c.get(Calendar.DAY_OF_MONTH))
    fun key(t: Long): String = key(Calendar.getInstance().apply { timeInMillis = t * 1000 })
}

private class Ev(val t: Long, val kind: String, val title: String, val note: Plan.N? = null)

private val EVC = mapOf("pub" to LEAF, "prem" to Color(0xffc9a14f), "note" to Color(0xff2f7df6))

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.PlanPage() {
    val p = pal
    var ev by remember { mutableStateOf<List<Ev>?>(null) }
    var msg by remember { mutableStateOf("") }
    val today = remember { Plan.key(Calendar.getInstance()) }
    var day by remember { mutableStateOf(today) }
    var ym by remember { mutableStateOf(Calendar.getInstance().let { it.get(Calendar.YEAR) * 12 + it.get(Calendar.MONTH) }) }
    var text by remember { mutableStateOf("") }
    Lead("Planung", "Dein Kalender: Veröffentlichtes, Premieren und eigene Notizen. Eine Premiere ist eine Ankündigung, die du jetzt veröffentlichst und die bis zu 7 Tage vorausliegt. Weiter entfernte Termine merkst du dir als Notiz. Notizen liegen nur auf diesem Handy.")
    val load = {
        msg = "lade … (der Server prüft deine Wallet, das kann etwas dauern)"
        work {
            msg = try {
                val now = System.currentTimeMillis() / 1000
                ev = Own.all().filter { it.release > 0 }.map { Ev(it.release, if (it.release > now) "prem" else "pub", it.head) }
                ""
            } catch (e: Exception) {
                if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
            }
        }
    }
    LaunchedEffect(Unit) { if (Own.list.isNotEmpty()) load() }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Btn("Kalender laden", c = p.fg) { load() }
        if (msg.isNotEmpty()) Hint(msg, Modifier.padding(start = 6.dp))
    }
    ev?.let { l ->
        val now = System.currentTimeMillis() / 1000
        val next = l.filter { it.kind == "prem" && it.t > now }.minByOrNull { it.t }
        if (next != null) FlowRow(Modifier.padding(top = 6.dp)) {
            val d = next.t - now
            T(tr("Nächste Premiere:") + " ", 13.5f, 700, raw = true)
            T(next.title + " · " + tr("in") + " " + if (d < 3600) "${maxOf(1, d / 60)} " + tr("Min.") else if (d < 86400) "${d / 3600} " + tr("Std.") else "${d / 86400} " + tr("Tagen"), 13.5f, 400, raw = true)
        } else if (l.isNotEmpty()) Hint("Keine Premiere angekündigt.")
    }
    val byDay = remember(ev, Plan.notes.size) { (ev.orEmpty().map { Plan.key(it.t) to it } + Plan.notes.map { it.day to Ev(0, "note", it.text, it) }).groupBy({ it.first }, { it.second }) }
    val cal = Calendar.getInstance().apply {
        clear()
        set(ym / 12, ym % 12, 1)
    }
    Row(Modifier.fillMaxWidth().padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("◀") { ym-- }
        T(SimpleDateFormat("MMMM yyyy", Fmt.loc).format(cal.time), 16f, 600, modifier = Modifier.weight(1f), align = TextAlign.Center, raw = true)
        Btn("▶") { ym++ }
        Btn("Heute") {
            day = today
            ym = Calendar.getInstance().let { it.get(Calendar.YEAR) * 12 + it.get(Calendar.MONTH) }
        }
    }
    val r = RoundedCornerShape(10.dp)
    Row(Modifier.fillMaxWidth().padding(top = 6.dp)) {
        val w = Calendar.getInstance().apply { set(2024, 0, 1) }
        repeat(7) {
            T(SimpleDateFormat("EE", Fmt.loc).format(w.time), 11.5f, 400, p.mut, Modifier.weight(1f), align = TextAlign.Center, raw = true)
            w.add(Calendar.DAY_OF_MONTH, 1)
        }
    }
    val off = (cal.get(Calendar.DAY_OF_WEEK) + 5) % 7
    val n = cal.getActualMaximum(Calendar.DAY_OF_MONTH)
    ((1..off).map { 0 } + (1..n)).chunked(7).forEach { wk ->
        Row(Modifier.fillMaxWidth().padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            repeat(7) { i ->
                val d = wk.getOrNull(i) ?: 0
                if (d == 0) return@repeat Box(Modifier.weight(1f).height(50.dp))
                val k = String.format(java.util.Locale.US, "%04d-%02d-%02d", ym / 12, ym % 12 + 1, d)
                Column(
                    Modifier.weight(1f).height(50.dp).clip(r).background(if (k == day) p.soft else Color.Transparent).border(2.dp, if (k == today) p.ac else Color.Transparent, r).tap { day = k },
                    Arrangement.Center, Alignment.CenterHorizontally,
                ) {
                    T(d.toString(), 13.5f, 400, p.mut, raw = true)
                    Row(Modifier.padding(top = 4.dp).height(7.dp), horizontalArrangement = Arrangement.spacedBy(3.dp)) { byDay[k]?.map { it.kind }?.distinct()?.sorted()?.forEach { Box(Modifier.size(7.dp).background(EVC[it]!!, CircleShape)) } }
                }
            }
        }
    }
    FlowRow(Modifier.padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        Hint("grün: veröffentlicht")
        Hint("gold: Premiere")
        Hint("blau: Notiz")
    }
    Card(Modifier.padding(top = 10.dp)) {
        val t = SimpleDateFormat("yyyy-MM-dd", java.util.Locale.US).parse(day) ?: Date()
        T(DateFormat.getDateInstance(DateFormat.FULL, Fmt.loc).format(t), 15f, 600, raw = true)
        val l = byDay[day].orEmpty().sortedBy { it.t }
        if (l.isEmpty()) Hint("An diesem Tag ist nichts eingetragen.", Modifier.padding(top = 6.dp))
        l.forEach { e ->
            Row(Modifier.fillMaxWidth().padding(top = 9.dp)) {
                Dot(EVC[e.kind]!!, 8.dp, Modifier.padding(top = 5.dp))
                Column(Modifier.weight(1f).padding(start = 9.dp)) {
                    T(tr(if (e.kind == "pub") "Veröffentlicht" else if (e.kind == "prem") "Premiere" else "Notiz") + if (e.t > 0) "  " + DateFormat.getTimeInstance(DateFormat.SHORT, Fmt.loc).format(Date(e.t * 1000)) else "", 13.5f, 600, EVC[e.kind]!!, raw = true)
                    T(e.title, 14f, 400, modifier = Modifier.padding(top = 2.dp), lh = 19f, raw = true)
                }
                e.note?.let { x -> Btn("Löschen") { Plan.del(x) } }
            }
        }
        Row(Modifier.padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Field(text, "Notiz, zum Beispiel „Video über Pi aufnehmen“", Modifier.weight(1f)) { text = it.take(140) }
            Btn("Notiz merken") {
                if (text.isNotBlank()) {
                    Plan.add(day, text.trim())
                    text = ""
                }
            }
        }
    }
    T("Bereit zum Veröffentlichen", 15f, 600, modifier = Modifier.padding(top = 18.dp, bottom = 6.dp))
    LaunchedEffect(Unit) {
        try {
            Box1.pull()
            Pub.known()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    val open = Box1.mine.filter { it.optBoolean("publishable") && !it.optBoolean("pub") && it.optString("sd_hash") !in Pub.done }
    if (open.isEmpty()) Hint("Es ist nichts vorbereitet. Lade unter „Hochladen“ eine Datei hoch und bereite sie vor.")
    open.forEach { x ->
        Line()
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            T(x.optString("name"), 14f, 400, modifier = Modifier.weight(1f), max = 1, raw = true)
            Btn("Veröffentlichen", c = p.fg) {
                Make.go("ve")
                Pub.open(x)
            }
        }
    }
}

/* ---- Playlists ---- */

/** Öffentliche Playlist anlegen oder eine eigene ändern. Der Entwurf bleibt beim Wechseln der Seite stehen. */
object NewList {
    class I(val id: String, val title: String, val own: Boolean)

    var chan by mutableStateOf("")
    var title by mutableStateOf("")
    var name by mutableStateOf("")
    var typed = false
    var desc by mutableStateOf("")
    var bid by mutableStateOf("0.001")
    val items = mutableStateListOf<I>()
    var mine by mutableStateOf<List<Own.C>?>(null)
    var msg by mutableStateOf("")
    var quote by mutableStateOf<JSONObject?>(null)
    var pw by mutableStateOf("")
    var busy by mutableStateOf(false)
    var sent by mutableStateOf("")

    /** Die Playlist, die gerade geändert wird. null: Es wird eine neue */
    var ed by mutableStateOf<Own.C?>(null)
        private set
    private var seq = 0

    /** Claim-ID einer Playlist, die auf der Seite gleich aufgehen soll */
    var want by mutableStateOf("")

    fun show(c: Own.C) {
        want = c.claim
        Make.go("pq")
    }

    /** Eine eigene Playlist zum Ändern öffnen, mit `null` zurück zu einer neuen */
    fun edit(c: Own.C?) {
        val me = ++seq
        ed = c
        items.clear()
        title = c?.title.orEmpty()
        desc = c?.desc.orEmpty()
        name = ""
        typed = false
        msg = ""
        sent = ""
        busy = false
        dirty()
        if (c == null) return
        Make.go("pq")
        busy = true
        msg = "Einträge werden geladen …"
        work {
            val ids = c.ids.orEmpty()
            val got = HashMap<String, Item>()
            for (x in ids.chunked(30)) {
                try {
                    Item.list(Api.get("/api/claims?ids=" + x.joinToString(",")).optJSONArray("items")).forEach { got[it.claim] = it }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                }
                if (me != seq) return@work
            }
            items.addAll(ids.map { k -> got[k]?.let { I(k, it.head, Acc.mine(it.channelId)) } ?: I(k, k.take(12) + "… (" + tr("nicht mehr im Netz") + ")", false) })
            msg = ""
            busy = false
        }
    }

    fun dirty() {
        quote = null
        pw = ""
    }

    fun add(id: String, t: String, own: Boolean): Boolean {
        if (items.any { it.id == id.lowercase() }) {
            msg = "Das Video ist schon in der Liste."
            return false
        }
        if (items.size >= 200) {
            msg = "Eine Playlist kann höchstens 200 Einträge haben."
            return false
        }
        items.add(I(id.lowercase(), t, own))
        msg = ""
        dirty()
        return true
    }

    fun body(): JSONObject = ed?.let { JSONObject().put("txid", it.txid).put("vout", it.vout).put("title", title.trim()).put("description", desc).put("tags", it.tags).put("ids", items.joinToString(",") { x -> x.id }) }
        ?: JSONObject().put("channel", chan).put("name", name.trim()).put("title", title.trim()).put("desc", desc).put("bid", bid.trim().replace(',', '.')).put("ids", items.joinToString(",") { it.id })

    fun check() {
        sent = ""
        dirty()
        msg = if (ed == null && chan.isEmpty()) "Wähle einen Kanal." else if (title.isBlank()) "Bitte einen Titel eingeben." else if (items.isEmpty()) "Füge mindestens ein Video hinzu." else ""
        if (msg.isNotEmpty() || busy) return
        run("lade …") {
            val j = ask(if (ed == null) "/api/playlist/preview" else "/api/update/preview", body())
            if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
            quote = j
        }
    }

    fun send() {
        val q = quote ?: return
        if (pw.isEmpty()) {
            msg = "Bitte das Wallet-Passwort eingeben."
            return
        }
        if (busy) return
        run("lade …", LOST) {
            val was = ed
            val j = ask(if (was == null) "/api/playlist/create" else "/api/update/send", body().put("pw", pw).put("expect_bid", q.optLong("bid")).put("expect_fee", q.optLong("fee")))
            pw = ""
            if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
            edit(null)
            sent = if (was == null) j.optString("claim_id") else "geändert"
            Own.touched()
        }
    }

    fun run(say: String, lost: String = "nicht erreichbar", f: suspend () -> Unit) {
        busy = true
        msg = say
        work {
            msg = try {
                f()
                ""
            } catch (e: Exception) {
                if (e is Failed) e.message ?: "Fehler" else lost
            } finally {
                busy = false
            }
        }
    }
}

/** Eine Adresse (lbry://…) oder Claim-ID nachschlagen */
private suspend fun find(v: String): List<JSONObject> {
    val j = if (HEX40.matches(v)) Api.get("/api/claims?ids=" + v.lowercase()) else Api.get("/api/resolve?u=" + Api.enc(v))
    if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
    return j.list("items")
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.PlayPage() {
    val p = pal
    var at by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    var head by remember { mutableStateOf<JSONObject?>(null) }
    var line by remember { mutableStateOf("") }
    val got = remember { mutableStateListOf<Item>() }
    var job by remember { mutableStateOf<Job?>(null) }
    val open = {
        val v = at.trim()
        job?.cancel()
        got.clear()
        head = null
        line = ""
        if (v.isEmpty()) msg = "Bitte eine Adresse oder Claim-ID eingeben." else {
            msg = "lade …"
            job = Store.scope.launch {
                msg = try {
                    val pl = find(v).firstOrNull { it.optString("kind") == "collection" } ?: throw Failed("Das ist keine Playlist.")
                    head = pl
                    val a = pl.optJSONArray("refs")
                    val refs = (0 until minOf(500, a?.length() ?: 0)).map { a!!.optString(it) }
                    if (refs.isEmpty()) throw Failed("Die Playlist ist leer.")
                    val m = HashMap<String, Item>()
                    refs.chunked(30).forEachIndexed { i, x ->
                        try {
                            Item.list(Api.get("/api/claims?ids=" + x.joinToString(",")).optJSONArray("items")).forEach { m[it.claim] = it }
                        } catch (e: CancellationException) {
                            throw e
                        } catch (e: Exception) {
                        }
                        msg = tr("lade …") + " ${minOf(refs.size, (i + 1) * 30)}/${refs.size}"
                    }
                    val l = refs.mapNotNull { m[it] }.filter { it.kind != "channel" }
                    got.addAll(l)
                    val miss = refs.size - l.size
                    line = "${l.size} " + tr("Einträge") + (if (miss > 0) " · $miss " + tr("nicht lesbar") else "") + if ((a?.length() ?: 0) >= 500) " · " + tr("Es werden die ersten 500 Einträge gezeigt.") else ""
                    ""
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
                }
            }
        }
    }
    Lead("Playlists", "Öffne die öffentliche Playlist eines anderen Creators. Gib die Adresse (lbry://…) oder die Claim-ID der Playlist ein. Eine eigene Playlist legst du darunter an. Deine privaten Listen findest du weiter unter „Listen“.")
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(at, "lbry://@kanal/playlist oder Claim-ID", Modifier.weight(1f), search = true, done = { open() }) { at = it.take(300) }
        Btn("Playlist öffnen", c = p.fg) { open() }
    }
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 6.dp))
    head?.let {
        T(it.optString("title").ifEmpty { it.optString("name") }, 15f, 600, modifier = Modifier.padding(top = 10.dp), raw = true)
        if (it.optString("description").isNotEmpty()) T(it.optString("description"), 13.5f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 19f, raw = true)
        if (line.isNotEmpty()) Hint(line, Modifier.padding(top = 4.dp), raw = true)
    }
    got.forEach { Box(Modifier.padding(top = 10.dp)) { VideoRow(it, 140.dp) } }
    Line(18.dp)
    val n = NewList
    LaunchedEffect(Acc.chans.size) { if (Acc.chans.none { it.name == n.chan }) n.chan = (Acc.channel ?: Acc.chans.firstOrNull())?.name.orEmpty() }
    LaunchedEffect(Unit) { Own.load() }
    LaunchedEffect(n.want) {
        if (n.want.isEmpty()) return@LaunchedEffect
        at = n.want
        n.want = ""
        open()
    }
    MyLists { at = it.claim; open() }
    val old = n.ed
    if (old != null) T(if (german) "„${old.head}“ ändern" else "Edit “${old.head}”", 17f, 700, modifier = Modifier.padding(top = 18.dp, bottom = 4.dp), lh = 22f, raw = true) else {
        Sec("Neue Playlist")
        Hint("Stelle eine öffentliche Playlist auf deinem Kanal zusammen. Sie kann eigene Videos und Videos anderer Creator enthalten und ist für alle sichtbar, auch in anderen LBRY-Apps. Das Anlegen ist ein Eintrag in der Blockchain: Der Einsatz bleibt hinterlegt und kommt zurück, wenn du die Playlist löschst. Dazu kommt eine kleine Gebühr.")
    }
    val lab = @Composable { s: String -> Hint(s, Modifier.padding(top = 11.dp, bottom = 5.dp)) }
    val full = Modifier.fillMaxWidth()
    if (old == null) {
        lab("Kanal")
        if (Acc.chans.isEmpty()) Hint("Noch kein Kanal.") else Select(Acc.chans.map { it.name to it.name }, n.chan, raw = true) { n.chan = it; n.dirty() }
    }
    lab("Titel der Playlist")
    Field(n.title, "", full) {
        n.title = it.take(maxOf(200, old?.title.orEmpty().length))
        if (!n.typed) n.name = Pub.slug(n.title)
        n.dirty()
    }
    if (old == null) {
        lab("Name in der Adresse")
        Field(n.name, "", full) { n.name = it.take(80); n.typed = true; n.dirty() }
    }
    lab("Beschreibung (optional)")
    Field(n.desc, "", full.heightIn(min = 78.dp), single = false) { n.desc = it.take(maxOf(1500, old?.desc.orEmpty().length)); n.dirty() }
    if (old == null) {
        lab("Einsatz in LBC")
        Field(n.bid, "", full, number = true) { n.bid = it; n.dirty() }
    }
    var own by remember { mutableStateOf("") }
    var flt by remember { mutableStateOf("") }
    var extra by remember { mutableStateOf("") }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Meine Videos laden") {
            own = "lade … (der Server prüft deine Wallet, das kann etwas dauern)"
            work {
                own = try {
                    n.mine = Own.all()
                    ""
                } catch (e: Exception) {
                    if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
                }
            }
        }
        if (own.isNotEmpty()) Hint(own, Modifier.padding(start = 6.dp))
    }
    n.mine?.let { l ->
        Field(flt, "Filter nach Titel", full) { flt = it }
        val rest = l.filter { x -> n.items.none { it.id == x.claim } && flt.trim().lowercase() in x.head.lowercase() }.take(200)
        LazyColumn(Modifier.fillMaxWidth().heightIn(max = 260.dp).padding(top = 6.dp)) {
            items(rest, key = { it.claim }) { x ->
                Line()
                Row(Modifier.fillMaxWidth().tap { n.add(x.claim, x.head, true) }, verticalAlignment = Alignment.CenterVertically) {
                    T(x.head, 15f, 400, modifier = Modifier.weight(1f), max = 1, raw = true)
                    T("+", 17f, 400, p.mut, Modifier.padding(14.dp, 8.dp), raw = true)
                }
            }
        }
    }
    lab("Video eines anderen hinzufügen: Adresse oder Claim-ID")
    Row(verticalAlignment = Alignment.CenterVertically) {
        Field(extra, "lbry://@kanal/video", Modifier.weight(1f)) { extra = it.take(300) }
        Btn("Hinzufügen", live = !n.busy) {
            val v = extra.trim()
            if (v.isEmpty()) n.msg = "Bitte eine Adresse oder Claim-ID eingeben." else n.run("lade …") {
                val x = find(v).firstOrNull { it.optString("kind") != "channel" && it.optString("kind") != "collection" } ?: throw Failed("Das ist ein Kanal oder eine Playlist, kein Video.")
                if (n.add(x.optString("claim_id"), x.optString("title").ifEmpty { x.optString("name") }, false)) extra = "" else throw Failed(n.msg)
            }
        }
    }
    if (n.msg.isNotEmpty()) Hint(n.msg, Modifier.padding(top = 6.dp))
    T("Einträge der Playlist", 15f, 600, modifier = Modifier.padding(top = 14.dp, bottom = 4.dp))
    if (n.items.isEmpty()) Hint("Noch nichts hinzugefügt.")
    n.items.forEachIndexed { i, x ->
        Line()
        Row(verticalAlignment = Alignment.CenterVertically) {
            T("${i + 1}", 13.5f, 400, p.mut, Modifier.width(24.dp), raw = true)
            T(x.title + if (x.own) "  " + tr("eigenes") else "", 14f, 400, modifier = Modifier.weight(1f), max = 1, raw = true)
            if (i > 0) Btn("▲") { n.items.add(i - 1, n.items.removeAt(i)); n.dirty() }
            if (i < n.items.size - 1) Btn("▼") { n.items.add(i + 1, n.items.removeAt(i)); n.dirty() }
            Btn("✕") { n.items.removeAt(i); n.dirty() }
        }
    }
    Row(Modifier.padding(top = 10.dp)) {
        Btn(if (old == null) "Gebühr prüfen" else "Kosten prüfen", c = p.fg, live = !n.busy) { n.check() }
        if (old != null) Btn("Abbrechen", live = !n.busy) { n.edit(null) }
    }
    n.quote?.let { q ->
        Card(Modifier.padding(top = 8.dp)) {
            T(q.optString("url").ifEmpty { q.optString("name") }, 14f, 600, raw = true)
            Say("Einträge", n.items.size.toString())
            Say("Einsatz", Fmt.lbc(q.optLong("bid")).let { if (old == null) it else tr("bleibt unverändert") + " ($it)" })
            Say("Gebühr", Fmt.lbc(q.optLong("fee")))
        }
        PwField(n.pw, { n.pw = it }, "Wallet-Passwort", Modifier.padding(top = 10.dp).fillMaxWidth()) { n.send() }
        Btn(if (old == null) "Playlist veröffentlichen" else "Änderung senden", Modifier.padding(top = 4.dp), c = p.fg, live = !n.busy) { n.send() }
    }
    if (n.sent == "geändert") T("Gesendet. Die Änderung ist nach der Bestätigung sichtbar (etwa 5 Minuten).", 13.5f, 400, modifier = Modifier.padding(top = 8.dp), lh = 19.5f)
    else if (n.sent.isNotEmpty()) {
        T("Veröffentlicht. Sie wird nach der nächsten Bestätigung sichtbar (etwa 2 bis 3 Minuten). Die Claim-ID steht oben im Feld zum Öffnen, damit du sie danach kontrollieren kannst.", 13.5f, 400, modifier = Modifier.padding(top = 8.dp), lh = 19.5f)
        LaunchedEffect(n.sent) { at = n.sent }
    }
}

/** Die eigenen öffentlichen Playlists. Unbestätigtes steht oben und lässt sich noch nicht ändern. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.MyLists(open: (Own.C) -> Unit) {
    val l = Own.lists
    if (l.isEmpty()) return
    var del by remember { mutableStateOf("") }
    Sec("Deine Playlists")
    l.forEach { c ->
        Line()
        Column(Modifier.padding(vertical = 8.dp)) {
            T(c.head, 15f, 600, lh = 20f, raw = true)
            val n = c.ids.orEmpty().size
            T("$n " + tr(if (n == 1) "Eintrag" else "Einträge") + if (c.waits) " · " + tr("wird bestätigt") else "", 13f, 400, pal.mut, Modifier.padding(top = 2.dp), raw = true)
            FlowRow {
                Btn("Öffnen") { open(c) }
                if (!c.waits) {
                    Btn("Ändern") { NewList.edit(c) }
                    Btn("Löschen") {
                        del = c.claim
                        Del.start(c)
                    }
                }
            }
            if (del == c.claim && Del.id == c.claim) Card(Modifier.padding(top = 6.dp), 13.dp) { DelBody { del = "" } }
        }
    }
}

/* ---- Viele auf einmal ändern ---- */

private object Bulk {
    class P(val c: Own.C, val title: String, val desc: String, val tags: String)

    var rows by mutableStateOf<List<Own.C>?>(null)
    val sel = mutableStateMapOf<String, Boolean>()
    val state = mutableStateMapOf<String, Pair<String, Color?>>()
    var op by mutableStateOf("tag_add")
    var a by mutableStateOf("")
    var b by mutableStateOf("")
    var plan by mutableStateOf<List<P>>(emptyList())
    var skip = 0
    var fee by mutableStateOf("")
    var note by mutableStateOf("")
    var pw by mutableStateOf("")
    var sure by mutableStateOf(false)
    var prog by mutableStateOf("")
    var job by mutableStateOf<Job?>(null)

    val OPS = listOf(
        "tag_add" to "Tag hinzufügen", "tag_del" to "Tag entfernen", "desc_append" to "Text an die Beschreibung anhängen", "desc_prepend" to "Text an den Anfang der Beschreibung setzen",
        "desc_replace" to "In der Beschreibung ersetzen", "title_replace" to "Im Titel ersetzen", "title_prefix" to "Vor den Titel setzen", "title_suffix" to "An den Titel anhängen",
    )

    private fun norm(s: String) = s.split(',').map { it.trim().lowercase() }.filter { it.isNotEmpty() }

    private fun change(c: Own.C): P {
        var ti = c.title
        var de = c.desc
        val tg = norm(c.tags).toMutableList()
        when (op) {
            "tag_add" -> norm(a).forEach { if (it !in tg && tg.size < 5) tg.add(it) }
            "tag_del" -> tg.removeAll(norm(a))
            "desc_append" -> if (a.isNotEmpty() && !de.endsWith(a)) de = if (de.isEmpty()) a else "$de\n\n$a"
            "desc_prepend" -> if (a.isNotEmpty() && !de.startsWith(a)) de = if (de.isEmpty()) a else "$a\n\n$de"
            "desc_replace" -> if (a.isNotEmpty()) de = de.replace(a, b)
            "title_replace" -> if (a.isNotEmpty()) ti = ti.replace(a, b)
            "title_prefix" -> if (a.isNotEmpty() && !ti.startsWith(a)) ti = a + ti
            "title_suffix" -> if (a.isNotEmpty() && !ti.endsWith(a)) ti += a
        }
        return P(c, ti, de, tg.joinToString(", "))
    }

    fun dirty() {
        plan = emptyList()
        fee = ""
        note = ""
    }

    fun make() {
        skip = 0
        plan = rows.orEmpty().filter { sel[it.claim] == true }.map { change(it) }.filter { n ->
            val same = n.title == n.c.title && n.desc == n.c.desc && n.tags == norm(n.c.tags).joinToString(", ")
            val bad = n.title.length > 200 || n.desc.length > 1500 || n.title.isBlank()
            if (same || bad) {
                skip++
                state[n.c.claim] = (if (bad && !same) "Beschreibung zu lang" else "") to null
            }
            !same && !bad
        }
    }

    /** Welche Angabe sich ändert: vorher und nachher */
    fun diff(p: P): Pair<String, String> = if (p.title != p.c.title) p.c.title to p.title else if (p.desc != p.c.desc) p.c.desc to p.desc else norm(p.c.tags).joinToString(", ") to p.tags

    private fun body(p: P) = JSONObject().put("txid", p.c.txid).put("vout", p.c.vout).put("title", p.title).put("description", p.desc).put("tags", p.tags)

    fun preview() {
        fee = ""
        note = if (sel.values.none { it }) "Wähle zuerst Videos aus." else ""
        plan = emptyList()
        if (note.isNotEmpty()) return
        make()
        if (plan.isEmpty()) {
            note = "Bei keinem der ausgewählten Videos würde sich etwas ändern."
            return
        }
        val l = plan
        fee = "prüfe …"
        work {
            fee = try {
                val j = ask("/api/update/preview", body(l[0]))
                if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
                val x = j.optLong("fee") / 1e8
                tr("Gebühr etwa") + " " + num(x, 4) + " " + tr("LBC je Eintrag, insgesamt etwa") + " " + num(x * l.size, 3) + " LBC."
            } catch (e: Exception) {
                tr("Die Gebühr konnte nicht berechnet werden:") + " " + tr(if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar")
            }
        }
    }

    fun go() {
        if (job?.isActive == true) return
        if (plan.isEmpty()) make()
        prog = if (plan.isEmpty()) "Bei keinem der ausgewählten Videos würde sich etwas ändern." else if (!sure) "Bitte bestätige zuerst die Vorschau." else if (pw.isEmpty()) "Bitte das Wallet-Passwort eingeben." else ""
        if (prog.isNotEmpty()) return
        val l = plan
        val key = pw
        l.forEach { state[it.c.claim] = "wartet" to null }
        job = Store.scope.launch {
            var ok = 0
            var bad = 0
            fun paint() {
                prog = tr("Fertig:") + " ${ok + bad} " + tr("von") + " ${l.size} · $ok " + tr("gesendet") + if (bad > 0) " · $bad " + tr("mit Fehler") else ""
            }
            paint()
            try {
                run@ for (p in l) {
                    var tries = 0
                    while (true) {
                        state[p.c.claim] = "läuft …" to null
                        val err = try {
                            val v = ask("/api/update/preview", body(p))
                            if (!v.optBoolean("ok")) v.optString("error").ifEmpty { "Fehler" } else {
                                val j = ask("/api/update/send", body(p).put("pw", key).put("expect_fee", v.optLong("fee")))
                                if (j.optBoolean("ok")) "" else j.optString("error").ifEmpty { "Fehler" }
                            }
                        } catch (e: CancellationException) {
                            throw e
                        } catch (e: Exception) {
                            "nicht erreichbar"
                        }
                        if (err.isEmpty()) {
                            ok++
                            state[p.c.claim] = "gesendet" to LEAF
                            paint()
                            break
                        }
                        if (Regex("Guthaben reicht nicht|unbestätigt|Zahlung läuft|Es läuft schon").containsMatchIn(err) && tries < 20) {
                            tries++
                            state[p.c.claim] = "wartet auf Bestätigung, neuer Versuch folgt" to null
                            delay(60_000)
                            continue
                        }
                        state[p.c.claim] = tr("Fehler:") + " " + tr(err) to GOLD
                        bad++
                        paint()
                        if (Regex("Passwort|Fehlversuche|Prüfung").containsMatchIn(err)) break@run
                        break
                    }
                }
            } finally {
                l.forEach { if (state[it.c.claim]?.first in setOf("wartet", "läuft …", "wartet auf Bestätigung, neuer Versuch folgt")) state[it.c.claim] = "angehalten" to null }
                pw = ""
                plan = emptyList()
                prog += "\n" + tr("Geänderte Einträge erscheinen in der Liste erst nach der Bestätigung im nächsten Block.")
                Own.touched()
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.BulkPage() {
    val p = pal
    val b = Bulk
    var msg by remember { mutableStateOf("") }
    var flt by remember { mutableStateOf("") }
    Lead("Sammelbearbeitung", "Ändere Titel, Beschreibung oder Tags mehrerer Videos auf einmal. Jede Änderung ist ein Eintrag in der Blockchain und kostet eine kleine Gebühr in LBC. Vorschaubild und Kategorie lassen sich hier nicht ändern.")
    Hint("Der Node gibt nur bestätigte Münzen aus. Hast du wenig Guthaben in einer Münze, wird etwa ein Eintrag pro Block (ungefähr alle 2,5 Minuten) geändert. Lass diese Seite dann offen, bis alles durch ist.")
    Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        Btn("Meine Videos laden", c = p.fg) {
            msg = "lade … (der Server prüft deine Wallet, das kann etwas dauern)"
            work {
                msg = try {
                    val l = Own.all(true)
                    b.rows = l
                    if (l.isEmpty()) "Nichts veröffentlicht oder noch nicht bestätigt." else ""
                } catch (e: Exception) {
                    if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
                }
            }
        }
        if (msg.isNotEmpty()) Hint(msg, Modifier.padding(start = 6.dp))
    }
    val l = b.rows ?: return
    if (l.isEmpty()) return
    val shown = l.filter { flt.trim().lowercase() in it.head.lowercase() }
    Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(flt, "Filter nach Titel", Modifier.weight(1f)) { flt = it }
        Btn("Alle") { shown.forEach { b.sel[it.claim] = true }; b.dirty() }
        Btn("Keine") { b.sel.clear(); b.dirty() }
    }
    Hint("${b.sel.values.count { it }} " + tr("ausgewählt"), Modifier.padding(vertical = 6.dp), raw = true)
    val r = RoundedCornerShape(12.dp)
    LazyColumn(Modifier.fillMaxWidth().heightIn(max = 340.dp).clip(r).border(1.dp, p.bd, r)) {
        items(shown, key = { it.claim }) { c ->
            val on = b.sel[c.claim] == true
            Row(Modifier.fillMaxWidth().tap { b.sel[c.claim] = !on; b.dirty() }.padding(12.dp, 9.dp), verticalAlignment = Alignment.CenterVertically) {
                TickBox(on)
                T(c.head, 13.5f, 400, modifier = Modifier.weight(1f).padding(start = 10.dp), max = 1, raw = true)
                b.state[c.claim]?.let { (s, k) -> if (s.isNotEmpty()) T(s, 12f, 400, k ?: p.mut, Modifier.padding(start = 8.dp), max = 1) }
            }
            Line()
        }
    }
    Card(Modifier.padding(top = 12.dp)) {
        Select(Bulk.OPS, b.op) { b.op = it; b.dirty() }
        val two = b.op.endsWith("_replace")
        Field(b.a, if (b.op.startsWith("tag")) "Tags, durch Komma getrennt" else if (two) "Suchen nach" else "Text", Modifier.padding(top = 7.dp).fillMaxWidth()) { b.a = it; b.dirty() }
        if (two) Field(b.b, "Ersetzen durch", Modifier.padding(top = 7.dp).fillMaxWidth()) { b.b = it; b.dirty() }
        Btn("Vorschau", Modifier.padding(top = 4.dp)) { b.preview() }
        if (b.note.isNotEmpty()) Hint(b.note)
        if (b.plan.isNotEmpty()) {
            T("${b.plan.size} " + tr("würden sich ändern:"), 13.5f, 600, raw = true)
            if (b.skip > 0) Hint("${b.skip} " + tr("ohne Änderung oder nicht möglich:").trimEnd(':'), raw = true)
            b.plan.take(3).forEach { x ->
                val (v, n) = b.diff(x)
                Column(Modifier.padding(top = 8.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).border(1.dp, p.bd, RoundedCornerShape(10.dp)).padding(10.dp, 8.dp)) {
                    T(x.c.head, 13.5f, 600, raw = true, lh = 18f)
                    T(tr("vorher:") + " " + v.take(160).ifEmpty { "–" }, 13f, 400, p.mut, Modifier.padding(top = 3.dp), raw = true, lh = 18f)
                    T(tr("nachher:") + " " + n.take(160).ifEmpty { "–" }, 13f, 400, modifier = Modifier.padding(top = 2.dp), raw = true, lh = 18f)
                }
            }
        }
        if (b.fee.isNotEmpty()) T(b.fee, 13.5f, 400, modifier = Modifier.padding(top = 8.dp), lh = 19f)
    }
    Card(Modifier.padding(top = 12.dp)) {
        PwField(b.pw, { b.pw = it }, "Wallet-Passwort", Modifier.fillMaxWidth()) { b.go() }
        Tick(b.sure, "Ich habe Vorschau und Gebühr geprüft", Modifier.padding(top = 4.dp)) { b.sure = it }
        val runs = b.job?.isActive == true
        Row {
            Btn("Änderungen senden", c = p.fg, live = !runs) { b.go() }
            if (runs) Btn("Stopp") { b.job?.cancel() }
        }
        if (b.prog.isNotEmpty()) T(b.prog, 13.5f, 400, modifier = Modifier.padding(top = 4.dp), lh = 19.5f)
    }
}

/* ---- Kommentare ---- */

private object Words {
    class K(val j: JSONObject, val claim: String, val on: String) {
        val id: String = j.optString("id")
        val time: Long = j.optLong("time")
        val chan: String = j.optString("channel_id")
    }

    var all by mutableStateOf<List<K>>(emptyList())
    var vids by mutableIntStateOf(0)
    var bad by mutableIntStateOf(0)
    var why by mutableStateOf("")
    var msg by mutableStateOf("")
    var fail by mutableStateOf("")
    var busy by mutableStateOf(false)
    var seen by mutableStateOf(0L)
    var most by mutableIntStateOf(25)
    var own by mutableStateOf(false)
    var at = 0L

    fun load(force: Boolean) {
        if (busy) return
        busy = true
        fail = ""
        msg = "Suche deine Videos …"
        work {
            try {
                Acc.pull()
                seen = Store.get("kmseen").toLongOrNull() ?: 0
                val cl = Own.all(force).sortedWith(compareByDescending<Own.C> { it.release }.thenByDescending { it.height }).take(25)
                vids = cl.size
                bad = 0
                why = ""
                var done = 0
                val out = ArrayList<K>()
                val rest = ArrayDeque(cl)
                // Vier zugleich. Ein Fehler wird gezählt und angezeigt, nicht verschluckt.
                (0 until 4).map {
                    Store.scope.async {
                        while (true) {
                            val c = rest.removeFirstOrNull() ?: break
                            try {
                                val j = Api.get("/api/comments?claim_id=${c.claim}&page=1", 25_000)
                                if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
                                j.list("items").forEach { out.add(K(it, c.claim, c.head)) }
                            } catch (e: CancellationException) {
                                throw e
                            } catch (e: Exception) {
                                bad++
                                if (why.isEmpty()) why = if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar"
                            }
                            done++
                            msg = tr("lade") + " $done/${cl.size} …"
                        }
                    }
                }.forEach { it.await() }
                all = out.sortedByDescending { it.time }
                most = 25
                at = System.currentTimeMillis()
                msg = ""
                if (bad > 0) fail = tr(if (bad >= vids) "Die Kommentare lassen sich gerade nicht laden" else "Nicht bei allen Videos geladen") + " (${vids - bad}/$vids): " + tr(why)
                Make.counted(all.count { !Acc.mine(it.chan) })
                all.maxOfOrNull { it.time }?.let { if (it > seen) Store.put("kmseen", it.toString()) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                msg = ""
                fail = tr("Deine Videos lassen sich gerade nicht laden") + ": " + tr(if (e is Failed) e.message ?: "Fehler" else "nicht erreichbar")
            } finally {
                busy = false
            }
        }
    }
}

@Composable
fun ColumnScope.TalkPage() {
    val p = pal
    val w = Words
    LaunchedEffect(Unit) { if (System.currentTimeMillis() - w.at > 120_000) w.load(false) }
    Lead("Kommentare")
    val l = w.all.filter { w.own || !Acc.mine(it.chan) }
    val mine = w.all.count { Acc.mine(it.chan) }
    val neu = l.count { it.time > w.seen }
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Hint(tr(w.msg).ifEmpty { "${l.size} " + tr(if (l.size == 1) "Kommentar" else "Kommentare") + if (neu > 0) " · $neu " + tr("neu") else "" }, Modifier.weight(1f), raw = true)
        Btn("Aktualisieren", live = !w.busy) { w.load(true) }
    }
    if (w.fail.isNotEmpty()) T(w.fail, 13.5f, 400, modifier = Modifier.padding(vertical = 6.dp), lh = 19.5f, raw = true)
    if (l.isEmpty() && !w.busy && w.at > 0) Hint(if (w.vids == 0) "Du hast noch nichts veröffentlicht." else if (mine > 0) "Bisher gibt es nur deine eigenen Kommentare." else if (w.bad >= w.vids) "" else "Zu deinen Videos hat noch niemand kommentiert.", Modifier.padding(top = 12.dp))
    l.take(w.most).forEach { k -> androidx.compose.runtime.key(k.id) { WordRow(k) } }
    if (l.size > w.most) Btn("Mehr anzeigen") { w.most += 25 }
    if (mine > 0) Tick(w.own, "Meine eigenen Kommentare anzeigen", Modifier.padding(top = 12.dp)) { w.own = it }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun WordRow(k: Words.K) {
    val p = pal
    var open by remember { mutableStateOf(false) }
    val n = k.j.optString("channel_name").ifEmpty { "?" }
    Column {
        Line()
        T(k.on, 12.5f, 400, p.mut, Modifier.padding(top = 10.dp).tap {
            work { Item.list(Api.get("/api/claims?ids=" + k.claim).optJSONArray("items")).firstOrNull()?.let { Play.open(it) } }
        }, max = 1, raw = true)
        FlowRow(Modifier.padding(top = 3.dp)) {
            T(n, 13.5f, 600, modifier = Modifier.tap { if (k.chan.isNotEmpty()) Store.channel(k.chan, n) }, raw = true)
            T("  ·  " + Fmt.ago(k.time) + if (k.j.optString("parent_id").let { it.isNotEmpty() && it != "null" }) "  ·  " + tr("Antwort") else "", 13.5f, 400, p.mut, raw = true)
            if (k.time > Words.seen) T("  " + tr("neu"), 13.5f, 600, LEAF, raw = true)
        }
        T(k.j.optString("text"), 15f, 400, modifier = Modifier.padding(top = 4.dp), lh = 21f, raw = true)
        Btn("Antworten") { open = !open }
        if (open) Reply(k.claim, k.id) { open = false }
    }
}

/** Antwort auf einen Kommentar. Ist die Wallet gesperrt, wird das Passwort hier abgefragt. */
@Composable
private fun Reply(claim: String, parent: String, close: () -> Unit) {
    var t by remember { mutableStateOf("") }
    var ch by remember { mutableStateOf(Acc.channel?.name.orEmpty()) }
    var pw by remember { mutableStateOf("") }
    var lock by remember { mutableStateOf(false) }
    var msg by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    Column(Modifier.padding(bottom = 10.dp)) {
        Field(t, "Deine Antwort …", Modifier.fillMaxWidth().heightIn(min = 64.dp), single = false) { t = it.take(2000) }
        if (Acc.chans.size > 1) Select(Acc.chans.map { it.name to it.name }, ch, Modifier.padding(top = 6.dp), raw = true) { ch = it }
        if (lock) PwField(pw, { pw = it }, "Wallet-Passwort", Modifier.padding(top = 6.dp).fillMaxWidth()) {}
        Row(verticalAlignment = Alignment.CenterVertically) {
            Btn("Senden", c = pal.fg, live = !busy) {
                if (t.isBlank() || ch.isEmpty()) return@Btn
                busy = true
                msg = "…"
                work {
                    msg = try {
                        if (lock && pw.isNotEmpty()) {
                            Acc.unlock(pw)?.let { throw Failed(it) }
                            pw = ""
                            lock = false
                        }
                        val j = ask("/api/comments/create", JSONObject().put("channel", ch).put("claim_id", claim).put("text", t.trim()).put("parent_id", parent))
                        if (j.optBoolean("ok")) {
                            t = ""
                            "Gesendet."
                        } else if ("gesperrt" in j.optString("error")) {
                            lock = true
                            "Das Wallet ist gesperrt. Gib dein Passwort ein und sende erneut."
                        } else j.optString("error").ifEmpty { "Fehler" }
                    } catch (e: Exception) {
                        if (e is Failed) e.message ?: "Fehler" else "Fehler"
                    } finally {
                        busy = false
                    }
                }
            }
            Btn("Abbrechen", on = close)
        }
        if (msg.isNotEmpty()) Hint(msg)
    }
}

/* ---- Sichern ---- */

@Composable
private fun Box2(title: String, content: @Composable ColumnScope.() -> Unit) = Card(Modifier.padding(top = 12.dp)) {
    T(title, 15.5f, 600, modifier = Modifier.padding(bottom = 4.dp))
    content()
}

/** Liegt der Kanal vollständig hier, reicht der Platz, ist der Schlüssel gesichert? */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.SafePage() {
    val p = pal
    var size by remember { mutableStateOf<JSONObject?>(null) }
    var free by remember { mutableStateOf(0L) }
    var ss by remember { mutableStateOf<Pair<Int, Int>?>(null) }
    var kept by remember { mutableStateOf(Store.get("wbk")) }
    Lead("Sicherung", "Hier siehst du, wie viel von deinem Kanal sicher bei dir liegt, ob dein Speicher dafür reicht und ob du deinen Kanalschlüssel gesichert hast.")
    Poll(20_000) {
        Acc.pull()
        if (Acc.chans.isNotEmpty()) size = Api.get("/api/chansize?ids=" + Acc.chans.joinToString(",") { it.id } + "&want=1").sub("sizes")
        free = Api.get("/api/sysinfo").optLong("disk_free")
        val a = JSONArray(Api.text("/api/streams"))
        val l = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.filter { it.optBoolean("complete") }
        ss = l.size to l.count { it.optBoolean("offer") }
    }
    // Vor den Kästen rechnen: Jeder Kasten zeichnet sich für sich neu
    val known = Acc.chans.map { size?.optJSONObject(it.id) }.filter { it != null && !(it.optLong("upd") == 0L && (it.optJSONObject("part")?.optInt("cnt") ?: 0) == 0) }.map { it!! }
    val tot = known.sumOf { it.optLong("bytes") }
    val loc = known.sumOf { minOf(it.optLong("local"), it.optLong("bytes")) }
    val unk = known.size < Acc.chans.size || known.any { it.optBoolean("counting") }
    Box2("Sicherungsstatus") {
        if (Acc.chans.isEmpty()) Hint("Du hast hier noch keinen Kanal. Lege ihn unter „Veröffentlichen“ an.")
        Acc.chans.forEach { c ->
            T(c.name, 14f, 600, modifier = Modifier.padding(top = 8.dp), raw = true)
            val r = size?.optJSONObject(c.id)
            if (r == null || r.optLong("upd") == 0L && (r.optJSONObject("part")?.optInt("cnt") ?: 0) == 0) {
                Hint(if (r?.optBoolean("counting") == true) "wird gezählt …" else "Die Größe ist noch nicht bekannt.", Modifier.padding(top = 5.dp))
                return@forEach
            }
            val b = r.optLong("bytes")
            val h = minOf(r.optLong("local"), b)
            Bar(if (b > 0) h.toFloat() / b else 0f, LEAF, Modifier.padding(top = 5.dp))
            FlowRow(Modifier.padding(top = 6.dp)) {
                T(sz(h) + " ", 13.5f, 600, raw = true)
                T(tr("von") + " " + sz(b) + " " + tr("gesichert"), 13.5f, 400, raw = true)
                if (r.optBoolean("counting")) T(" " + tr("wird gezählt …"), 13.5f, 400, p.mut, raw = true)
            }
        }
        ss?.let { (n, o) ->
            FlowRow(Modifier.padding(top = 10.dp)) {
                T(tr("Vollständige Streams auf diesem Node:") + " $n " + tr("davon im Netz angeboten:") + " $o", 13.5f, 400, raw = true, lh = 19.5f)
            }
            if (n > 0 && o < n) T("Nicht alle vollständigen Streams werden angeboten. Prüfe die Sichtbarkeit in den Einstellungen.", 13.5f, 400, GOLD, Modifier.padding(top = 5.dp), lh = 19.5f)
        }
        Hint("Gesichert heißt: das Video liegt vollständig auf deinem Node. Wie viele Kopien andere Nodes haben, zählt der Node noch nicht.", Modifier.padding(top = 8.dp))
    }
    Box2("Speicher-Rechner") {
        if (Acc.chans.isEmpty() || tot == 0L && unk) Hint(if (Acc.chans.isEmpty()) "Du hast hier noch keinen Kanal. Lege ihn unter „Veröffentlichen“ an." else "Die Größe ist noch nicht bekannt.") else {
            val need = maxOf(0L, tot - loc)
            val row = @Composable { k: String, v: Long -> FlowRow(Modifier.padding(top = 5.dp)) { T(tr(k) + " ", 13.5f, 400, p.mut, raw = true); T(sz(v), 13.5f, 600, raw = true) } }
            row("Dein Kanal:", tot)
            row("Schon bei dir:", loc)
            row("Zu laden:", need)
            if (free > 0) {
                row("Freier Platz auf diesem Node:", free)
                val left = free - need
                val ok = left >= 0 && left >= need / 10 + 5_000_000_000L
                T(
                    if (left < 0) tr("Es fehlen etwa") + " " + sz(-left) + ". " + tr("Schließe eine Platte an (Node → Speicher).") else tr(if (ok) "Der Platz reicht." else "Der Platz reicht knapp. Plane etwas Reserve ein."),
                    13.5f, 600, if (ok) LEAF else GOLD, Modifier.padding(top = 8.dp), lh = 19f, raw = true,
                )
            }
            if (unk) Hint("wird gezählt …", Modifier.padding(top = 5.dp))
        }
    }
    Box2("Kanalschlüssel sichern") {
        T("Der Schlüssel deines Kanals steckt in den 12 Wörtern deines Wallets. Ohne sie ist der Kanal verloren, auch wenn alle Videos im Netz bleiben. Schreibe sie auf Papier und bewahre sie getrennt vom Rechner auf.", 13.5f, 400, lh = 19.5f)
        if (Acc.exists == false) T("Es gibt noch kein Wallet auf diesem Node. Lege zuerst eines an.", 13.5f, 400, GOLD, Modifier.padding(top = 8.dp), lh = 19f) else {
            Tick(kept.isNotEmpty(), "Ich habe die 12 Wörter auf Papier gesichert", Modifier.padding(top = 4.dp)) {
                kept = if (it) SimpleDateFormat("yyyy-MM-dd", java.util.Locale.US).format(Date()) else ""
                Store.put("wbk", kept)
            }
            T(if (kept.isNotEmpty()) tr("Bestätigt am") + " " + kept else tr("Noch nicht bestätigt: Ohne gesicherte Wörter kannst du den Kanal nicht wiederherstellen."), 13.5f, 400, if (kept.isNotEmpty()) p.fg else GOLD, lh = 19f, raw = true)
        }
        Hint("Dieser Haken wird nur auf diesem Handy gemerkt und ersetzt keine Prüfung.", Modifier.padding(top = 6.dp))
        Btn("Zum Wallet") { openArea("wallet") }
    }
}

/** Anleitung: Inhalte von Odysee mit eigenen Nodes im Netz halten */
@Composable
fun ColumnScope.OdyseePage() {
    val p = pal
    var kind by remember { mutableStateOf("unk") }
    var say by remember { mutableStateOf(listOf("Prüfung läuft …", "Der Node fragt deinen Router. Das dauert einen Moment.")) }
    var line by remember { mutableStateOf("") }
    Poll(15_000) {
        suspend fun get(u: String) = try {
            Api.get(u, 12_000)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            null
        }
        val pm = get("/api/portmap")
        val br = get("/api/bridge")
        val vo = get("/api/volumes")
        val reach = br?.optJSONObject("reach")
        val v4 = pm?.optString("v4").orEmpty()
        val v6 = pm?.optString("v6").orEmpty()
        when {
            br?.optString("mode") == "serve" -> {
                kind = "ok"
                say = listOf("Dieser Node läuft auf einem Server", "Er läuft selbst als Brücke und hat eine öffentliche Adresse. Du brauchst keine Portfreigabe und keinen zweiten VPS.", "Die Schritte unten gelten für Creator, die von zuhause anbieten. Sie tragen die Brücken-ID dieses Nodes bei sich ein.")
            }
            reach?.optBoolean("ok") == true || v4 == "ok" || v6 == "ok" -> {
                kind = "ok"
                say = listOf("Von außen erreichbar", "Dein Anschluss ist von außen erreichbar. Du kannst direkt von zuhause anbieten und brauchst keinen VPS. Weiter mit Schritt 4.")
            }
            v4 == "suche" || v6 == "suche" -> {
                kind = "wait"
                say = listOf("Prüfung läuft …", "Der Node fragt deinen Router. Das dauert einen Moment.")
            }
            pm != null || reach != null -> {
                val why = when {
                    pm?.optString("ext_kind") in setOf("cgnat", "dslite") -> "Dein Anbieter teilt die öffentliche Adresse mit anderen (CGNAT oder DS-Lite). Eine Portfreigabe hilft hier nicht."
                    v4 == "abgelehnt" -> "Der Router hat die Freigabe abgelehnt."
                    v4 == "kein_router" -> "Der Router lässt keine Freigabe per Programm zu oder wurde nicht gefunden."
                    reach?.optString("why") == "zu" -> "Router oder Firewall blockiert den Port."
                    else -> "Weder der Router noch die Prüfung über eine Brücke konnten eine Freigabe bestätigen."
                }
                kind = "no"
                say = listOf("Nicht erreichbar", "Von außen kommt niemand zu dir.", why, "Nimm den Weg über deinen eigenen VPS (Schritte 2 und 3).")
            }
            else -> {
                kind = "unk"
                say = listOf("Prüfung hier nicht möglich", "Dieses Gerät kann die Erreichbarkeit nicht selbst messen (zum Beispiel am Handy). Wenn du am Router keine Freigabe einrichten kannst, nimm den Weg über den VPS.")
            }
        }
        val m = br?.optString("mode")
        line = tr("Brücke:") + " " + when (m) {
            "seed" -> tr(if (br.optBoolean("connected")) "mit der Brücke verbunden" else "verbinde …") + br.optString("id").let { if (it.isEmpty()) "" else " · " + tr("Eigene ID") + " " + it.take(16) + "…" }
            "serve" -> tr("Dieser Node läuft selbst als Brücke") + " · " + br.optInt("seeders") + " " + tr("Seeder verbunden")
            else -> tr("aus")
        }
        vo?.optJSONObject("current")?.let { c -> line += " · " + tr("Speicher:") + " " + if (c.optBoolean("missing")) tr("nicht erreichbar, Laufwerk prüfen") else nf(c.optLong("files")) + " " + tr("Blobs") }
    }
    Lead("Inhalte von Odysee sichern", "Ein Video bleibt nur im Netz, solange jemand es anbietet. Wenn Odysee wegfällt, tragen die Nodes der Creator selbst. So bringst du deinen Kanal zuverlässig ins Netz, ohne öffentliche Brücken und ohne fremde Server.")
    val r = RoundedCornerShape(14.dp)
    val edge = if (kind == "ok") LEAF else if (kind == "no") GOLD else p.bd
    Column(Modifier.padding(top = 10.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, edge, r).padding(14.dp)) {
        T(say[0], 15f, 600)
        say.drop(1).forEach { T(it, 13.5f, 400, modifier = Modifier.padding(top = 5.dp), lh = 19.5f) }
    }
    if (line.isNotEmpty()) T(line, 13.5f, 400, modifier = Modifier.padding(top = 9.dp), lh = 19.5f, raw = true)
    T("So kommt dein Pi mit Speicher ins Netz", 13.5f, 600, modifier = Modifier.padding(top = 16.dp, bottom = 6.dp))
    val node = @Composable { a: String, b: String ->
        Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).border(1.dp, p.bd, RoundedCornerShape(12.dp)).padding(11.dp, 9.dp)) {
            T(a, 14f, 600)
            T(b, 12.5f, 400, p.mut, Modifier.padding(top = 2.dp))
        }
    }
    val way = @Composable { s: String ->
        Row(Modifier.padding(start = 16.dp).height(28.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.width(2.dp).height(28.dp).background(p.bd))
            T(s, 12.5f, 400, p.mut, Modifier.padding(start = 18.dp))
        }
    }
    node("Raspberry Pi mit Speicher", "Seeder zu Hause, USB-Platte oder SSD")
    way("baut die Verbindung selbst nach außen auf (iroh)")
    node("VPS oder Heim-Anschluss mit Portfreigabe", "Brücke, nur eine Tür, speichert nichts")
    way("holt Blobs nur bei Bedarf")
    node("LBRY-Apps und Zuschauer", "finden deine Videos wie gewohnt")
    val iroh = @Composable { Btn("Zur iroh-Karte") { openArea("netz") } }
    iroh()
    Info("Wie komme ich an meinen Schlüssel von Odysee?", true) {
        Hint("Die Odysee-App bietet keinen Schlüssel-Export. Ob die Anmeldung in der LBRY-Desktop-App mit derselben E-Mail dein Konto lädt, ist nicht bestätigt. Neuere Konten mit Wander haben eine Wiederherstellungsphrase, sichere sie. Ohne Schlüssel kannst du den Kanal nicht übernehmen, deine Videos bleiben aber im Netz, solange jemand sie anbietet. Alles Weitere klärt der Odysee-Support. Bewahre Schlüssel und Phrase nur auf deinem eigenen Gerät auf.")
    }
    val step = @Composable { n: Int, a: String, b: String, end: @Composable () -> Unit ->
        Row(Modifier.padding(top = 14.dp)) {
            T("$n.", 15.5f, 600, modifier = Modifier.width(24.dp), raw = true)
            Column {
                T(a, 15.5f, 600, lh = 21f)
                Hint(b, Modifier.padding(top = 4.dp))
                end()
            }
        }
    }
    step(1, "Prüfen, ob du einen VPS brauchst", "Die Prüfung oben läuft automatisch. Steht dort „Von außen erreichbar“, kannst du direkt von zuhause anbieten und gleich zu Schritt 4 springen. Sonst brauchst du Schritt 2 und 3.") {}
    step(2, "Eigenen VPS einrichten (nur ohne Portfreigabe)", "Miete einen kleinen Linux-Server (Debian oder Ubuntu) mit öffentlicher IPv4-Adresse. Er leitet nur Verbindungen weiter, dein Speicher bleibt zuhause. Installiere dort den Node und öffne in der Firewall den UDP-Port 7843 sowie die Ports, die dir die Brücken-Karte nennt. Öffne die Oberfläche des VPS nur per SSH-Tunnel, nie offen im Internet. Wähle im Reiter „iroh“ die Rolle „Brücke“ und stelle unter „Brücke“ den Zugang auf „Nur Eingeladene“, dann nutzt nur dein Heim-Node die Brücke. Kopiere dort deine Brücken-ID.") { iroh() }
    step(3, "Node zuhause installieren (PC oder Pi)", "Installiere denselben Node auf deinem PC oder Pi und wähle im Reiter „iroh“ die Rolle „Seeder“. Trage unter der Szene bei „Fest eintragen“ die Brücken-ID deines VPS ein. Sobald die Szene eine Verbindung zeigt, erreicht dich das Netz auch hinter Mobilfunk, CGNAT oder einem Router ohne Freigabe. Kopiere deine „Seeder-ID“ und trage sie beim VPS unter „Nur Eingeladene“ ein.") { iroh() }
    step(4, "Speicher anschließen", "Schließe eine USB-Platte oder SSD an den PC oder Pi an und binde sie unter „Node → Speicher → Externe Speicher“ ein. Plane Platz ein: Ein durchschnittliches Video ist etwa 216 MB groß, 1 TB reicht für rund 4.600 davon.") { Btn("Zum Speicher") { openArea("speicher") } }
    step(5, "Inhalte bereitstellen", "Veröffentliche neue Videos über „Hochladen“ und „Veröffentlichen“. Für bestehende Videos deines Kanals öffne das Kanalmenü und wähle „Alle Videos laden“, lass die Sichtbarkeit an und den Node laufen. Jedes Video, das du vollständig hast und anbietest, bleibt im Netz.") {}
    Hint("Bis die Veröffentlichung steht, bekommst du das Programm und die Anleitung für den VPS im LBRY-Discord. Rechtliches zur Brücke (Sitzungsprotokoll, Haftung) findest du bei „Brücke“. Das ist keine Rechtsberatung.", Modifier.padding(top = 14.dp))
}
