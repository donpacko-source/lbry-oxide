package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.w3c.dom.Element
import java.io.File
import java.io.IOException
import java.net.URLDecoder
import java.util.zip.ZipFile
import javax.xml.parsers.DocumentBuilderFactory
import kotlin.coroutines.coroutineContext

/** Dateien zum Lesen vom Node holen. Sie liegen im Zwischenspeicher der App, den Android selbst aufräumt. */
object Files {
    fun dir(c: Context) = File(c.cacheDir, "read").apply { mkdirs() }

    /** Vor dem Laden: Datei nicht anbieten, außer sie liegt schon auf dem Node (gleiche Regel wie auf der Webseite). */
    suspend fun prep(x: Item) {
        if (x.local || x.sd.isEmpty()) return
        try {
            Api.post("/api/offer?sd=" + x.sd + "&on=0")
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }

    fun url(x: Item) = Api.BASE + "/file/" + x.sd + "?live=1" + if (x.size > 0) "&size=" + x.size else ""

    suspend fun get(c: Context, x: Item, max: Long, tell: (Long) -> Unit = {}): File {
        if (x.size > max) throw IOException("big")
        val f = File(dir(c), x.sd)
        if (f.exists() && f.length() > 0) return f
        prep(x)
        Lib.know(x)
        val j = Api.post("/api/get/" + x.sd + "?watch=1")
        if (!j.optBoolean("ok")) throw IOException(j.optString("error", "Fehler"))
        withContext(Dispatchers.IO) {
            val t = File(dir(c), x.sd + ".teil")
            val h = Api.open(url(x))
            try {
                h.connectTimeout = 8_000
                h.readTimeout = 120_000
                if (h.responseCode >= 400) throw IOException("http")
                h.inputStream.use { i ->
                    t.outputStream().use { o ->
                        val b = ByteArray(64 * 1024)
                        var n = 0L
                        while (true) {
                            val r = i.read(b)
                            if (r < 0) break
                            o.write(b, 0, r)
                            n += r
                            if (n > max) throw IOException("big")
                            coroutineContext.ensureActive()
                            tell(n)
                        }
                    }
                }
                t.renameTo(f)
            } finally {
                h.disconnect()
                t.delete()
            }
        }
        return f
    }
}

/** Der Leser: Artikel, EPUB, Comics (CBZ) und PDF. */
object Reader {
    var item by mutableStateOf<Item?>(null)
        private set
    var kind = ""
        private set
    var msg by mutableStateOf("")
    var title by mutableStateOf("")
        private set
    var blocks by mutableStateOf<List<Md.B>>(emptyList())
        private set
    var retry by mutableStateOf(false)
        private set

    /** Kapitel oder Seite, und wie viele es gibt */
    var at by mutableIntStateOf(0)
        private set
    var n by mutableIntStateOf(0)
        private set
    var zoom by mutableIntStateOf(100)
        private set
    private var zip: ZipFile? = null
    private var pdf: PdfRenderer? = null
    private var spine: List<String> = emptyList()
    private var base = ""
    private var pages: List<String> = emptyList()
    private var job: Job? = null
    private val lock = Mutex()
    private lateinit var app: Context

    fun kindOf(x: Item): String {
        val e = x.file.substringAfterLast('.', "").lowercase()
        return when {
            x.media.startsWith("text/") && e !in setOf("html", "htm") || Kind.TEXT.containsMatchIn(x.file) -> "text"
            e == "epub" || x.media.startsWith("application/epub") -> "epub"
            e == "cbz" -> "cbz"
            e == "pdf" || x.media == "application/pdf" -> "pdf"
            else -> ""
        }
    }

    fun open(c: Context, x: Item, k: String = kindOf(x)) {
        close()
        app = c.applicationContext
        kind = k
        title = x.head
        item = x
        zoom = app.getSharedPreferences("app", Context.MODE_PRIVATE).getInt("bkfs", 100)
        load()
    }

    fun load() {
        val x = item ?: return
        job?.cancel()
        retry = false
        blocks = emptyList()
        msg = "lädt …"
        job = Store.scope.launch {
            val t0 = System.currentTimeMillis()
            val clock = launch {
                while (true) {
                    delay(1_000)
                    val s = (System.currentTimeMillis() - t0) / 1000
                    if (msg.startsWith(tr("lädt …")) || msg == "lädt …") msg = tr("lädt …") + " $s s" + got
                }
            }
            try {
                when (kind) {
                    "text" -> {
                        if (x.sd.isEmpty()) return@launch show(Md.parse(x.desc))
                        val f = Files.get(app, x, 8L shl 20) { got = " · " + Fmt.size(it) }
                        val b = withContext(Dispatchers.Default) { Md.parse(f.readText()) }
                        if (b.isEmpty()) msg = "Der Text ist leer." else show(b)
                    }
                    "epub" -> epub(Files.get(app, x, 60L shl 20) { got = " · " + Fmt.size(it) })
                    "cbz" -> cbz(Files.get(app, x, 120L shl 20) { got = " · " + Fmt.size(it) })
                    "pdf" -> pdf(Files.get(app, x, 300L shl 20) { got = " · " + Fmt.size(it) })
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                if (item?.sd != x.sd) return@launch
                val big = e.message == "big"
                msg = when (kind) {
                    "text" -> if (big) "Dieser Text ist zu groß für die Ansicht." else "Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal."
                    "epub" -> if (big) "Dieses Buch ist zu groß für den Leser. Lade es herunter." else if (zip != null) "Dieses EPUB kann der Leser nicht öffnen (kopiergeschützt oder ungewöhnlich aufgebaut). Du kannst es herunterladen." else "Das Buch konnte nicht geladen werden."
                    "cbz" -> if (big) "Dieser Comic ist zu groß für den Leser. Lade ihn herunter." else "Der Comic konnte nicht geladen werden."
                    else -> if (big) "Dieses Buch ist zu groß für den Leser. Lade es herunter." else "Das Buch konnte nicht geladen werden."
                }
                retry = !big
            } finally {
                got = ""
                clock.cancel()
            }
        }
    }

    private var got = ""

    private fun show(b: List<Md.B>) {
        msg = ""
        blocks = b
    }

    fun close() {
        job?.cancel()
        item = null
        msg = ""
        blocks = emptyList()
        n = 0
        at = 0
        val z = zip
        val p = pdf
        zip = null
        pdf = null
        // Erst schließen, wenn keine Seite mehr gezeichnet wird
        Store.scope.launch(Dispatchers.IO) {
            lock.withLock {
                try {
                    z?.close()
                    p?.close()
                } catch (e: Exception) {
                }
            }
        }
    }

    private fun mark(): String = (if (kind == "epub") "ep:" else "cb:") + item?.sd
    private fun saved(): Int = app.getSharedPreferences("app", Context.MODE_PRIVATE).getInt(mark(), 0)

    fun go(i: Int) {
        if (i !in 0 until n) return
        at = i
        app.getSharedPreferences("app", Context.MODE_PRIVATE).edit().putInt(mark(), i).apply()
        if (kind == "epub") job = Store.scope.launch { chapter() }
    }

    fun size(d: Int) {
        zoom = (zoom + d).coerceIn(80, 180)
        app.getSharedPreferences("app", Context.MODE_PRIVATE).edit().putInt("bkfs", zoom).apply()
    }

    private fun path(dir: String, h: String): String {
        val o = ArrayList<String>()
        (dir + URLDecoder.decode(h.substringBefore('#').replace("+", "%2B"), "UTF-8")).split('/').forEach { if (it == "..") o.removeLastOrNull() else if (it.isNotEmpty() && it != ".") o.add(it) }
        return o.joinToString("/")
    }

    private fun read(name: String): ByteArray = zip!!.let { z -> z.getInputStream(z.getEntry(name) ?: throw IOException("fehlt $name")).use { it.readBytes() } }

    private suspend fun epub(f: File) {
        withContext(Dispatchers.IO) {
            zip = ZipFile(f)
            val b = DocumentBuilderFactory.newInstance().apply { isNamespaceAware = true }.newDocumentBuilder().apply {
                setEntityResolver { _, _ -> org.xml.sax.InputSource(java.io.StringReader("")) }
            }
            val rf = (b.parse(read("META-INF/container.xml").inputStream()).getElementsByTagNameNS("*", "rootfile").item(0) as Element).getAttribute("full-path")
            val opf = b.parse(read(rf).inputStream())
            base = if ('/' in rf) rf.substringBeforeLast('/') + "/" else ""
            val man = HashMap<String, String>()
            opf.getElementsByTagNameNS("*", "item").let { l -> for (i in 0 until l.length) (l.item(i) as Element).let { man[it.getAttribute("id")] = it.getAttribute("href") } }
            spine = opf.getElementsByTagNameNS("*", "itemref").let { l -> (0 until l.length).mapNotNull { man[(l.item(it) as Element).getAttribute("idref")] } }.filter { Regex("\\.(x?html?|xml)$", RegexOption.IGNORE_CASE).containsMatchIn(it) }
            if (spine.isEmpty()) throw IOException("leer")
            opf.getElementsByTagNameNS("*", "title").item(0)?.textContent?.trim()?.takeIf { it.isNotEmpty() }?.let { title = it.take(120) }
        }
        n = spine.size
        at = saved().coerceIn(0, n - 1)
        chapter()
    }

    private suspend fun chapter() {
        val x = item ?: return
        try {
            val b = withContext(Dispatchers.IO) {
                val p = path(base, spine[at])
                val dir = if ('/' in p) p.substringBeforeLast('/') + "/" else ""
                var s = String(read(p))
                s = Regex("<body\\b[^>]*>([\\s\\S]*)</body>", RegexOption.IGNORE_CASE).find(s)?.groupValues?.get(1) ?: s
                // Text und Tags trennen: im Text zählen Umbrüche nicht, und Sonderzeichen sind keine Formatierung
                s = Regex("<[^>]*>|[^<]+").replace(s) { m ->
                    if (m.value[0] == '<') {
                        val src = Regex("^<(?:img|image)\\b[^>]*?\\s(?:src|(?:xlink:)?href)\\s*=\\s*[\"']([^\"']+)[\"']", RegexOption.IGNORE_CASE).find(m.value)?.groupValues?.get(1)
                        if (src == null || ':' in src) (if (src == null) m.value else "") else img(x, path(dir, src))?.let { "<img src=\"file:$it\">" } ?: ""
                    } else Md.hide(m.value.replace(Regex("\\s+"), " "))
                }
                Md.parse(s)
            }
            if (item?.sd == x.sd) show(b)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            blocks = emptyList()
            msg = "Dieses Kapitel konnte nicht gelesen werden."
        }
    }

    /** Ein Bild aus dem Archiv als Datei */
    private fun img(x: Item, name: String): String? = try {
        val z = zip
        val e = z?.getEntry(name)
        if (e == null || e.size > 40_000_000) null else {
            val f = File(Files.dir(app), x.sd.take(16) + "-" + Integer.toHexString(name.hashCode()) + "." + name.substringAfterLast('.', "jpg").take(5))
            if (!f.exists()) f.outputStream().use { o -> z.getInputStream(e).use { it.copyTo(o) } }
            f.path
        }
    } catch (e: Exception) {
        null
    }

    private suspend fun cbz(f: File) {
        pages = withContext(Dispatchers.IO) {
            val z = ZipFile(f).also { zip = it }
            val num = Regex("\\d+")
            z.entries().asSequence().map { it.name }
                .filter { Regex("\\.(jpe?g|png|webp|gif|avif)$", RegexOption.IGNORE_CASE).containsMatchIn(it) && !Regex("(^|/)(__MACOSX|\\.)").containsMatchIn(it) }
                .sortedBy { s -> num.replace(s.lowercase()) { it.value.padStart(8, '0') } }.toList()
        }
        if (pages.isEmpty()) {
            msg = "Keine Seiten gefunden."
            return
        }
        n = pages.size
        at = saved().coerceIn(0, n - 1)
        msg = ""
    }

    private suspend fun pdf(f: File) {
        n = withContext(Dispatchers.IO) { PdfRenderer(ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY)).also { pdf = it }.pageCount }
        at = saved().coerceIn(0, maxOf(0, n - 1))
        msg = ""
    }

    /** Eine Seite: Bilddatei beim Comic, gezeichnetes Bild beim PDF */
    suspend fun page(i: Int, width: Int): Any? = withContext(Dispatchers.IO) {
        lock.withLock {
            val x = item ?: return@withLock null
            try {
                if (kind == "cbz") pages.getOrNull(i)?.let { img(x, it) }?.let { File(it) } else pdf?.openPage(i)?.use { p ->
                    val w = width.coerceIn(400, 2200)
                    Bitmap.createBitmap(w, maxOf(1, minOf(4000, w * p.height / maxOf(1, p.width))), Bitmap.Config.ARGB_8888).also {
                        it.eraseColor(android.graphics.Color.WHITE)
                        p.render(it, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                    }
                }
            } catch (e: Exception) {
                null
            }
        }
    }
}

/** Kanal zum Antippen */
@Composable
fun ChanChip(x: Item, modifier: Modifier = Modifier, before: () -> Unit = {}) {
    if (x.channel.isEmpty()) return
    val p = pal
    Row(
        modifier.clip(CircleShape).border(1.dp, p.bd, CircleShape).tap {
            before()
            if (x.channelId.isNotEmpty()) Store.channel(x.channelId, x.channel)
        }.padding(11.dp, 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        T(x.channel, 12.5f, 600, max = 1, raw = true)
        T(" ›", 12.5f, 600, p.mut)
    }
}

/** „Einsatz 0,01 LBC · Support 2,49 LBC“ */
fun stake(x: Item): String = listOf(if (x.amount > 0) tr("Einlage") + " " + Fmt.lbc(x.amount) else "", if (x.support > 0) "Support " + Fmt.lbc(x.support) else "").filter { it.isNotEmpty() }.joinToString(" · ")

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ReaderScreen(x: Item) {
    val p = pal
    val ctx = LocalContext.current
    BackHandler { Reader.close() }
    if (Reader.kind == "cbz" || Reader.kind == "pdf") return Pages()
    val s = rememberLazyListState()
    val t = remember(x.claim) { if (Reader.kind == "text" && x.claim.isNotEmpty()) Talk(x.claim, x.channelId) else null }
    LaunchedEffect(Reader.at) { s.scrollToItem(0) }
    val k = if (Reader.kind == "epub") Reader.zoom / 100f else 1f
    // Das Vorschaubild ist meist dasselbe wie das erste Bild im Text, nur unter anderer Adresse: Es steht nur da, wenn der Text kein eigenes zeigen kann
    val pics = remember(Reader.blocks) { Md.pics(Reader.blocks) }
    val lost = remember(Reader.blocks) { mutableStateListOf<String>() }
    Column(Modifier.fillMaxSize().background(p.card).tap { }) {
        Row(Modifier.fillMaxWidth().padding(16.dp, 10.dp, 6.dp, 4.dp), verticalAlignment = Alignment.CenterVertically) {
            T(Reader.title, 16f, 700, max = 1, raw = true, modifier = Modifier.weight(1f))
            T("Schließen", 14f, 400, p.mut, Modifier.tap { Reader.close() }.padding(10.dp))
        }
        if (Reader.kind == "epub" && Reader.n > 0) Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            T("‹ Zurück", 14f, 500, p.fg.copy(alpha = if (Reader.at > 0) 1f else .35f), Modifier.tap { Reader.go(Reader.at - 1) }.padding(8.dp, 10.dp))
            T(if (german) "Kapitel ${Reader.at + 1} von ${Reader.n}" else "Chapter ${Reader.at + 1} of ${Reader.n}", 13f, 400, p.mut, raw = true)
            T("Weiter ›", 14f, 500, p.fg.copy(alpha = if (Reader.at < Reader.n - 1) 1f else .35f), Modifier.tap { Reader.go(Reader.at + 1) }.padding(8.dp, 10.dp))
            Box(Modifier.weight(1f))
            T("A−", 14f, 500, modifier = Modifier.tap { Reader.size(-10) }.padding(10.dp))
            T("A+", 14f, 500, modifier = Modifier.tap { Reader.size(10) }.padding(10.dp))
        }
        LazyColumn(Modifier.weight(1f).fillMaxWidth(), s, contentPadding = PaddingValues(16.dp, 0.dp, 16.dp, 40.dp)) {
            if (Reader.kind == "text") item("meta") {
                Column {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(9.dp)) {
                        ChanChip(x) { Reader.close() }
                        T(listOf(Fmt.ago(x.release), Fmt.size(x.size)).filter { it.isNotEmpty() }.joinToString(" · "), 13f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
                    }
                    stake(x).takeIf { it.isNotEmpty() }?.let { T(it, 12f, 400, p.ac, Modifier.padding(top = 6.dp), raw = true) }
                    FlowRow(Modifier.padding(top = 4.dp)) {
                        val b = Modifier.padding(10.dp, 9.dp)
                        if (x.claim.isNotEmpty() && x.name.isNotEmpty()) {
                            T("Tip", 14f, 400, p.mut, Modifier.tap { Tip.open(x.name, x.claim, x.head) }.then(b))
                            T("Unterstützen", 14f, 400, p.mut, Modifier.tap { Tip.open(x.name, x.claim, x.head, true) }.then(b))
                            LaunchedEffect(x.claim) { Lists.load() }
                            Row(Modifier.tap { Lists.pick(x) }.then(b), verticalAlignment = Alignment.CenterVertically) {
                                val on = x.claim in Lists.picks
                                Ic(Icons.repost, 15.dp, if (on) p.ac else p.mut)
                                T(if (on) "Repost ✓" else "Repost", 14f, 400, if (on) p.ac else p.mut, Modifier.padding(start = 5.dp))
                            }
                        }
                        if (x.url.isNotEmpty()) T("Teilen", 14f, 400, p.mut, Modifier.tap { share(ctx, x) }.then(b))
                    }
                    if (lost.containsAll(pics)) thumbUrl(x.thumb)?.let { AsyncImage(it, null, Modifier.padding(top = 8.dp, bottom = 6.dp).fillMaxWidth().heightIn(max = 220.dp).clip(RoundedCornerShape(12.dp)), contentScale = ContentScale.Crop) }
                }
            }
            if (Reader.msg.isNotEmpty()) item("msg") {
                Column {
                    T(Reader.msg, 14f, 400, p.mut, Modifier.padding(top = 14.dp), lh = 20f)
                    if (Reader.retry) T("Nochmal versuchen", 14f, 500, p.ac, Modifier.tap { Reader.load() }.padding(vertical = 12.dp))
                }
            }
            items(Reader.blocks) { MdBlock(it, k, lost = { u -> lost.add(u) }) }
            // Unter dem Artikel, sobald er da ist (oder feststeht, dass er nicht lädt)
            if (t != null && (Reader.blocks.isNotEmpty() || Reader.retry)) {
                item("talk") {
                    LaunchedEffect(t) { if (t.total < 0) t.load() }
                    T(tr("Kommentare") + if (t.total > 0) " (${t.total})" else "", 16f, 700, modifier = Modifier.padding(top = 26.dp, bottom = 10.dp), raw = true)
                }
                talk(t)
            }
        }
    }
}

/** Comic und PDF: eine Seite nach der anderen, mit zwei Fingern größer. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun Pages() {
    Column(Modifier.fillMaxSize().background(Color.Black).tap { }) {
        Row(Modifier.fillMaxWidth().padding(14.dp, 6.dp, 4.dp, 6.dp), verticalAlignment = Alignment.CenterVertically) {
            T(Reader.title, 14f, 500, Color.White, Modifier.weight(1f), max = 1, raw = true)
            if (Reader.n > 0) T(if (german) "Seite ${Reader.at + 1} von ${Reader.n}" else "Page ${Reader.at + 1} of ${Reader.n}", 13f, 400, Color(0xb3ffffff), Modifier.padding(horizontal = 8.dp), raw = true)
            T("Schließen", 14f, 400, Color(0xccffffff), Modifier.tap { Reader.close() }.padding(10.dp))
        }
        if (Reader.msg.isNotEmpty() || Reader.n == 0) {
            Column(Modifier.padding(16.dp)) {
                T(Reader.msg.ifEmpty { "lädt …" }, 14f, 400, Color(0xb3ffffff), lh = 20f)
                if (Reader.retry) T("Nochmal versuchen", 14f, 500, pal.ac, Modifier.tap { Reader.load() }.padding(vertical = 12.dp))
            }
            return@Column
        }
        val s = rememberPagerState(Reader.at) { Reader.n }
        var big by remember { mutableStateOf(false) }
        LaunchedEffect(s.currentPage) { if (Reader.at != s.currentPage) Reader.go(s.currentPage) }
        val w = LocalContext.current.resources.displayMetrics.widthPixels
        HorizontalPager(s, Modifier.weight(1f).fillMaxWidth(), userScrollEnabled = !big) { i ->
            val m by produceState<Any?>(null, i) { value = Reader.page(i, w * 3 / 2) ?: "" }
            Box(Modifier.fillMaxSize(), Alignment.Center) {
                if (m == "") T("Diese Seite konnte nicht gelesen werden.", 14f, 400, Color(0xb3ffffff)) else if (m != null) Zoom(m!!, s.currentPage == i) { big = it }
            }
        }
    }
}
