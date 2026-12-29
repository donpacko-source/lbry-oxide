package org.lbrynode.droid

import android.content.Context
import android.content.SharedPreferences
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

/** Zustand der App. Lebt so lange wie der Prozess, damit beim Zurückkommen alles steht wie vorher. */
object Store {
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private lateinit var sp: SharedPreferences

    /** Video, dessen Menü „Mehr“ offen ist */
    var more by mutableStateOf<Item?>(null)

    /** Darf im Mobilnetz im Voraus geladen werden? (Stufe Performance) */
    fun hold() = Droid.metered && Cfg["mobile_data"] != "1"

    /** Bereich, der gerade zu sehen ist. Leer: Startseite. */
    var area by mutableStateOf("")

    var ready by mutableStateOf(false)
    var waited by mutableIntStateOf(0)
    var dht by mutableStateOf("bad")
    var note by mutableStateOf("")

    /** Seitenleiste offen */
    var side by mutableStateOf(false)
    val dot: Color
        get() = when (dht) {
            "ok" -> Color(0xff52c58f)
            "warn" -> Color(0xfff0b04a)
            else -> Color(0xffff6b5e)
        }
    private var noteJob: Job? = null

    fun init(c: Context) {
        if (::sp.isInitialized) return
        sp = c.applicationContext.getSharedPreferences("app", Context.MODE_PRIVATE)
        Feed.mode = sp.getString("feedmode", "disc") ?: "disc"
        Feed.order = sp.getString("order", "trend") ?: "trend"
        Feed.view = sp.getString("view", "cards") ?: "cards"
        Feed.loadFilter(sp.getString("filter", "{}") ?: "{}")
        Resume.load(sp.getString("resume", "[]") ?: "[]")
        Lib.init(sp.getString("libtab", "ov") ?: "ov", sp.getString("libsort", "new") ?: "new")
        Acc.load(sp.getString("acc", "{}") ?: "{}")
        Subs.init(sp.getString("subgroups", "{}") ?: "{}")
        Posts.init(get("fd_mode"), get("fd_bm").ifEmpty { "[]" })
        Media.init(sp.getString("mdkind", "article") ?: "article")
        Subs.sort = sp.getString("subsort", "new") ?: "new"
        Own.init(c)
        Shorts.init(c, sp.getString("shmode", "disc") ?: "disc")
        Chans.init()
        Feed.recall(c)
        scope.launch {
            while (isActive && !ready) {
                try {
                    status()
                    ready = true
                } catch (e: Exception) {
                    waited++
                    delay(250)
                }
            }
            Feed.reload(true)
            refresh()
            while (isActive) {
                delay(5_000)
                if (visible) try {
                    status()
                } catch (e: Exception) {
                }
            }
        }
    }

    @Volatile
    var visible = true

    /** Konto und Einstellungen neu lesen: beim Start. */
    fun refresh() {
        scope.launch {
            Acc.pull()
            try {
                Cfg.pull()
                Roles.sync()
            } catch (e: Exception) {
            }
        }
    }

    private suspend fun status() {
        val j = Api.get("/api/status", 4_000)
        val n = j.optInt("dht_contacts")
        dht = if (!j.optBoolean("dht_running")) "warn" else if (n >= 5) "ok" else if (n > 0) "warn" else "bad"
        Loads.seen(j.optJSONArray("jobs"))
        Acc.status(j.optJSONArray("wal"))
    }

    fun put(k: String, v: String) = sp.edit().putString(k, v).apply()
    fun get(k: String): String = sp.getString(k, "") ?: ""

    fun say(s: String) {
        note = s
        noteJob?.cancel()
        noteJob = scope.launch {
            delay(4_500)
            note = ""
        }
    }

    fun channel(id: String, name: String) = soon { Chan.open(id, name) }

    /** Sobald der Node antwortet: Die Liste vom letzten Mal steht nach dem Öffnen schon vorher da. */
    fun soon(f: () -> Unit) {
        if (ready) return f()
        say("Der Node startet …")
        scope.launch {
            while (!ready && waited < 120) delay(100)
            if (ready) f()
        }
    }

    /** Laden auf den Node, mit der eingestellten Rückfrage. */
    fun load(x: Item) {
        if (!Pay.gate(x) { load(x.copy(fee = false)) }) LoadAsk.load(x) { fetch(x) }
    }

    private fun fetch(x: Item) {
        say(x.head + " " + tr("wird geladen."))
        Loads.go(x)
    }
}

/** Startseite: Entdecken, Abos, Weiterschauen und Suche. Gleiche Abfragen und Regeln wie auf der Webseite. */
object Feed {
    val TOPICS = listOf("krypto", "politik", "gaming", "musik", "natur", "geschichte", "technik", "dokus", "humor", "gesundheit", "kochen", "sport", "wissenschaft")
    private val EN = mapOf(
        "krypto" to "crypto", "politik" to "politics", "musik" to "music", "natur" to "nature", "geschichte" to "history",
        "technik" to "technology", "dokus" to "documentary", "gesundheit" to "health", "kochen" to "cooking", "sport" to "sports",
        "wissenschaft" to "science",
    )
    var mode by mutableStateOf("disc")
    var order by mutableStateOf("trend")
    var view by mutableStateOf("cards")
    val tags = mutableStateListOf<String>()
    val items = mutableStateListOf<Item>()
    var msg by mutableStateOf("")
    var busy by mutableStateOf(false)
    var more by mutableStateOf(false)
    var query by mutableStateOf("")

    /** Filter: Länge, Zeitraum (nur bei "Beliebt"), Sprache, schon Bekanntes ausblenden */
    var len by mutableStateOf("")
    var days by mutableIntStateOf(30)
    var lp by mutableStateOf("auto")
    var hide by mutableStateOf(true)
    var sheet by mutableStateOf(false)
    val filters: Int get() = (if (len.isEmpty()) 0 else 1) + (if (lp == "auto") 0 else 1)

    fun loadFilter(s: String) {
        try {
            val j = JSONObject(s)
            len = j.optString("len")
            days = j.optInt("days", 30)
            lp = j.optString("lp", "auto")
            hide = j.optBoolean("hide", true)
        } catch (e: Exception) {
        }
    }

    fun saveFilter() {
        Store.put("filter", JSONObject().put("len", len).put("days", days).put("lp", lp).put("hide", hide).toString())
        sheet = false
        reload()
    }

    fun fits(x: Item, len: String): Boolean = len.isEmpty() || x.duration > 0 && when (len) {
        "s" -> x.duration < 300
        "m" -> x.duration in 300 until 1200
        "l" -> x.duration in 1200 until 3600
        else -> x.duration >= 3600
    }
    private var offset = 0
    private var phase = 1
    private val seen = HashSet<String>()

    /** Noch die Liste vom letzten Mal. Sie bleibt stehen, bis die neue da ist. */
    private var old = false
    private var snap: File? = null
    private val count: Int get() = if (old) 0 else items.size

    /** Die letzte Abfrage ging schief */
    private var broken = false

    private fun key() = listOf(mode, order, days, lang(), tags.joinToString(","), len, hide).joinToString("|")

    /** Gleich beim Öffnen die Liste vom letzten Mal zeigen, noch bevor der Node antwortet. */
    fun recall(c: Context) {
        val f = File(c.filesDir, "start_list.json").also { snap = it }
        if (order == "mix" && mode == "disc") return
        try {
            val j = JSONObject(f.readText())
            if (j.optString("k") != key()) return
            items.addAll(Item.list(j.optJSONArray("items")).distinctBy { it.claim + it.sd })
            old = items.isNotEmpty()
        } catch (e: Exception) {
        }
    }

    private fun keep() {
        val f = snap ?: return
        if (old || items.isEmpty() || query.isNotEmpty() || mode == "resume") return
        val s = JSONObject().put("k", key()).put("items", JSONArray().also { a -> items.take(12).forEach { a.put(it.card()) } }).toString()
        Store.scope.launch(Dispatchers.IO) {
            try {
                f.writeText(s)
            } catch (e: Exception) {
            }
        }
    }

    private fun put(l: List<Item>) {
        if (l.isEmpty()) return
        if (old) items.clear()
        old = false
        items.addAll(l)
    }
    private var job: Job? = null
    private var mix = Triple("top", 30, 0)

    fun lang(): String = if (lp == "auto") Locale.getDefault().language.take(2).lowercase() else lp

    private fun tagQuery(c: String): String {
        val l = tags.toList()
        val en = l.map { EN[it] ?: it }
        return when (c) {
            "en" -> en
            "de" -> l
            else -> (l + en.filter { it !in l }).let { if (it.size <= 5) it else l }
        }.joinToString(", ")
    }

    fun setMode2(m: String) {
        mode = m
        query = ""
        Store.put("feedmode", m)
        reload()
    }

    fun setOrder2(o: String) {
        order = o
        Store.put("order", o)
        reload()
    }

    fun setView2(v: String) {
        view = v
        Store.put("view", v)
    }

    fun toggle(t: String) {
        if (!tags.remove(t)) tags.add(t)
        reload()
    }

    fun search(q: String) {
        query = q.trim()
        reload()
    }

    fun reload(first: Boolean = false) {
        job?.cancel()
        if (!first || !old) {
            old = false
            items.clear()
        }
        seen.clear()
        offset = 0
        phase = 1
        more = false
        msg = ""
        if (order == "mix") {
            val p = listOf("top" to 7, "top" to 30, "top" to 90, "top" to 365, "trend" to 0).random()
            mix = Triple(p.first, p.second, (0 until if (p.first == "trend") 15 else 40).random() * 12)
        }
        if (mode == "resume" && query.isEmpty()) {
            busy = false
            items.addAll(Resume.items())
            if (items.isEmpty()) msg = "Hier erscheinen Videos, die du angefangen hast."
            return
        }
        job = Store.scope.launch {
            next(0)
            keep()
        }
    }

    fun loadMore() {
        if (busy || !more || !Store.ready) return
        job = Store.scope.launch { next(0) }
    }

    private suspend fun next(round: Int) {
        busy = true
        broken = false
        try {
            when {
                query.isNotEmpty() -> found()
                mode == "abos" -> subs()
                else -> discover(round)
            }
            // Geantwortet, aber nichts gefunden: Dann gilt auch die alte Liste nicht mehr
            if (old && !broken) {
                old = false
                items.clear()
            }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = "nicht erreichbar"
            more = false
        }
        busy = false
    }

    private suspend fun found() {
        val q = query
        val path = if (q.startsWith("lbry://") || q.startsWith("@")) "/api/resolve?u=" + Api.enc(q) else "/api/search?type=stream&order=&q=" + Api.enc(q)
        val j = Api.get(path)
        if (!j.optBoolean("ok")) {
            broken = true
            msg = j.optString("error", "Fehler")
            return
        }
        items.addAll(Item.list(j.optJSONArray("items")).distinctBy { it.claim + it.sd })
        if (items.isEmpty()) msg = "Nichts gefunden."
    }

    private suspend fun discover(round: Int) {
        val l = if (phase == 2) "" else lang()
        var o = order
        var d = days
        var off = offset
        if (order == "mix") {
            o = mix.first
            d = mix.second
            off = mix.third + offset
        }
        val j = Api.get("/api/discover?order=$o&days=$d&lang=$l&tags=" + Api.enc(tagQuery(l)) + "&kind=video&offset=$off")
        if (!j.optBoolean("ok")) {
            broken = true
            msg = j.optString("error", "Fehler")
            more = false
            return
        }
        val all = Item.list(j.optJSONArray("items"))
        val add = all.filter { it.kind != "channel" && it.claim.isNotEmpty() && fits(it, len) && !Acc.hidden(it) && !(hide && (it.local || Resume.done(it.sd))) && seen.add(it.claim) }
        put(add)
        offset += 12
        more = all.isNotEmpty()
        if (!more && phase == 1 && l.isNotEmpty()) {
            phase = 2
            offset = 0
            more = true
            if (count < 6 && round < 6) return discover(round + 1)
        } else if (more && add.isEmpty() && round < 6) {
            return discover(round + 1)
        }
        if (count == 0) msg = "Nichts gefunden. Probiere andere Themen oder ändere den Filter."
    }

    private suspend fun subs() {
        val l = fromSubs()
        if (l == null) {
            msg = "Noch keine Abos. Suche einen Kanal und tippe auf „Abonnieren“."
            return
        }
        val all = l.filter { seen.add(it.claim) }
        put(all)
        if (all.isEmpty()) msg = "Keine Videos gefunden."
    }

    /** Die neuesten Beiträge der Abos, neueste zuerst. null: keine Abos. */
    suspend fun fromSubs(): List<Item>? {
        val s = Api.get("/api/subs")
        val a = s.optJSONArray("items") ?: s.optJSONArray("subs") ?: JSONArray()
        if (a.length() == 0) return null
        val jobs = (0 until minOf(10, a.length())).mapNotNull { a.optJSONObject(it) }.map { c ->
            Store.scope.async {
                try {
                    val id = c.optString("id")
                    Item.list(Api.get("/api/channel?id=$id&offset=0&order=release_time").optJSONArray("items"), Item.clean(c.optString("name")), id).take(6)
                } catch (e: Exception) {
                    emptyList()
                }
            }
        }
        return jobs.flatMap { it.await() }.filter { it.kind != "channel" }.distinctBy { it.claim }.sortedByDescending { it.release }
    }
}

/** Angefangene Videos mit ihrer Stelle, nur auf diesem Handy. */
object Resume {
    private class E(val item: Item, val pos: Long, val dur: Long)

    /** Zählt hoch, wenn sich etwas geändert hat */
    var turn by mutableIntStateOf(0)
        private set

    private val m = LinkedHashMap<String, E>()

    fun load(s: String) {
        try {
            val a = JSONArray(s)
            for (i in 0 until a.length()) {
                val j = a.getJSONObject(i)
                val x = Item.of(j.getJSONObject("x"), j.optString("c"))
                m[x.sd] = E(x, j.optLong("p"), j.optLong("d"))
            }
        } catch (e: Exception) {
        }
    }

    fun set(x: Item, pos: Long, dur: Long) {
        if (x.sd.isEmpty() || dur <= 0) return
        m.remove(x.sd)
        m[x.sd] = E(x, pos, dur)
        while (m.size > 60) m.remove(m.keys.first())
        val a = JSONArray()
        m.values.forEach { a.put(JSONObject().put("x", it.item.json()).put("c", it.item.channel).put("p", it.pos).put("d", it.dur)) }
        Store.put("resume", a.toString())
        turn++
    }

    private fun near(e: E) = e.dur > 0 && e.pos >= e.dur * 95 / 100
    fun done(sd: String): Boolean = m[sd]?.let { near(it) } ?: false
    fun pos(sd: String): Long = m[sd]?.takeIf { !near(it) }?.pos ?: 0
    fun part(sd: String): Float = m[sd]?.let { it.pos.toFloat() / it.dur } ?: 0f
    fun left(sd: String): Long = m[sd]?.let { it.dur - it.pos } ?: 0
    fun rank(sd: String): Int = m.keys.indexOf(sd)
    fun items(): List<Item> = m.values.filter { it.pos > 5_000 && !near(it) }.map { it.item }.reversed()
}

/** Kanalbilder. Meist stehen sie schon in den Listen des Nodes. Sonst einmal je Kanal erfragt, höchstens zwei Anfragen zugleich. */
object Chans {
    val img = mutableStateMapOf<String, String>()
    private val asked = ConcurrentHashMap.newKeySet<String>()

    /** Kanal und Adresse seines Bildes (leer: keins), auch vom letzten Mal */
    private val known = LinkedHashMap<String, String>()
    private var job: Job? = null

    fun init() {
        try {
            val j = JSONObject(Store.get("chthumb").ifEmpty { "{}" })
            j.keys().forEach { learn(it, j.optString(it), false) }
        } catch (e: Exception) {
        }
    }

    fun learn(id: String, t: String, keep: Boolean = true) {
        if (id.isEmpty()) return
        asked.add(id)
        synchronized(known) {
            if (known[id] == t) return
            known.remove(id)
            known[id] = t
            while (known.size > 400) known.remove(known.keys.first())
        }
        thumbUrl(t)?.let { img[id] = it }
        if (!keep) return
        job?.cancel()
        job = Store.scope.launch {
            delay(2_000)
            Store.put("chthumb", synchronized(known) { JSONObject(known as Map<*, *>) }.toString())
        }
    }

    fun want(id: String, name: String) {
        if (id.isEmpty() || name.isEmpty() || !asked.add(id)) return
        Store.scope.launch {
            gate.withPermit {
                try {
                    val j = Api.get("/api/resolve?u=" + Api.enc("lbry://@$name#$id"), 30_000)
                    Item.list(j.optJSONArray("items")).firstOrNull { it.kind == "channel" }?.let { learn(id, it.thumb) }
                } catch (e: Exception) {
                }
            }
        }
    }

    private val gate = Semaphore(2)
}
