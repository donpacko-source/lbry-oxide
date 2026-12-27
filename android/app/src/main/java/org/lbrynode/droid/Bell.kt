package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

/** Benachrichtigungen hinter der Glocke: Kommentare, Antworten, Erwähnungen, Live, Videos, Reaktionen, Handel und neue Versionen. */
object Bell {
    /** k: Art, leer bei Kommentaren unter eigenen Videos. v: worum es geht. reply: Antwort auf einen Kommentar */
    class N(val id: String, val t: Long, val cid: String, val name: String, val text: String, val about: String, val k: String, val reply: Boolean = false)

    val KINDS = listOf("comment" to "Kommentar", "reply" to "Antwort im Feed", "mention" to "Erwähnung", "live" to "ist live", "video" to "Neues Video", "like" to "Like / Weitergabe", "swap" to "Handel", "update" to "Neue Version")
    private val LIKE = setOf("like", "repost", "quote")

    var items by mutableStateOf<List<N>>(emptyList())
        private set
    var seen by mutableLongStateOf(0L)
        private set
    var off by mutableStateOf<Set<String>>(emptySet())
        private set
    var show by mutableStateOf(false)

    /** Stand beim Öffnen, damit Neues in der Liste markiert bleibt */
    var was = 0L
        private set
    private var base = 0L
    private var ready = false

    fun like(x: N) = x.k in LIKE
    fun visible(x: N) = (if (like(x)) "like" else x.k.ifEmpty { "comment" }) !in off

    /** Ungelesene. Reaktionen zählen zusammen als eine. */
    val unread: Int get() = items.filter { it.t > seen && visible(it) }.let { l -> l.count { !like(it) } + if (l.any { like(it) }) 1 else 0 }

    private fun load() {
        if (ready) return
        ready = true
        seen = Store.get("bell:seen").toLongOrNull() ?: 0
        base = Store.get("bell:base").toLongOrNull() ?: 0
        if (base == 0L) {
            base = System.currentTimeMillis() / 1000
            Store.put("bell:base", base.toString())
        }
        off = Store.get("bell:off").split(',').filter { it.isNotEmpty() }.toSet()
        items = try {
            JSONArray(Store.get("bell:items").ifEmpty { "[]" }).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it) } }.map {
                N(it.optString("id"), it.optLong("t"), it.optString("cid"), it.optString("n"), it.optString("x"), it.optString("v"), it.optString("k"), it.optBoolean("r"))
            }
        } catch (e: Exception) {
            emptyList()
        }
    }

    private fun add(l: List<N>) {
        val ids = items.map { it.id }.toHashSet()
        val n = l.filter { ids.add(it.id) }
        if (n.isEmpty()) return
        items = (items + n).sortedByDescending { it.t }.take(50)
        News.tell(n.filter { visible(it) })
        Store.put(
            "bell:items",
            JSONArray(items.map { JSONObject().put("id", it.id).put("t", it.t).put("cid", it.cid).put("n", it.name).put("x", it.text).put("v", it.about).put("k", it.k).put("r", it.reply) }).toString(),
        )
    }

    fun push(x: N) {
        load()
        add(listOf(x))
    }

    fun read() {
        seen = System.currentTimeMillis() / 1000
        Store.put("bell:seen", seen.toString())
        News.clear()
    }

    fun open() {
        load()
        was = seen
        show = true
        read()
        work { comments() }
    }

    fun toggle(k: String) {
        off = if (k in off) off - k else off + k
        Store.put("bell:off", off.joinToString(","))
    }

    private var busy = false

    /** Neue Kommentare unter den letzten eigenen Veröffentlichungen */
    private suspend fun comments() {
        if (busy || !Acc.on || Acc.chans.isEmpty()) return
        busy = true
        try {
            val mine = Acc.chans.map { it.id }.toSet()
            val l = Api.get("/api/claims/mine", 120_000).list("claims").sortedByDescending { it.optLong("height") }.take(6)
            for (v in l) {
                val j = Api.get("/api/comments?claim_id=" + Api.enc(v.optString("claim_id")) + "&page=1")
                if (!j.optBoolean("ok")) continue
                add(
                    j.list("items").filter { it.optString("channel_id") !in mine && it.optLong("time") > base }.map {
                        N(it.optString("id"), it.optLong("time"), it.optString("channel_id"), it.optString("channel_name"), it.optString("text").take(160), v.optString("title").ifEmpty { v.optString("name") }, "", it.optString("parent_id").let { p -> p.isNotEmpty() && p != "null" })
                    },
                )
                delay(300)
            }
        } finally {
            busy = false
        }
    }

    /** Neues aus dem Feed: Antworten, Erwähnungen, Reaktionen, Live-Streams und Videos */
    private suspend fun feed() {
        add(Api.get("/api/feed/notes?since=$base", 15_000).list("notes").map { N("n:" + it.optString("id"), it.optLong("ts"), it.optString("ch"), it.optString("name"), it.optString("t"), it.optString("on"), it.optString("k")) })
        add(
            Api.get("/api/plive/list", 15_000).list("items").filter { !it.optBoolean("mine") && it.optBoolean("follow") }
                .map { N("lv:" + it.optString("sess"), System.currentTimeMillis() / 1000, "", it.optString("name"), it.optString("title"), "", "live") },
        )
        add(
            Api.get("/api/feed?limit=30", 15_000).list("posts").filter { !it.optBoolean("mine") }.mapNotNull { it.optJSONObject("post") }
                .filter { it.optString("k") == "post" && it.optLong("ts") > base && it.optString("t").contains('▶') }
                .map { N("vd:" + it.optString("id"), it.optLong("ts"), it.optString("ch"), it.optString("name"), it.optString("t").take(160), "", "video") },
        )
    }

    /** Neue Videos der Abos. Der Node prüft sie von sich aus alle 15 Minuten, gefragt wird das Netz hier nur, wenn er etwas gefunden hat. */
    private val checked = HashMap<String, Long>()
    private suspend fun subs() {
        if ("video" in off) return
        for (s in Api.get("/api/subs", 15_000).list("subs")) {
            val id = s.optString("id")
            val at = s.optLong("last_check")
            val n = s.optInt("last_new")
            if (n <= 0 || at <= base || (checked[id] ?: 0) >= at) continue
            val name = s.optString("name")
            val l = Item.list(Api.get("/api/channel?id=$id&offset=0&order=release_time").optJSONArray("items"), Item.clean(name), id)
            checked[id] = at
            add(l.filter { it.kind != "channel" && it.release > at - 3 * 86_400 }.take(minOf(n, 3)).map { N("vc:" + it.claim, at, id, Item.clean(name), it.title.ifEmpty { it.name }, "", "video") })
        }
    }

    private var last = 0L
    private var talked = -3_600_000L // gleich in der ersten Runde, auch kurz nach dem Einschalten des Handys

    /** Eine Runde, solange die App nicht auf dem Bildschirm ist: der Feed alle drei Minuten, Kommentare und Handel seltener */
    suspend fun away(woken: Boolean = false) {
        val now = android.os.SystemClock.elapsedRealtime()
        if (!Store.ready || Store.visible || !(Acc.on || Acc.exists != true) || now - last < (if (woken) 60_000 else 170_000)) return
        last = now
        part { feed() }
        part { subs() }
        part { Kd.round() }
        if (now - talked > 28 * 60_000) {
            talked = now
            part { comments() }
            part { Fresh.look() }
        }
    }

    private suspend fun part(f: suspend () -> Unit) = try {
        f()
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: Exception) {
    }

    private var running = false
    fun start() {
        if (running) return
        running = true
        load()
        Store.scope.launch {
            var n = 0
            delay(8_000)
            while (true) {
                // Abgemeldet: nichts holen. Ohne Konto gibt es trotzdem Neues aus dem Feed.
                if (Store.ready && Store.visible && (Acc.on || Acc.exists != true)) {
                    part { feed() }
                    part { subs() }
                    if (n % 10 == 0) part { comments() }
                    // Kurz nach dem Start hat der Node vielleicht gerade erst nachgesehen
                    if (n % 60 == 0 || n == 7) part { Fresh.look() }
                    n++
                } else away()
                delay(60_000)
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun BellSheet() {
    if (!Bell.show) return
    val p = pal
    val r = RoundedCornerShape(16.dp)
    val h = LocalConfiguration.current.screenHeightDp
    val was = remember { Bell.was }
    val l = Bell.items.filter { Bell.visible(it) }
    val likes = l.filter { Bell.like(it) }
    BackHandler { Bell.show = false }
    Box(Modifier.fillMaxSize().tap { Bell.show = false }) {
        Column(
            Modifier.padding(12.dp, 56.dp, 12.dp, 12.dp).fillMaxWidth().heightIn(max = (h * .72f).dp).clip(r).background(p.card).border(1.dp, p.bd, r).tap { }
                .verticalScroll(rememberScrollState()).padding(12.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                T("Benachrichtigungen", 15f, 700, modifier = Modifier.weight(1f))
                T("Alle gelesen", 14f, 400, p.mut, Modifier.tap { Bell.read() }.padding(8.dp, 8.dp))
            }
            if (Bell.items.isEmpty()) Hint("Neue Kommentare, Antworten, Erwähnungen, Live-Streams und Videos erscheinen hier.", Modifier.padding(top = 10.dp, bottom = 6.dp))
            l.filter { !Bell.like(it) || it === likes.first() }.take(30).forEach { x ->
                val liked = Bell.like(x)
                val new = (if (liked) likes.maxOf { it.t } else x.t) > was
                Line()
                Column(
                    Modifier.fillMaxWidth().drawBehind { if (new) drawRect(p.ac, Offset.Zero, Size(3.dp.toPx(), size.height)) }.tap {
                        if (x.k.isEmpty()) return@tap
                        Bell.show = false
                        News.go(x.k, if (x.id.startsWith("vc:")) x.cid else "", x.name)
                    }.padding(start = if (new) 12.dp else 0.dp, top = 10.dp, bottom = 10.dp),
                ) {
                    if (liked) {
                        T("${likes.size} " + tr(if (likes.size == 1) "neue Reaktion auf deine Beiträge" else "neue Reaktionen auf deine Beiträge"), 13.5f, 700, raw = true)
                        return@Column
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        T(x.name.ifEmpty { tr("anonym") }, 13.5f, 700, modifier = Modifier.weight(1f, false).tap { if (x.cid.isNotEmpty()) { Bell.show = false; Chan.open(x.cid, x.name) } }, max = 1, raw = true)
                        val kind = Bell.KINDS.firstOrNull { it.first == x.k }?.second ?: if (x.k.isEmpty() && x.reply) "Antwort" else ""
                        T("  ·  " + (if (kind.isNotEmpty()) tr(kind) + "  ·  " else "") + Fmt.ago(x.t), 13f, 400, p.mut, raw = true, max = 1)
                    }
                    if (x.about.isNotEmpty()) T("„" + x.about + "“", 13f, 400, p.mut, Modifier.padding(top = 2.dp), max = 2, raw = true, lh = 18f)
                    T(x.text, 14f, 400, modifier = Modifier.padding(top = 3.dp), raw = true, lh = 20f)
                }
            }
            FlowRow(Modifier.padding(top = 6.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) { Bell.KINDS.forEach { (k, n) -> Tick(k !in Bell.off, n, size = 13.5f) { Bell.toggle(k) } } }
            if (!Droid.notif || !Droid.battery) {
                val act = LocalContext.current as? android.app.Activity
                Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    T(
                        if (!Droid.notif) "Android zeigt von dieser App keine Mitteilungen." else "Ohne Akku-Ausnahme kommen Mitteilungen verspätet oder gar nicht, wenn das Handy ruht.",
                        13f, 400, p.mut, Modifier.weight(1f).padding(end = 10.dp), lh = 18f,
                    )
                    Btn("Erlauben", c = p.ac) { act?.let { Droid.ask(it, if (!Droid.notif) "notif" else "battery") } }
                }
            }
            T(
                "Alle Kommentare ansehen", 14f, 400, p.mut,
                Modifier.padding(top = 6.dp).fillMaxWidth().tap { Bell.show = false; Make.go("km") }.padding(10.dp), align = TextAlign.Center,
            )
        }
    }
}
