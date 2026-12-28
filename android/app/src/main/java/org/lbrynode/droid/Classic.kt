package org.lbrynode.droid

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp

/* Look „Klassisch“ (Einstellungen → Aussehen): grün, angelehnt an die alte LBRY-App. Auswahlfelder statt Reiter, Häkchen statt Schieber,
   Leiste oben, unten nur Text, alles Übrige auf der Seite „Alle Bereiche“. Die Seiten selbst bleiben dieselben. */

val KL_BAR = Color(0xff155b4a)
private val KL_FIELD = Color(0xff2b6b5b)

val KL_DARK = Pal(
    Color(0xff0c332a), Color(0xffeef3ea), Color(0xffa9c6b7), Color(0xff14463a), Color(0xff1b5747),
    Color(0xff235c4d), Color(0xff8de8c4), Color(0x228de8c4), true, Color(0xff8de8c4), Color(0xff8de8c4), true,
)
val KL_LIGHT = Pal(
    Color(0xfff3f6f4), Color(0xff16211c), Color(0xff55645d), Color.White, Color(0xffeaf1ed),
    Color(0xffe1e9e5), Color(0xff155b4a), Color(0xffe3f2eb), false, Color(0xff8de8c4), Color(0xff8de8c4), true,
)

/** Schrift auf gefüllten Knöpfen, Rand von Feldern, Fläche der unteren Leiste */
val Pal.onAc: Color get() = if (dark) Color(0xff0c332a) else Color.White
val Pal.rim: Color get() = if (dark) Color(0xff2f6a59) else Color(0xffcbd7d1)
/** Schrift auf der Akzentfarbe, in beiden Looks */
val Pal.ink: Color get() = if (kl) onAc else Color(0xff04110f)
val Pal.foot: Color get() = if (dark) Color(0xff092820) else Color.White

val klassisch: Boolean get() = Prefs.get("look") == "klassisch"

val KlarFont = FontFamily(Font(R.font.klar_400, FontWeight.W400), Font(R.font.klar_600, FontWeight.W600))
private val KopfFont = FontFamily(Font(R.font.kopf_600, FontWeight.W600))

/** Überschrift mit Serifen */
@Composable
fun KTitle(s: String, size: Float, modifier: Modifier = Modifier, c: Color = pal.fg, raw: Boolean = false) =
    BasicText(if (raw) s else tr(s), modifier, style = look(size, 600, c, -.015f, size * 1.16f).copy(fontFamily = KopfFont, fontFeatureSettings = "lnum"))

/** Auswahlfeld. wide: füllt die Breite, die es bekommt */
@Composable
fun KChoice(l: List<Pair<String, String>>, on: String, modifier: Modifier = Modifier, raw: Boolean = false, wide: Boolean = false, pick: (String) -> Unit) {
    val p = pal
    val r = RoundedCornerShape(10.dp)
    var at by remember { mutableStateOf(Rect.Zero) }
    Row(
        modifier.clip(r).background(p.card).border(1.dp, p.rim, r).onGloballyPositioned { at = it.boundsInRoot() }
            .tap { Pop.open(at, l.map { (k, n) -> Pop.I(n, raw = raw, on = k == on) { pick(k) } }) }.height(44.dp).padding(start = 13.dp, end = 9.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        T(l.firstOrNull { it.first == on }?.second ?: "", 15.5f, 400, modifier = if (wide) Modifier.weight(1f) else Modifier.weight(1f, false), max = 1, raw = raw)
        Ic(Icons.down, 15.dp, p.mut, Modifier.padding(start = 7.dp), stroke = 2.2f)
    }
}

/** Leiste oben: Logo, Suche, Glocke, Menü */
@Composable
fun KHead() {
    val focus = LocalFocusManager.current
    var q by remember(Feed.query) { mutableStateOf(Feed.query) }
    val go = {
        focus.clearFocus()
        openArea("abos")
        Feed.search(q.trim())
    }
    Row(Modifier.fillMaxWidth().height(60.dp).background(KL_BAR).padding(start = 12.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        androidx.compose.foundation.Image(androidx.compose.ui.res.painterResource(R.drawable.logo), "LBRY Oxide", Modifier.size(34.dp).tap { openArea("abos") })
        Row(
            Modifier.padding(start = 10.dp, end = 4.dp).weight(1f).height(40.dp).clip(RoundedCornerShape(10.dp)).background(KL_FIELD).padding(start = 12.dp, end = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Ic(Icons.search, 18.dp, Color(0xffd9ece4), stroke = 2f)
            Box(Modifier.weight(1f).padding(horizontal = 9.dp), Alignment.CenterStart) {
                if (q.isEmpty()) T("Suchen oder lbry://", 15.5f, 400, Color(0xffd9ece4), max = 1)
                BasicTextField(
                    q, { q = it }, Modifier.fillMaxWidth(), textStyle = look(15.5f, 400, Color.White), singleLine = true, cursorBrush = SolidColor(Color.White),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search), keyboardActions = KeyboardActions(onSearch = { go() }),
                )
            }
            if (Feed.query.isNotEmpty()) Box(Modifier.size(34.dp).tap { q = ""; focus.clearFocus(); Feed.search("") }, Alignment.Center) { Ic(Icons.close, 15.dp, Color(0xffd9ece4), stroke = 2f) }
        }
        val bell = tr("Benachrichtigungen")
        Box(Modifier.size(42.dp, 44.dp).tap { if (Bell.show) Bell.show = false else Bell.open() }.semantics { contentDescription = bell }, Alignment.Center) {
            Ic(Icons.bell, 22.dp, Color(0xffe3f1eb), stroke = 1.8f)
            Bell.unread.let { if (it > 0) T(if (it > 99) "99+" else "$it", 10f, 600, Color.White, Modifier.offset(9.dp, (-9).dp).background(Color(0xffe5484d), CircleShape).padding(5.dp, 1.dp), raw = true) }
        }
        val menu = tr("Alle Bereiche")
        Box(Modifier.size(44.dp).tap { Store.side = !Store.side }.semantics { contentDescription = menu }, Alignment.Center) { Ic(if (Store.side) Icons.close else listOf("M4 7h16M4 12h16M4 17h16"), 24.dp, Color.White, stroke = 1.9f) }
    }
}

/** Untere Leiste: nur Text, der Bereich ist hinterlegt */
@Composable
fun KFoot() {
    val p = pal
    if (Prefs.get("lay_tb", "on") == "off") return
    Row(Modifier.fillMaxWidth().background(p.foot).padding(8.dp, 8.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        listOf("abos" to "Start", "shorts" to "Shorts", "videos" to "LBRY", "medien" to "Medien", "feed" to "Feed").forEach { (k, n) ->
            val on = !Store.side && k == (if (Shorts.open) "shorts" else if (Studio.open) "" else Store.area.ifEmpty { "abos" })
            Box(Modifier.weight(1f).height(44.dp).clip(RoundedCornerShape(10.dp)).background(if (on) KL_BAR else Color.Transparent).tap { openArea(k) }, Alignment.Center) {
                T(n, 15.5f, if (on) 600 else 400, if (on) Color.White else p.mut, max = 1)
            }
        }
    }
}

/** Alles, was nicht in der unteren Leiste steht */
@Composable
fun KMenu() {
    val p = pal
    BackHandler { Store.side = false }
    Column(Modifier.fillMaxSize().background(p.bg).tap { }) {
        KHead()
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
            KTitle("Alle Bereiche", 30f, Modifier.padding(18.dp, 18.dp, 18.dp, 14.dp))
            val all = MENU.flatMap { it.second }
            val trade = Entry("handel", "Handel", listOf("M7.5 20V4.500M4 8l3.500-3.500L11 8", "M16.500 4v15.500M13 16l3.500 3.500L20 16"))
            listOf("subs", "lists", "mitmachen", "kanal", "upload", "wallet", "handel", "node", "netz", "settings").forEach { k ->
                val e = if (k == "handel") trade else all.first { it.key == k }
                Line()
                Row(
                    Modifier.fillMaxWidth().height(56.dp).tap {
                        openArea(if (k == "handel") "wallet" else k)
                        if (k == "handel") Wal.tab = "trade"
                    }.padding(horizontal = 18.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Ic(e.icon, 23.dp, p.ac, stroke = 1.7f)
                    T(e.name, 17.5f, 400, modifier = Modifier.weight(1f).padding(start = 16.dp))
                    when (k) {
                        "kanal" -> Row(Modifier.tap { Store.side = false; Acc.menu = true }.padding(vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                            T(Acc.channel?.let { Item.clean(it.name) } ?: "Kanal wählen", 14.5f, 400, p.mut, max = 1, raw = Acc.channel != null)
                            Ic(Icons.down, 14.dp, p.mut, Modifier.padding(start = 6.dp), stroke = 2f)
                        }
                        "subs" -> if (Subs.all.isNotEmpty()) T("${Subs.all.size}", 14.5f, 400, p.mut, raw = true)
                        "node" -> Box(Modifier.size(9.dp).background(Store.dot, CircleShape))
                    }
                }
            }
            Line()
        }
        KFoot()
    }
}

/** Startseite: Liste, Thema und Filter in einer Zeile */
@Composable
fun KStart() {
    val p = pal
    val r = RoundedCornerShape(10.dp)
    val orders = listOf("trend" to "Trends", "new" to "Neu", "top" to "Beliebt", "mix" to "Zufall")
    Row(Modifier.fillMaxWidth().padding(vertical = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        KChoice(orders + listOf("abos" to "Meine Abos", "resume" to "Weiterschauen"), if (Feed.mode == "disc") Feed.order else Feed.mode, Modifier.weight(1f), wide = true) { k ->
            if (orders.none { it.first == k }) Feed.setMode2(k) else {
                if (Feed.mode != "disc") Feed.setMode2("disc")
                Feed.setOrder2(k)
            }
        }
        if (Feed.mode == "disc") KChoice(listOf("" to "Alle Themen") + Feed.TOPICS.map { t -> t to t.replaceFirstChar { it.uppercase() } }, Feed.tags.firstOrNull() ?: "", Modifier.weight(1.1f), wide = true) { k ->
            Feed.tags.toList().filter { it != k }.forEach { Feed.toggle(it) }
            if (k.isNotEmpty() && k !in Feed.tags) Feed.toggle(k)
        }
        val say = tr("Filter")
        Box(Modifier.size(44.dp).clip(r).background(p.card).border(1.dp, if (Feed.filters > 0) p.ac else p.rim, r).tap { Feed.sheet = true }.semantics { contentDescription = say }, Alignment.Center) {
            Ic(listOf("M4 7h9M17 7h3M4 17h3M11 17h9", "M13 7a2 2 0 1 0 4 0a2 2 0 1 0-4 0z", "M7 17a2 2 0 1 0 4 0a2 2 0 1 0-4 0z"), 20.dp, if (Feed.filters > 0) p.ac else p.fg)
        }
    }
    if (Feed.query.isNotEmpty()) T(if (german) "Ergebnisse für „${Feed.query}“" else "Results for “${Feed.query}”", 15f, 600, max = 1, raw = true)
}
