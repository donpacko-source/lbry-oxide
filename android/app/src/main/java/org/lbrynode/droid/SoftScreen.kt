package org.lbrynode.droid

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/** Medien → Software, KI und Dateien: entdecken, eigene Dateien, Sammlungen und Projekte. */
object Pc {
    /** Ein Eintrag oder, bei Software, ein ganzes Projekt mit seiner neuesten Version */
    class Row1(val x: Item, val r: Rel?) {
        val key: String get() = if (r != null) x.channelId + "|" + Rel.key(r.project) else x.claim
    }

    val KINDS = setOf("software", "ai", "other")
    val NOTE = mapOf(
        "ai" to "KI-Modelle, LoRAs und Datensätze. Bevorzuge .safetensors und .gguf. Dateien wie .ckpt oder .pt können beim Laden in manchen Programmen Code ausführen.",
        "software" to "Programme und Apps. Alles ohne Gewähr: nur öffnen, wenn du dem Kanal vertraust.", "other" to "Alle Dateien, die keine Videos sind.",
    )
    private val FLT = mapOf(
        "software" to listOf(
            Triple("windows", "Windows", "windows, exe, msi, win64, win"), Triple("linux", "Linux", "linux, appimage, deb, rpm, flatpak"), Triple("android", "Android", "android, apk"), Triple("macos", "macOS", "macos, mac, dmg, osx"),
            Triple("games", "Spiele", "game, games, spiel, gaming"), Triple("tools", "Werkzeuge", "tool, tools, utility, utilities"), Triple("foss", "Open Source", "foss, opensource, open-source, gpl"),
        ),
        "ai" to listOf(
            Triple("llm", "Sprachmodelle", "llm, gguf, llama, mistral, ollama"), Triple("img", "Bild", "stable-diffusion, sdxl, flux, lora, comfyui"), Triple("aud", "Sprache & Audio", "whisper, tts, rvc, voice, speech"),
            Triple("emb", "Embeddings", "embedding, embeddings, tokenizer, bert"), Triple("ds", "Datensätze", "dataset, datasets, parquet, jsonl"), Triple("tool", "Werkzeuge", "onnx, tflite, notebook, jupyter, webui"),
        ),
        "other" to listOf(
            Triple("doc", "Dokumente", "pdf, docs, documentation, dokument"), Triple("arc", "Archive", "archive, zip, backup"), Triple("data", "Daten", "data, csv, database, datenbank"), Triple("font", "Schriften", "font, fonts, schrift, typeface"),
            Triple("tpl", "Vorlagen", "template, templates, vorlage"), Triple("script", "Skripte & Configs", "script, scripts, config, dotfiles, bash"), Triple("mod", "Mods", "mod, mods, modding, minecraft, skyrim"),
        ),
    )
    private val WEAP = Regex(
        "\\b(ar-?15|ar-?10|ak-?47|ak-?74|fgc-?9|fgc-?2|ghost[\\s_-]?gun|firearms?|handguns?|pistol|rifle|shotgun|suppressor|silencer|glock|lower[\\s_-]?receiver|fosscad|fcg|auto[\\s_-]?sear|lightning[\\s_-]?link|full[\\s_-]?auto|liberator|schusswaffe|waffen?|3d2a|sbr|smg|9\\s?mm|\\.223|5\\.56)\\b",
        RegexOption.IGNORE_CASE,
    )
    private val D3 = setOf("stl", "3mf", "obj", "step", "stp", "iges", "igs", "glb", "gltf", "fbx", "blend", "amf", "scad", "f3d", "gcode")
    private val T3 = Regex("(?i)3d|3d-print|3d-druck|3dprint|3dprinting|stl|3mf|3d-model")

    var kind by mutableStateOf("")
    var mode by mutableStateOf("disc")
    var order by mutableStateOf("new")
        private set
    var flt by mutableStateOf("")
        private set
    var tags by mutableStateOf("")
        private set
    var size by mutableStateOf("")
        private set
    val items = mutableStateListOf<Row1>()
    var msg by mutableStateOf("")
        private set
    var busy by mutableStateOf(false)
        private set
    var more by mutableStateOf(false)
        private set
    var weap by mutableIntStateOf(0)
        private set
    private var offset = 0
    private val seen = HashSet<String>()
    private var job: Job? = null

    fun filters() = (if (kind == "software") listOf(Triple("dev", tr("Für mein Gerät") + " (Android)", "android, apk")) else emptyList()) + FLT[kind].orEmpty()

    fun open(k: String) {
        kind = k
        flt = ""
        tags = ""
        load()
        Pro.count()
    }

    fun sort(o: String) {
        order = o
        load()
    }

    fun filter(k: String) {
        flt = k
        tags = ""
        load()
    }

    fun big(s: String) {
        size = s
        load()
    }

    fun find(t: String) {
        flt = ""
        tags = t.trim().lowercase().split(Regex("[\\s,;]+")).filter { it.isNotEmpty() }.take(6).joinToString(", ")
        load()
    }

    fun load() {
        job?.cancel()
        items.clear()
        seen.clear()
        offset = 0
        weap = 0
        msg = ""
        more = false
        job = Store.scope.launch { next() }
    }

    fun loadMore() {
        if (!busy && more) job = Store.scope.launch { next() }
    }

    /** Waffenbezogenes ist ausgeblendet, bis man es einschaltet */
    fun arms() {
        Store.put("pcweap", "0")
        load()
    }

    private fun fits(x: Item): Boolean {
        val m = x.size / 1048576
        if (size.isNotEmpty() && (x.size <= 0 || !(if (size == "s") m <= 100 else if (size == "m") m in 101..2048 else m > 2048))) return false
        // 3D-Druck-Dateien sind in dieser Version nicht vorgesehen
        return FileSheet.ext(x) !in D3 && x.tags.none { T3.matches(it) }
    }

    /** Dateien desselben Projekts teilen sich eine Zeile mit der neuesten Version */
    private fun add(x: Item) {
        val r = if (kind == "software") Rel.of(x.file, x.title, x.desc)?.takeIf { x.channelId.isNotEmpty() } else null
        if (r != null && r.type.isNotEmpty()) return
        val n = Row1(x, r)
        val i = if (r == null) -1 else items.indexOfFirst { it.key == n.key }
        if (i < 0) items.add(n) else {
            val o = items[i].r!!
            if (o.gone && !r!!.gone || o.gone == r!!.gone && Rel.cmp(r.version, o.version) > 0) items[i] = n
        }
    }

    private suspend fun next() {
        busy = true
        try {
            var auto = 0
            while (true) {
                val t = tags.ifEmpty { filters().firstOrNull { it.first == flt }?.third.orEmpty() }
                val j = Api.get("/api/discover?order=$order&days=0&lang=&tags=" + Api.enc(t) + "&kind=$kind&offset=$offset")
                if (!j.optBoolean("ok")) {
                    msg = j.optString("error", "Fehler")
                    more = false
                    break
                }
                val all = Item.list(j.optJSONArray("items"))
                var n = 0
                all.filter { it.kind != "channel" && it.claim.isNotEmpty() && !Acc.hidden(it) && fits(it) }.forEach { x ->
                    if (x.claim in seen) return@forEach
                    if (Store.get("pcweap") != "0" && WEAP.containsMatchIn(x.title + " " + x.name + " " + x.file + " " + x.tags.joinToString(" "))) {
                        weap++
                        return@forEach
                    }
                    seen.add(x.claim)
                    n++
                    add(x)
                }
                offset += 12
                more = all.isNotEmpty()
                if (more && n == 0 && auto++ < 6) continue
                if (items.isEmpty()) msg = "Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas mit passender Kategorie, oder suche nach einem anderen Tag."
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

    fun open(x: Row1) = if (x.r != null) Proj.open(x.x.channelId, x.r.project, x.x.channel) else FileSheet.open(x.x)
}

/** Kopf über der Liste: Bereich, Filter, Reihenfolge, Größe und Suche */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PcHead(own: Int) {
    val p = pal
    Coll.load()
    Row(Modifier.fillMaxWidth().padding(top = 18.dp)) {
        Tabs(
            listOf("disc" to tr("Entdecken"), "lib" to tr("Meine Dateien") + if (own > 0) " · $own" else "", "col" to tr("Sammlungen") + if (Coll.count > 0) " · ${Coll.count}" else "", "pro" to tr("Projekte") + if (Pro.fresh > 0) " · ${Pro.fresh} " + tr("neu") else ""),
            Pc.mode,
        ) { Pc.mode = it }
    }
    if (Pc.mode != "disc") return
    T(tr(Pc.NOTE[Pc.kind].orEmpty()) + if (Pc.tags.isNotEmpty()) " " + tr("Suche:") + " ${Pc.tags}." else "", 13f, 400, p.mut, Modifier.padding(top = 9.dp), lh = 19f, raw = true)
    if (p.kl) return KSoft()
    FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
        (listOf("" to tr("Alle")) + Pc.filters().map { it.first to tr(it.second) }).forEach { (k, n) -> Under(n, Pc.tags.isEmpty() && k == Pc.flt, true) { Pc.filter(k) } }
    }
    Row(Modifier.padding(top = 8.dp, bottom = 9.dp), horizontalArrangement = Arrangement.spacedBy(18.dp), verticalAlignment = Alignment.CenterVertically) {
        listOf("new" to "Neu", "trend" to "Trends", "top" to "Beliebt").forEach { (k, n) -> Under(n, k == Pc.order) { Pc.sort(k) } }
        Select(listOf("" to "Größe: alle", "s" to "bis 100 MB", "m" to "100 MB bis 2 GB", "l" to "über 2 GB"), Pc.size, Modifier.weight(1f)) { Pc.big(it) }
    }
    PcSeek()
}

@Composable
private fun KSoft() {
    Row(Modifier.padding(top = 10.dp, bottom = 9.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        KChoice(listOf("" to tr("Alle")) + Pc.filters().map { it.first to tr(it.second) }, if (Pc.tags.isEmpty()) Pc.flt else "", Modifier.weight(1f), raw = true, wide = true) { Pc.filter(it) }
        KChoice(listOf("new" to "Neu", "trend" to "Trends", "top" to "Beliebt"), Pc.order, Modifier.weight(.8f), wide = true) { Pc.sort(it) }
        KChoice(listOf("" to "Größe: alle", "s" to "bis 100 MB", "m" to "100 MB bis 2 GB", "l" to "über 2 GB"), Pc.size, Modifier.weight(1f), wide = true) { Pc.big(it) }
    }
    PcSeek()
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PcSeek() {
    val p = pal
    Seek("Tag suchen, z. B. linux oder obs", Pc.tags) { Pc.find(it) }
    if (!Store.ready) T("Der Node startet …", 13f, 400, p.mut, Modifier.padding(top = 14.dp)) else if (Pc.msg.isNotEmpty()) T(Pc.msg, 13f, 400, p.mut, Modifier.padding(top = 14.dp), lh = 19f)
    if (Pc.weap > 0) FlowRow(Modifier.padding(top = 8.dp)) {
        T("${Pc.weap} " + tr("waffenbezogene Dateien ausgeblendet."), 13f, 400, p.mut, raw = true, lh = 19f)
        T("Anzeigen", 13f, 500, p.ac, Modifier.tap { Pc.arms() }.padding(horizontal = 10.dp), lh = 19f)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PcRow(e: Pc.Row1) {
    val x = e.x
    val ai = remember(x.claim) { AiInfo.of(x) }
    val l = if (e.r != null) listOf(tr("Projekt"), e.r.version, listOf(e.r.os, e.r.cpu).filter { it.isNotEmpty() }.joinToString(" "), if (e.r.gone) tr("zurückgezogen") else "").filter { it.isNotEmpty() } else x.tags.take(3)
    FileRow(if (e.r != null) x.copy(title = e.r.project) else x, l, if (Pc.kind == "software") "software" else if (Pc.kind == "ai") "ai" else "", listOfNotNull(ai?.params, ai?.quant).filter { it.isNotEmpty() }) { Pc.open(e) }
}

/** Die Liste zum gewählten Bereich */
fun LazyListScope.pcBody(own: List<Lib.S>) {
    when (Pc.mode) {
        "lib" -> {
            items(own, key = { it.sd }) { PcMine(it) }
            item("note") {
                Hint("„Anbieten“ heißt: Dein Node kündigt die Datei im Netz an, damit andere sie von dir laden können. „Nicht anbieten“ behält sie nur für dich. Die Änderung gilt ab der nächsten Ankündigung.", Modifier.padding(top = 10.dp))
            }
        }
        "col" -> item("col") { Colls() }
        "pro" -> item("pro") { Projects() }
        else -> items(Pc.items, key = { it.key }) { PcRow(it) }
    }
}

/** Eigene Datei: gibt es eine neuere Version, oder hat der Kanal diese zurückgezogen? */
@Composable
private fun PcMine(s: Lib.S) {
    val m = Lib.meta[s.sd]
    val soft = s.complete && m != null && m.id.isNotEmpty() && m.cid.isNotEmpty() && Lib.kind(s) !in setOf("ai", "model")
    val n by produceState<Pair<Soft.Z?, Rel?>?>(null, s.sd, soft) { if (soft) value = Soft.newer(m!!.cid, m.id) }
    Column {
        Mine(s)
        n?.second?.let { GoneNote(it) }
        n?.first?.let { z ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Fresh(tr("Neue Version") + " " + z.r.version)
                Btn(tr("Öffnen") + " " + z.r.version, c = pal.ac) { FileSheet.open(z.x) }
            }
        }
    }
}

@Composable
private fun Fresh(s: String) = T(s, 11.5f, 600, pal.ac, Modifier.border(1.dp, pal.ac, CircleShape).padding(9.dp, 3.dp), raw = true)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Colls() {
    val c = LocalContext.current
    var sure by remember { mutableStateOf("") }
    var t by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    Column {
        Hint(if (Coll.all.isEmpty()) "Noch keine Sammlung. Öffne eine Datei und wähle „Zu Sammlung“." else "Deine Sammlungen liegen nur in dieser App. Zum Teilen kopierst du die Links.", Modifier.padding(top = 10.dp))
        Coll.all.forEach { (n, l) ->
            T("$n  ·  ${l.size}", 16f, 600, modifier = Modifier.padding(top = 18.dp), raw = true)
            FlowRow {
                Btn("Links kopieren") { copy(c, Coll.links(n), "Kopiert") }
                Btn(if (sure == n) "Wirklich löschen?" else "Sammlung löschen") { if (sure != n) sure = n else Coll.drop(n) }
            }
            l.forEach { x ->
                FileRow(x) { FileSheet.open(x) }
                Btn("Entfernen") { Coll.remove(n, x) }
            }
        }
        T("Sammlung importieren", 14f, 600, modifier = Modifier.padding(top = 22.dp, bottom = 6.dp))
        Field(t, "# Meine Tools\nlbry://name#claimid", Modifier.fillMaxWidth().heightIn(min = 96.dp), single = false) { t = it }
        Btn("Importieren") {
            work {
                val n = Coll.take(t) { msg = tr("lädt …") + " $it" }
                msg = "$n " + tr("übernommen")
                t = ""
            }
        }
        if (msg.isNotEmpty()) Hint(msg, raw = true)
    }
}

/** Projekte, denen du folgst, und die aus deinen Kanälen */
@Composable
private fun Projects() {
    var own by remember { mutableStateOf<List<Triple<String, String, String>>>(emptyList()) }
    Poll(if (Pro.left > 0) 3_000 else 30_000, Pro.left > 0) { Pro.call() }
    LaunchedEffect(Acc.chans.size, Pro.items.size) {
        val l = ArrayList<Triple<String, String, String>>()
        for (c in Acc.chans.toList()) try {
            Soft.chan(c.id).filter { Soft.shows(it) }.distinctBy { Rel.key(it.r.project) }.forEach { if (Pro.find(c.id, it.r.project) == null) l.add(Triple(c.id, it.r.project, c.name)) }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
        own = l
        Pro.count(true)
    }
    Column {
        Queue()
        if (Pro.items.isEmpty()) Hint("Du folgst noch keinem Projekt. Öffne eine Software und tippe auf den Projektnamen.", Modifier.padding(vertical = 12.dp)) else {
            T("Denen du folgst", 14f, 600, modifier = Modifier.padding(top = 16.dp, bottom = 4.dp))
            Pro.items.sortedBy { it.project.lowercase() }.forEach { ProjRow(it.cid, it.project, it.channel, it.seen) }
        }
        if (own.isNotEmpty()) T("Aus deinen Kanälen", 14f, 600, modifier = Modifier.padding(top = 16.dp, bottom = 4.dp))
        own.forEach { (id, n, c) -> ProjRow(id, n, c, null) }
    }
}

@Composable
private fun ProjRow(cid: String, name: String, ch: String, seen: String?) {
    val v by produceState("", cid, name) {
        try {
            Soft.list(cid, name).takeIf { it.isNotEmpty() }?.let { value = Soft.top(it).r.version }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
        }
    }
    Entry2(name, listOf(ch, v).filter { it.isNotEmpty() }.joinToString(" · "), on = { Proj.open(cid, name, ch) }) {
        if (seen != null && v.isNotEmpty() && seen != v && (seen.isEmpty() || Rel.cmp(v, seen) > 0)) Fresh(tr("Neu") + " " + v)
    }
}

/** Projekte eines Kanals, für die Kanalseite */
@Composable
fun ChanProjects(id: String, name: String) {
    val l by produceState<List<Triple<Soft.Z, Int, Boolean>>?>(null, id) {
        value = try {
            Soft.chan(id).filter { Soft.shows(it) }.groupBy { Rel.key(it.r.project) }.values.map { a ->
                val f = Soft.list(id, a[0].r.project)
                Triple(if (f.isEmpty()) a[0] else Soft.top(f), f.map { it.r.version }.distinct().size, f.isEmpty())
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            emptyList()
        }
    }
    val a = l ?: return Hint(tr("Lädt") + " …", Modifier.padding(top = 12.dp), raw = true)
    Column(Modifier.padding(top = 6.dp)) {
        if (a.isEmpty()) Hint("Dieser Kanal hat keine Software-Projekte.", Modifier.padding(top = 6.dp))
        a.forEach { (z, n, code) ->
            Entry2(
                z.r.project, (if (code) tr("Quellcode") else z.r.version + (if (z.r.gone) " (" + tr("zurückgezogen") + ")" else "") + " · $n " + tr(if (n == 1) "Version" else "Versionen")) + if (z.x.release > 0) " · " + day(z.x.release) else "",
                on = { Proj.open(id, z.r.project, name) },
            )
        }
    }
}

/** Release-Karte in der Dateiansicht: Angaben, was neu ist, alle Versionen */
@Composable
fun RelCard(x: Item, r: Rel) = Soft1 {
    val p = pal
    val l by produceState<List<Soft.Z>?>(null, x.claim) {
        value = try {
            if (x.channelId.isEmpty()) emptyList() else Soft.list(x.channelId, r.project)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            emptyList()
        }
    }
    var n by remember(x.claim) { mutableIntStateOf(6) }
    val v = r.version.ifEmpty { r.type }
    T(r.project + " " + v + if (x.channelId.isNotEmpty()) " ›" else "", 16f, 700, modifier = if (x.channelId.isEmpty()) Modifier else Modifier.tap { Proj.open(x.channelId, r.project, x.channel); FileSheet.close() }, raw = true, lh = 21f)
    if (Soft.sys(r).isNotEmpty()) Hint(Soft.sys(r), Modifier.padding(top = 2.dp), raw = true)
    if (r.auto) Hint("Projekt und Version hat der Node am Dateinamen erkannt.", Modifier.padding(top = 2.dp))
    if (r.gone) GoneNote(r)
    val a = l
    val ok = a.orEmpty().filter { !it.r.gone }
    val same = ok.firstOrNull { it.r.os == r.os && it.r.cpu == r.cpu }
    if (same != null && r.type.isEmpty() && Rel.cmp(same.r.version, r.version) > 0) Row(verticalAlignment = Alignment.CenterVertically) {
        T(tr("Es gibt eine neuere Version") + ":", 13.5f, 400, raw = true)
        Btn(same.r.version + " " + tr("ansehen"), c = p.ac) { FileSheet.open(same.x) }
    }
    if (r.changes.isNotEmpty()) {
        Hint("Was ist neu", Modifier.padding(top = 8.dp))
        T(r.changes, 13.5f, 400, modifier = Modifier.padding(top = 2.dp), lh = 20f, raw = true)
    }
    if (a == null) return@Soft1 Hint(tr("Suche andere Versionen") + " …", Modifier.padding(top = 8.dp), raw = true)
    if (a.size < 2) return@Soft1
    val top = (ok.firstOrNull() ?: a[0]).r.version
    val best = ok.ifEmpty { a }.filter { it.r.version == top }.maxByOrNull { Soft.fits(it.r) }
    Hint(tr("Alle Versionen") + " (${a.size})", Modifier.padding(top = 10.dp, bottom = 5.dp), raw = true)
    a.take(n).forEach { z ->
        val me = z.x.claim == x.claim
        VerRow(
            z, listOf(Soft.sys(z.r), Fmt.size(z.x.size), if (z.x.release > 0) day(z.x.release) else "").filter { it.isNotEmpty() }.joinToString(" · "),
            if (z.r.gone) "zurückgezogen" else if (z === best && Soft.fits(z.r) > 0) "passt zu deinem Gerät" else if (z.r.version == top) "neueste" else "", z.r.gone, z.r.version + if (me) " · " + tr("diese") else "",
            if (me) null else { { FileSheet.open(z.x) } },
        )
    }
    if (a.size > n) Btn(tr("Alle zeigen") + " (${a.size})") { n = a.size }
}

/** Was der Name einer KI-Datei verrät */
@Composable
fun AiCard(i: AiInfo) = Soft1 {
    T("KI-Datei", 13.5f, 600)
    if (i.form.isNotEmpty()) Kv("Format", tr(i.form))
    if (i.use.isNotEmpty()) Kv("Läuft mit", tr(i.use))
    if (i.params.isNotEmpty()) Kv("Parameter (laut Name)", i.params)
    if (i.quant.isNotEmpty()) Kv("Quantisierung", i.quant)
    if (i.mem.isNotEmpty()) Kv("Speicherbedarf (grob)", "≈ " + i.mem + " RAM/VRAM")
    if (i.safe) Hint("Dieses Format enthält nur Zahlen (Gewichte) und führt keinen Code aus.", Modifier.padding(top = 4.dp))
}

/** Eine Datei in eine Sammlung legen */
@Composable
fun CollPick(x: Item) = Soft1 {
    Coll.load()
    val l = Coll.all.keys.toList()
    var on by remember { mutableStateOf(l.firstOrNull() ?: "\u0000") }
    var n by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    T("Zu Sammlung hinzufügen", 13.5f, 600, modifier = Modifier.padding(bottom = 6.dp))
    Select(l.map { it to it } + ("\u0000" to tr("Neue Sammlung …")), on, raw = true) { on = it }
    if (on == "\u0000") Field(n, "Name der Sammlung", Modifier.padding(top = 8.dp).fillMaxWidth()) { n = it.take(40) }
    Btn("Hinzufügen", c = pal.fg) {
        val k = if (on == "\u0000") n.trim() else on
        msg = if (k.isEmpty()) tr("Bitte einen Namen eingeben") else if (Coll.add(k, x)) "✓ " + tr("Gespeichert in") + " „$k“" else tr("Nicht möglich")
    }
    if (msg.isNotEmpty()) Hint(msg, raw = true)
}
