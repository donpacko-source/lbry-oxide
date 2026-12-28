package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

private val LENGTHS = listOf("" to "Alle", "s" to "bis 5 Min", "m" to "5–20 Min", "l" to "20–60 Min", "xl" to "über 1 Std")
private val TIMES = listOf(7 to "diese Woche", 30 to "dieser Monat", 365 to "dieses Jahr", 0 to "alle Zeit")
private val LANGS = listOf(
    "auto" to "Automatisch", "" to "Alle Sprachen", "de" to "Deutsch", "en" to "English", "fr" to "Français", "es" to "Español",
    "pt" to "Português", "it" to "Italiano", "ru" to "Русский", "tr" to "Türkçe", "pl" to "Polski", "nl" to "Nederlands",
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun <V : Any> Choice(title: String, all: List<Pair<V, String>>, on: V?, pick: (V) -> Unit) {
    val p = pal
    T(title, 13f, 400, p.mut, Modifier.padding(top = 16.dp, bottom = 8.dp))
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        all.forEach { (k, n) ->
            val sel = k == on
            T(
                n, 13f, 600, if (sel) p.ac else p.mut,
                Modifier.clip(CircleShape).background(if (sel) p.glow else p.card).border(1.dp, if (sel) p.ac else p.bd, CircleShape).tap { pick(k) }.padding(13.dp, 8.dp),
            )
        }
    }
}

/** Filter der Startseite, dieselben Möglichkeiten wie auf der Webseite. */
@Composable
fun FilterSheet() {
    val p = pal
    BackHandler { Feed.sheet = false }
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).tap { Feed.sheet = false }, Alignment.BottomCenter) {
        Column(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp, 18.dp, 0.dp, 0.dp)).background(if (p.kl) p.card else if (p.dark) Color(0xff111317) else Color.White).tap { }
                .verticalScroll(rememberScrollState()).padding(18.dp),
        ) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                T("Filter", 17f, 600, modifier = Modifier.weight(1f))
                T("Schließen", 14f, 400, p.mut, Modifier.tap { Feed.sheet = false }.padding(6.dp))
            }
            Choice("Länge", LENGTHS, Feed.len) { Feed.len = it }
            if (Feed.order == "top") Choice("Zeitraum", TIMES, Feed.days) { Feed.days = it }
            Choice("Sprache der Videos", LANGS, Feed.lp) { Feed.lp = it }
            Choice("Schon bekannt", listOf(true to "Gesehenes und Geladenes ausblenden"), if (Feed.hide) true else null) { Feed.hide = !Feed.hide }
            Row(Modifier.fillMaxWidth().padding(top = 22.dp), horizontalArrangement = Arrangement.End, verticalAlignment = Alignment.CenterVertically) {
                T(
                    "Zurücksetzen", 14f, 400, p.mut,
                    Modifier.tap {
                        Feed.len = ""
                        Feed.days = 30
                        Feed.lp = "auto"
                        Feed.hide = true
                    }.padding(12.dp, 10.dp),
                )
                T("Anzeigen", 14f, 600, p.ac, Modifier.clip(CircleShape).background(p.glow).border(1.dp, p.ac, CircleShape).tap { Feed.saveFilter() }.padding(18.dp, 10.dp))
            }
        }
    }
}
