package org.lbrynode.droid

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

/** Videos, bei denen „Laden“ angetippt wurde, und alles Angehaltene: wie weit sie sind und wann sie fertig sind. Die Zahlen kommen mit den Aufträgen aus /api/status. */
object Loads {
    /** `pct`: 0 bis 99, solange es lädt oder angehalten ist. `bad`: nicht alles bekommen */
    data class S(val pct: Int, val end: Boolean = false, val bad: Boolean = false, val hold: Boolean = false) {
        val busy get() = !end && !bad && !hold
    }

    val of = mutableStateMapOf<String, S>()

    /** Was gerade lädt und was angehalten ist, egal wer es angestoßen hat: für die Bibliothek */
    var run by mutableStateOf<Set<String>>(emptySet())
        private set
    var held by mutableStateOf<Set<String>>(emptySet())
        private set
    private val sent = HashSet<String>()
    private var job: Job? = null

    /** Die Wörter gibt es im Englischen schon in anderer Bedeutung, deshalb stehen sie hier */
    val stop get() = if (german) "Anhalten" else "Pause"
    val on get() = if (german) "Fortsetzen" else "Resume"

    private fun put(sd: String, s: S) {
        if (of[sd] != s) of[sd] = s
    }

    private fun pct(j: JSONObject): Int = j.optInt("total").let { n -> if (n > 0) (100L * j.optInt("have") / n).toInt().coerceAtMost(99) else 0 }

    /** Die Aufträge aus /api/status */
    fun seen(l: JSONArray?): Map<String, JSONObject> {
        val now = if (l == null) emptyMap() else (0 until l.length()).map { l.getJSONObject(it) }.associateBy { it.optString("hash") }
        run = now.filterValues { it.optBoolean("running") }.keys
        held = now.filterValues { it.optString("state") == "angehalten" }.keys
        for (sd in held) if (sd !in sent) put(sd, S(pct(now.getValue(sd)), hold = true))
        // Anderswo fortgesetzt oder gelöscht
        for (sd in of.filterValues { it.hold }.keys.toList()) if (sd !in held && sd !in sent) {
            if (sd in run) {
                put(sd, S(pct(now.getValue(sd))))
                watch()
            } else of.remove(sd)
        }
        return now
    }

    /** Gleich nachsehen, statt auf die nächste Runde zu warten */
    suspend fun look() {
        seen(Api.get("/api/status", 4_000).optJSONArray("jobs"))
        Lib.fresh()
    }

    /** Anhalten: Was da ist, bleibt liegen, „Fortsetzen“ macht an derselben Stelle weiter. */
    fun pause(sd: String) {
        if (!sent.add(sd)) return
        val old = of[sd]
        of[sd] = S(old?.pct ?: Lib.all.firstOrNull { it.sd == sd }?.pct ?: 0, hold = true)
        Store.scope.launch {
            try {
                // Nein heißt: Es ist in diesem Augenblick fertig geworden
                if (!Api.post("/api/pause/$sd").optBoolean("ok")) of.remove(sd)
                sent -= sd
                look()
            } catch (e: Exception) {
                sent -= sd
                if (old != null) of[sd] = old else of.remove(sd)
                Store.say("Node nicht erreichbar")
            }
        }
    }

    /** Alles, was lädt, oder alles Angehaltene */
    fun all(go: Boolean) = work {
        if (go) held.toList().forEach { Api.post("/api/get/$it") } else Api.post("/api/pause/all")
        look()
    }

    fun go(x: Item) {
        Lib.know(x)
        of[x.sd] = S(of[x.sd]?.pct ?: 0)
        sent += x.sd
        Store.scope.launch {
            val e = try {
                val j = Api.post("/api/get/" + x.sd)
                if (j.optBoolean("ok")) "" else j.optString("error", "Fehler")
            } catch (e: Exception) {
                "Node nicht erreichbar"
            }
            sent -= x.sd
            if (e.isEmpty()) watch() else fail(x.sd, e)
        }
    }

    /** Fragt nach, solange etwas lädt und die App zu sehen ist. */
    private fun watch() {
        if (job?.isActive == true) return
        job = Store.scope.launch {
            val gone = HashMap<String, Int>()
            while (of.values.any { it.busy }) {
                delay(1_200)
                if (!Store.visible) continue
                val l = try {
                    Api.get("/api/status", 4_000).optJSONArray("jobs")
                } catch (e: Exception) {
                    null
                } ?: continue
                val now = seen(l)
                for (sd in of.filterValues { it.busy }.keys.toList()) {
                    val j = now[sd]
                    if (sd in sent) continue
                    if (j == null) {
                        // gelöscht, oder der Node hat neu gestartet
                        gone[sd] = (gone[sd] ?: 0) + 1
                        if (gone[sd] == 3) of.remove(sd)
                    } else if (j.optBoolean("running")) put(sd, S(pct(j)))
                    else if (j.optString("state") == "fertig") {
                        of[sd] = S(100, end = true)
                        Lib.fresh()
                    }
                    else fail(sd, j.optString("state"))
                }
            }
        }
    }

    private fun fail(sd: String, why: String) {
        of[sd] = S(0, bad = true)
        val m = Regex("^unvollständig: (\\d+) von (\\d+)").find(why)
        Store.say(
            if (m != null) tr("Ein Teil des Videos ist gerade nirgends zu finden") + " (${m.groupValues[1]} / ${m.groupValues[2]})."
            else if (Regex("^Fehler: |^keine Peers|^SD-Blob").containsMatchIn(why) && !Regex("(?i)speicher|space|denied").containsMatchIn(why)) "Gerade bietet niemand dieses Video an. Versuch es später noch einmal."
            else why.removePrefix("Fehler: "),
        )
    }
}

/** Ring, der sich mit dem Download füllt. Bei 0 dreht er sich in Schritten, das kostet weniger als eine laufende Animation. In der Mitte steht, was Antippen tut: anhalten oder, bei `hold`, weiterladen. */
@Composable
fun LoadRing(pct: Int, size: Dp, c: Color, modifier: Modifier = Modifier, hold: Boolean = false) {
    val part by animateFloatAsState(pct / 100f, tween(1_000, easing = LinearEasing), label = "geladen")
    var turn by remember { mutableFloatStateOf(0f) }
    val turns = pct == 0 && !hold
    if (turns) LaunchedEffect(Unit) {
        while (true) {
            delay(80)
            turn = (turn + 30f) % 360f
        }
    }
    Canvas(modifier.size(size)) {
        val w = 1.8.dp.toPx()
        val at = Offset(w / 2, w / 2)
        val s = Size(this.size.width - w, this.size.height - w)
        drawArc(c.copy(alpha = .22f), 0f, 360f, false, at, s, style = Stroke(w))
        drawArc(c, if (turns) turn - 90f else -90f, if (turns) 100f else 360f * part, false, at, s, style = Stroke(w, cap = StrokeCap.Round))
        val line = { x: Float, y: Float, u: Float, v: Float -> drawLine(c, Offset(x * this.size.width, y * this.size.height), Offset(u * this.size.width, v * this.size.height), w, StrokeCap.Round) }
        if (hold) {
            line(.5f, .33f, .5f, .67f)
            line(.37f, .55f, .5f, .67f)
            line(.63f, .55f, .5f, .67f)
        } else {
            line(.41f, .38f, .41f, .62f)
            line(.59f, .38f, .59f, .62f)
        }
    }
}
