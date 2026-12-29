package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream

/** Der Feed: Beiträge, Handel, Welt-Chat. Gleiche Abfragen und Regeln wie auf der Webseite. */
object Posts {
    class P(val raw: JSONObject) {
        val id: String = raw.optString("id")
        val ch: String = raw.optString("ch")
        val name: String = Item.clean(raw.optString("name"))
        val k: String = raw.optString("k")
        val t: String = raw.optString("t")
        val ts: Long = raw.optLong("ts")
        val img: String = raw.optString("img").takeIf { it.length == 64 }.orEmpty()
        val vid: String = raw.optString("vid")
    }

    data class V(
        val post: P, val target: P?, val likes: Int, val replies: Int, val reposts: Int, val views: Int, val mine: Boolean, val liked: Boolean, val shared: Boolean,
    ) {
        /** Der Beitrag, um den es geht: beim Weitergeben der weitergegebene. */
        val main: P get() = if (post.k == "repost" && target != null) target else post
    }

    class Th(val vid: String, val title: String, val chan: String, val thumb: String)
    class Card(val why: String, val item: Item, val ts: Long, val add: Long, val sum: Long)
    class Live(val sess: String, val name: String, val ch: String, val title: String, val follow: Boolean, val mature: Boolean, val watching: Int)
    class Msg(val ch: String, val name: String, val t: String)
    class Re(val k: String, val name: String, val ch: String, val t: String, val ts: Long)
    class Trade(val sell: Boolean, val vol: Double, val rel: String, val px: Double, val age: Long, val ok: Boolean?, val mine: Boolean)

    var mode by mutableStateOf("follow")
        private set
    private var modeSet = false
    var query by mutableStateOf("")
        private set
    var seek by mutableStateOf(false)
    var enabled by mutableStateOf<Boolean?>(null)
        private set
    var running by mutableStateOf(false)
        private set
    var near by mutableIntStateOf(0)
        private set
    val vids = mutableStateMapOf<String, Int>()
    val items = mutableStateListOf<V>()
    var busy by mutableStateOf(false)
        private set
    var loaded by mutableStateOf(false)
        private set
    var more by mutableStateOf(false)
        private set
    var fresh by mutableIntStateOf(0)
        private set
    var cards by mutableStateOf<List<Card>>(emptyList())
        private set
    var cardMsg by mutableStateOf("")
        private set
    private var cardsAt = 0L
    val live = mutableStateListOf<Live>()

    /** Der eigene laufende Stream, so wie ihn der Node zählt */
    var mine by mutableStateOf<JSONObject?>(null)

    /** Blatt über dem Feed: „info“ oder „mod“ */
    var sheet by mutableStateOf("")
    var strangers by mutableStateOf(false)

    /** Was gerade offen ist: Beitrag oder Diskussion, übereinander */
    val stack = mutableStateListOf<Any>()
    val replies = mutableStateListOf<Pair<V, Int>>()
    val above = mutableStateListOf<V>()

    /** Beitrag, in dem gerade ein Video läuft */
    var play by mutableStateOf("")

    var write by mutableStateOf<Draft?>(null)
    var reacts by mutableStateOf<V?>(null)
    var block by mutableStateOf<Msg?>(null)

    class Draft(val kind: String, val ref: String = "", val ctx: String = "", val vid: String = "")

    private var job: Job? = null
    private var loop: Job? = null
    private var saved = ArrayList<JSONObject>()

    fun init(m: String, bm: String) {
        if (m in setOf("follow", "all", "saved", "trade", "welt")) {
            mode = if (m == "welt") "follow" else m
            modeSet = true
        }
        take(bm)
    }

    private fun take(bm: String) {
        try {
            val a = JSONArray(bm)
            saved = ArrayList((0 until a.length()).mapNotNull { a.optJSONObject(it) })
        } catch (e: Exception) {
        }
    }

    private fun keep() = Store.put("fd_bm", JSONArray(saved.take(200)).toString())
    fun has(id: String) = saved.any { it.optJSONObject("post")?.optString("id") == id }

    fun mark(v: V) {
        val p = v.main
        if (!saved.removeAll { it.optJSONObject("post")?.optString("id") == p.id }) {
            saved.add(0, JSONObject().put("post", p.raw).apply { if (v.post.k == "quote" && v.target != null) put("target", v.target.raw) })
        }
        keep()
        if (mode == "saved") load(true)
    }

    private fun one(j: JSONObject): V? {
        val p = j.optJSONObject("post") ?: return null
        return V(
            P(p), j.optJSONObject("target")?.let { P(it) }, j.optInt("likes"), j.optInt("replies"), j.optInt("reposts"), j.optInt("views"), j.optBoolean("mine"),
            j.optBoolean("liked_mine"), j.optBoolean("reposted_mine"),
        )
    }

    fun list(j: JSONObject): List<V> = (j.optJSONArray("posts") ?: JSONArray()).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(::one) } }

    suspend fun status(): Boolean = try {
        val s = Api.get("/api/feed/status", 8_000)
        running = s.optBoolean("running")
        near = if (s.has("nb_total") && !s.isNull("nb_total")) s.optInt("nb_total") else (s.optJSONArray("topics") ?: JSONArray()).let { a -> (0 until a.length()).sumOf { a.optJSONObject(it)?.optInt("neighbors") ?: 0 } }
        vids.clear()
        s.optJSONArray("videos")?.let { a -> for (i in 0 until a.length()) a.optJSONObject(i)?.let { vids[it.optString("vid")] = it.optInt("neighbors") } }
        enabled = s.optBoolean("enabled")
        enabled == true
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        enabled == true
    }

    fun open(m: String) {
        if (mode == "welt" && m != "welt") Chat.stop()
        mode = m
        modeSet = true
        Store.put("fd_mode", m)
        stack.clear()
        query = ""
        load(true)
    }

    fun find(q: String) {
        query = q.trim()
        seek = query.isNotEmpty()
        stack.clear()
        if (mode == "saved" || mode == "welt" || mode == "trade") {
            Chat.stop()
            mode = "follow"
        }
        load(true)
    }

    fun load(reset: Boolean) {
        job?.cancel()
        if (reset) {
            items.clear()
            loaded = false
            fresh = 0
        }
        job = Store.scope.launch {
            busy = true
            try {
                val on = status()
                if (!on && !modeSet && mode == "follow") mode = "all"
                when {
                    on && mode == "welt" -> Chat.start()
                    on && mode == "trade" -> trades()
                    mode == "saved" -> {
                        items.addAll(saved.mapNotNull { one(it) })
                        more = false
                    }
                    on -> {
                        val before = if (reset || items.isEmpty()) 0 else items.last().post.ts
                        val j = Api.get("/api/feed?limit=30" + (if (mode == "all" || query.isNotEmpty()) "&all=1" else "") + (if (query.isNotEmpty()) "&q=" + Api.enc(query) else "") + if (before > 0) "&before=$before" else "")
                        val got = list(j)
                        val have = items.map { it.post.id }.toSet()
                        items.addAll(got.filter { it.post.id !in have })
                        more = got.size >= 30
                    }
                    else -> more = false
                }
                if (mode == "all" && query.isEmpty()) launch { chain() }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
            loaded = true
            busy = false
        }
    }

    private suspend fun chain() {
        if (System.currentTimeMillis() - cardsAt < 300_000) return
        if (cards.isEmpty()) cardMsg = tr("Lade Videos aus der Blockchain …")
        try {
            val j = Api.get("/api/feed/cards?lang=" + Feed.lang())
            if (j.optBoolean("ok")) {
                val a = j.optJSONArray("cards") ?: JSONArray()
                cards = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.mapNotNull { c -> c.optJSONObject("item")?.let { Card(c.optString("why"), Item.of(it), c.optLong("ts"), c.optLong("add"), c.optLong("sum")) } }
                    .filter { !Acc.hidden(it.item) }
                cardMsg = ""
                cardsAt = System.currentTimeMillis()
            } else cardMsg = tr("Videos aus der Blockchain gerade nicht erreichbar") + ": " + tr(j.optString("error"))
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            cardMsg = tr("Videos aus der Blockchain gerade nicht erreichbar")
        }
    }

    /** Läuft, solange der Feed zu sehen ist. */
    fun watch() {
        loop?.cancel()
        loop = Store.scope.launch {
            var n = 0
            while (isActive) {
                if (Store.visible && Store.ready) {
                    if (n % 2 == 0) lives()
                    if (n % 3 == 2) poll()
                    n++
                }
                delay(5_000)
            }
        }
        if (!loaded && !busy) load(true) else if (mode == "welt") load(true)
    }

    fun rest() {
        loop?.cancel()
        Chat.stop()
        if (play.isNotEmpty()) {
            play = ""
            Play.pause()
        }
    }

    private suspend fun poll() {
        if (busy) return
        try {
            val top = stack.lastOrNull()
            if (top is Th) return thread(top)
            if (top != null || mode == "saved" || mode == "welt" || query.isNotEmpty()) return
            if (!status()) return
            if (mode == "trade") return trades()
            val have = items.map { it.post.id }.toSet()
            val t = items.firstOrNull()?.post?.ts ?: 0
            fresh = list(Api.get("/api/feed?limit=30" + if (mode == "all") "&all=1" else "")).count { it.post.id !in have && it.post.ts >= t }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    suspend fun lives() {
        try {
            val a = Api.get("/api/plive/list", 8_000).optJSONArray("items") ?: JSONArray()
            val every = (0 until a.length()).mapNotNull { a.optJSONObject(it) }
            mine = every.firstOrNull { it.optBoolean("mine") }
            val l = every.filter { !it.optBoolean("mine") }
                .map { Live(it.optString("sess"), Item.clean(it.optString("name")), it.optString("ch"), it.optString("title"), it.optBoolean("follow"), it.optBoolean("mature"), it.optInt("watching")) }
            if (l.isNotEmpty()) strangers = setting("live_unknown") == "1"
            live.clear()
            live.addAll(l)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    private suspend fun setting(k: String): String {
        val a = Api.get("/api/settings").optJSONArray("settings") ?: return ""
        return (0 until a.length()).mapNotNull { a.optJSONObject(it) }.firstOrNull { it.optString("key") == k }?.let { it.optString("value").ifEmpty { it.optString("default") } } ?: ""
    }

    fun set(k: String, v: String, then: () -> Unit = {}) {
        Store.scope.launch {
            try {
                val j = Api.post("/api/settings", JSONObject().put(k, v).toString())
                if (j.optBoolean("ok", true)) then() else Store.say(j.optString("error", "Fehler"))
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
        }
    }

    fun turnOn() = set("feed", "1") {
        Store.say("wird gestartet …")
        Store.scope.launch {
            delay(3_000)
            load(true)
            delay(5_000)
            load(true)
        }
    }

    fun showStrangers() = set("live_unknown", "1") { strangers = true }

    // Beitrag und Diskussion

    fun detail(v: V) {
        stack.add(v)
        fill()
    }

    /** Ein einzelner Beitrag, zum Beispiel aus der Glocke. Falsch, wenn es ihn nicht mehr gibt. */
    suspend fun openPost(id: String): Boolean {
        val v = Api.get("/api/feed?id=$id").list("posts").firstOrNull()?.let { one(it) } ?: return false
        stack.clear()
        detail(v)
        return true
    }

    /** Einen laufenden Stream ansehen. Falsch, wenn er vorbei ist. */
    suspend fun watchLive(sess: String): Boolean {
        lives()
        Watch.ask(live.firstOrNull { it.sess == sess } ?: return false)
        return true
    }

    fun thread(x: Item) = discuss(Th(x.claim, x.head, x.channel, x.thumb))

    fun discuss(t: Th) {
        stack.add(t)
        fill()
    }

    fun back() {
        stack.removeLastOrNull()
        if (stack.isEmpty()) {
            replies.clear()
            above.clear()
        } else fill()
    }

    fun fill() {
        val top = stack.lastOrNull() ?: return
        replies.clear()
        above.clear()
        Store.scope.launch {
            try {
                if (top is Th) thread(top) else if (top is V) {
                    if (top.post.k == "reply") {
                        val a = list(Api.get("/api/feed/chain?id=" + top.post.id))
                        if (stack.lastOrNull() === top) above.addAll(a)
                    }
                    var n = 0
                    suspend fun go(id: String, deep: Int) {
                        for (x in list(Api.get("/api/feed?reply=$id&limit=100")).reversed()) {
                            if (stack.lastOrNull() !== top) return
                            replies.add(x to deep)
                            n++
                            if (x.replies > 0) if (deep < 3 && n < 60) go(x.post.id, deep + 1) else replies.add(x to -1)
                        }
                    }
                    go(top.main.id, 0)
                }
            } catch (e: Exception) {
            }
        }
    }

    private suspend fun thread(t: Th) {
        val l = list(Api.get("/api/feed?vid=" + t.vid + "&limit=100"))
        if (stack.lastOrNull() !== t) return
        replies.clear()
        replies.addAll(l.map { it to 0 })
        status()
    }

    // Senden

    /** Gepostet und geliked wird unter dem Kanal, der oben am Namen gewählt ist */
    fun me(): String = Acc.channel?.name.orEmpty()

    fun may(): Boolean {
        if (Acc.on && me().isNotEmpty()) return true
        if (!Acc.on) Acc.login = true else Store.say("Zum Mitmachen brauchst du einen Kanal (Tab Kanal).")
        return false
    }

    /** null: gesendet. Sonst der Fehler. Ist die Wallet gesperrt, öffnet sich die Anmeldung. */
    suspend fun send(kind: String, ref: String = "", text: String = "", img: String = "", vid: String = "", channel: String = me()): String? = try {
        val j = Api.post("/api/feed/post", JSONObject().put("channel", channel).put("kind", kind).put("ref", ref).put("text", text).put("img", img).put("vid", vid).toString())
        val e = j.optString("error", "Fehler")
        if (j.optBoolean("ok")) null else {
            if ("gesperrt" in e) Acc.login = true
            e
        }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        "nicht erreichbar"
    }

    private fun swap(id: String, f: (V) -> V) {
        for (i in items.indices) if (items[i].main.id == id) items[i] = f(items[i])
        for (i in replies.indices) if (replies[i].first.main.id == id) replies[i] = f(replies[i].first) to replies[i].second
        for (i in stack.indices) (stack[i] as? V)?.let { if (it.main.id == id) stack[i] = f(it) }
    }

    fun like(v: V) {
        if (v.liked || !may()) return
        Store.scope.launch { send("like", v.main.id)?.let { Store.say(it) } ?: swap(v.main.id) { it.copy(liked = true, likes = it.likes + 1) } }
    }

    fun share(v: V) {
        if (!may()) return
        Store.scope.launch { send("repost", v.main.id)?.let { Store.say(it) } ?: swap(v.main.id) { it.copy(shared = true, reposts = it.reposts + 1) } }
    }

    fun delete(v: V) = Ask.open(tr("Endgültig löschen") + "?", "Löschen") {
        Store.scope.launch {
            val c = Acc.chans.firstOrNull { it.id == v.post.ch }?.name ?: me()
            val e = send("del", v.post.id, channel = c)
            if (e != null) return@launch Store.say(e)
            saved.removeAll { it.optJSONObject("post")?.optString("id") == v.post.id }
            keep()
            items.removeAll { it.post.id == v.post.id }
            if ((stack.lastOrNull() as? V)?.post?.id == v.post.id) back() else fill()
        }
    }

    /** Bild verkleinert und neu gespeichert: Kamera-Angaben wie der Ort fallen dabei weg. */
    suspend fun shrink(c: Context, u: Uri): ByteArray? = withContext(Dispatchers.IO) {
        try {
            val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            c.contentResolver.openInputStream(u)?.use { BitmapFactory.decodeStream(it, null, o) }
            o.inSampleSize = maxOf(1, Integer.highestOneBit(maxOf(1, maxOf(o.outWidth, o.outHeight) / 1280)))
            o.inJustDecodeBounds = false
            val b0 = c.contentResolver.openInputStream(u)?.use { BitmapFactory.decodeStream(it, null, o) } ?: return@withContext null
            val turn = try {
                c.contentResolver.openInputStream(u)?.use { ExifInterface(it).getAttributeInt(ExifInterface.TAG_ORIENTATION, 1) } ?: 1
            } catch (e: Exception) {
                1
            }.let { mapOf(3 to 180f, 6 to 90f, 8 to 270f)[it] ?: 0f }
            var max = 1280f
            var q = 82
            var out: ByteArray? = null
            repeat(5) {
                if (out != null && out!!.size <= 900_000) return@repeat
                val s = minOf(1f, max / maxOf(b0.width, b0.height))
                val b = Bitmap.createBitmap(b0, 0, 0, b0.width, b0.height, Matrix().apply { postScale(s, s); postRotate(turn) }, true)
                out = ByteArrayOutputStream().also { x -> b.compress(Bitmap.CompressFormat.JPEG, q, x) }.toByteArray()
                max *= .75f
                q = maxOf(50, q - 10)
            }
            out
        } catch (e: Exception) {
            null
        }
    }

    // Videos in Beiträgen: Angaben einmal je Adresse holen, höchstens zwei zugleich

    val clips = mutableStateMapOf<String, Item>()
    private val asked = HashSet<String>()
    private val gate = Semaphore(2)

    fun clip(u: String) {
        if (!asked.add(u)) return
        Store.scope.launch {
            gate.withPermit {
                try {
                    val j = Api.get(if (u.startsWith("id:")) "/api/claims?ids=" + u.drop(3) else "/api/resolve?u=" + Api.enc(u))
                    Item.list(j.optJSONArray("items")).firstOrNull { it.kind != "channel" }?.let { clips[u] = it }
                } catch (e: Exception) {
                    asked.remove(u)
                }
            }
        }
    }

    // Handel

    var trade by mutableStateOf<List<Trade>?>(null)
        private set
    var tradeOn by mutableStateOf(true)
        private set
    var tradeNear by mutableIntStateOf(0)
        private set
    var tradeKdf by mutableStateOf(false)
        private set
    var tradeKind by mutableStateOf("")

    private suspend fun trades() {
        val j = Api.get("/api/market/list?watch=1")
        tradeOn = j.optBoolean("enabled")
        tradeNear = j.optInt("neighbors")
        tradeKdf = j.optBoolean("kdf")
        val a = j.optJSONArray("items") ?: JSONArray()
        trade = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.map {
            Trade(it.optBoolean("sell"), it.optString("vol").toDoubleOrNull() ?: 0.0, it.optString("rel"), it.optString("px").toDoubleOrNull() ?: 0.0, it.optLong("age"), if (it.isNull("ok") || !it.has("ok")) null else it.optBoolean("ok"), it.optBoolean("mine"))
        }
    }

    fun tradeStart() = set("market_gossip", "1") { load(true) }

    // Reaktionen

    suspend fun reactsOf(id: String): List<Re>? = try {
        val a = Api.get("/api/feed/reacts?id=$id").takeIf { it.optBoolean("ok") }?.optJSONArray("reacts")
        a?.let { (0 until it.length()).mapNotNull { i -> it.optJSONObject(i) }.map { x -> Re(x.optString("k"), Item.clean(x.optString("name")), x.optString("ch"), x.optString("t"), x.optLong("ts")) } }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        null
    }

    /** Leiste der zuletzt aktiven Kanäle und Themen, aus den Beiträgen, die schon da sind. */
    fun active(): List<P> = items.map { it.post }.filter { it.name.isNotEmpty() && System.currentTimeMillis() / 1000 - it.ts < 2 * 86400 }.distinctBy { it.ch.ifEmpty { it.name } }.take(10)

    private val TAG = Regex("#[\\p{L}\\p{N}_]{1,40}")
    fun tags(): List<String> {
        val n = HashMap<String, Int>()
        items.forEach { v -> TAG.findAll(v.main.t.replace(Regex("lbry://\\S+"), "")).forEach { n.merge(it.value.lowercase(), 1, Int::plus) } }
        return n.entries.sortedWith(compareByDescending<Map.Entry<String, Int>> { it.value }.thenBy { it.key }).take(8).map { it.key }
    }
}

/** Ein Chatraum: der offene für alle im Feed oder der eines Streams. Nichts davon kommt in die Chain. */
class Room(private val pace: Long, private val word: String) {
    val msgs = mutableStateListOf<Posts.Msg>()
    var head by mutableStateOf("")
        private set
    var on by mutableStateOf(false)
        private set
    private var sess = ""
    private var after = 0L
    private var job: Job? = null
    private var sentAt = 0L

    /** Wer hier schreibt. Beim eigenen Stream der sendende Kanal, sonst der gewählte. */
    private var by = ""

    /** Der offene Raum: Seine Kennung nennt der Node */
    suspend fun start() {
        if (job?.isActive == true) return
        val j = Api.get("/api/welt")
        if (!j.optBoolean("ok")) {
            head = tr("nicht erreichbar")
            return
        }
        start(j.optString("sess"))
    }

    fun start(s: String, who: String = "") {
        stop()
        sess = s
        by = who
        after = 0
        head = ""
        on = true
        job = Store.scope.launch {
            while (isActive) {
                if (Store.visible) pull()
                delay(pace)
            }
        }
    }

    private suspend fun pull() {
        try {
            val s = sess
            val j = Api.get("/api/plive/room?sess=$s&after=$after", 10_000)
            if (s != sess) return
            if (!j.optBoolean("ok")) {
                head = tr(j.optString("error"))
                return
            }
            after = j.optLong("last")
            val a = j.optJSONArray("msgs") ?: JSONArray()
            for (i in 0 until a.length()) a.optJSONObject(i)?.let { msgs.add(Posts.Msg(it.optString("ch"), it.optString("name"), it.optString("t"))) }
            while (msgs.size > 150) msgs.removeAt(0)
            head = tr(word) + " (ca.): " + j.optInt("watching")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    fun stop() {
        job?.cancel()
        on = false
        msgs.clear()
    }

    fun send(t: String, done: () -> Unit) {
        if (t.isBlank() || System.currentTimeMillis() - sentAt < 1_500 || by.isEmpty() && !Posts.may()) return
        sentAt = System.currentTimeMillis()
        Store.scope.launch {
            try {
                val j = Api.post("/api/plive/chat", JSONObject().put("sess", sess).put("channel", by.ifEmpty { Posts.me() }).put("text", t.trim()).toString())
                if (j.optBoolean("ok")) {
                    done()
                    pull()
                } else {
                    val e = j.optString("error", "Fehler")
                    if ("gesperrt" in e) Acc.login = true
                    Store.say(e)
                }
            } catch (e: Exception) {
                Store.say("nicht erreichbar")
            }
        }
    }
}

/** Der offene Chat aller Kanäle */
val Chat = Room(3_000, "Online")
