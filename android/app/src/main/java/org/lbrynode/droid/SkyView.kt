package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.sin

/** Takt der Anzeige: „Alle“ flüssig, „Sparsam“ viermal je Sekunde, „Aus“ steht. Bei verdeckter App läuft nichts. */
@Composable
private fun clock(big: Boolean): Long {
    var t by remember { mutableLongStateOf(System.currentTimeMillis()) }
    val a = Prefs.anim
    LaunchedEffect(a, big) {
        while (true) {
            delay(if (a == "voll") 40 else if (big) 80 else if (a == "dezent") 250 else 1_000)
            if (Store.visible) t = System.currentTimeMillis()
        }
    }
    return t
}

@Composable
private fun SkyCanvas(modifier: Modifier, big: Boolean) {
    val ctx = LocalContext.current
    val dark = pal.dark
    remember { Sky.load(ctx); 0 }
    val t = clock(big)
    Canvas(modifier) {
        Sky.turn
        drawIntoCanvas {
            val c = it.nativeCanvas
            c.save()
            c.scale(density, density)
            Sky.draw(c, size.width / density, size.height / density, big, t, dark)
            c.restore()
        }
    }
}

@Composable
fun SkyMini(modifier: Modifier) {
    Poll(5_000) { if (!Sky.open) Sky.pull() }
    if (!Sky.open) SkyCanvas(modifier, false) else Box(modifier)
}

/** Großes Bild des Netzes: drehen, vergrößern, Punkte antippen. */
@Composable
fun SkyDialog() {
    if (!Sky.open) return
    val p = pal
    val r = RoundedCornerShape(18.dp)
    var word by remember { mutableStateOf("") }
    val close = {
        Sky.open = false
        Sky.sel = null
        Sky.zoom = 1f
        Sky.free()
    }
    BackHandler { close() }
    DisposableEffect(Unit) { onDispose { Sky.drag = false } }
    Poll(1_500) { Sky.pull() }
    Box(Modifier.fillMaxSize().background(Color(0xb3000000)).tap { close() }.padding(14.dp), Alignment.Center) {
        Column(
            Modifier.widthIn(max = 460.dp).fillMaxWidth().clip(r).background(p.card).border(1.dp, p.bd, r).tap { }.verticalScroll(rememberScrollState()).padding(14.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            T("Das Netz", 16f, 600, modifier = Modifier.padding(bottom = 8.dp))
            SkyCanvas(
                Modifier.fillMaxWidth().aspectRatio(1f).pointerInput(Unit) {
                    awaitEachGesture {
                        val d = awaitFirstDown()
                        val t0 = System.currentTimeMillis()
                        var far = 0f
                        var many = false
                        Sky.drag = true
                        do {
                            val e = awaitPointerEvent()
                            if (e.changes.size > 1) many = true
                            val z = e.calculateZoom()
                            val m = e.calculatePan() / density
                            far += hypot(m.x, m.y)
                            if (many || far > 6) {
                                if (Sky.view == "map") {
                                    Sky.mz = (Sky.mz * z).coerceIn(1f, 14f)
                                    val s = (size.width / density - 8) / 360 * Sky.mz
                                    Sky.mlo = (Sky.mlo - m.x / s).coerceIn(-180f, 180f)
                                    Sky.mla = (Sky.mla + m.y / s).coerceIn(-70f, 80f)
                                } else if (Sky.view == "globe") {
                                    Sky.zoom = (Sky.zoom * z).coerceIn(1f, 10f)
                                    Sky.lam -= m.x * .008f / Sky.zoom
                                    Sky.phi = (Sky.phi + m.y * .006f / Sky.zoom).coerceIn(-1.2f, 1.2f)
                                }
                                if (Sky.view in setOf("map", "globe")) e.changes.forEach { if (it.positionChanged()) it.consume() }
                            }
                        } while (e.changes.any { it.pressed })
                        Sky.drag = false
                        if (!many && far <= 6 && System.currentTimeMillis() - t0 < 450) {
                            Sky.touch(d.position.x / density, d.position.y / density)
                            word = Sky.say()
                        }
                    }
                }, true,
            )
            Row(Modifier.padding(top = 10.dp).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
                Sky.VIEWS.filter { Sky.geo || it.first !in setOf("globe", "map", "flow") }.forEach { (k, n) ->
                    val on = k == Sky.view
                    T(n, 13f, 500, if (on) p.ac else p.mut, Modifier.clip(CircleShape).border(1.dp, if (on) p.ac else p.bd, CircleShape).tap { Prefs.set("ringview", k); Sky.sel = null; word = "" }.padding(12.dp, 7.dp))
                }
            }
            Sky.turn
            val n = Sky.nodes.size
            val l = ArrayList<String>()
            l += (if (Sky.net > 0) (if (german) "ca. ${nf(Sky.net)} aktive Nodes im Netz (geschätzt), " else "about ${nf(Sky.net)} active nodes in the network (estimated), ") else "") +
                if (german) "$n davon kennt dein Node direkt." else "your node knows $n of them directly."
            if (Sky.geo && Sky.view != "ring") l += if (german) "Orte auf ca. 25 km gerundet, keine IPs. IP-Ortung: DB-IP.com (CC BY 4.0)." else "Places rounded to about 25 km, no IPs. IP location: DB-IP.com (CC BY 4.0)."
            Sky.last?.let { (a, b) -> l += if (german) "Letzte Suche: $a Schritte, vor ${maxOf(1L, b / 1000)} s." else "Last search: $a steps, ${maxOf(1L, b / 1000)} s ago." }
            T(l.joinToString(" "), 12.5f, 400, p.mut, Modifier.padding(top = 10.dp), lh = 18f, raw = true, align = TextAlign.Center)
            T(word.ifEmpty { tr(HINT[Sky.view] ?: "") }, 12.5f, 400, if (word.isEmpty()) p.mut else p.fg, Modifier.padding(top = 8.dp), lh = 18f, raw = true, align = TextAlign.Center)
            if (Sky.g.isNotEmpty()) T(tr("Deine Kontakte nach Region") + ": " + Sky.regions().joinToString(" · ") { tr(it.first) + " " + it.second }, 12.5f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 18f, raw = true, align = TextAlign.Center)
            Row(Modifier.fillMaxWidth().padding(top = 6.dp), horizontalArrangement = Arrangement.Center) {
                Btn("Netzwerk ›") { close(); openArea("netz") }
                Btn("Schließen") { close() }
            }
        }
    }
}

private val HINT = mapOf(
    "ring" to "Tippe auf einen Punkt für Details.", "map" to "Tippe auf einen Punkt für Details. Zoomen mit zwei Fingern, Ziehen verschiebt.",
    "radar" to "Mitte = dein Node. Abstand = Entfernung, Richtung = Himmelsrichtung. Tippe auf einen Punkt für Details.", "stars" to "Jeder Stern ist ein Kontakt, Linien verbinden Nachbarn. Tippe auf einen Stern für Details.",
    "flow" to "Die Breite zeigt die Anzahl der Kontakte je Region. Tippe auf eine Region für Details.", "globe" to "Tippe auf einen Punkt für Details. Zoomen mit zwei Fingern, Ziehen dreht.",
)
