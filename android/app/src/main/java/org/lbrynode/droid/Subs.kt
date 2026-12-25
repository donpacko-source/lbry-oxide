package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import java.text.NumberFormat

/** Abonnierte Kanäle: Liste, Regel je Kanal, Gruppen. */
object Subs {
    class S(val id: String, val name: String, val auto: Boolean, val announce: Boolean, val checked: Long, val fresh: Int) {
        val title: String get() = Item.clean(name).ifBlank { id.take(8) }
    }

    /** Größe eines Kanals und wie viel davon hier liegt */
    class Z(val bytes: Long, val local: Long, val text: String)

    var all by mutableStateOf<List<S>>(emptyList())
        private set
    var loaded by mutableStateOf(false)
        private set
    var state by mutableStateOf("")
        private set
    var now by mutableStateOf(0L)
        private set
    val size = mutableStateMapOf<String, Z>()
    val live = mutableStateMapOf<String, Boolean>()
    var sort by mutableStateOf("new")
    var fresh by mutableStateOf(false)
    var group by mutableStateOf("")

    /** Gruppen und „Alles sichern“ merkt sich nur dieses Gerät, wie bisher die Webseite */
    var groups by mutableStateOf<Map<String, String>>(emptyMap())
        private set
    private var rules: Set<String> = emptySet()

    fun init(g: String, r: String) {
        groups = map(g)
        rules = map(r).filter { it.value == "all" }.keys
    }

    private fun map(s: String): Map<String, String> = try {
        JSONObject(s).let { j -> j.keys().asSequence().associateWith { j.optString(it) } }
    } catch (e: Exception) {
        emptyMap()
    }

    private fun save() {
        Store.put("subgroups", JSONObject(groups).toString())
        Store.put("subrule", JSONObject(rules.associateWith { "all" }).toString())
    }

    private fun take(j: JSONObject) {
        val a = j.optJSONArray("subs") ?: return
        all = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.map {
            S(it.optString("id"), it.optString("name"), it.optBoolean("auto"), it.optBoolean("announce"), it.optLong("last_check"), it.optInt("last_new"))
        }
        now = j.optLong("now")
        state = if (j.optBoolean("busy")) j.optString("status").ifEmpty { "prüfe …" } else ""
        loaded = true
    }

    suspend fun pull() {
        try {
            take(Api.get("/api/subs"))
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    suspend fun sizes() {
        if (all.isEmpty()) return
        try {
            val s = Api.get("/api/chansize?ids=" + all.joinToString(",") { it.id } + "&want=1").optJSONObject("sizes") ?: return
            val nf = NumberFormat.getInstance(Fmt.loc)
            for (x in all) {
                val r = s.optJSONObject(x.id) ?: continue
                val part = r.optJSONObject("part")?.optInt("cnt") ?: 0
                val b = r.optLong("bytes")
                val h = r.optLong("local")
                size[x.id] = Z(
                    b, h,
                    if (r.optLong("upd") > 0) (if (h > 0) tr("bei dir") + " " + short(h) + " " + tr("von") + " " else "") + (if (r.optBoolean("approx")) "≈ " else "") + short(b) + " · " + nf.format(r.optInt("cnt")) + " " + tr("Beiträge") +
                        (if (r.optBoolean("counting")) " · " + tr("aktualisiere …") else "")
                    else if (part > 0) (if (german) "zähle: ${nf.format(part)} Beiträge bisher" else "counting: ${nf.format(part)} posts so far")
                    else tr("wartet auf Zählung"),
                )
            }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    suspend fun lives() {
        for (x in all.take(25)) try {
            live[x.id] = Api.get("/api/live?id=" + x.id).let { it.optBoolean("ok") && it.optBoolean("live") }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    private fun short(b: Long): String {
        val l = Fmt.loc
        return when {
            b >= 1L shl 40 -> String.format(l, "%.2f TB", b / (1L shl 40).toDouble())
            b >= 10L shl 30 -> String.format(l, "%.0f GB", b / (1L shl 30).toDouble())
            b >= 1L shl 30 -> String.format(l, "%.1f GB", b / (1L shl 30).toDouble())
            b >= 1L shl 20 -> String.format(l, "%.0f MB", b / (1L shl 20).toDouble())
            b >= 1024 -> "${b / 1024} KB"
            else -> "$b B"
        }
    }

    private fun post(path: String) {
        Store.scope.launch {
            try {
                val j = Api.post(path)
                if (j.optBoolean("ok", true)) take(j) else Store.say(j.optString("error", "Fehler"))
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
        }
    }

    fun check() = post("/api/subs/check")
    fun drop(x: S) = post("/api/subs/del?id=" + x.id)
    fun offer(x: S) = post("/api/subs/set?id=" + x.id + "&announce=" + if (x.announce) 0 else 1)

    /** view: nur ansehen, new: neue behalten, all: alles sichern */
    fun rule(x: S): String = if (!x.auto) "view" else if (x.id in rules) "all" else "new"

    fun rule(x: S, r: String) {
        rules = if (r == "all") rules + x.id else rules - x.id
        save()
        post("/api/subs/set?id=" + x.id + "&auto=" + if (r == "view") 0 else 1)
        if (r == "all") Store.scope.launch {
            try {
                val j = Api.post("/api/getall/start?id=" + x.id + "&name=" + Api.enc(x.name))
                Store.say(tr("Alles sichern") + ": " + if (j.optBoolean("ok", true)) tr("Das Laden aller Videos hat begonnen.") else tr(j.optString("error", "Fehler")))
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
        }
    }

    fun put(x: S, g: String) {
        groups = if (g.isEmpty()) groups - x.id else groups + (x.id to g)
        if (group.isNotEmpty() && group !in groups.values) group = ""
        save()
    }

    fun shown(): List<S> {
        val nm = compareBy<S> { it.title.lowercase() }
        return all.filter { (!fresh || it.fresh > 0) && (group.isEmpty() || groups[it.id] == group) }.sortedWith(
            when (sort) {
                "az" -> nm
                "size" -> compareByDescending<S> { size[it.id]?.bytes ?: 0 }.then(nm)
                "mine" -> compareByDescending<S> { size[it.id]?.local ?: 0 }.then(nm)
                else -> compareByDescending<S> { it.fresh }.then(nm)
            },
        )
    }
}

@Composable
private fun Pill(s: String, on: Boolean, modifier: Modifier = Modifier, raw: Boolean = false, act: () -> Unit) =
    T(s, 14f, 500, if (on) pal.ac else pal.mut, modifier.tap(act).padding(vertical = 8.dp), raw = raw)

@Composable
fun SubsScreen() {
    val p = pal
    BackHandler { openArea("abos") }
    LaunchedEffect(Unit) {
        var n = 0
        while (true) {
            if (Store.visible && Store.ready) {
                Subs.pull()
                if (n % 3 == 0) Subs.sizes()
                if (n % 38 == 0) launch { Subs.lives() }
                n++
            }
            delay(8_000)
        }
    }
    val sorts = listOf("new" to "Neu zuerst", "az" to "A–Z", "size" to "Größe", "mine" to "Auf deinem Node")
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(Side, 0.dp, Side, 24.dp)) {
        item("head") {
            T(tr("Abos").uppercase(), 11f, 700, p.mut, Modifier.padding(2.dp, 10.dp), ls = .14f, raw = true)
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(top = 4.dp, bottom = 6.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                var at by remember { mutableStateOf(Rect.Zero) }
                Pill("↕ " + tr(sorts.first { it.first == Subs.sort }.second), false, Modifier.onGloballyPositioned { at = it.boundsInRoot() }, true) {
                    Pop.open(at, sorts.map { (k, n) -> Pop.I(n, on = Subs.sort == k) { Subs.sort = k; Store.put("subsort", k) } })
                }
                val n = Subs.all.count { it.fresh > 0 }
                Pill(tr("Nur Neues") + if (n > 0) " ($n)" else "", Subs.fresh, raw = true) { Subs.fresh = !Subs.fresh }
                Subs.groups.values.toSortedSet().forEach { g -> Pill(g, Subs.group == g, raw = true) { Subs.group = if (Subs.group == g) "" else g } }
            }
            if (!Subs.loaded) T("lade …", 13f, 400, p.mut, Modifier.padding(vertical = 10.dp))
            else if (Subs.all.isEmpty()) Empty("Noch keine Abos.")
        }
        items(Subs.shown(), key = { it.id }) { SubRow(it) }
        item("foot") {
            Row(Modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                T("Jetzt prüfen", 14f, 500, p.mut, Modifier.tap { Subs.check() }.padding(10.dp, 12.dp))
                T(Subs.state, 13f, 400, p.mut)
            }
            T("Neue Videos abonnierter Kanäle werden automatisch geladen (Prüfung alle 15 Minuten). Kanäle abonnierst du in der Kanalansicht oben.", 13f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 19.5f)
        }
    }
}

/** Hinweis, wenn es noch nichts gibt. */
@Composable
fun Empty(s: String, modifier: Modifier = Modifier) {
    val p = pal
    val r = RoundedCornerShape(14.dp)
    Column(modifier.fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).padding(20.dp, 30.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        T("i", 18f, 700, p.mut)
        T(s, 14f, 400, p.mut, Modifier.padding(top = 16.dp), align = TextAlign.Center, lh = 20f)
    }
}

@Composable
private fun SubRow(x: Subs.S) {
    val p = pal
    val z = Subs.size[x.id]
    val g = Subs.groups[x.id]
    val rule = Subs.rule(x)
    val open = { Store.channel(x.id, x.title) }
    var at by remember { mutableStateOf(Rect.Zero) }
    LaunchedEffect(x.id) { Chans.want(x.id, x.title) }
    Column(Modifier.drawBehind { drawRect(p.bd, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }) {
        Row(Modifier.fillMaxWidth().tap(open).padding(12.dp, 10.dp, 0.dp, 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Avatar(x.title, 52.dp, Chans.img[x.id])
            Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    T(x.title, 16f, 700, max = 1, raw = true, modifier = Modifier.weight(1f, false))
                    if (x.fresh > 0) T("${x.fresh} " + tr("neu"), 11f, 700, Color(0xff04110f), Modifier.background(p.ac, CircleShape).padding(8.dp, 2.dp), raw = true)
                    if (Subs.live[x.id] == true) T("● Live", 11f, 700, Color(0xffff6b5e))
                }
                T(z?.text ?: tr("wartet auf Zählung"), 13f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1, raw = true)
                Box(Modifier.padding(top = 6.dp, bottom = 5.dp).fillMaxWidth().height(3.dp).clip(CircleShape).background(p.soft)) {
                    if (z != null && z.bytes > 0 && z.local > 0) Box(Modifier.fillMaxWidth((z.local.toFloat() / z.bytes).coerceIn(.02f, 1f)).height(3.dp).background(p.ac))
                }
                T(
                    listOf(
                        tr(if (rule == "all") "Alles sichern" else if (rule == "new") "Neue behalten" else "Nur ansehen"), g.orEmpty(),
                        if (x.checked > 0) tr("geprüft") + " " + Fmt.ago(System.currentTimeMillis() / 1000 - maxOf(0, Subs.now - x.checked)) else tr("noch nicht geprüft"),
                    ).filter { it.isNotEmpty() }.joinToString(" · "),
                    12.5f, 400, p.mut, lh = 17f, raw = true,
                )
            }
            MenuButton {
                listOf(
                    Pop.I("Videos ansehen", act = open),
                    Pop.I("Unterstützen") { Tip.open("", x.id, x.title, true) },
                    Pop.I("Nur ansehen", on = rule == "view") { Subs.rule(x, "view") },
                    Pop.I("Neue behalten", on = rule == "new") { Subs.rule(x, "new") },
                    Pop.I("Alles sichern", on = rule == "all") { Subs.rule(x, "all") },
                    Pop.I("Im Netz anbieten", on = x.announce) { Subs.offer(x) },
                    Pop.I(tr("Gruppe") + (if (g != null) ": $g" else "") + " …", raw = true) {
                        Pop.open(
                            at,
                            Subs.groups.values.toSortedSet().map { n -> Pop.I(n, raw = true, on = n == g) { Subs.put(x, n) } } +
                                Pop.I("Neue Gruppe …") { Ask.input("Name der Gruppe", "", "Anlegen", 24) { Subs.put(x, it) } } +
                                if (g != null) listOf(Pop.I("Aus Gruppe entfernen", danger = true) { Subs.put(x, "") }) else emptyList(),
                        )
                    },
                    Pop.I("Abo entfernen", danger = true) { Subs.drop(x) },
                )
            }
            Box(Modifier.width(0.dp).height(30.dp).onGloballyPositioned { at = it.boundsInRoot() })
        }
    }
}

/** „Listen“: Reposts, „Später ansehen“ und eigene Listen, als Blatt über der Seite. */
@Composable
fun ListsSheet() {
    val p = pal
    val cur = Lists.at
    LaunchedEffect(Unit) { Lists.load() }
    BackHandler { if (cur.isEmpty()) Lists.show = false else Lists.at = "" }
    val r = RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)
    val l = Lists.all.firstOrNull { it.id == cur }
    Box(Modifier.fillMaxSize().background(Color(0x8c000000)).tap { Lists.show = false }, Alignment.BottomCenter) {
        Column(Modifier.fillMaxWidth().heightIn(max = 620.dp).clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.padding(16.dp, 14.dp, 16.dp, 18.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                T(if (cur == "repost") "Reposts" else l?.let { Lists.name(it) } ?: tr("Listen"), 16f, 700, max = 1, raw = true, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { Lists.show = false }.padding(10.dp, 6.dp))
            }
            Column(Modifier.verticalScroll(rememberScrollState())) {
                if (cur.isNotEmpty()) Row {
                    T("← Alle Listen", 14f, 400, p.mut, Modifier.tap { Lists.at = "" }.padding(10.dp, 10.dp))
                    if (l != null && l.id != "later") {
                        T("Umbenennen", 14f, 400, p.mut, Modifier.tap { Ask.input("Neuer Name", l.title, "Umbenennen", 80) { Lists.rename(l.id, it) } }.padding(10.dp, 10.dp))
                        T("Liste löschen", 14f, 400, p.mut, Modifier.tap {
                            Ask.open(if (german) "Liste „${l.title}“ löschen? Die Videos selbst bleiben erhalten." else "Delete the list “${l.title}”? The videos themselves stay.", "Löschen") { Lists.drop(l.id) }
                        }.padding(10.dp, 10.dp))
                    }
                }
                when {
                    cur == "repost" -> {
                        if (Lists.reposts.isEmpty()) T("Noch nichts gepostet. Tippe bei Videos, Beiträgen oder Kommentaren auf „Reposten\".", 13f, 400, p.mut, Modifier.padding(4.dp, 8.dp), lh = 19f)
                        Lists.reposts.forEach { x -> ListRow(x.title, x.author + (if (x.t > 0) (if (x.author.isEmpty()) "" else " · ") + Fmt.ago(x.t) else ""), "", { Lists.unpick(x.id) }) { if (x.name.isNotEmpty()) Lists.go(x.name, x.claim) } }
                    }
                    l != null -> {
                        if (l.items.isEmpty()) T(
                            if (german) "Noch leer. Tippe bei einem Video auf ⋯ und wähle „${if (l.id == "later") "Später ansehen" else "Zu Liste hinzufügen"}“."
                            else "Still empty. Tap ⋯ on a video and choose “${if (l.id == "later") "Watch later" else "Add to list"}”.",
                            13f, 400, p.mut, Modifier.padding(4.dp, 8.dp), lh = 19f, raw = true,
                        )
                        l.items.sortedByDescending { it.t }.forEach { x -> ListRow(x.title, x.author, x.thumb, { Lists.remove(l.id, x.claim) }) { Lists.go(x.name, x.claim) } }
                    }
                    else -> {
                        fun n(k: Int) = "$k " + tr(if (k == 1) "Eintrag" else "Einträge")
                        ListRow("Reposts", n(Lists.reposts.size), null) { Lists.at = "repost" }
                        Lists.all.forEach { x -> ListRow(Lists.name(x), n(x.n), null) { Lists.at = x.id } }
                        var t by remember { mutableStateOf("") }
                        val add = {
                            if (t.isNotBlank()) Lists.create(t.trim(), null)
                            t = ""
                        }
                        Row(Modifier.padding(4.dp, 10.dp, 0.dp, 0.dp), verticalAlignment = Alignment.CenterVertically) {
                            Field(t, "Neue Liste …", Modifier.weight(1f), done = add) { t = it.take(80) }
                            T("Anlegen", 14f, 500, modifier = Modifier.tap(add).padding(14.dp, 12.dp))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ListRow(title: String, sub: String, thumb: String?, del: (() -> Unit)? = null, on: () -> Unit) {
    val p = pal
    Row(
        Modifier.fillMaxWidth().drawBehind { drawRect(p.bd, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }.tap(on).padding(4.dp, 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        thumb?.let { thumbUrl(it) }?.let { AsyncImage(it, null, Modifier.padding(end = 10.dp).size(80.dp, 45.dp).clip(RoundedCornerShape(8.dp)).background(p.soft), contentScale = ContentScale.Crop) }
        Column(Modifier.weight(1f)) {
            T(title, 15f, 700, max = 2, lh = 19f, raw = true)
            if (sub.isNotEmpty()) T(sub, 13f, 400, p.mut, Modifier.padding(top = 5.dp), max = 1, raw = true)
        }
        if (del != null) Box(Modifier.size(40.dp).tap(del), Alignment.Center) { Ic(Icons.close, 14.dp, p.mut, stroke = 2f) }
    }
}

/** Tip oder Support. Rechnen und Senden macht der Node über dieselbe Schnittstelle wie die Webseite, das Passwort bleibt nur bis zum Absenden stehen. */
object Tip {
    class To(val name: String, val id: String, val title: String)

    var to by mutableStateOf<To?>(null)
        private set
    var support by mutableStateOf(false)
    var amount by mutableStateOf("0.01")
    var busy by mutableStateOf(false)
        private set
    var msg by mutableStateOf("")
    var quote by mutableStateOf<JSONObject?>(null)
        private set
    var done by mutableStateOf("")
        private set

    fun open(name: String, id: String, title: String, sup: Boolean = false) {
        if (!Acc.on) {
            Acc.login = true
            return
        }
        support = sup
        amount = Prefs.get("tipdef").ifEmpty { "0.01" }
        msg = ""
        done = ""
        quote = null
        to = To(name, id, title)
    }

    fun close() {
        to = null
        quote = null
    }

    fun change() {
        quote = null
    }

    private fun sum(): String = amount.trim().replace(',', '.')

    fun check() {
        val x = to ?: return
        quote = null
        done = ""
        if (sum().toDoubleOrNull()?.let { it > 0 } != true) {
            msg = "Betrag angeben"
            return
        }
        busy = true
        msg = "prüfe Claim und Münzen … (kann etwas dauern)"
        Store.scope.launch {
            try {
                val j = Api.post("/api/tip/preview", JSONObject().put("name", x.name).put("claim_id", x.id).put("amount", sum()).put("mode", if (support) "support" else "tip").toString())
                if (to !== x) return@launch
                if (j.optBoolean("ok")) {
                    msg = ""
                    quote = j
                } else msg = j.optString("error", "Fehler")
            } catch (e: Exception) {
                msg = "nicht erreichbar"
            } finally {
                busy = false
            }
        }
    }

    fun send(pw: String) {
        val q = quote ?: return
        if (busy) return
        if (pw.isEmpty()) {
            msg = "Bitte das Passwort eingeben"
            return
        }
        busy = true
        msg = "signiere und sende …"
        Store.scope.launch {
            try {
                val j = Api.post(
                    "/api/tip/send",
                    JSONObject().put("pw", pw).put("name", q.optString("name")).put("claim_id", q.optString("claim_id")).put("amount", sum()).put("mode", if (support) "support" else "tip")
                        .put("expect_amount", q.optLong("amount")).put("expect_fee", q.optLong("fee")).toString(),
                )
                if (j.optBoolean("ok")) {
                    msg = ""
                    quote = null
                    done = j.optString("txid")
                } else msg = j.optString("error", "Fehler")
            } catch (e: Exception) {
                msg = "Unklar, ob gesendet (keine Antwort). Prüfe zuerst Verlauf und Guthaben, bevor du es nochmal versuchst."
            } finally {
                busy = false
            }
        }
    }
}

@Composable
private fun Radio(on: Boolean, s: String, act: () -> Unit) {
    val p = pal
    Row(Modifier.fillMaxWidth().tap(act).padding(vertical = 6.dp)) {
        Box(Modifier.padding(top = 1.dp).size(17.dp).border(1.5.dp, if (on) p.ac else p.mut, CircleShape), Alignment.Center) { if (on) Box(Modifier.size(9.dp).background(p.ac, CircleShape)) }
        T(s, 13.5f, 400, modifier = Modifier.padding(start = 9.dp), lh = 19f)
    }
}

@Composable
fun Sum(k: String, v: String) {
    Row(Modifier.padding(top = 4.dp)) {
        T(tr(k) + ": ", 13f, 400, pal.mut, raw = true)
        T(v, 13f, 700, lh = 18f, raw = true)
    }
}

@Composable
fun TipDialog(x: Tip.To) {
    val p = pal
    val ctx = androidx.compose.ui.platform.LocalContext.current
    val r = RoundedCornerShape(18.dp)
    var pw by remember(x) { mutableStateOf("") }
    BackHandler { Tip.close() }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { Tip.close() }.padding(16.dp), Alignment.Center) {
        Column(Modifier.fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.verticalScroll(rememberScrollState()).padding(16.dp)) {
            T(if (Tip.support) "Unterstützen" else "Tip senden", 16f, 700)
            T(x.title.ifBlank { x.name.ifBlank { x.id } }, 13f, 400, p.mut, Modifier.padding(top = 6.dp, bottom = 8.dp), lh = 18f, raw = true)
            Radio(!Tip.support, "Tip (Betrag geht an den Kanal)") { Tip.support = false; Tip.change() }
            Radio(Tip.support, "Unterstützen (Betrag bleibt deins, gebunden, hebt den Beitrag im Ranking)") { Tip.support = true; Tip.change() }
            Row(Modifier.padding(top = 4.dp)) {
                listOf("1", "5", "10").forEach { a -> T("$a LBC", 14f, 400, p.mut, Modifier.tap { Tip.amount = a; Tip.change() }.padding(10.dp, 10.dp)) }
            }
            Field(Tip.amount, "Betrag in LBC", Modifier.fillMaxWidth(), number = true) { Tip.amount = it.filter { c -> c.isDigit() || c == '.' || c == ',' }.take(16); Tip.change() }
            Row(Modifier.padding(top = 4.dp)) {
                T("Prüfen", 14f, 500, p.ac.copy(alpha = if (Tip.busy) .5f else 1f), Modifier.tap { if (!Tip.busy) Tip.check() }.padding(10.dp, 12.dp))
                T(if (Tip.done.isEmpty()) "Abbrechen" else "Schließen", 14f, 400, p.mut, Modifier.tap { Tip.close() }.padding(10.dp, 12.dp))
            }
            if (Tip.msg.isNotEmpty()) T(Tip.msg, 13f, 400, p.mut, Modifier.padding(4.dp, 2.dp, 4.dp, 8.dp), lh = 19f)
            Tip.quote?.let { q ->
                val f = { n: Long -> String.format(Fmt.loc, "%.8f LBC", n / 1e8) }
                Sum("Art", tr(if (Tip.support) "Unterstützen" else "Tip"))
                Sum("Video", q.optString("title").ifEmpty { q.optString("name") })
                Sum("Empfänger", if (Tip.support) tr("du selbst (gebunden)") else q.optString("to"))
                Sum("Betrag", f(q.optLong("amount")))
                Sum("Gebühr", f(q.optLong("fee")) + " (${q.optInt("rate")} Dewies/Byte, " + tr(q.optString("fee_source")) + ")")
                Sum("Gesamt", f(q.optLong("amount") + q.optLong("fee")))
                val go = {
                    Tip.send(pw)
                    pw = ""
                }
                PwField(pw, { pw = it }, "Passwort zur Bestätigung", Modifier.padding(top = 10.dp).fillMaxWidth(), go)
                T("Jetzt senden", 14f, 500, p.ac.copy(alpha = if (Tip.busy) .5f else 1f), Modifier.tap { if (!Tip.busy) go() }.padding(10.dp, 14.dp))
            }
            if (Tip.done.isNotEmpty()) T(tr("Gesendet. Transaktion") + " " + Tip.done, 13f, 400, modifier = Modifier.tap { copy(ctx, Tip.done, "Kopiert") }.padding(4.dp, 4.dp), lh = 19f, raw = true)
            T("Ein Tip lässt sich nicht zurückholen. Ein Support lässt sich später wieder lösen, solange du den Schlüssel hast. Pro Zahlung gilt die Wallet-Grenze (Standard 50 LBC).", 12.5f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 18.5f)
        }
    }
}

/** „Wer hat das noch?“: fragt im Thema des Kanals nach Seedern, die das Video haben. */
object Who {
    var item by mutableStateOf<Item?>(null)
}

@Composable
fun WhoSheet(x: Item) {
    val p = pal
    var st by remember(x) { mutableStateOf("") }
    var ids by remember(x) { mutableStateOf<List<String>>(emptyList()) }
    var found by remember(x) { mutableStateOf(0) }
    var direct by remember(x) { mutableStateOf(false) }
    var round by remember(x) { mutableStateOf(0) }
    LaunchedEffect(x, round) {
        repeat(60) {
            try {
                val j = Api.get("/api/rescue?sd=" + x.sd)
                found = j.optInt("found")
                direct = j.optBoolean("direct")
                ids = (j.optJSONArray("ids") ?: JSONArray()).let { a -> (0 until a.length()).map { i -> a.optString(i) } }
                st = if (found > 0) "$found " + tr(if (found == 1) "Seeder hat geantwortet." else "Seeder haben geantwortet.") else if (j.optBoolean("asked")) tr("Warte auf Antworten …") else ""
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
            }
            delay(2_000)
        }
    }
    Sheet(tr("Wer hat das noch?"), { Who.item = null }) {
        Column(Modifier.padding(horizontal = 8.dp)) {
            T(x.head, 14f, 500, max = 2, lh = 19f, raw = true)
            T(
                "Dein Node fragt im Thema dieses Kanals, ob jemand das Video hat. Antworten kommen nur von Seeder-Nodes, deren Betreiber Direktverbindungen erlaubt hat. Die Frage sehen alle Nachbarn im Thema.",
                13f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 19.5f,
            )
            if (st.isNotEmpty()) T(st, 13.5f, 400, modifier = Modifier.padding(top = 10.dp), raw = true)
            if (ids.isNotEmpty()) T(ids.joinToString(" · ") { "$it…" }, 12.5f, 400, p.mut, Modifier.padding(top = 4.dp), lh = 18f, raw = true)
            if (found > 0 && direct) T("Dein Node probiert diese Seeder beim Laden zuerst. Starte das Laden jetzt noch einmal.", 13f, 400, p.mut, Modifier.padding(top = 6.dp), lh = 19f)
            Row(Modifier.padding(top = 6.dp)) {
                T("Nachfragen", 14f, 500, p.ac, Modifier.tap {
                    st = "…"
                    Store.scope.launch {
                        try {
                            val j = Api.post("/api/rescue/ask", JSONObject().put("sd", x.sd).put("ch", x.channelId).toString())
                            if (j.optBoolean("ok")) round++ else st = tr(j.optString("error", "Fehler"))
                        } catch (e: Exception) {
                            st = tr("nicht erreichbar")
                        }
                    }
                }.padding(vertical = 12.dp).padding(end = 16.dp))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { Who.item = null }.padding(vertical = 12.dp))
            }
            if (found > 0 && !direct) T("Direktabholung einschalten", 14f, 500, p.ac, Modifier.tap {
                Ask.open(tr("Direktabholung einschalten? Dein Node verbindet sich dann direkt mit diesen Seedern, und sie sehen deine IP-Adresse."), "Einschalten") {
                    Store.scope.launch {
                        try {
                            Api.post("/api/settings", JSONObject().put("direct_client", "1").toString())
                            round++
                        } catch (e: Exception) {
                        }
                    }
                }
            }.padding(vertical = 10.dp))
        }
    }
}
