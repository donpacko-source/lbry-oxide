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

/** Videos, bei denen „Laden“ angetippt wurde: wie weit sie sind und wann sie fertig sind. Die Zahlen kommen mit den Aufträgen aus /api/status. */
object Loads {
    /** `pct`: 0 bis 99, solange es lädt. `bad`: nicht alles bekommen */
    class S(val pct: Int, val end: Boolean = false, val bad: Boolean = false) {
        val busy get() = !end && !bad
    }

    val of = mutableStateMapOf<String, S>()
    private val sent = HashSet<String>()
    private var job: Job? = null

    fun go(x: Item) {
        Lib.know(x)
        of[x.sd] = S(0)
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
                val now = (0 until l.length()).map { l.getJSONObject(it) }.associateBy { it.optString("hash") }
                for (sd in of.filterValues { it.busy }.keys.toList()) {
                    val j = now[sd]
                    val n = j?.optInt("total") ?: 0
                    if (sd in sent) continue
                    if (j == null) {
                        // gelöscht, oder der Node hat neu gestartet
                        gone[sd] = (gone[sd] ?: 0) + 1
                        if (gone[sd] == 3) of.remove(sd)
                    } else if (j.optBoolean("running")) of[sd] = S(if (n > 0) (100L * j.optInt("have") / n).toInt().coerceAtMost(99) else 0)
                    else if (j.optString("state") == "fertig") of[sd] = S(100, end = true)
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

/** Ring, der sich mit dem Download füllt. Bei 0 dreht er sich in Schritten, das kostet weniger als eine laufende Animation. */
@Composable
fun LoadRing(pct: Int, size: Dp, c: Color, modifier: Modifier = Modifier) {
    val part by animateFloatAsState(pct / 100f, tween(1_000, easing = LinearEasing), label = "geladen")
    var turn by remember { mutableFloatStateOf(0f) }
    if (pct == 0) LaunchedEffect(Unit) {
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
        drawArc(c, if (pct == 0) turn - 90f else -90f, if (pct == 0) 100f else 360f * part, false, at, s, style = Stroke(w, cap = StrokeCap.Round))
    }
}
