package org.lbrynode.droid

import android.content.ContentValues
import android.content.Context
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import coil.compose.AsyncImagePainter
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.io.IOException
import java.text.DateFormat
import java.util.Date
import java.util.zip.ZipFile

/** Medien: Artikel, Bücher, Fotos, Musik und Comics entdecken, dazu alles, was davon schon hier liegt. */
object Media {
    val KINDS = listOf("article" to "Artikel", "book" to "Bücher", "photo" to "Fotos", "audio" to "Musik & Audio", "comic" to "Comics", "software" to "Software", "ai" to "KI", "other" to "Dateien")
    val NOTE = mapOf(
        "article" to "Texte und Beiträge zum Lesen.", "book" to "PDF, EPUB und andere Bücher. EPUB liest du direkt hier.", "photo" to "Fotos und Bilder. Antippen für Vollbild, wischen zum Blättern.",
        "audio" to "Musik, Hörbücher und Podcasts. Antippen zum Abspielen.", "comic" to "CBZ-Comics mit Seitenleser. CBR (RAR) kannst du nur herunterladen.",
    )
    var kind by mutableStateOf("article")
        private set
    var order by mutableStateOf("new")
        private set
    var mine by mutableStateOf(false)
    var tags by mutableStateOf("")
        private set
    val items = mutableStateListOf<Item>()
    var msg by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set
    var more by mutableStateOf(false)
        private set
    private var offset = 0
    private var auto = 0
    private val seen = HashSet<String>()
    private var job: Job? = null
    private var begun = false

    fun init(k: String) {
        if (KINDS.any { it.first == k }) kind = k
    }

    fun start() {
        if (begun) return
        begun = true
        if (kind in Pc.KINDS) Pc.open(kind) else load()
    }

    fun pick(k: String) {
        // Software, KI und Dateien haben eine eigene Seite mit Projekten und Sammlungen
        if (k == kind) return
        kind = k
        tags = ""
        Store.put("mdkind", k)
        if (k in Pc.KINDS) Pc.open(k) else load()
    }

    fun sort(o: String) {
        order = o
        load()
    }

    fun find(t: String) {
        tags = t.trim().lowercase().split(Regex("[\\s,;]+")).filter { it.isNotEmpty() }.take(6).joinToString(", ")
        load()
    }

    fun load() {
        job?.cancel()
        items.clear()
        seen.clear()
        offset = 0
        auto = 0
        msg = ""
        more = false
        job = Store.scope.launch { next() }
    }

    fun loadMore() {
        if (busy || !more) return
        auto = 0
        job = Store.scope.launch { next() }
    }

    private suspend fun next() {
        busy = true
        try {
            while (true) {
                val j = Api.get("/api/discover?order=$order&days=0&lang=&tags=" + Api.enc(tags) + "&kind=$kind&offset=$offset")
                if (!j.optBoolean("ok")) {
                    msg = j.optString("error", "Fehler")
                    more = false
                    break
                }
                val all = Item.list(j.optJSONArray("items"))
                val add = all.filter { it.kind != "channel" && it.claim.isNotEmpty() && !Acc.hidden(it) && fits(it) && seen.add(it.claim) }
                items.addAll(add)
                offset += 12
                more = all.isNotEmpty()
                if (more && add.isEmpty() && auto++ < 6) continue
                if (items.isEmpty()) msg = "Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas oder suche nach einem anderen Tag."
                break
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            msg = "nicht erreichbar"
            more = false
        }
        busy = false
    }

    private fun fits(x: Item): Boolean {
        val t = x.isText || Kind.TEXT.containsMatchIn(x.file)
        return if (kind == "article") t else if (kind == "book") !t else true
    }

    fun open(c: Context, x: Item) {
        when (kind) {
            "article" -> Reader.open(c, x, "text")
            "audio" -> Play.open(x)
            "photo" -> Pics.open(items.map { Pics.P(Files.url(it), it.head, it) }, items.indexOf(x))
            else -> FileSheet.open(x)
        }
    }
}

@Composable
fun Seek(hint: String, now: String = Media.tags, go: (String) -> Unit) {
    val p = pal
    val f = LocalFocusManager.current
    var q by remember { mutableStateOf(now) }
    val run = {
        f.clearFocus()
        go(q)
    }
    Row(Modifier.fillMaxWidth().height(44.dp).clip(RoundedCornerShape(12.dp)).background(p.soft).padding(start = 14.dp, end = 5.dp), verticalAlignment = Alignment.CenterVertically) {
        Ic(Icons.search, 17.dp, p.mut, stroke = 2f)
        Box(Modifier.weight(1f).padding(horizontal = 10.dp), Alignment.CenterStart) {
            if (q.isEmpty()) T(hint, 15f, 400, p.mut, max = 1)
            BasicTextField(
                q, { q = it }, Modifier.fillMaxWidth(), textStyle = look(15f, 400, p.fg), singleLine = true, cursorBrush = SolidColor(p.ac),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search), keyboardActions = KeyboardActions(onSearch = { run() }),
            )
        }
        Box(Modifier.size(34.dp).clip(CircleShape).background(Brush.linearGradient(listOf(p.g1, p.g2))).tap(run), Alignment.Center) { Ic(Icons.go, 16.dp, Color(0xff041014), stroke = 2.4f) }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MediaScreen() {
    val p = pal
    val ctx = LocalContext.current
    BackHandler { openArea("abos") }
    LaunchedEffect(Store.ready) { if (Store.ready) Media.start() }
    // Auch in „Entdecken“ steht neben „Meine Medien“, wie viele es sind
    LaunchedEffect(Unit) { Lib.watch() }
    DisposableEffect(Unit) { onDispose { Lib.rest() } }
    // Software, KI und Dateien haben zusätzlich Sammlungen und Projekte
    val pc = Media.kind in Pc.KINDS
    val own = remember(Lib.all, Lib.meta, pc) { Lib.all.filter { s -> Lib.kind(s).let { if (pc) it in setOf("doc", "model", "app", "ai") else it == "image" || it == "audio" || it == "doc" } } }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(Side, 0.dp, Side, 24.dp)) {
        item("head") {
            Column {
                T(tr("Medien").caps(), 12f, 500, p.mut, Modifier.padding(top = 8.dp), ls = .14f, raw = true)
                T("Artikel, Bücher, Fotos, Musik, Comics, Software, KI-Modelle und andere Dateien aus dem Netz.", 13f, 400, p.mut, Modifier.padding(top = 5.dp, bottom = 10.dp), lh = 19f)
                if (p.kl) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    KChoice(Media.KINDS.map { (k, n) -> k to n }, Media.kind, Modifier.weight(1.1f), wide = true) { Media.pick(it) }
                    if (!pc) KChoice(listOf("0" to "Entdecken", "1" to "Meine Medien"), if (Media.mine) "1" else "0", Modifier.weight(1.1f), wide = true) { Media.mine = it == "1" }
                    if (!pc && !Media.mine) KChoice(listOf("new" to "Neu", "trend" to "Trends", "top" to "Beliebt"), Media.order, Modifier.weight(.9f), wide = true) { Media.sort(it) }
                }
                else FlowRow(horizontalArrangement = Arrangement.spacedBy(18.dp)) {
                    Media.KINDS.forEach { (k, n) -> Under(n, k == Media.kind) { Media.pick(k) } }
                }
                if (pc) PcHead(own.size)
                else if (!p.kl) Row(Modifier.padding(top = 18.dp), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
                    Under(tr("Entdecken"), !Media.mine, true) { Media.mine = false }
                    Under(tr("Meine Medien") + if (own.isNotEmpty()) " · ${own.size}" else "", Media.mine, true) { Media.mine = true }
                }
                if (if (pc) Pc.mode != "lib" else !Media.mine) {
                    if (pc) return@Column
                    T(tr(Media.NOTE[Media.kind].orEmpty()) + if (Media.tags.isNotEmpty()) " " + tr("Suche:") + " ${Media.tags}." else "", 13f, 400, p.mut, Modifier.padding(top = 9.dp), lh = 19f, raw = true)
                    if (p.kl) Gap(10.dp) else Row(Modifier.padding(top = 14.dp, bottom = 9.dp), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
                        listOf("new" to "Neu", "trend" to "Trends", "top" to "Beliebt").forEach { (k, n) -> Under(n, k == Media.order) { Media.sort(k) } }
                    }
                    Seek("Tag suchen, z. B. natur oder krimi") { Media.find(it) }
                    if (!Store.ready) T("Der Node startet …", 13f, 400, p.mut, Modifier.padding(top = 14.dp))
                    else if (Media.msg.isNotEmpty()) T(Media.msg, 13f, 400, p.mut, Modifier.padding(top = 14.dp), lh = 19f)
                } else {
                    val off = own.count { it.complete && it.offer }
                    if (own.isNotEmpty()) Row(Modifier.padding(top = 10.dp), verticalAlignment = Alignment.CenterVertically) {
                        val sum = Fmt.size(own.sumOf { if (it.total > 0) it.size * it.have / it.total else it.size })
                        T("${own.size} " + tr("Dateien") + " · $sum · $off " + tr("im Netz angeboten"), 13f, 400, p.mut, Modifier.weight(1f, false), raw = true)
                        if (off > 0) T("Alle nicht anbieten", 12.5f, 500, p.mut, Modifier.tap { Lib.offer(own.filter { it.offer }, false) }.padding(10.dp, 6.dp))
                    } else T(if (Lib.loaded) (if (pc) "Noch nichts geladen. Öffne unter „Entdecken“ eine Datei und tippe auf „Für andere bereithalten“." else "Noch nichts geladen. Öffne unter „Entdecken“ ein Foto, Buch oder Lied.") else "lade …", 13f, 400, p.mut, Modifier.padding(top = 12.dp), lh = 19f)
                }
            }
        }
        if (pc) pcBody(own)
        if (pc && Pc.mode != "disc") return@LazyColumn
        if (!pc && Media.mine) {
            items(own, key = { it.sd }) { Mine(it) }
            item("note") {
                T(
                    "„Anbieten“ heißt: Dein Node kündigt die Datei im Netz an, damit andere sie von dir laden können. „Nicht anbieten“ behält sie nur für dich. Die Änderung gilt ab der nächsten Ankündigung.",
                    13f, 400, p.mut, Modifier.padding(top = 10.dp), lh = 19f,
                )
            }
            return@LazyColumn
        }
        val busy = if (pc) Pc.busy else Media.busy
        val none = if (pc) Pc.items.isEmpty() else Media.items.isEmpty()
        if (pc) Unit
        else if (Media.kind == "photo") items(Media.items.chunked(3), key = { it[0].claim }) { r ->
            Row(Modifier.padding(top = 6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                r.forEach { Photo(it, Modifier.weight(1f)) { Media.open(ctx, it) } }
                repeat(3 - r.size) { Box(Modifier.weight(1f)) }
            }
        } else items(Media.items, key = { it.claim }) { x -> FileRow(x) { Media.open(ctx, x) } }
        if (busy) items(if (none) 3 else 1) {
            Row(Modifier.padding(top = 14.dp)) {
                Box(Modifier.size(54.dp).clip(RoundedCornerShape(12.dp)).background(p.soft.copy(alpha = .55f)))
                Column(Modifier.padding(start = 12.dp)) {
                    Box(Modifier.fillMaxWidth(.8f).height(14.dp).clip(RoundedCornerShape(7.dp)).background(p.soft.copy(alpha = .55f)))
                    Box(Modifier.padding(top = 9.dp).fillMaxWidth(.5f).height(12.dp).clip(RoundedCornerShape(6.dp)).background(p.soft.copy(alpha = .55f)))
                }
            }
        }
        item("end") {
            Column {
                if ((if (pc) Pc.more else Media.more) && !none && !busy) T("Mehr laden", 14f, 400, p.mut, Modifier.fillMaxWidth().tap { if (pc) Pc.loadMore() else Media.loadMore() }.padding(16.dp), align = TextAlign.Center)
                T(if (pc) "Selbst etwas anbieten?" else "Selbst etwas veröffentlichen?", 16f, 700, modifier = Modifier.padding(top = 26.dp))
                T(if (pc) "Unter Hochladen veröffentlichst du eine Datei mit Kategorie. Gefundene Dateien kannst du im Dialog „für andere bereithalten“." else "Fotos, Bücher, Musik und Texte lädst du unter Hochladen hoch. Das findest du auch in der Seitenleiste.", 13f, 400, p.mut, Modifier.padding(top = 6.dp), lh = 19f)
                T("Zu Hochladen", 14f, 400, p.mut, Modifier.tap { openArea("upload") }.padding(10.dp, 14.dp))
            }
        }
    }
}

/** Reiter mit dünnem Unterstrich */
@Composable
fun Under(s: String, on: Boolean, raw: Boolean = false, act: () -> Unit) {
    val p = pal
    T(
        s, 14f, 500, if (on) p.fg else p.mut,
        Modifier.tap(act).drawBehind { if (on) drawRect(p.ac, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }.padding(vertical = 8.dp), raw = raw,
    )
}

@Composable
private fun Photo(x: Item, modifier: Modifier, on: () -> Unit) {
    val u = thumbUrl(x.thumb) ?: if (x.size in 1..2_000_000) Files.url(x) else null
    Box(modifier.aspectRatio(1f).clip(RoundedCornerShape(10.dp)).background(Color(0xff07131b)).tap(on), Alignment.Center) {
        T(Kind.ext(x.file).ifEmpty { "IMG" }, 12f, 400, Color(0xff80828b), raw = true)
        if (u != null) AsyncImage(u, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
    }
}

/** Quadrat mit Vorschaubild oder Dateiart */
@Composable
private fun Square(thumb: String, file: String, kind: String) {
    val p = pal
    val u = thumbUrl(thumb)
    var got by remember(u) { mutableStateOf(false) }
    val (c, b) = when (kind) {
        "app", "software" -> Color(0xff6ec6ff) to Color(0x1f6ec6ff)
        "ai" -> Color(0xffc59bff) to Color(0x21c59bff)
        "model" -> Color(0xffffb35a) to Color(0x1fffb35a)
        else -> p.ac to p.soft
    }
    Box(Modifier.size(54.dp).clip(RoundedCornerShape(12.dp)).background(b), Alignment.Center) {
        if (!got) T(Kind.ext(file).ifEmpty { "FILE" }.take(5), 13f, 700, c, raw = true)
        if (u != null) AsyncImage(u, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop, onState = { got = it is AsyncImagePainter.State.Success })
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun FileRow(x: Item, marks: List<String> = x.tags.take(3), kind: String = "", more: List<String> = emptyList(), on: () -> Unit) {
    val p = pal
    LaunchedEffect(x.claim) { if (x.local) Lib.know(x) }
    Row(Modifier.fillMaxWidth().drawBehind { drawRect(p.bd, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }.tap(on).padding(vertical = 13.dp)) {
        Square(x.thumb, x.file, kind)
        Column(Modifier.weight(1f).padding(start = 12.dp)) {
            T(x.head, 16f, 600, lh = 20f, max = 2, raw = true)
            FlowRow(Modifier.padding(top = 5.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ChanChip(x)
                T((listOf(Fmt.size(x.size)) + more + Fmt.ago(x.release)).filter { it.isNotEmpty() }.joinToString(" · "), 12f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
            }
            stake(x).takeIf { it.isNotEmpty() }?.let { T(it, 12f, 400, p.ac, Modifier.padding(top = 5.dp), raw = true) }
            if (marks.isNotEmpty()) FlowRow(Modifier.padding(top = 7.dp), horizontalArrangement = Arrangement.spacedBy(4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                marks.forEach { t -> T(t, 11f, 400, p.mut, Modifier.border(1.dp, p.bd, CircleShape).padding(8.dp, 3.dp), max = 1, raw = true) }
            }
        }
    }
}

/** Eintrag unter „Meine Medien“ */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Mine(s: Lib.S) {
    val p = pal
    val ctx = LocalContext.current
    val x = Lib.item(s)
    LaunchedEffect(x.claim) { Lib.want(x.claim) }
    Row(Modifier.fillMaxWidth().drawBehind { drawRect(p.bd, Offset(0f, size.height - 1.dp.toPx()), Size(size.width, 1.dp.toPx())) }.padding(vertical = 13.dp)) {
        Square(x.thumb, s.file, Lib.kind(s))
        Column(Modifier.weight(1f).padding(start = 12.dp)) {
            T(x.head, 16f, 600, lh = 20f, max = 2, raw = true)
            FlowRow(Modifier.padding(top = 5.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ChanChip(x)
                T(Fmt.size(s.size) + " · " + if (s.complete) tr("komplett") else tr("lädt") + " ${s.pct} %", 12f, 400, p.mut, Modifier.padding(top = 5.dp), raw = true)
            }
            T(
                if (!s.complete) "Wird erst angeboten, wenn sie komplett ist" else if (s.offer) "✓ Wird im Netz angeboten" else "Nicht angeboten (nur für dich)",
                12f, 400, if (s.complete && s.offer) p.ac else p.mut, Modifier.padding(top = 6.dp),
            )
            Row(Modifier.padding(top = 4.dp)) {
                val b = Modifier.padding(10.dp, 9.dp)
                if (s.complete) {
                    T(if (s.offer) "Nicht anbieten" else "Anbieten", 14f, 400, p.mut, Modifier.tap { Lib.offer(listOf(s), !s.offer) }.then(b))
                    T("Öffnen", 14f, 400, p.mut, Modifier.tap {
                        when (Lib.kind(s)) {
                            "image" -> {
                                val l = Lib.all.filter { it.complete && Lib.kind(it) == "image" }
                                Pics.open(l.map { Lib.item(it).let { i -> Pics.P(Files.url(i), i.head, i) } }, l.indexOfFirst { it.sd == s.sd })
                            }
                            "audio" -> Play.open(x)
                            else -> if (Reader.kindOf(x) == "text") Reader.open(ctx, x) else FileSheet.open(x)
                        }
                    }.then(b))
                } else T("Nachladen", 14f, 400, p.mut, Modifier.tap { Lib.fetch(s) }.then(b))
                T("Löschen", 14f, 400, p.mut, Modifier.tap { Lib.delete(listOf(s)) }.then(b))
            }
        }
    }
}

/** Seite einer Datei: Angaben, Prüfsumme, Lesen, Herunterladen, für andere bereithalten. */
object FileSheet {
    var item by mutableStateOf<Item?>(null)
        private set

    fun open(x: Item) {
        item = x
    }

    fun close() {
        item = null
    }

    private val EXE = setOf(
        "exe", "msi", "bat", "cmd", "scr", "com", "ps1", "vbs", "sh", "run", "jar", "apk", "dmg", "pkg", "deb", "rpm", "appimage", "appx", "msix", "lnk", "js", "bin", "llamafile",
    )
    val ZIP = setOf("zip", "cbz", "jar", "apk", "3mf", "docx", "xlsx", "pptx", "odt", "epub", "whl", "aab", "xpi")
    val IMG = setOf("png", "jpg", "jpeg", "gif", "webp", "avif", "bmp")
    val TXT = setOf("txt", "md", "log", "json", "csv", "xml", "ini", "cfg", "yml", "yaml", "py", "js", "ts", "c", "h", "cpp", "rs", "go", "java", "sh", "bat", "html", "css", "gcode", "nfo")
    fun ext(x: Item) = Regex("\\.([a-z0-9]{1,9})$", RegexOption.IGNORE_CASE).find(x.file)?.groupValues?.get(1)?.lowercase() ?: ""
    fun exe(x: Item) = ext(x) in EXE

    /** Ganz auf den Node laden und dabei sagen, wie weit es ist. */
    suspend fun full(x: Item, tell: (String) -> Unit) {
        Files.prep(x)
        Lib.know(x)
        val j = Api.post("/api/get/" + x.sd + "?watch=1")
        if (!j.optBoolean("ok")) throw IOException(j.optString("error", "Fehler"))
        tell(tr("lädt auf deinen Node …"))
        val t0 = System.currentTimeMillis()
        while (true) {
            if (System.currentTimeMillis() - t0 > 10 * 60_000) throw IOException("timeout")
            delay(1_500)
            Lib.pull()
            val s = Lib.all.firstOrNull { it.sd == x.sd } ?: continue
            if (s.complete) return
            if (s.total > 0) tell(tr("lädt …") + " ${s.pct} % (" + Fmt.size(s.size) + ")")
        }
    }

    /** In „Downloads“ ablegen. */
    suspend fun save(c: Context, x: Item, tell: (String) -> Unit) {
        val name = x.file.ifBlank { x.name.ifBlank { x.sd.take(12) } }.replace(Regex("[\\\\/:*?\"<>|]"), "_").take(120)
        withContext(Dispatchers.IO) {
            val h = Api.open(Files.url(x))
            try {
                h.connectTimeout = 8_000
                h.readTimeout = 120_000
                if (h.responseCode >= 400) throw IOException("http")
                put(c, name, h.inputStream) { n -> withContext(Dispatchers.Main) { tell(tr("lädt …") + " " + Fmt.size(n) + if (x.size > 0) " / " + Fmt.size(x.size) else "") } }
            } finally {
                h.disconnect()
            }
        }
        tell("✓ " + tr("Gespeichert in „Downloads“:") + " $name")
    }

    /** Einen Datenstrom unter diesem Namen in „Downloads“ schreiben. Bricht es ab, bleibt keine halbe Datei zurück. */
    suspend fun put(c: Context, name: String, from: java.io.InputStream, tell: suspend (Long) -> Unit = {}) {
        val r = c.contentResolver
        val u = if (Build.VERSION.SDK_INT >= 29) r.insert(
            MediaStore.Downloads.EXTERNAL_CONTENT_URI,
            ContentValues().apply {
                put(MediaStore.Downloads.DISPLAY_NAME, name)
                put(MediaStore.Downloads.IS_PENDING, 1)
            },
        ) ?: throw IOException("Downloads") else null
        try {
            val o = if (u != null) r.openOutputStream(u) ?: throw IOException("Downloads") else File(c.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS), name).outputStream()
            o.use { out ->
                from.use { i ->
                    val b = ByteArray(128 * 1024)
                    var n = 0L
                    var last = 0L
                    while (true) {
                        val k = i.read(b)
                        if (k < 0) break
                        out.write(b, 0, k)
                        n += k
                        if (n - last > 2_000_000) {
                            last = n
                            tell(n)
                        }
                    }
                }
            }
            if (u != null && Build.VERSION.SDK_INT >= 29) r.update(u, ContentValues().apply { put(MediaStore.Downloads.IS_PENDING, 0) }, null, null)
        } catch (e: Exception) {
            if (u != null) r.delete(u, null, null)
            throw e
        }
    }
}

@Composable
private fun Fact(k: String, v: @Composable () -> Unit) {
    val p = pal
    Row(Modifier.fillMaxWidth().drawBehind { drawRect(p.bd, size = Size(size.width, 1.dp.toPx())) }.padding(vertical = 7.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
        T(k, 13f, 400, p.mut)
        Box(Modifier.weight(1f), Alignment.CenterEnd) { v() }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun FileScreen(x: Item) {
    val p = pal
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    val e = FileSheet.ext(x)
    val exe = FileSheet.exe(x)
    var note by remember(x) { mutableStateOf("") }
    var busy by remember(x) { mutableStateOf(false) }
    var names by remember(x) { mutableStateOf<List<Pair<String, Long>>>(emptyList()) }
    var text by remember(x) { mutableStateOf("") }
    val here = x.local || Lib.all.any { it.sd == x.sd && it.complete }
    var held by remember(x) { mutableStateOf(x.local) }
    fun work(f: suspend () -> Unit) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                f()
            } catch (er: CancellationException) {
                throw er
            } catch (er: Exception) {
                note = if (er.message == "timeout") "Das dauert zu lange. Es fehlen wohl Peers. Versuche es später noch einmal." else if (er.message.isNullOrBlank() || er.message == "http") "Laden fehlgeschlagen." else er.message!!
            } finally {
                busy = false
            }
        }
    }
    val rel = remember(x) { Rel.of(x.file, x.title, x.desc) }
    val ai = remember(x) { AiInfo.of(x) }
    val sure = remember(x) { Genuine(x, rel) }
    var coll by remember(x) { mutableStateOf(false) }
    BackHandler { FileSheet.close() }
    val r = RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)
    Box(Modifier.fillMaxSize().background(Color(0x8c000000)).tap { FileSheet.close() }, Alignment.BottomCenter) {
        Column(Modifier.padding(top = 44.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.padding(16.dp, 12.dp, 16.dp, 0.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                T(x.head, 16f, 700, max = 1, raw = true, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { FileSheet.close() }.padding(10.dp, 6.dp))
            }
            Column(Modifier.verticalScroll(rememberScrollState()).padding(top = 6.dp, bottom = 18.dp)) {
                thumbUrl(x.thumb)?.let { AsyncImage(it, null, Modifier.fillMaxWidth().heightIn(max = 200.dp).clip(RoundedCornerShape(12.dp)).background(Color(0xff07131b)), contentScale = ContentScale.Fit) }
                val about = rel?.text ?: x.desc
                if (about.isNotBlank()) Box(Modifier.padding(vertical = 8.dp).heightIn(max = 120.dp).verticalScroll(rememberScrollState())) { T(about, 13f, 400, lh = 19f, raw = true) }
                if (rel != null) RelCard(x, rel)
                if (exe && ai == null || e == "llamafile") ExeNote(x)
                Fact("Datei") { T(x.file.ifEmpty { x.name }, 13f, 600, align = TextAlign.End, raw = true) }
                Fact("Größe") { T(Fmt.size(x.size).ifEmpty { tr("unbekannt") }, 13f, 600, raw = true) }
                Fact("Typ") { T(x.media.ifEmpty { "?" }, 13f, 600, align = TextAlign.End, raw = true) }
                if (ai != null) {
                    if (ai.pickle) T(
                        "Dieses Format (.ckpt, .pt, .pkl …) basiert auf Python-Pickle. Beim Laden in manchen Programmen kann darin versteckter Code ausgeführt werden. Bevorzuge .safetensors oder .gguf, oder öffne die Datei nur in einer geschützten Umgebung.",
                        13f, 400, modifier = Modifier.padding(vertical = 6.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(Color(0x21ff5a5a)).padding(12.dp, 10.dp), lh = 19f,
                    )
                    AiCard(ai)
                }
                if (x.release > 0) Fact("Veröffentlicht") { T(DateFormat.getDateInstance(DateFormat.MEDIUM, Fmt.loc).format(Date(x.release * 1000)), 13f, 600, raw = true) }
                stake(x).takeIf { it.isNotEmpty() }?.let { s -> Fact("LBC auf dem Beitrag") { T(s, 13f, 600, align = TextAlign.End, raw = true) } }
                if (x.channel.isNotEmpty()) Fact("Kanal") { ChanChip(x) { FileSheet.close() } }
                Fact("Prüfsumme (SD-Hash)") { BasicText(x.sd, style = look(10.5f, 400, p.mut, align = TextAlign.End, lh = 14f).copy(fontFamily = FontFamily.Monospace)) }
                T("Jeder Teil der Datei wird beim Laden gegen diesen Hash geprüft. Veränderte Daten werden abgelehnt.", 13f, 400, p.mut, Modifier.padding(top = 2.dp), lh = 19f)
                if (x.sd.isNotEmpty()) GenuineBox(sure)
                if (text.isNotEmpty()) Box(Modifier.padding(top = 8.dp).fillMaxWidth().heightIn(max = 240.dp).clip(RoundedCornerShape(12.dp)).background(Color(0xff07131b)).verticalScroll(rememberScrollState()).padding(10.dp)) {
                    BasicText(text, style = look(12f, 400, Color(0xffdfe9f0), lh = 17f).copy(fontFamily = FontFamily.Monospace))
                }
                if (names.isNotEmpty()) Column(Modifier.padding(top = 8.dp).fillMaxWidth().heightIn(max = 260.dp).border(1.dp, p.bd, RoundedCornerShape(12.dp)).verticalScroll(rememberScrollState()).padding(10.dp, 6.dp)) {
                    names.take(400).forEach { (a, b) ->
                        Row(Modifier.padding(vertical = 2.dp)) {
                            T(a, 12f, 400, modifier = Modifier.weight(1f), lh = 16f, raw = true)
                            if (!a.endsWith("/")) T(Fmt.size(b).ifEmpty { "0 B" }, 12f, 400, p.mut, Modifier.padding(start = 10.dp), raw = true)
                        }
                    }
                }
                if (note.isNotEmpty()) T(note, 13f, 400, p.mut, Modifier.padding(top = 10.dp), lh = 19f)
                FlowRow(Modifier.padding(top = 8.dp), verticalArrangement = Arrangement.Center) {
                    val b = Modifier.padding(10.dp, 11.dp)
                    val k = Reader.kindOf(x)
                    if (k.isNotEmpty()) T(if (k == "pdf") "PDF öffnen" else "Lesen", 14f, 500, modifier = Modifier.tap { FileSheet.close(); Reader.open(ctx, x) }.then(b))
                    T("Herunterladen", 14f, 600, Color(0xff04110f), Modifier.padding(horizontal = 4.dp).clip(CircleShape).background(p.ac.copy(alpha = if (busy) .5f else 1f)).tap {
                        work {
                            if (!here) FileSheet.full(x) { note = it }
                            FileSheet.save(ctx, x) { note = it }
                        }
                    }.padding(16.dp, 11.dp))
                    T("Hash kopieren", 14f, 400, p.mut, Modifier.tap { copy(ctx, x.sd, "Hash kopiert") }.then(b))
                    if (x.claim.isNotEmpty() && x.name.isNotEmpty()) {
                        T("Tip", 14f, 400, p.mut, Modifier.tap { Tip.open(x.name, x.claim, x.head) }.then(b))
                        T("Unterstützen", 14f, 400, p.mut, Modifier.tap { Tip.open(x.name, x.claim, x.head, true) }.then(b))
                    }
                    if (x.claim.isNotEmpty()) T("Zu Sammlung", 14f, 400, p.mut, Modifier.tap { coll = !coll }.then(b))
                    if (e in FileSheet.ZIP && x.size in 23..(300L shl 20) && names.isEmpty()) T("Inhalt ansehen", 14f, 400, p.mut, Modifier.tap {
                        work {
                            val f = Files.get(ctx, x, 300L shl 20) { note = tr("lädt …") + " " + Fmt.size(it) }
                            names = withContext(Dispatchers.IO) { ZipFile(f).use { z -> z.entries().asSequence().map { it.name to maxOf(0L, it.size) }.take(5000).toList() } }
                            note = "${names.size} " + tr("Einträge, entpackt") + " " + Fmt.size(names.sumOf { it.second }) + if (names.size > 400) " " + tr("(die ersten 400 gezeigt)") else ""
                        }
                    }.then(b))
                    if (e in FileSheet.IMG) T("Bild ansehen", 14f, 400, p.mut, Modifier.tap { Pics.open(listOf(Pics.P(Files.url(x), x.head, x)), 0) }.then(b))
                    if (e in FileSheet.TXT && x.size in 1..(2L shl 20) && text.isEmpty()) T("Text ansehen", 14f, 400, p.mut, Modifier.tap {
                        work {
                            val f = Files.get(ctx, x, 2L shl 20)
                            text = withContext(Dispatchers.IO) { f.readText().let { it.take(6000) + if (it.length > 6000) "\n…" else "" } }
                        }
                    }.then(b))
                    T(if (held && here) "Wird angeboten ✓" else "Für andere bereithalten", 14f, 400, p.mut.copy(alpha = if (held && here) .6f else 1f), Modifier.tap {
                        if (!(held && here)) work {
                            Lib.know(x)
                            Api.post("/api/offer?sd=" + x.sd + "&on=1")
                            val j = Api.post("/api/get/" + x.sd)
                            if (!j.optBoolean("ok")) throw IOException(j.optString("error", "Fehler"))
                            held = true
                            note = tr("lädt auf deinen Node") + (if (x.size > 0) " (" + Fmt.size(x.size) + ")" else "") + ". " + tr("Danach bietet dein Node die Datei anderen an, solange du sichtbar bist.")
                            while (Lib.all.none { it.sd == x.sd && it.complete }) {
                                delay(3_000)
                                Lib.pull()
                                Lib.all.firstOrNull { it.sd == x.sd }?.takeIf { !it.complete }?.let { s -> note = tr("lädt auf deinen Node …") + " ${s.pct} %" }
                            }
                            note = "✓ " + tr("Liegt auf deinem Node und wird anderen angeboten")
                        }
                    }.then(b))
                }
                if (coll) CollPick(x)
            }
        }
    }
}
