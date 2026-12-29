package org.lbrynode.droid

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.graphics.Bitmap
import android.media.MediaMetadataRetriever
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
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
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import coil.compose.AsyncImagePainter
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
import java.io.File
import java.text.NumberFormat
import java.util.Calendar

/** Art einer Datei nach ihrem Namen, dieselben Regeln wie auf der Webseite. */
object Kind {
    private fun rx(s: String) = Regex("\\.($s)$", RegexOption.IGNORE_CASE)
    val ALL = listOf(
        Triple("video", "Videos", rx("mp4|m4v|webm|mkv|mov|avi|ogv|mpe?g|ts")),
        Triple("image", "Fotos", rx("jpe?g|png|gif|webp|avif|bmp")),
        Triple("audio", "Audio", rx("mp3|flac|ogg|opus|m4a|aac|wav")),
        Triple("doc", "Bücher & Dokumente", rx("pdf|epub|mobi|azw3?|txt|md|docx?|odt|cbz|cbr")),
        Triple("model", "3D-Modelle", rx("stl|obj|glb|gltf|3mf|fbx|blend")),
        Triple("ai", "KI-Modelle", rx("gguf|ggml|ggla|safetensors|ckpt|pt|pth|onnx|tflite|mlmodel|pkl|pickle|joblib|h5|hdf5|keras|npz|npy|llamafile|engine|nemo|pb|parquet|arrow|jsonl|ipynb")),
        Triple("app", "Software & Sonstiges", null),
    )
    private val END = rx("[a-z0-9]{2,5}|appimage|flatpak|flatpakref|msixbundle|appxbundle")
    private val EXT = rx("[a-z0-9]{2,5}|appimage|flatpak")
    val TEXT = rx("md|markdown|txt")

    fun of(name: String): String = ALL.firstOrNull { it.third?.containsMatchIn(name) == true }?.first ?: if (END.containsMatchIn(name)) "app" else "video"
    fun ext(name: String): String = EXT.find(name)?.groupValues?.get(1)?.uppercase()?.replace("APPIMAGE", "APP")?.replace("FLATPAK", "FLAT") ?: ""
}

/** Alles, was der Node geladen hat, mit den gemerkten Angaben (Titel, Bild, Kanal). */
object Lib {
    class S(val sd: String, val file: String, val size: Long, val have: Int, val total: Int, val complete: Boolean, val offer: Boolean, val pin: Boolean = false, val seen: Boolean = false) {
        val pct: Int get() = if (total > 0) Math.round(100f * have / total) else 0
    }

    class M(val t: String, val th: String, val ch: String, val cid: String, val rt: Long, val id: String)

    var all by mutableStateOf<List<S>>(emptyList())
        private set
    var meta by mutableStateOf<Map<String, M>>(emptyMap())
        private set
    var loaded by mutableStateOf(false)
        private set
    var jobs by mutableStateOf<List<Pair<String, Boolean>>>(emptyList())
        private set

    var tab by mutableStateOf("ov")
        private set
    var query by mutableStateOf("")
    var kind by mutableStateOf("all")
    var stat by mutableStateOf("all")
    var chan by mutableStateOf("")
    var sort by mutableStateOf("new")
        private set
    var pick by mutableStateOf(false)
    val picked = mutableStateListOf<String>()
    var hash by mutableStateOf(false)

    private var last = ""
    private var lastMeta = ""
    private var job: Job? = null

    fun init(t: String, s: String) {
        tab = t
        sort = s
    }

    fun go(t: String) {
        tab = t
        Store.put("libtab", t)
    }

    fun order(s: String) {
        sort = s
        Store.put("libsort", s)
    }

    /** Läuft nur, solange Bibliothek oder Medien zu sehen sind. */
    fun watch() {
        job?.cancel()
        job = Store.scope.launch {
            while (isActive) {
                if (Store.visible && Store.ready) pull()
                delay(if (all.any { !it.complete }) 5_000 else 15_000)
            }
        }
    }

    fun rest() {
        job?.cancel()
        pick = false
        picked.clear()
    }

    suspend fun pull() {
        try {
            val s = Api.text("/api/streams")
            if (s != last) {
                all = withContext(Dispatchers.Default) {
                    val a = JSONArray(s)
                    (0 until a.length()).map { i ->
                        val j = a.getJSONObject(i)
                        S(j.optString("sd"), j.optString("title"), j.optLong("size"), j.optInt("have"), j.optInt("total"), j.optBoolean("complete"), j.optBoolean("offer", true), j.optBoolean("pin"), j.optBoolean("seen"))
                    }
                }
                last = s
                picked.retainAll(all.map { it.sd }.toSet())
            }
            val m = Api.text("/api/meta")
            if (m != lastMeta) {
                meta = withContext(Dispatchers.Default) {
                    val o = JSONObject(m).optJSONObject("meta") ?: JSONObject()
                    val r = HashMap<String, M>()
                    for (k in o.keys()) {
                        val j = o.optJSONObject(k) ?: continue
                        r[k] = M(j.optString("t"), j.optString("th"), Item.clean(j.optString("ch")), j.optString("cid"), j.optLong("rt"), j.optString("id"))
                    }
                    r
                }
                lastMeta = m
            }
            loaded = true
            jobs = if (tab != "dl") emptyList() else {
                Loads.seen(Api.get("/api/status", 4_000).optJSONArray("jobs")).values.filter { it.optBoolean("running") || it.optString("state") !in listOf("fertig", "angehalten") }
                    .map { it.optString("hash").take(12) + "… " + tr(it.optString("state")) to it.optBoolean("running") }
            }
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    private fun again() {
        last = ""
        Store.scope.launch { pull() }
    }

    /** Es hat sich etwas geändert, zum Beispiel ist ein Video jetzt gesichert */
    suspend fun fresh() {
        last = ""
        if (loaded) pull()
    }

    private val sent = HashMap<String, Int>()

    /** Titel, Bild und Kanal beim Node hinterlegen, damit die Bibliothek sie zum Hash kennt. */
    fun know(x: Item) {
        if (x.sd.length != 96 || x.claim.isEmpty()) return
        val m = JSONObject().put("t", x.head).put("th", x.thumb).put("ch", x.channel).put("cid", x.channelId).put("rt", x.release).put("id", x.claim)
        if (sent.put(x.sd, m.toString().hashCode()) == m.toString().hashCode()) return
        Store.scope.launch {
            try {
                Api.post("/api/meta", JSONObject().put(x.sd, m).toString())
            } catch (e: Exception) {
                sent.remove(x.sd)
            }
        }
    }

    /** Einträge aus der Kette (Adresse, Einsatz), nachgeladen für das, was gerade zu sehen ist. */
    val claims = mutableStateMapOf<String, Item>()
    private val asked = HashSet<String>()
    private val wish = LinkedHashSet<String>()
    private var ask: Job? = null

    fun want(id: String) {
        if (id.isEmpty() || !asked.add(id)) return
        wish.add(id)
        if (ask?.isActive == true) return
        ask = Store.scope.launch {
            delay(400)
            while (wish.isNotEmpty()) {
                val part = wish.take(30)
                wish.removeAll(part.toSet())
                try {
                    Item.list(Api.get("/api/claims?ids=" + part.joinToString(",")).optJSONArray("items")).forEach { claims[it.claim] = it }
                } catch (e: Exception) {
                }
            }
        }
    }

    fun title(s: S): String = meta[s.sd]?.t.orEmpty().ifBlank { s.file }.ifBlank { "Stream " + s.sd.take(8) }
    fun kind(s: S): String = Kind.of(s.file.ifBlank { meta[s.sd]?.t.orEmpty() })
    fun date(s: S): Long = meta[s.sd]?.rt ?: 0

    fun item(s: S): Item {
        val m = meta[s.sd]
        val c = m?.let { claims[it.id] }
        return Item(
            m?.id.orEmpty(), c?.name.orEmpty(), "stream", title(s), c?.desc.orEmpty(), c?.url.orEmpty(), s.sd, s.size, "", s.file, c?.duration ?: 0,
            date(s), m?.th.orEmpty(), s.complete, m?.cid.orEmpty(), m?.ch.orEmpty(), false, 0, c?.tags ?: emptyList(), c?.amount ?: 0, c?.support ?: 0, c?.hash.orEmpty(), c?.sig ?: 0,
        )
    }

    /** Öffnen je nach Art: Video und Ton im Player, Bilder in der Bildanzeige, der Rest im Leser. */
    fun open(s: S) {
        if (!s.complete) return turn(s)
        val x = item(s)
        when (kind(s)) {
            "video", "audio" -> Play.open(x)
            "image" -> {
                val l = shown.filter { it.complete && kind(it) == "image" }.ifEmpty { listOf(s) }
                Pics.open(l.map { Pics.P("${Api.BASE}/file/${it.sd}", title(it), item(it)) }, l.indexOfFirst { it.sd == s.sd })
            }
            else -> Play.open(x)
        }
    }

    /** Was in der Liste gerade steht, zum Blättern in der Bildanzeige. */
    var shown: List<S> = emptyList()

    /** Lädt es gerade, dann anhalten, sonst weiterladen */
    fun turn(s: S) = if (s.sd in Loads.run) Loads.pause(s.sd) else fetch(s)

    /** Was Antippen bei einem unvollständigen Video tut */
    fun next(s: S): String = if (s.sd in Loads.run) Loads.stop else if (s.sd in Loads.held) Loads.on else tr("Nachladen")

    fun fetch(s: S) {
        Store.scope.launch {
            try {
                val j = Api.post("/api/get/" + s.sd)
                Store.say(if (j.optBoolean("ok")) j.optString("note").ifEmpty { title(s) + " " + tr("wird geladen.") } else j.optString("error", "Fehler"))
                Loads.look()
            } catch (e: Exception) {
                Store.say("Node nicht erreichbar")
            }
        }
    }

    /** Nur angesehen, soll aber bleiben. */
    fun hold(s: S) {
        Store.scope.launch {
            try {
                Api.post("/api/get/" + s.sd)
                all = all.map { x -> if (x.sd == s.sd) S(x.sd, x.file, x.size, x.have, x.total, x.complete, x.offer, x.pin) else x }
                Store.say(tr("Bleibt auf deinem Node"))
            } catch (e: Exception) {
                Store.say("Node nicht erreichbar")
            }
        }
    }

    fun byHash(h: String): String {
        val x = h.trim().lowercase()
        if (!Regex("[0-9a-f]{96}").matches(x)) return "Der Hash muss 96 Hex-Zeichen haben"
        fetch(S(x, "Stream " + x.take(8), 0, 0, 0, false, true))
        return ""
    }

    fun delete(l: List<S>) {
        val q = if (german) (if (l.size == 1) "„${title(l[0])}“" else "${l.size} Einträge") + " wirklich löschen? Die Dateien werden vom Node entfernt."
        else "Really delete " + (if (l.size == 1) "“${title(l[0])}”" else "${l.size} entries") + "? The files are removed from the node."
        val pin = l.count { it.pin }
        val warn = if (pin == 0) "" else "\n\n" + if (l.size == 1) tr("Achtung: Es ist langfristig gesichert.") else tr("Achtung, davon langfristig gesichert:") + " $pin"
        Ask.open(q + warn, "Löschen") {
            Store.scope.launch {
                var free = 0L
                for (s in l) try {
                    val j = Api.post("/api/streams/del/" + s.sd + if (s.pin) "?pinned=1" else "")
                    if (j.optBoolean("ok")) free += j.optLong("bytes")
                } catch (e: Exception) {
                }
                pick = false
                picked.clear()
                Store.say(Fmt.size(free).ifEmpty { "0 B" } + " " + tr("freigegeben"))
                again()
                if (pin > 0) Pins.pull()
            }
        }
    }

    fun offer(l: List<S>, on: Boolean) {
        Store.scope.launch {
            for (s in l) try {
                Api.post("/api/offer?sd=" + s.sd + "&on=" + if (on) 1 else 0)
            } catch (e: Exception) {
                Store.say("Node nicht erreichbar")
            }
            // Der Node merkt sich die Liste vier Sekunden lang
            all = all.map { x -> if (l.any { it.sd == x.sd }) S(x.sd, x.file, x.size, x.have, x.total, x.complete, on, x.pin, x.seen) else x }
            delay(4_200)
            again()
        }
    }

    fun reflect(s: S) {
        Store.scope.launch {
            try {
                val j = Api.post("/api/reflect/" + s.sd)
                if (!j.optBoolean("ok")) return@launch Store.say(j.optString("error", "Fehler"))
                if (j.optString("note").isNotEmpty()) return@launch Store.say(j.optString("note"))
                val n = title(s)
                while (true) {
                    val r = Api.get("/api/reflect")
                    val a = r.optJSONArray("jobs") ?: return@launch
                    val x = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.firstOrNull { it.optString("sd_hash") == s.sd } ?: return@launch
                    when (x.optString("state")) {
                        "läuft" -> Store.say(tr("An Reflector") + " ${r.optString("upstream")}: $n – ${x.optInt("done")} " + tr("von") + " ${x.optInt("total")} Blobs")
                        "fertig" -> return@launch Store.say(
                            "✓ $n" + if (x.optInt("sent") > 0 || x.optBoolean("sd_sent")) " " + tr("an den Reflector gesendet") + " (${x.optInt("sent")} Blobs, ${Fmt.size(x.optLong("bytes"))})"
                            else ": " + tr("Der Reflector hatte schon alles"),
                        )
                        else -> return@launch Store.say(tr("Reflector-Upload fehlgeschlagen:") + " " + tr(x.optString("error", "unbekannt")))
                    }
                    delay(1_000)
                }
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
                Store.say("Node nicht erreichbar")
            }
        }
    }

    class C(val name: String, val id: String, val n: Int, val bytes: Long)

    fun chans(): List<C> = all.filter { meta[it.sd]?.ch?.isNotEmpty() == true }.groupBy { meta[it.sd]!!.ch }.map { (n, l) ->
        C(n, l.firstNotNullOfOrNull { s -> meta[s.sd]!!.cid.takeIf { it.isNotEmpty() } } ?: "", l.size, l.sumOf { it.size })
    }.sortedWith(compareByDescending<C> { it.n }.thenBy { it.name.lowercase() })

    fun ofChan(n: String) {
        chan = n
        stat = "all"
        kind = "all"
        go("all")
    }

    /** Suche mit Zusätzen: kanal:name, >100mb, <2gb, Jahr. */
    class Q(q: String) {
        val words = ArrayList<String>()
        var ch = ""
        var min = 0.0
        var max = 0.0
        var year = 0

        init {
            q.trim().lowercase().split(Regex("\\s+")).filter { it.isNotEmpty() }.forEach { w ->
                val s = Regex("([<>])(\\d+(?:[.,]\\d+)?)(kb|mb|gb)").matchEntire(w)
                when {
                    w.startsWith("kanal:") && w.length > 6 -> ch = w.drop(6)
                    w.startsWith("channel:") && w.length > 8 -> ch = w.drop(8)
                    s != null -> {
                        val v = s.groupValues[2].replace(',', '.').toDouble() * mapOf("kb" to 1e3, "mb" to 1e6, "gb" to 1e9)[s.groupValues[3]]!!
                        if (s.groupValues[1] == ">") min = v else max = v
                    }
                    Regex("(19|20)\\d\\d").matches(w) -> year = w.toInt()
                    else -> words.add(w)
                }
            }
        }

        fun fits(s: S): Boolean {
            val m = meta[s.sd]
            val c = m?.ch.orEmpty().lowercase()
            if (ch.isNotEmpty() && ch !in c || min > 0 && s.size <= min || max > 0 && s.size >= max) return false
            if (year > 0 && (m == null || m.rt == 0L || Calendar.getInstance().apply { timeInMillis = m.rt * 1000 }.get(Calendar.YEAR) != year)) return false
            if (words.size == 1 && Regex("[0-9a-f]{8,}").matches(words[0]) && s.sd.startsWith(words[0])) return true
            val hay = title(s).lowercase() + " " + c + " " + Kind.ext(s.file).lowercase()
            return words.all { it in hay }
        }
    }
}

/** Standbilder aus den eigenen Videos, wenn ein Eintrag kein Vorschaubild hat. Eins nach dem anderen, danach liegt es im Zwischenspeicher. */
object Posters {
    val got = mutableStateMapOf<String, String>()
    private val asked = HashSet<String>()
    private val gate = Semaphore(1)

    fun want(c: Context, sd: String) {
        if (!asked.add(sd)) return
        val f = File(c.cacheDir, "poster/$sd.jpg")
        Store.scope.launch {
            if (!f.exists()) gate.withPermit {
                withContext(Dispatchers.IO) {
                    val r = MediaMetadataRetriever()
                    try {
                        val u = "${Api.BASE}/file/$sd"
                        r.setDataSource(u, Api.auth(u))
                        val d = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 2_000
                        val at = minOf(1_000L, d / 4) * 1000
                        val b = if (Build.VERSION.SDK_INT >= 27) r.getScaledFrameAtTime(at, MediaMetadataRetriever.OPTION_CLOSEST_SYNC, 480, 480) else r.getFrameAtTime(at)
                        if (b != null) {
                            f.parentFile?.mkdirs()
                            f.outputStream().use { b.compress(Bitmap.CompressFormat.JPEG, 72, it) }
                        }
                    } catch (e: Exception) {
                    } finally {
                        try {
                            r.release()
                        } catch (e: Exception) {
                        }
                    }
                }
            }
            if (f.exists()) got[sd] = f.path
        }
    }
}

/** Vorschaubild eines Eintrags: Bild vom Kanal, sonst Standbild aus dem Video, sonst das Foto selbst, sonst Dateiart oder Anfangsbuchstabe. */
@Composable
fun LibPic(s: Lib.S, modifier: Modifier, size: Float) {
    val p = pal
    val ctx = LocalContext.current
    val k = Lib.kind(s)
    val th = thumbUrl(Lib.meta[s.sd]?.th.orEmpty())
    var bad by remember(s.sd, th) { mutableStateOf(false) }
    var got by remember(s.sd, th) { mutableStateOf(false) }
    val own = !s.complete || th != null && !bad
    if (!own && k == "video") LaunchedEffect(s.sd) { Posters.want(ctx, s.sd) }
    val u: Any? = when {
        th != null && !bad -> th
        !s.complete -> null
        k == "image" -> "${Api.BASE}/file/${s.sd}"
        k == "video" -> Posters.got[s.sd]?.let { File(it) }
        else -> null
    }
    Box(modifier, Alignment.Center) {
        if (!got) {
            val e = Kind.ext(s.file)
            T(if (k == "video" || e.isEmpty()) Fmt.first(Lib.title(s).trim()) else e.uppercase(), size, 700, p.mut, raw = true)
        }
        if (u != null) AsyncImage(u, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop, onState = {
            got = it is AsyncImagePainter.State.Success
            if (it is AsyncImagePainter.State.Error && u == th) bad = true
        })
    }
}

@Composable
private fun Mark(s: String, modifier: Modifier, size: Float = 10f) =
    T(s, size, 400, Color.White, modifier.background(Color(0xa6000000), RoundedCornerShape(6.dp)).padding(6.dp, 1.5.dp), raw = true)

private val AMBER = Color(0xfff4b740)

private fun left(sd: String): String {
    val n = maxOf(1, Math.round(Resume.left(sd) / 60_000f))
    return if (german) "noch $n Min" else "$n min left"
}

/** Kleine Karte in den Reihen der Übersicht. */
@Composable
private fun Small(s: Lib.S, modifier: Modifier = Modifier.width(150.dp), resume: Boolean = false) {
    val p = pal
    Column(modifier.tap { Lib.open(s) }) {
        val r = RoundedCornerShape(12.dp)
        Box(Modifier.fillMaxWidth().height(84.dp).clip(r).background(p.soft).border(1.dp, p.bd, r)) {
            LibPic(s, Modifier.fillMaxSize(), 20f)
            val part = Resume.part(s.sd)
            when {
                !s.complete -> Mark(
                    (if (s.sd in Loads.held) (if (german) "angehalten · " else "paused · ") else if (s.sd in Loads.run) (if (german) "lädt " else "loading ") else tr("unvollständig") + " · ") + "${s.pct} %",
                    Modifier.align(Alignment.BottomEnd).padding(5.dp, 6.dp),
                )
                Resume.done(s.sd) -> Mark("✓ " + tr("gesehen"), Modifier.align(Alignment.BottomEnd).padding(5.dp, 6.dp))
                part > 0f && Resume.pos(s.sd) > 5_000 -> {
                    Mark(left(s.sd), Modifier.align(if (resume) Alignment.BottomStart else Alignment.BottomEnd).padding(6.dp, 7.dp), if (resume) 11f else 10f)
                    Box(Modifier.align(Alignment.BottomStart).fillMaxWidth(part.coerceIn(0f, 1f)).height(3.dp).background(if (resume) p.ac else AMBER))
                }
            }
        }
        if (resume) T(Lib.title(s), 12.5f, 600, modifier = Modifier.padding(top = 5.dp), max = 2, lh = 17f, raw = true) else {
            T(Lib.title(s), 13f, 500, modifier = Modifier.padding(top = 5.dp), max = 1, ls = -.01f, raw = true)
            T(listOf(Lib.meta[s.sd]?.ch.orEmpty(), Fmt.size(s.size)).filter { it.isNotEmpty() }.joinToString(" · "), 11f, 400, p.mut, Modifier.padding(top = 3.dp), max = 1, raw = true)
        }
    }
}

@Composable
private fun Hd(s: String, more: String = "", on: () -> Unit = {}) {
    Row(Modifier.fillMaxWidth().padding(top = 16.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        T(s, 16f, 700, modifier = Modifier.weight(1f))
        if (more.isNotEmpty()) T(more, 13f, 500, pal.ac, Modifier.tap(on).padding(4.dp, 2.dp))
    }
}

@Composable
private fun Shelf(title: String, l: List<Lib.S>, more: String = "", resume: Boolean = false, on: () -> Unit = {}) {
    if (l.isEmpty()) return
    Column {
        Hd(title, more, on)
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(10.dp)) { l.forEach { Small(it, resume = resume) } }
    }
}

/** Reihe zum Antippen mit Zahl dahinter. small: Zahl klein und blass. */
@Composable
fun Chips(l: List<Triple<String, String, Int>>, on: String, small: Boolean = true, raw: Boolean = false, pick: (String) -> Unit) {
    val p = pal
    if (p.kl) return Row(Modifier.padding(top = 8.dp)) { KChoice(l.map { (k, n, c) -> k to (if (raw) n else tr(n)) + if (c >= 0) " ($c)" else "" }, on, raw = true, pick = pick) }
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(top = 6.dp), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
        l.forEach { (k, n, c) ->
            val sel = k == on
            Row(
                Modifier.tap { pick(k) }.drawBehind { if (sel) drawRect(p.ac, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }.padding(vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                T(n, 14f, 500, if (sel) p.fg else p.mut, raw = raw)
                if (c >= 0) T(" $c", if (small) 11.5f else 14f, 500, (if (sel) p.fg else p.mut).copy(alpha = if (small) .7f else 1f))
            }
        }
    }
}

@Composable
private fun LibHead(chs: List<Lib.C>) {
    val p = pal
    val all = Lib.all
    val top = remember(all, Lib.meta) { all.filter { it.complete }.sortedByDescending { Lib.date(it) }.take(4) }
    Box(Modifier.fillMaxWidth().height(128.dp)) {
        Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
            repeat(4) { i ->
                val s = top.getOrNull(i)
                Box(Modifier.weight(1f).fillMaxSize().background(Fmt.avatar(s?.let { Lib.meta[it.sd]?.ch }.orEmpty().ifEmpty { "$i" }).copy(alpha = .2f))) {
                    if (s != null) LibPic(s, Modifier.fillMaxSize(), .1f)
                }
            }
        }
        Box(Modifier.fillMaxSize().background(Brush.horizontalGradient(0f to p.bg.copy(alpha = .96f), .28f to p.bg.copy(alpha = .94f), 1f to p.bg.copy(alpha = .55f))))
        Box(Modifier.fillMaxSize().background(Brush.verticalGradient(.45f to Color.Transparent, 1f to p.bg)))
        Column(Modifier.fillMaxSize().padding(14.dp), verticalArrangement = Arrangement.SpaceBetween) {
            Column {
                if (p.kl) KTitle("Meine Bibliothek", 30f) else T("Meine Bibliothek", 26f, 600, ls = -.025f)
                T(if (all.isNotEmpty() || !Lib.loaded) "Alles, was dein Node geladen hat" else "Noch leer. Lade ein Video über die Suche oder per Hash.", 13f, 400, p.mut, Modifier.padding(top = 6.dp))
            }
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                val nf = NumberFormat.getInstance(Fmt.loc)
                val inc = all.count { !it.complete }
                (listOf(nf.format(all.size) to "Einträge", Fmt.size(all.sumOf { it.size }).ifEmpty { "0 B" } to "belegt", nf.format(chs.size) to "Kanäle") +
                    if (inc > 0) listOf(nf.format(inc) to "lädt") else emptyList()).forEach { (a, b) ->
                    Row {
                        T(a, 12f, 700)
                        T(" " + tr(b), 12f, 400, p.mut, raw = true)
                    }
                }
            }
        }
    }
}

/** Hinweis am Ende, wie auf der Webseite. */
@Composable
private fun Foot() {
    val p = pal
    Row(
        Modifier.padding(top = 22.dp, bottom = 12.dp).fillMaxWidth().clip(RoundedCornerShape(0.dp, 12.dp, 12.dp, 0.dp)).background(p.soft)
            .drawBehind { drawRect(p.ac, size = Size(4.dp.toPx(), size.height)) }.padding(18.dp, 12.dp, 14.dp, 12.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Mark(Modifier.size(24.dp))
        Ic(Icons.load, 22.dp, p.mut, stroke = 1.8f)
        T(
            "Daten zu teilen ist in der Regel unkritisch, solange du dich nicht als jemand anderes ausgibst und damit Gewinn machst und keine schädlichen Inhalte verbreitest. Die Rechtslage ist von Land zu Land verschieden. Das ist keine Rechtsberatung.",
            12.5f, 400, p.mut, Modifier.weight(1f), lh = 18.75f,
        )
    }
}

@Composable
fun LibraryScreen() {
    val p = pal
    val ctx = LocalContext.current
    val state = rememberLazyListState()
    BackHandler { if (Lib.pick) { Lib.pick = false; Lib.picked.clear() } else if (Lib.tab != "ov") Lib.go("ov") else openArea("abos") }
    LaunchedEffect(Unit) { Lib.watch() }
    androidx.compose.runtime.DisposableEffect(Unit) { onDispose { Lib.rest() } }
    if (Lib.tab == "pn") PinWatch()
    val all = Lib.all
    val meta = Lib.meta
    val chs = remember(all, meta) { Lib.chans() }
    val now = System.currentTimeMillis() / 1000
    val week = { s: Lib.S -> Lib.date(s) > 0 && now - Lib.date(s) < 7 * 86400 }

    // Filtern und sortieren wie auf der Webseite: erst Art und Suche, dann Zustand, dann Kanal
    val count = remember(all, meta) { all.groupingBy { Lib.kind(it) }.eachCount() }
    val base = remember(all, meta, Lib.kind, Lib.query) {
        val q = Lib.Q(Lib.query)
        all.filter { (Lib.kind == "all" || Lib.kind(it) == Lib.kind) && (Lib.query.isBlank() || q.fits(it)) }
    }
    val byStat = { k: String ->
        base.filter {
            when (k) {
                "unseen" -> !Resume.done(it.sd)
                "seen" -> Resume.done(it.sd)
                "incomplete" -> !it.complete
                "fresh" -> week(it)
                else -> true
            }
        }
    }
    val st = remember(base, Lib.stat, Resume.turn) { byStat(Lib.stat) }
    val shown = remember(st, Lib.chan, Lib.sort) {
        val l = st.filter { Lib.chan.isEmpty() || meta[it.sd]?.ch == Lib.chan }
        val az = compareBy<Lib.S> { Lib.title(it).lowercase() }
        when (Lib.sort) {
            "az" -> l.sortedWith(az)
            "chan" -> l.sortedWith(compareBy<Lib.S> { meta[it.sd]?.ch.orEmpty().lowercase().ifEmpty { "~" } }.then(az))
            "big" -> l.sortedByDescending { it.size }
            "small" -> l.sortedBy { it.size }
            "seen" -> l.sortedWith(compareByDescending<Lib.S> { Resume.rank(it.sd) }.thenByDescending { Lib.date(it) })
            else -> l.sortedByDescending { Lib.date(it) }
        }.also { Lib.shown = it }
    }
    var limit by remember(Lib.kind, Lib.stat, Lib.chan, Lib.sort, Lib.query) { mutableIntStateOf(60) }

    LazyColumn(Modifier.fillMaxSize(), state, contentPadding = PaddingValues(bottom = 24.dp)) {
        item("head") { LibHead(chs) }
        item("find") {
            Row(Modifier.padding(Side, 10.dp, Side, 0.dp).fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Field(Lib.query, "In der Bibliothek suchen", Modifier.weight(1f), search = true) {
                    Lib.query = it
                    if (it.isNotBlank() && Lib.tab != "all") Lib.go("all")
                }
                T(if (Lib.pick) "Fertig" else "Auswählen", 14f, 500, p.mut, Modifier.tap {
                    Lib.pick = !Lib.pick
                    Lib.picked.clear()
                    if (Lib.pick) Lib.go("all")
                }.padding(start = 14.dp, end = 10.dp, top = 12.dp, bottom = 12.dp))
                MenuButton {
                    listOf(
                        Pop.I("Stream per Hash laden") { Lib.go("all"); Lib.hash = true; Store.scope.launch { delay(120); state.scrollToItem(maxOf(0, state.layoutInfo.totalItemsCount - 2)) } },
                        Pop.I("Größte zuerst (Aufräumen)") { Lib.order("big"); Lib.go("all") },
                        Pop.I("Neueste zuerst") { Lib.order("new"); Lib.go("all") },
                    )
                }
            }
        }
        item("tabs") {
            if (p.kl) return@item Row(Modifier.padding(horizontal = Side).padding(top = 10.dp, bottom = 6.dp)) {
                KChoice(
                    listOf(Triple("ov", "Übersicht", 0), Triple("all", "Alles", all.size), Triple("ch", "Kanäle", chs.size), Triple("dl", "Lädt", all.count { !it.complete }), Triple("pn", "Gesichert", 0))
                        .map { (k, n, c) -> k to tr(n) + if (c > 0) " ($c)" else "" },
                    Lib.tab, raw = true,
                ) { Lib.go(it) }
            }
            Row(
                Modifier.padding(horizontal = Side).padding(top = 10.dp, bottom = 4.dp).fillMaxWidth().drawBehind { drawRect(p.bd, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(18.dp),
            ) {
                listOf(Triple("ov", "Übersicht", 0), Triple("all", "Alles", all.size), Triple("ch", "Kanäle", chs.size), Triple("dl", "Lädt", all.count { !it.complete }), Triple("pn", "Gesichert", all.count { it.pin })).forEach { (k, n, c) ->
                    val sel = Lib.tab == k
                    val col = if (sel) p.ac else p.mut
                    Row(
                        Modifier.tap { Lib.go(k) }.drawBehind { if (sel) drawRect(p.ac, Offset(0f, size.height - 2.dp.toPx()), Size(size.width, 2.dp.toPx())) }.padding(top = 8.dp, bottom = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        T(n, 14f, 500, col)
                        if (c > 0) T(" $c", 11.5f, 500, col.copy(alpha = .8f))
                    }
                }
            }
        }
        val empty = Lib.loaded && all.isEmpty()
        when (Lib.tab) {
            "ov" -> item("ov") {
                Column(Modifier.padding(horizontal = Side)) {
                    if (!Lib.loaded) T("lade …", 13f, 400, p.mut, Modifier.padding(top = 14.dp))
                    if (empty) T("Noch nichts in der Bibliothek.", 13f, 400, p.mut, Modifier.padding(top = 14.dp))
                    val done = all.filter { it.complete }
                    Shelf("Weiterschauen", done.filter { Resume.pos(it.sd) > 5_000 }.sortedByDescending { Resume.rank(it.sd) }.take(8), resume = true)
                    Shelf("Neueste", done.sortedByDescending { Lib.date(it) }.take(12), "Alle ›") { Lib.order("new"); Lib.go("all") }
                    if (chs.isNotEmpty()) {
                        Hd("Meine Kanäle", "Alle ›") { Lib.go("ch") }
                        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                            chs.take(14).forEach { c ->
                                Column(Modifier.width(60.dp).tap { Lib.ofChan(c.name) }, horizontalAlignment = Alignment.CenterHorizontally) {
                                    LaunchedEffect(c.id) { Chans.want(c.id, c.name) }
                                    Avatar(c.name, 50.dp, Chans.img[c.id])
                                    T(c.name, 11f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1, align = TextAlign.Center, raw = true)
                                }
                            }
                        }
                    }
                    Shelf("Größte Dateien", done.sortedByDescending { it.size }.take(10), "Aufräumen ›") { Lib.order("big"); Lib.go("all") }
                }
            }
            "ch" -> {
                if (chs.isEmpty()) item("cx") { T("Noch keine Kanäle erkannt.", 13f, 400, p.mut, Modifier.padding(Side, 14.dp)) }
                items(chs.chunked(2), key = { "c" + it[0].name }) { l ->
                    Row(Modifier.padding(Side, 10.dp, Side, 0.dp).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        l.forEach { c ->
                            LaunchedEffect(c.id) { Chans.want(c.id, c.name) }
                            Row(Modifier.weight(1f).border(1.dp, p.bd, RoundedCornerShape(14.dp)).tap { Lib.ofChan(c.name) }.padding(10.dp), verticalAlignment = Alignment.CenterVertically) {
                                Avatar(c.name, 40.dp, Chans.img[c.id])
                                Column(Modifier.padding(start = 10.dp)) {
                                    T(c.name, 14f, 700, max = 1, raw = true)
                                    T("${c.n} · " + Fmt.size(c.bytes), 12f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1)
                                }
                            }
                        }
                        if (l.size == 1) Box(Modifier.weight(1f))
                    }
                }
            }
            "pn" -> pinned()
            "dl" -> {
                val inc = all.filter { !it.complete }
                if (inc.isEmpty()) item("dx") { T("Nichts in Arbeit. Alles ist vollständig geladen.", 13f, 400, p.mut, Modifier.padding(Side, 14.dp)) }
                val run = inc.count { it.sd in Loads.run }
                val held = inc.count { it.sd in Loads.held }
                if (run > 1 || held > 1) item("da") {
                    Row(Modifier.padding(Side, 6.dp, Side, 0.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        if (run > 1) Btn(if (german) "Alle anhalten" else "Pause all") { Loads.all(false) }
                        if (held > 1) Btn(if (german) "Alle fortsetzen" else "Resume all") { Loads.all(true) }
                    }
                }
                items(inc.chunked(2), key = { "d" + it[0].sd }) { l ->
                    Row(Modifier.padding(Side, 10.dp, Side, 0.dp).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        l.forEach { Small(it, Modifier.weight(1f)) }
                        if (l.size == 1) Box(Modifier.weight(1f))
                    }
                }
                items(Lib.jobs) { (n, run) ->
                    Row(Modifier.padding(Side, 8.dp, Side, 0.dp), verticalAlignment = Alignment.CenterVertically) {
                        Box(Modifier.size(8.dp).background(if (run) Color(0xfff0b04a) else Color(0xffff6b5e), CircleShape))
                        T(n, 13f, 400, p.mut, Modifier.padding(start = 8.dp), raw = true)
                    }
                }
            }
            else -> {
                item("filter") {
                    Column(Modifier.padding(horizontal = Side)) {
                        val vid = count["video"] ?: 0
                        val rest = all.size - vid
                        val other = Lib.kind != "all" && Lib.kind != "video"
                        if (count.size > 1) Chips(
                            buildList {
                                add(Triple("all", tr("Alle"), all.size))
                                if (vid > 0) add(Triple("video", "Videos", vid))
                                if (rest > 0) add(Triple("other", tr("Andere"), rest))
                                if (other) Kind.ALL.forEach { (k, n, _) -> if (k != "video" && (count[k] ?: 0) > 0) add(Triple(k, "· " + tr(n), count[k]!!)) }
                            },
                            Lib.kind, false, true,
                        ) { k -> Lib.kind = if (k == "other") (if (other) "all" else Kind.ALL.first { it.first != "video" && (count[it.first] ?: 0) > 0 }.first) else k }
                        if (all.size > 3) Chips(
                            listOf("all" to "Alle", "unseen" to "Ungesehen", "seen" to "Gesehen", "incomplete" to "Unvollständig", "fresh" to "Neu (7 Tage)")
                                .map { Triple(it.first, it.second, byStat(it.first).size) }.filter { it.first == "all" || it.third > 0 || Lib.stat == it.first },
                            Lib.stat,
                        ) { Lib.stat = it }
                        val cc = st.mapNotNull { s -> meta[s.sd]?.ch?.takeIf { it.isNotEmpty() } }.groupingBy { it }.eachCount().toList().sortedWith(compareByDescending<Pair<String, Int>> { it.second }.thenBy { it.first })
                        if (cc.size > 1 || Lib.chan.isNotEmpty()) Chips(
                            (if (Lib.chan.isNotEmpty() && cc.none { it.first == Lib.chan }) listOf(Lib.chan to 0) + cc else cc).take(40).map { Triple(it.first, it.first, it.second) }, Lib.chan, raw = true,
                        ) { Lib.chan = if (Lib.chan == it) "" else it }
                        Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                            T("Sortieren", 13f, 400, p.mut, Modifier.padding(end = 8.dp))
                            Choice(
                                listOf("new" to "Neueste zuerst", "seen" to "Zuletzt gesehen", "az" to "Titel A–Z", "chan" to "Kanal A–Z", "big" to "Größte zuerst", "small" to "Kleinste zuerst"),
                                Lib.sort,
                            ) { Lib.order(it) }
                        }
                        Row(Modifier.fillMaxWidth().height(40.dp), verticalAlignment = Alignment.CenterVertically) {
                            val open = shown.count { !it.complete }
                            val n = if (german) (if (shown.size == 1) "1 Eintrag" else "${shown.size} Einträge") else if (shown.size == 1) "1 entry" else "${shown.size} entries"
                            T(n + if (open > 0) " · $open " + tr("unvollständig") else "", 13f, 400, p.mut, Modifier.weight(1f), raw = true)
                            if (Lib.pick) T(
                                tr("Langfristig sichern") + " (${Lib.picked.size})", 14f, 500, p.fg.copy(alpha = if (Lib.picked.isEmpty()) .45f else 1f),
                                Modifier.tap {
                                    val l = all.filter { it.sd in Lib.picked }
                                    if (l.isNotEmpty()) Pins.add(l.map { Lib.item(it) }) { Lib.pick = false; Lib.picked.clear(); Store.say(tr("Langfristig gesichert") + ": ${l.size}") }
                                }.padding(4.dp, 8.dp), max = 1, raw = true,
                            )
                            if (Lib.pick) T(
                                tr("Löschen") + " (${Lib.picked.size})", 14f, 500, Color(0xffff6b5e).copy(alpha = if (Lib.picked.isEmpty()) .45f else 1f),
                                Modifier.tap { if (Lib.picked.isNotEmpty()) Lib.delete(all.filter { it.sd in Lib.picked }) }.padding(10.dp, 8.dp), raw = true,
                            )
                        }
                        if (!Lib.loaded) T("lade …", 13f, 400, p.mut)
                        else if (empty) T("Noch nichts in der Bibliothek. Lade ein Video über die Suche oder per Hash.", 13f, 400, p.mut, lh = 19f)
                        else if (shown.isEmpty()) T("Nichts gefunden.", 13f, 400, p.mut)
                    }
                }
                items(shown.take(limit), key = { it.sd }, contentType = { "tile" }) { Tile(it) }
                if (shown.size > limit) item("mehr") {
                    T(
                        tr("Mehr anzeigen") + " (" + (shown.size - limit) + " " + tr("weitere") + ")", 14f, 500, p.ac,
                        Modifier.fillMaxWidth().tap { limit += 60 }.padding(12.dp), align = TextAlign.Center, raw = true,
                    )
                }
                item("hash") { HashLoad() }
            }
        }
        item("foot") { Box(Modifier.padding(horizontal = Side)) { Foot() } }
    }
}

@Composable
private fun HashLoad() {
    val p = pal
    var h by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    Column(Modifier.padding(Side, 8.dp)) {
        T((if (Lib.hash) "– " else "+ ") + tr("Stream per Hash laden"), 13f, 400, p.mut, Modifier.tap { Lib.hash = !Lib.hash }.padding(vertical = 8.dp), raw = true)
        if (!Lib.hash) return@Column
        Field(h, "SD-Hash (96 Zeichen) einfügen", Modifier.fillMaxWidth()) { h = it }
        Row(verticalAlignment = Alignment.CenterVertically) {
            T("Laden", 14f, 500, p.ac, Modifier.tap {
                msg = Lib.byHash(h)
                if (msg.isEmpty()) h = ""
            }.padding(vertical = 12.dp).padding(end = 14.dp))
            T(msg, 13f, 400, p.mut)
        }
    }
}

/** Große Karte in „Alles“. */
@Composable
private fun Tile(s: Lib.S) {
    val p = pal
    val ctx = LocalContext.current
    val m = Lib.meta[s.sd]
    val x = Lib.item(s)
    val on = s.sd in Lib.picked
    LaunchedEffect(m?.id) { if (m != null) Lib.want(m.id) }
    val r = RoundedCornerShape(14.dp)
    val hit = {
        if (Lib.pick) {
            if (!Lib.picked.remove(s.sd)) Lib.picked.add(s.sd)
        } else if (s.complete) Lib.open(s)
    }
    Column(Modifier.padding(Side, 8.dp, Side, 12.dp)) {
        Box(Modifier.fillMaxWidth().aspectRatio(16 / 9f).clip(r).background(p.soft).then(if (on) Modifier.border(2.dp, p.ac, r) else Modifier).tap { hit() }) {
            LibPic(s, Modifier.fillMaxSize(), 34f)
            if (s.pin) Box(Modifier.align(Alignment.TopEnd).padding(end = if (Lib.kind(s) == "video") 8.dp else 92.dp, top = 8.dp).size(24.dp).background(Color(0xb8041014), CircleShape), Alignment.Center) { Shield(true, 16.dp) }
            if (Resume.done(s.sd)) Mark("✓ " + tr("gesehen"), Modifier.align(Alignment.TopStart).padding(start = if (Lib.pick) 40.dp else 6.dp, top = 6.dp), 11f)
            val k = Lib.kind(s)
            if (k != "video") T(
                Kind.ext(s.file).ifEmpty { mapOf("audio" to "AUDIO", "image" to "FOTO", "doc" to "DOK", "model" to "3D", "ai" to "KI", "app" to "SOFTWARE")[k].orEmpty() }, 11f, 700, Color.White,
                Modifier.align(Alignment.TopEnd).padding(8.dp).background(if (k == "app") Color(0xff8a2b1c) else Color(0xc7041014), RoundedCornerShape(7.dp)).padding(8.dp, 3.dp), ls = .03f,
            )
            if (s.complete) Box(Modifier.align(Alignment.BottomEnd).padding(10.dp).size(38.dp).background(Color(0xb3041014), CircleShape), Alignment.Center) {
                Ic(Icons.play, 16.dp, Color.White, Modifier.padding(start = 2.dp), fill = true)
            } else {
                T(
                    Lib.next(s) + " · ${s.pct} %", 13f, 500, Color(0xffececee),
                    Modifier.align(Alignment.Center).clip(CircleShape).background(Color(0xc7041014)).border(1.dp, Color(0x33ffffff), CircleShape).tap { if (Lib.pick) hit() else Lib.turn(s) }.padding(16.dp, 8.dp), raw = true,
                )
                Box(Modifier.align(Alignment.BottomStart).fillMaxWidth(s.pct / 100f).height(3.dp).background(p.ac))
            }
            val part = Resume.part(s.sd)
            if (s.complete && part > 0f && !Resume.done(s.sd)) Box(Modifier.align(Alignment.BottomStart).fillMaxWidth(part.coerceIn(0f, 1f)).height(3.dp).background(AMBER))
            if (Lib.pick) Box(
                Modifier.padding(9.dp).size(24.dp).background(if (on) p.ac else Color(0x8c041014), CircleShape).border(2.dp, if (on) p.ac else Color(0xbfffffff), CircleShape), Alignment.Center,
            ) { if (on) T("✓", 13f, 700, p.ink) }
        }
        Row(Modifier.padding(top = 9.dp)) {
            val chan = { if (!Lib.pick && x.channelId.isNotEmpty()) Store.channel(x.channelId, x.channel) }
            if (x.channel.isNotEmpty()) {
                LaunchedEffect(x.channelId) { Chans.want(x.channelId, x.channel) }
                Avatar(x.channel, 36.dp, Chans.img[x.channelId], Modifier.padding(end = 10.dp).tap { chan() })
            }
            Column(Modifier.weight(1f)) {
                T(x.head, 16f, 500, ls = -.01f, lh = 20f, max = 2, raw = true, modifier = Modifier.tap { hit() })
                val sub = listOf(
                    Fmt.size(s.size), if (s.complete) "" else "${s.have} " + tr("von") + " ${s.total} Blobs", if (s.seen) tr("nur angesehen") else "", Fmt.ago(x.release),
                    if (x.amount > 0) tr("Einsatz") + " " + Fmt.lbc(x.amount) else "",
                ).filter { it.isNotEmpty() }.joinToString(" · ")
                BasicText(
                    buildAnnotatedString {
                        if (x.channel.isNotEmpty()) {
                            withLink(LinkAnnotation.Clickable("k", TextLinkStyles(SpanStyle(fontWeight = FontWeight.W600))) { chan() }) { append(x.channel) }
                            append(" · ")
                        }
                        append(sub)
                    },
                    Modifier.padding(top = 5.dp), style = look(12.5f, 400, p.mut, lh = 17f), maxLines = 2, overflow = TextOverflow.Ellipsis,
                )
                Row(Modifier.padding(top = 6.dp)) {
                    if (x.claim.isNotEmpty()) T("Tip", 12.5f, 400, p.mut, Modifier.tap { Tip.open(x.name, x.claim, x.head) }.padding(11.dp, 6.dp))
                    if (s.complete && x.claim.isNotEmpty()) T("Teilen", 12.5f, 400, p.mut, Modifier.tap { share(ctx, x) }.padding(11.dp, 6.dp))
                }
            }
            MenuButton(true) {
                buildList {
                    if (s.complete) add(Pop.I(if (Kind.TEXT.containsMatchIn(s.file)) "Lesen" else "Abspielen") { Lib.open(s) }) else if (s.sd in Loads.run || s.sd in Loads.held) add(Pop.I(Lib.next(s), raw = true) { Lib.turn(s) }) else add(Pop.I("Fehlende Blobs nachladen") { Lib.fetch(s) })
                    if (s.seen) add(Pop.I("Behalten") { Lib.hold(s) })
                    add(if (s.pin) Pop.I("Nicht mehr sichern") { Pins.drop(s.sd) } else Pop.I("Langfristig sichern") { Pins.add(listOf(x)) })
                    if (s.complete) add(Pop.I("An Reflector senden") { Lib.reflect(s) })
                    if (x.channelId.isNotEmpty()) add(Pop.I(tr("Zum Kanal") + " " + x.channel, raw = true) { Store.channel(x.channelId, x.channel) })
                    if (x.claim.isNotEmpty()) add(Pop.I("Tip / Unterstützen") { Tip.open(x.name, x.claim, x.head) })
                    add(Pop.I("Hash kopieren") { copy(ctx, s.sd, "Hash kopiert") })
                    add(Pop.I("Löschen", danger = true) { Lib.delete(listOf(s)) })
                }
            }
        }
    }
}

fun copy(c: Context, s: String, msg: String) {
    try {
        c.getSystemService(ClipboardManager::class.java)?.setPrimaryClip(ClipData.newPlainText("LBRY Oxide", s))
        Store.say(msg)
    } catch (e: Exception) {
    }
}
