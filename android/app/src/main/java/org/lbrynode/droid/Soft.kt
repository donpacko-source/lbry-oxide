package org.lbrynode.droid

import android.content.Context
import android.os.Build
import android.util.Base64
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.io.IOException

/** Software im Netz: Projekte, Versionen, READMEs und Quellcode eines Kanals. Dieselben Regeln wie auf der Webseite. */
object Soft {
    class Z(val x: Item, r0: Rel, val lic: String) {
        var r by mutableStateOf(r0)
        val pre: Boolean get() = '-' in r.version
    }

    private class Mem(val at: Long, val l: Deferred<List<Z>>)

    private val mem = HashMap<String, Mem>()

    /** Alle Software-Einträge eines Kanals (die 100 neuesten Dateien), fünf Minuten gemerkt. Gleichzeitige Anfragen teilen sich eine Antwort. */
    suspend fun chan(cid: String, age: Long = 300_000): List<Z> {
        val now = System.currentTimeMillis()
        mem[cid]?.let { if (now - it.at < age) return it.l.await() }
        val d = Store.scope.async {
            val out = LinkedHashMap<String, Z>()
            for (o in 0 until 100 step 20) {
                val j = Api.get("/api/channel?id=$cid&type=files&n=20&offset=$o")
                if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
                val l = j.list("items")
                l.forEach { i ->
                    val x = Item.of(i, "", cid)
                    // sig 0: Die Unterschrift des Kanals stimmt nicht
                    if (i.has("sig") && i.optInt("sig") == 0 || x.claim in out) return@forEach
                    Rel.of(x.file, x.title, x.desc)?.let { out[x.claim] = Z(x, it, i.optString("license")) }
                }
                if (l.size < 20) break
            }
            out.values.toList()
        }
        mem[cid] = Mem(now, d)
        try {
            return d.await()
        } catch (e: Throwable) {
            if (mem[cid]?.l === d && d.isCompleted) mem.remove(cid)
            throw e
        }
    }

    fun forget(cid: String?) {
        mem.remove(cid)
    }

    private fun same(z: Z, p: String) = Rel.key(z.r.project) == Rel.key(p)

    /** Alle Dateien desselben Projekts, neueste Version zuerst */
    suspend fun list(cid: String, p: String) = sort(chan(cid).filter { it.r.type.isEmpty() && same(it, p) })
    private fun sort(l: List<Z>) = l.sortedWith { a, b -> Rel.cmp(b.r.version, a.r.version).takeIf { it != 0 } ?: (fits(b.r) - fits(a.r)).takeIf { it != 0 } ?: b.x.release.compareTo(a.x.release) }
    suspend fun readmes(cid: String, p: String) = chan(cid).filter { it.r.type.equals("readme", true) && it.x.sd.isNotEmpty() && same(it, p) }.sortedByDescending { it.x.release }
    suspend fun sources(cid: String, p: String) = chan(cid).filter { it.r.type.equals("source", true) && it.x.sd.isNotEmpty() && same(it, p) }.sortedByDescending { it.x.release }

    /** Zählt dieser Eintrag als Projekt? READMEs allein nicht. */
    fun shows(z: Z) = z.r.type.isEmpty() || z.r.type.equals("source", true)

    /** Neueste fertige Version, eine Vorabversion nur, wenn es nichts anderes gibt */
    fun top(l: List<Z>): Z = l.filter { !it.r.gone }.ifEmpty { l }.let { a -> a.firstOrNull { !it.pre } ?: a[0] }

    private val cpu = if (Build.SUPPORTED_ABIS.any { "arm64" in it }) "arm64" else if (Build.SUPPORTED_ABIS.any { "x86_64" in it }) "x86-64" else ""

    /** Passt eine Datei zu diesem Handy? 0: nein */
    fun fits(r: Rel): Int = if (!r.os.equals("android", true)) 0 else if (r.cpu.isEmpty()) 2 else if (r.cpu.equals(cpu, true)) 3 else if (cpu.isNotEmpty()) 0 else 1
    fun sys(r: Rel) = listOf(r.os, r.cpu).filter { it.isNotEmpty() }.joinToString(" · ")

    /** Neuere Version zu einer geladenen Datei: gleiches Projekt, gleicher Kanal, gleiches System. Zweites: Diese hier ist zurückgezogen. */
    suspend fun newer(cid: String, claim: String): Pair<Z?, Rel?>? = try {
        val all = chan(cid, 1_800_000)
        val me = all.firstOrNull { it.x.claim == claim }
        if (me == null || me.r.type.isNotEmpty()) null else {
            val l = all.filter { it.r.type.isEmpty() && !it.r.gone && same(it, me.r.project) && it.r.os == me.r.os && it.r.cpu == me.r.cpu && Rel.cmp(it.r.version, me.r.version) > 0 && (me.pre || !it.pre) }
            sort(l).firstOrNull() to me.r.takeIf { it.gone }
        }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        null
    }

    // ---- Texte ----

    private val texts = HashMap<String, String>()
    private val DATA = Regex("^( {0,3}\\[[^\\]\\n]{1,100}\\]:[ \\t]*)data:image/(png|jpeg|webp|gif);base64,([A-Za-z0-9+/=]+)[ \\t]*$", RegexOption.MULTILINE)

    /** README eines Eintrags. Bilder, die darin stecken, liegen danach als Dateien im Zwischenspeicher. */
    suspend fun text(c: Context, x: Item): String {
        texts[x.sd]?.let { return it }
        val f = Files.get(c, x, 8L shl 20)
        val t = withContext(Dispatchers.IO) { pics(c, f.readText(), x.sd.take(16)) }
        if (texts.size > 6) texts.clear()
        texts[x.sd] = t
        return t
    }

    private fun pics(c: Context, s: String, id: String): String {
        var n = 0
        return DATA.replace(s) { m ->
            val f = File(Files.dir(c), "rm-$id-${n++}." + m.groupValues[2])
            try {
                if (!f.exists()) f.writeBytes(Base64.decode(m.groupValues[3], Base64.DEFAULT))
                m.groupValues[1] + "file:" + f.path
            } catch (e: Exception) {
                ""
            }
        }
    }

    /** Die Bilder einer README, für den Streifen oben */
    fun shots(t: String): List<String> = Regex("^ {0,3}\\[[^\\]\\n]{1,100}\\]:[ \\t]*file:(\\S+)$", RegexOption.MULTILINE).findAll(t).map { it.groupValues[1] }.take(8).toList()

    /** Wie viele Nodes melden diese Datei? */
    suspend fun held(sd: String): Int {
        val j = Api.get("/api/holders?sd=$sd")
        if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
        return j.optInt("n")
    }

    fun heldText(n: Int): String = if (n == 0) tr("Kein Node meldet diese Datei. Server wie die von Odysee können sie trotzdem haben.")
    else "$n " + tr(if (n == 1) "Node bietet diese Datei an" else "Nodes bieten diese Datei an") + if (n < 2) ". " + tr("Hilf mit und behalte sie auf deinem Node.") else ""
}

/** Projekte, denen du folgst, und die Warteschlange zum Sichern ganzer Projekte. Beides liegt auf dem Node. */
object Pro {
    class P(val cid: String, val project: String, val channel: String, val seen: String)

    var items by mutableStateOf<List<P>>(emptyList())
        private set
    var left by mutableIntStateOf(0)
        private set
    var current by mutableStateOf("")
        private set
    var note by mutableStateOf("")
        private set
    var failed by mutableIntStateOf(0)
        private set

    /** Wie viele haben eine neue Version? */
    var fresh by mutableIntStateOf(0)
        private set
    private var last = 0L

    suspend fun call(path: String = "", body: String = "") {
        val j = if (path.isEmpty()) Api.get("/api/projects") else Api.post("/api/projects/$path", body)
        if (!j.optBoolean("ok")) throw Failed(j.optString("error").ifEmpty { "Fehler" })
        items = j.list("items").map { P(it.optString("cid"), it.optString("project"), it.optString("channel"), it.optString("seen")) }
        left = j.optInt("left")
        current = j.optString("current")
        note = j.optString("note")
        failed = j.optInt("failed")
    }

    fun find(cid: String, p: String) = items.firstOrNull { it.cid == cid && Rel.key(it.project) == Rel.key(p) }
    suspend fun put(cid: String, p: String, cn: String, v: String) = call("add?cid=$cid&project=" + Api.enc(p) + "&channel=" + Api.enc(cn) + "&seen=" + Api.enc(v))
    suspend fun drop(cid: String, p: String) = call("del?cid=$cid&project=" + Api.enc(p))

    /** Zahl am Reiter „Projekte“, höchstens alle 30 Minuten neu */
    fun count(force: Boolean = false) {
        val now = System.currentTimeMillis()
        if (!force && now - last < 1_800_000) return
        last = now
        work {
            if (!force) call()
            var n = 0
            for (i in items) try {
                val l = Soft.list(i.cid, i.project)
                if (l.isNotEmpty() && Rel.cmp(Soft.top(l).r.version, i.seen.ifEmpty { "0" }) > 0) n++
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
            fresh = n
        }
    }
}

/** Sammlungen: Listen von Dateien, liegen nur auf diesem Handy und lassen sich als Links teilen. */
object Coll {
    var all by mutableStateOf<Map<String, List<Item>>>(emptyMap())
        private set
    val count: Int get() = all.values.sumOf { it.size }
    private var read = false

    fun load() {
        if (read) return
        read = true
        try {
            val j = JSONObject(Store.get("pccol").ifEmpty { "{}" })
            all = j.keys().asSequence().associateWith { k -> j.list(k).map { Item.of(it, it.optString("ch")) } }
        } catch (e: Exception) {
        }
    }

    private fun save(m: Map<String, List<Item>>) {
        all = m
        val j = JSONObject()
        m.forEach { (k, l) -> j.put(k, org.json.JSONArray().also { a -> l.forEach { x -> a.put(x.copy(desc = "").json().put("file_name", x.file).put("ch", x.channel).put("tags", org.json.JSONArray(x.tags.take(5))).put("amount", x.amount).put("effective_amount", x.amount + x.support)) } }) }
        Store.put("pccol", j.toString())
    }

    fun add(name: String, x: Item): Boolean {
        load()
        val n = name.trim().take(40)
        if (n.isEmpty() || x.claim.isEmpty()) return false
        val l = all[n].orEmpty()
        if (l.none { it.claim == x.claim }) save(all + (n to (l + x).takeLast(500)))
        return true
    }

    fun remove(name: String, x: Item) {
        val l = all[name].orEmpty().filter { it.claim != x.claim }
        save(if (l.isEmpty()) all - name else all + (name to l))
    }

    fun drop(name: String) = save(all - name)
    fun links(name: String) = "# $name\n" + all[name].orEmpty().filter { it.name.isNotEmpty() && it.claim.isNotEmpty() }.joinToString("\n") { "lbry://" + it.name + "#" + it.claim }

    /** Kopierte Links einlesen. „# Name“ beginnt eine neue Sammlung. */
    suspend fun take(t: String, tell: (Int) -> Unit): Int {
        var name = tr("Importiert")
        var n = 0
        for (s in t.lines().map { it.trim() }.filter { it.isNotEmpty() }.take(60)) {
            if (s[0] == '#') {
                name = s.trimStart('#').trim().take(40).ifEmpty { name }
                continue
            }
            if (!s.startsWith("lbry://", true)) continue
            tell(n + 1)
            try {
                val x = Item.list(Api.get("/api/resolve?u=" + Api.enc(s)).optJSONArray("items")).firstOrNull()
                if (x != null && x.claim.isNotEmpty() && x.kind != "channel" && add(name, x)) n++
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
            }
        }
        return n
    }
}

/** Ist eine Datei echt? Der Node rechnet die Prüfsumme der ganzen Datei nach. */
class Genuine(val x: Item, val r: Rel?) {
    var text by mutableStateOf("")
        private set

    /** 1: Original, -1: passt nicht, 0: offen */
    var good by mutableIntStateOf(0)
        private set
    var sha by mutableStateOf("")
        private set
    var extra by mutableStateOf("")
        private set

    /** Die Summe in der Beschreibung ist eine andere */
    var differs by mutableStateOf(false)
        private set
    var busy by mutableStateOf(false)
        private set
    var bad by mutableStateOf("")
        private set

    fun run(here: Boolean) {
        if (busy) return
        busy = true
        bad = ""
        good = 0
        sha = ""
        extra = ""
        work {
            try {
                if (!here) {
                    text = tr("Wird erst ganz auf den Node geladen") + " …"
                    FileSheet.full(x) { text = it }
                }
                while (true) {
                    val j = Api.post("/api/filehash?sd=" + x.sd)
                    if (!j.optBoolean("ok") || j.optString("error").isNotEmpty()) throw Failed(tr("Prüfung nicht möglich") + ": " + tr(j.optString("error")))
                    if (j.optBoolean("running")) {
                        text = tr("Prüfe") + " … " + if (j.optLong("total") > 0) "${100 * j.optLong("done") / j.optLong("total")} %" else ""
                        delay(700)
                        continue
                    }
                    val ok = x.hash.isNotEmpty() && x.hash == j.optString("sha384")
                    if (ok && x.sig == 1 && x.channel.isNotEmpty()) {
                        good = 1
                        text = "✓ " + tr("Original von") + " @" + x.channel
                        extra = tr("Genau diese Datei hat der Kanal veröffentlicht. Ob das Programm harmlos ist, sagt das nicht.")
                    } else if (x.hash.isEmpty()) text = tr("Dieser Eintrag enthält keine Prüfsumme der ganzen Datei. Die einzelnen Teile wurden beim Laden geprüft.")
                    else if (!ok) {
                        good = -1
                        text = "✕ " + tr("Die Datei passt nicht zur Prüfsumme im Eintrag. Nicht verwenden.")
                    } else text = tr(if (x.channelId.isNotEmpty()) "Die Datei passt zum Eintrag. Die Unterschrift des Kanals konnte der Node nicht prüfen." else "Die Datei passt zum Eintrag. Er ist anonym, es steht kein Kanal dahinter.")
                    sha = j.optString("sha256")
                    differs = !r?.sha.isNullOrEmpty() && r!!.sha != sha
                    break
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                text = ""
                bad = if (e.message == "timeout") tr("Das dauert zu lange. Es fehlen wohl Peers. Versuche es später noch einmal.") else if (e is Failed) e.message!! else if (e is IOException) tr("Prüfung nicht möglich") else tr("nicht erreichbar")
            } finally {
                busy = false
            }
        }
    }
}

/** „Selbst geprüft“: Kanäle bestätigen im Feed, dass sie dieselbe Datei haben. Gezählt wird je Kanal einmal, der Herausgeber zählt nicht. */
class Vouch(val x: Item, val sha: String) {
    class C(val sha: String, val how: String, val ch: String, val name: String)

    var all by mutableStateOf<List<C>?>(null)
        private set

    suspend fun pull() {
        val j = Api.get("/api/feed?all=1&vid=${x.claim}&limit=100")
        all = (j.list("posts").ifEmpty { j.list("items") }).mapNotNull { v ->
            val p = v.optJSONObject("post") ?: v
            val t = p.optString("t").ifEmpty { p.optString("text") }
            val h = SHA.find(t)?.groupValues?.get(1)?.lowercase()
            val how = CHECK.find(t)?.groupValues?.get(1)
            if (h == null || how !in HOW) null else C(h, how!!, p.optString("ch"), p.optString("name"))
        }.filter { it.ch != x.channelId }.distinctBy { it.ch }
    }

    companion object {
        val HOW = mapOf("same-as-developer" to "Gleiche Datei wie beim Entwickler", "built-from-source" to "Selbst gebaut, gleiche Prüfsumme")
        private val SHA = Regex("(?im)^SHA-256: ([0-9a-f]{64})$")
        private val CHECK = Regex("(?im)^Check: ([a-z-]+)$")
    }
}

/** KI-Dateien: was der Name über Format, Größe und Quantisierung verrät */
class AiInfo(x: Item) {
    private val n = x.file.ifEmpty { x.name }
    private val e = FileSheet.ext(x)
    private val f = AIF[e] ?: if ("tokenizer" in n.lowercase()) "Tokenizer" to "gehört zu einem Modell" else null
    val form = f?.first.orEmpty()
    val use = f?.second.orEmpty()
    val params = Regex("(?:^|[^a-z0-9])(\\d+x)?(\\d+(?:[.,]\\d+)?)\\s?([bm])(?![a-z0-9])", RegexOption.IGNORE_CASE).find(n)?.let { it.groupValues[1] + it.groupValues[2] + it.groupValues[3].uppercase() }.orEmpty()
    val quant = Regex("(?:^|[^a-z0-9])((?:IQ|Q)\\d(?:_[A-Z0-9]+){0,2}|F16|F32|BF16|FP16|FP8|INT8|INT4|AWQ|GPTQ)(?![a-z0-9])", RegexOption.IGNORE_CASE).find(n)?.groupValues?.get(1)?.uppercase().orEmpty()
    val mem = if (x.size > 0 && e in setOf("gguf", "ggml", "safetensors", "onnx", "pt", "pth", "ckpt", "bin")) Fmt.size(Math.round(x.size * 1.15)) else ""
    val pickle = e in setOf("ckpt", "pt", "pth", "pkl", "pickle", "joblib", "h5", "hdf5", "keras") || e == "bin" && "pytorch_model" in n.lowercase()
    val safe = e == "safetensors" || e == "gguf"

    companion object {
        private val RX = Regex("\\.(gguf|ggml|ggla|safetensors|ckpt|pt|pth|onnx|tflite|mlmodel|pkl|pickle|joblib|h5|hdf5|keras|npz|npy|llamafile|engine|nemo|pb|parquet|arrow|jsonl|ipynb)$|(^|[\\\\/])(pytorch_model[^\\\\/]*\\.bin|tokenizer\\.(json|model))$", RegexOption.IGNORE_CASE)
        fun of(x: Item): AiInfo? = if (RX.containsMatchIn(x.file.ifEmpty { x.name })) AiInfo(x) else null
        private val AIF = mapOf(
            "gguf" to ("GGUF" to "läuft mit llama.cpp, Ollama, LM Studio, KoboldCpp"), "ggml" to ("GGML (alt)" to "altes Format, neuere Programme erwarten GGUF"), "ggla" to ("GGLA (LoRA für llama.cpp)" to ""),
            "safetensors" to ("Safetensors" to "für Transformers, ComfyUI, Automatic1111, Kohya"), "onnx" to ("ONNX" to "läuft mit ONNX Runtime auf vielen Geräten"), "tflite" to ("TensorFlow Lite" to "für Handy und kleine Geräte"),
            "ckpt" to ("Checkpoint (Pickle)" to ""), "pt" to ("PyTorch (Pickle)" to ""), "pth" to ("PyTorch (Pickle)" to ""), "bin" to ("PyTorch-Gewichte (Pickle)" to ""), "pkl" to ("Python-Pickle" to ""), "pickle" to ("Python-Pickle" to ""),
            "joblib" to ("Joblib (Pickle)" to ""), "h5" to ("Keras/HDF5" to ""), "hdf5" to ("Keras/HDF5" to ""), "keras" to ("Keras" to ""), "llamafile" to ("Llamafile (ausführbar)" to "enthält ein Programm: nur starten, wenn du dem Kanal vertraust"),
            "mlmodel" to ("Core ML" to "für Apple-Geräte"), "engine" to ("TensorRT-Engine" to "läuft nur auf der GPU, für die sie gebaut wurde"), "nemo" to ("NVIDIA NeMo" to ""), "pb" to ("TensorFlow" to ""),
            "parquet" to ("Datensatz (Parquet)" to "lesbar mit pandas, DuckDB, Hugging Face datasets"), "arrow" to ("Datensatz (Arrow)" to ""), "jsonl" to ("Datensatz (JSON Lines)" to "eine Zeile pro Beispiel"),
            "ipynb" to ("Jupyter-Notebook" to "enthält Code, der erst läuft, wenn du ihn selbst startest"), "npz" to ("NumPy-Archiv" to ""), "npy" to ("NumPy-Array" to ""),
        )
    }
}
