package org.lbrynode.droid

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date

/** Die eigenen Einträge im Netz. Zuerst die letzte bekannte Liste, dann frisch vom Wallet-Server. */
object Own {
    class C(val j: JSONObject) {
        val claim: String = j.optString("claim_id")
        val name: String = j.optString("name")
        val title: String = j.optString("title")
        val desc: String = j.optString("description")
        val tags: String = j.optString("tags")
        val media: String = j.optString("media_type")
        val txid: String = j.optString("txid")
        val vout: Int = j.optInt("vout")
        val bid: Long = j.optLong("bid")
        val size: Long = j.optLong("size")
        val height: Long = j.optLong("height")
        val release: Long = j.optLong("release_time")
        val fee: JSONObject? = j.optJSONObject("fee")
        val thumb: String = j.optString("thumbnail")

        /** Lizenz, wie sie im Eintrag steht, und ihr Schlüssel in unserer Auswahl. Eigene Worte haben keinen */
        val license: String = j.optString("license")
        val lic: String = j.optString("lic")

        /** Unterschrieben, aber andere LBRY-Apps erkennen es nicht (Änderungen mit 0.8.1 und älter) */
        val unsigned: Boolean = j.optBoolean("unsigned")

        /** Playlist: Claim-IDs in ihrer Reihenfolge, sonst null */
        val ids: List<String>? = if (j.optBoolean("list") || j.has("ids") && !j.has("list")) j.optString("ids").split(',').filter { it.isNotEmpty() } else null

        /** Bei einem Repost: der Eintrag, auf den er zeigt */
        val of: String = j.optString("of")
        val waits: Boolean get() = height <= 0
        val changed: Boolean = j.optBoolean("update")
        val head: String get() = title.ifBlank { name }
    }

    var list by mutableStateOf<List<C>>(emptyList())
        private set
    var reposts by mutableStateOf<List<C>>(emptyList())
        private set
    var lists by mutableStateOf<List<C>>(emptyList())
        private set

    /** Angaben zur Datei je Eintrag: Bild, Dateiname, Länge und SD-Hash */
    val info = mutableStateMapOf<String, Item>()
    private val tx = HashMap<String, String>()

    /** Aufrufe je Stream */
    var views by mutableStateOf<Map<String, JSONObject>>(emptyMap())
        private set

    /** Vollständig auf dem Node? Fehlt der Stream ganz, steht er nicht darin. */
    var streams by mutableStateOf<Map<String, Boolean>?>(null)
        private set
    var at by mutableStateOf(0L)
        private set
    var note by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set
    private var last = 0L
    private var tries = 0
    private var again: Job? = null

    /** Zählt die Wechsel des Wallets: Antworten für das vorige gelten nicht mehr */
    private var turn = 0
    private var file: File? = null

    fun init(c: Context) {
        val f = File(c.applicationContext.filesDir, "own.json")
        file = f
        Store.scope.launch {
            val t = withContext(Dispatchers.IO) { if (f.exists()) f.readText() else "" }
            if (t.isNotEmpty() && list.isEmpty()) read(t)
        }
    }

    private fun read(t: String) {
        try {
            val j = JSONObject(t)
            list = j.list("c").map { C(it) }
            reposts = j.list("r").map { C(it) }
            lists = j.list("l").map { C(it) }
            at = j.optLong("at")
            j.list("i").forEach {
                val k = it.optString("k")
                info[k] = Item.of(it.sub("x"), it.optString("c"))
                tx[k] = it.optString("t")
            }
        } catch (e: Exception) {
        }
    }

    private suspend fun save() = withContext(Dispatchers.IO) {
        try {
            val j = JSONObject().put("at", at)
            j.put("c", JSONArray().also { a -> list.take(150).forEach { a.put(it.j) } })
            j.put("r", JSONArray().also { a -> reposts.take(50).forEach { a.put(it.j) } })
            j.put("l", JSONArray().also { a -> lists.take(50).forEach { a.put(it.j) } })
            val ids = list.take(150).map { it.claim } + reposts.take(50).map { it.of }
            j.put("i", JSONArray().also { a ->
                ids.forEach { k -> info[k]?.let { x -> a.put(JSONObject().put("k", k).put("t", tx[k].orEmpty()).put("c", x.channel).put("x", x.json().put("file_name", x.file).put("description", x.desc.take(1500)))) } }
            })
            file?.writeText(j.toString())
        } catch (e: Exception) {
        }
    }

    // ---- Format ----

    /** Formate: Schlüssel, Name in den Reitern, Zeichen */
    val KINDS = listOf(
        Triple("video", "Videos", listOf("M8 5.500v13l10.500-6.500z")),
        Triple("audio", "Musik", listOf("M9 18V6l10-2v12", "M4 18a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0z", "M14 16a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0z")),
        Triple("image", "Bilder", listOf("M5.5 5h13a2.5 2.5 0 0 1 2.5 2.5v9a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-9a2.5 2.5 0 0 1 2.5-2.5z", "M7 10a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0z", "M4 17l5-4.500 3.500 3 3-2.500L20 16")),
        Triple("doc", "Bücher", listOf("M5 4h9a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3z", "M5 17a3 3 0 0 1 3-3h9")),
        Triple("post", "Beiträge", listOf("M5 6h14M5 11h14M5 16h9")),
        Triple("soft", "Software", listOf("M12 3l8 4.500v9L12 21l-8-4.500v-9z", "M4 7.500l8 4.500 8-4.500M12 12v9")),
        Triple("model", "3D-Modelle", listOf("M12 4l7 12H5z", "M12 4v8M12 12l7 4M12 12l-7 4")),
        Triple("ai", "KI-Modelle", listOf("M8 6h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-8a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z", "M9.500 2.500v3.500M14.500 2.500v3.500M9.500 18v3.500M14.500 18v3.500M2.500 9.500H6M2.500 14.500H6M18 9.500h3.500M18 14.500h3.500")),
        Triple("file", "Dateien", listOf("M6 3h8l4 4v14H6zM14 3v4h4")),
        Triple("list", "Playlists", listOf("M4 6h12M4 11h12M4 16h7", "M15 14v6l5-3z")),
        Triple("rep", "Reposts", listOf("M7 7h9a3 3 0 0 1 3 3v2M17 17H8a3 3 0 0 1-3-3v-2M9.500 4.500L7 7l2.500 2.500M14.500 19.500L17 17l-2.500-2.500")),
    )
    private val EXE = setOf("exe", "msi", "bat", "cmd", "scr", "com", "ps1", "vbs", "sh", "run", "jar", "apk", "dmg", "pkg", "deb", "rpm", "appimage", "appx", "msix", "lnk", "js", "bin")
    private val BOOK = Regex("pdf|epub|mobi|msword|officedocument|opendocument")

    /** Welches Format hat ein Eintrag? Die Angaben zur Datei gehen vor, sonst zählt die Endung. */
    fun kind(c: C): String {
        val i = info[c.claim]
        val f = i?.file.orEmpty()
        val m = c.media
        if (Rel.of(f, c.title, c.desc) != null) return "soft"
        if (m.startsWith("text/") || Kind.TEXT.containsMatchIn(f)) return "post"
        for (k in listOf("video", "audio", "image")) if (m.startsWith("$k/")) return k
        val t = Kind.of(f)
        return when {
            t in setOf("doc", "model", "ai", "image", "audio") -> t
            BOOK.containsMatchIn(m) -> "doc"
            m.startsWith("model/") -> "model"
            f.substringAfterLast('.', "").lowercase() in EXE -> "soft"
            t == "video" && '.' in f -> "video"
            else -> "file"
        }
    }

    /** null: noch unbekannt, ob der Node ihn hat */
    fun here(c: C): Boolean? {
        val sd = info[c.claim]?.sd.orEmpty()
        val s = streams ?: return null
        return if (sd.isEmpty()) null else s[sd] == true
    }

    fun partly(c: C): Boolean = streams?.containsKey(info[c.claim]?.sd.orEmpty()) == true
    fun missing(c: C): Boolean = !c.waits && here(c) == false

    /** Eigene Projekte: jedes zählt einmal, Spiegel anderer nicht */
    fun projects(): Set<String> = list.mapNotNull { c -> Rel.of(info[c.claim]?.file.orEmpty(), c.title, c.desc)?.takeIf { it.mirror.isEmpty() }?.let { Rel.key(it.project) } }.toSet()

    // ---- Laden ----

    private fun stale(e: String): String {
        val t = tr(e.ifEmpty { "Fehler" }).replaceFirstChar { it.uppercase() }
        return if (list.isEmpty()) t else tr("Stand von") + " " + stamp(at / 1000) + ". " + t
    }

    fun load(force: Boolean = false) {
        again?.cancel()
        if (busy || !force && System.currentTimeMillis() - last < 10_000) return
        busy = true
        val me = turn
        work {
            try {
                near()
                val j = Api.get("/api/claims/mine?quick=1", 120_000)
                if (me != turn) return@work
                if (!j.optBoolean("ok")) {
                    val e = j.optString("error")
                    if (e.startsWith("Es gibt noch kein Wallet")) {
                        empty()
                        save()
                    }
                    note = stale(e)
                } else {
                    take(j)
                    last = System.currentTimeMillis()
                    fill()
                    save()
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (me == turn) note = stale("nicht erreichbar")
            } finally {
                if (me == turn) busy = false
            }
        }
    }

    private fun empty() {
        list = emptyList()
        reposts = emptyList()
        lists = emptyList()
        info.clear()
        tx.clear()
        at = 0
    }

    /** Ein anderes Wallet ist aktiv: Was hier stand, gehört zu einem anderen Konto */
    fun swap() {
        turn++
        again?.cancel()
        busy = false
        last = 0
        note = ""
        empty()
        work { save() }
    }

    /** Was der Node selbst weiß: vollständige Streams und Abrufe */
    private suspend fun near() {
        try {
            val a = JSONArray(Api.text("/api/streams"))
            streams = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.associate { it.optString("sd").lowercase() to it.optBoolean("complete") }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        try {
            val v = Api.get("/api/views").sub("items")
            views = v.keys().asSequence().associateWith { v.sub(it) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    private fun take(j: JSONObject) {
        // Gerade gesendet, noch nicht bestätigt: Die Angaben kennt der Node aus der eigenen Transaktion
        val p = j.list("pending").map { C(it) }
        val neu = p.map { it.claim }.toSet()
        val plain = p.filter { it.of.isEmpty() && it.ids == null }
        list = plain + j.list("claims").map { C(it) }.filter { it.claim !in neu }
        reposts = p.filter { it.of.isNotEmpty() } + j.list("reposts").map { C(it) }.filter { it.claim !in neu }
        lists = p.filter { it.ids != null } + j.list("lists").map { C(it) }.filter { it.claim !in neu }
        plain.forEach {
            val x = Item.of(it.j, info[it.claim]?.channel.orEmpty())
            info[it.claim] = if (x.url.isEmpty()) x.copy(url = info[it.claim]?.url?.ifEmpty { null } ?: ("lbry://" + it.name + "#" + it.claim)) else x
            tx[it.claim] = "wartet " + it.txid
        }
        at = System.currentTimeMillis() - j.optLong("age") * 1000
        note = j.optString("note").let { if (it.isEmpty()) "" else stale(it) }
        // Alter Stand oder etwas Unbestätigtes: bald noch einmal nachsehen, solange die Seite offen ist
        val old = j.optBoolean("stale")
        tries = if (old) tries + 1 else 0
        if (old || p.isNotEmpty()) again = Store.scope.launch {
            delay(if (old) minOf(8_000L shl minOf(tries - 1, 6), 300_000L) else 50_000L)
            if (Store.visible && Store.area == "upload" && Make.page in setOf("pub", "pq")) load(true)
        }
    }

    /** Bild, Dateiname, Länge und SD-Hash holen, je Eintrag nur einmal. Geänderte Einträge haben eine neue Transaktion. */
    private suspend fun fill() {
        val wait = list.filter { it.waits }.map { it.claim }.toSet()
        val w = (list.map { it.claim to it.txid } + reposts.map { it.of to it.txid }).filter { (k, t) -> k.isNotEmpty() && tx[k] != t && !(k in wait && tx[k] == "wartet $t") }.distinctBy { it.first }.take(300)
        w.chunked(30).forEach { p ->
            val j = Api.get("/api/claims?ids=" + p.joinToString(",") { it.first })
            if (!j.optBoolean("ok")) return
            Item.list(j.optJSONArray("items")).forEach { x ->
                val t = p.firstOrNull { it.first == x.claim }?.second ?: return@forEach
                info[x.claim] = x.copy(sd = x.sd.lowercase())
                tx[x.claim] = t
            }
        }
    }

    /** Ein Eintrag ist gesendet, geändert oder gelöscht worden: Liste bald neu holen */
    fun touched() {
        last = 0
        Wal.fresh()
        load(true)
    }

    /** Alle eigenen Einträge, notfalls frisch vom Server. Für Statistik, Planung und Listen. */
    suspend fun all(force: Boolean = false): List<C> {
        if (!force && list.isNotEmpty() && System.currentTimeMillis() - at < 120_000) return list.filter { !it.waits }
        val me = turn
        val j = Api.get("/api/claims/mine", 180_000)
        if (!j.optBoolean("ok") || me != turn) throw Failed(j.optString("error").ifEmpty { "Fehler" })
        take(j)
        return list.filter { !it.waits }
    }

    /** Zu jedem Eintrag die Datei-Angaben, falls sie noch fehlen */
    suspend fun known() = fill()

    // ---- Datum ----

    private fun fmt(p: String, t: Long) = SimpleDateFormat(p, Fmt.loc).format(Date(t * 1000))
    private fun year(t: Long) = Calendar.getInstance().apply { timeInMillis = t * 1000 }.get(Calendar.YEAR)
    fun day(t: Long): String = fmt((if (german) "d. MMMM" else "d MMMM") + if (year(t) == year(System.currentTimeMillis() / 1000)) "" else " yyyy", t)
    fun month(t: Long): String = if (t <= 0) tr("Ohne Datum") else fmt("MMMM yyyy", t)
}

/** Fehler mit einer Meldung, die man zeigen kann */
class Failed(m: String) : Exception(m)
