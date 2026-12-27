package org.lbrynode.droid

import android.content.Context
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp

/** Rückfrage vor dem Laden oder Abspielen, je nach Einstellung. */
object LoadAsk {
    class Q(val title: String, val text: String, val yes: String, val never: Boolean, val act: () -> Unit)

    var now by mutableStateOf<Q?>(null)

    private fun size(x: Item) = if (x.size > 0) " (" + sz(x.size) + ")" else ""

    /** Laden auf den Node: Abos immer direkt, sonst mit Frage. Über der eingestellten Größe wird immer gefragt. */
    fun load(x: Item, go: () -> Unit) {
        var skip = Prefs.get("askload") == "0" || Subs.all.any { it.id == x.channelId }
        val mb = Prefs.get("askmax").toDoubleOrNull() ?: 0.0
        if (mb > 0 && x.size > mb * 1048576) skip = false
        if (skip) return go()
        now = Q(
            x.head, if (german) "Das Video wird auf deinen Node geladen${size(x)} und dort auch für andere angeboten. Das belegt Speicher." else "The video is loaded onto your node${size(x)} and offered to others there. This uses storage.",
            "Laden", true, go,
        )
    }

    /** Antippen: Liefert true, wenn erst gefragt wird. */
    fun watch(x: Item, go: () -> Unit): Boolean {
        if (Prefs.get("askwatch") != "1" || x.local) return false
        now = Q(
            x.head, if (german) "Das Video wird abgespielt${size(x)} und dabei auf deinen Node geladen." else "The video is played${size(x)} and loaded onto your node while playing.",
            "Abspielen", false, go,
        )
        return true
    }
}

@Composable
fun LoadDialog(q: LoadAsk.Q) {
    val p = pal
    val r = RoundedCornerShape(16.dp)
    var never by remember(q) { mutableStateOf(false) }
    BackHandler { LoadAsk.now = null }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { LoadAsk.now = null }.padding(20.dp), Alignment.Center) {
        Column(Modifier.widthIn(max = 420.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.padding(18.dp, 18.dp, 18.dp, 8.dp)) {
            T(q.title, 15f, 600, lh = 20f, max = 3, raw = true)
            Hint(q.text, Modifier.padding(top = 8.dp), raw = true)
            if (q.never) Tick(never, "Nicht mehr fragen", Modifier.padding(top = 6.dp), 13.5f) { never = it }
            Row(Modifier.fillMaxWidth().padding(top = 4.dp)) {
                Btn(q.yes, main = true) {
                    if (never) Prefs.set("askload", "0")
                    LoadAsk.now = null
                    q.act()
                }
                Btn("Abbrechen", Modifier.padding(start = 10.dp)) { LoadAsk.now = null }
            }
        }
    }
}

/** Spürbares Zeichen, solange ein Video lädt. Nur, wenn es eingeschaltet ist. */
object Buzz {
    private fun v(c: Context): Vibrator? = c.applicationContext.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator

    @Suppress("DEPRECATION")
    private fun run(c: Context, p: LongArray, again: Boolean) {
        val v = v(c) ?: return
        try {
            if (Build.VERSION.SDK_INT >= 26) v.vibrate(VibrationEffect.createWaveform(p, if (again) 0 else -1)) else v.vibrate(p, if (again) 0 else -1)
        } catch (e: Exception) {
        }
    }

    private var on = false

    fun once(c: Context, ms: Long) = run(c, longArrayOf(0, ms), false)

    fun loading(c: Context, b: Boolean) {
        val want = b && Prefs.on("vib", false)
        if (want == on) return
        on = want
        if (want) run(c, longArrayOf(0, 70, 50, 70, 230), true) else try {
            v(c)?.cancel()
        } catch (e: Exception) {
        }
    }
}

/** Kleine Videos schon laden, wenn der Finger auf der Kachel verweilt: bis 120 MB, höchstens sechs in der Stunde, nicht im Mobilnetz. */
object Early {
    private val done = HashSet<String>()
    private val at = ArrayDeque<Long>()

    fun go(x: Item) {
        if (!Prefs.on("prefetch") || Prefs.get("askwatch") == "1" || Store.hold() || x.local || x.sd.isEmpty() || x.size !in 1..120L * 1024 * 1024) return
        val now = System.currentTimeMillis()
        while (at.isNotEmpty() && now - at.first() > 3_600_000) at.removeFirst()
        if (at.size >= 6 || !done.add(x.sd)) return
        at.addLast(now)
        Lib.know(x)
        work { Api.post("/api/get/" + x.sd + "?watch=pre") }
    }
}

fun Modifier.early(x: Item): Modifier = pointerInput(x.sd) {
    awaitEachGesture {
        awaitFirstDown(false)
        // Losgelassen oder weitergescrollt: dann nicht
        val out = withTimeoutOrNull(300) {
            waitForUpOrCancellation()
            true
        }
        if (out == null) Early.go(x)
    }
}

/** Ruft f auf, sobald ein Eingabefeld verlassen wird. */
fun Modifier.leave(f: () -> Unit): Modifier = composed {
    var had by remember { mutableStateOf(false) }
    onFocusChanged {
        if (had && !it.isFocused) f()
        had = it.isFocused
    }
}
