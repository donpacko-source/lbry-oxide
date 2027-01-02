package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.unit.dp

class Entry(val key: String, val name: String, val icon: List<String>)

private fun ring(x: Float, y: Float, r: Float) = "M${x - r} ${y}a$r $r 0 1 0 ${2 * r} 0a$r $r 0 1 0 ${-2 * r} 0z"

/** Dieselben Einträge in derselben Reihenfolge wie in der Seitenleiste der Webseite. */
val MENU = listOf(
    "Ansehen" to listOf(
        Entry("abos", "Start", Icons.start),
        Entry("shorts", "Shorts", Icons.shorts),
        Entry("feed", "Feed", Icons.feed),
        Entry("subs", "Abos", listOf("M4 6h16M4 12h16M4 18h10")),
        Entry("lists", "Listen", listOf("M4 6h11M4 11h11M4 16h7", "M17.5 7v8M14 11.5l3.5 3.5 3.5-3.5")),
        Entry("mitmachen", "Mitmachen", listOf(ring(9f, 8f, 3.2f), "M3 20c.8-3.6 3-5.5 6-5.5s5.2 1.9 6 5.5", "M17 5.5a3 3 0 0 1 0 5.6M18.5 14.8c1.6.8 2.6 2.4 3 5.2")),
    ),
    "Meins" to listOf(
        Entry("kanal", "Mein Kanal", listOf(ring(12f, 8f, 4f), "M4 20c1.5-4 4.5-6 8-6s6.5 2 8 6")),
        Entry("upload", "Creator", listOf("M12 16V4", "M7 9l5-5 5 5", "M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3")),
        Entry("videos", "Bibliothek", Icons.lbry),
        Entry("wallet", "Wallet", listOf("M6 6h12a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3h-12a3 3 0 0 1-3-3v-7a3 3 0 0 1 3-3z", "M3 10h18", ring(16.5f, 14.5f, 1.2f))),
    ),
    "System" to listOf(
        Entry("node", "Node", listOf("M5 4h14a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-2a2 2 0 0 1 2-2z", "M5 14h14a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-2a2 2 0 0 1 2-2z", "M7 7h.01M7 17h.01")),
        Entry("netz", "Netzwerk", listOf(ring(12f, 5f, 2.2f), ring(5f, 18f, 2.2f), ring(19f, 18f, 2.2f), "M11 7l-5 9M13 7l5 9M7.2 18h9.6")),
        Entry("settings", "Einstellungen", Icons.gear),
    ),
)

/** Bereiche der App */
val NATIVE = setOf("videos", "subs", "medien", "feed", "node", "speicher", "traffic", "blobs", "netz", "mitmachen", "settings", "wallet", "kanal", "upload")

fun openArea(k: String) {
    Store.side = false
    Acc.menu = false
    if (k == "studio") return Studio.enter()
    if (k == "lists") {
        Lists.at = ""
        Lists.show = true
        return
    }
    val from = if (Shorts.open) "shorts" else Store.area.ifEmpty { "abos" }
    if (Studio.open) Studio.leave()
    Chan.close()
    if (k != "shorts") Shorts.leave()
    if (k == "settings") Sets.page = ""
    if (k == "wallet") Wal.tab = "ov"
    if (k == "upload") Make.home()
    if (k == "kanal") Mine.edit = false
    Pop.close()
    if (k == "abos" || k == "shorts" || k in NATIVE) Play.move(from, k)
    when (k) {
        "abos" -> Store.area = ""
        "shorts" -> Shorts.enter()
        in NATIVE -> Store.area = k
    }
}

/** Griff am linken Rand: antippen oder nach rechts ziehen öffnet die Seitenleiste. */
@Composable
fun SideHandle() {
    val p = pal
    if (p.kl) return
    val h = LocalConfiguration.current.screenHeightDp
    Box(
        Modifier.offset(y = (h * .36f).dp).size(20.dp, 200.dp).tap { Store.side = true }
            .pointerInput(Unit) { detectHorizontalDragGestures { c, d -> if (d > 2f) { c.consume(); Store.side = true } } },
    ) {
        Canvas(Modifier.fillMaxSize()) {
            drawRoundRect(p.ac.copy(alpha = .7f), Offset(-3.dp.toPx(), 16.dp.toPx()), Size(7.dp.toPx(), size.height - 32.dp.toPx()), androidx.compose.ui.geometry.CornerRadius(3.dp.toPx()))
            val y = size.height / 2
            val c = p.mut.copy(alpha = .55f)
            drawLine(c, Offset(8.dp.toPx(), y - 3.5.dp.toPx()), Offset(11.5.dp.toPx(), y), 1.5.dp.toPx())
            drawLine(c, Offset(11.5.dp.toPx(), y), Offset(8.dp.toPx(), y + 3.5.dp.toPx()), 1.5.dp.toPx())
        }
    }
}

@Composable
fun SideMenu() {
    val p = pal
    if (p.kl) return KMenu()
    val here = if (Studio.open) "upload" else if (Shorts.open) "shorts" else if (Store.area in setOf("speicher", "traffic", "blobs")) "node" else Store.area.ifEmpty { "abos" }
    BackHandler { Store.side = false }
    Box(Modifier.fillMaxSize().background(Color(0x73000000)).tap { Store.side = false }) {
        Column(
            Modifier.width(232.dp).fillMaxHeight().clip(RoundedCornerShape(0.dp, 18.dp, 18.dp, 0.dp)).background(p.bg)
                .drawBehind { drawRect(p.bd, Offset(size.width - 1.dp.toPx(), 0f), Size(1.dp.toPx(), size.height)) }
                .pointerInput(Unit) { detectHorizontalDragGestures { c, d -> if (d < -2f) { c.consume(); Store.side = false } } }
                .tap { }.padding(8.dp, 12.dp, 9.dp, 10.dp),
        ) {
            Row(Modifier.fillMaxWidth().padding(4.dp, 2.dp, 4.dp, 10.dp), verticalAlignment = Alignment.CenterVertically) {
                Logo(26.dp)
                Column(Modifier.weight(1f).padding(start = 7.dp)) {
                    T(appName, 14f, 700, ls = .01f, max = 1, raw = true)
                    T(tr("Menü").caps(), 9.5f, 600, p.mut, Modifier.padding(top = 1.dp), ls = .16f)
                }
                Box(Modifier.size(30.dp).tap { Store.side = false }, Alignment.Center) { Ic(Icons.close, 16.dp, p.mut) }
            }
            Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
                MENU.forEachIndexed { n, (head, l) ->
                    T(tr(head).caps(), 9.5f, 700, p.mut.copy(alpha = .8f), Modifier.padding(12.dp, if (n == 0) 6.dp else 16.dp, 12.dp, 4.dp), ls = .16f)
                    l.forEach { e ->
                        val on = e.key == here
                        Row(
                            Modifier.padding(top = 2.dp).fillMaxWidth().height(44.dp).drawBehind {
                                if (on) drawRect(p.ac, Offset(0f, 8.dp.toPx()), Size(3.dp.toPx(), size.height - 16.dp.toPx()))
                            }.tap { openArea(e.key) }.padding(horizontal = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Box(Modifier.size(24.dp), Alignment.Center) { Ic(e.icon, 17.dp, if (on) p.ac else p.fg.copy(alpha = .9f), stroke = 1.8f) }
                            T(e.name, 14f, 500, modifier = Modifier.padding(start = 11.dp))
                        }
                    }
                }
            }
            Box(Modifier.fillMaxWidth().height(1.dp).background(p.bd))
            Row(Modifier.padding(10.dp, 10.dp, 10.dp, 2.dp).height(26.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(8.dp).background(Store.dot, CircleShape))
                T("LBRY Oxide", 11.5f, 400, p.mut, Modifier.padding(start = 8.dp))
            }
        }
    }
}
