package org.lbrynode.droid

import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/** Seite „Einstellungen“: eine Liste mit dem aktuellen Stand, je Bereich eine Seite, dazu die Suche über alles. */
object Sets {
    var page by mutableStateOf("")

    class Cat(val key: String, val name: String, val icon: List<String>, val state: () -> String)
    class Opt(val name: String, val info: String = "", val less: Boolean = false, val show: () -> Boolean = { true }, val w: @Composable () -> Unit)

    private fun of(l: List<Pair<String, String>>, k: String) = tr(l.firstOrNull { it.first == k }?.second ?: "")

    val CATS = listOf(
        Cat("mob", "Handy & Akku", listOf("M9.5 2.5h5a2.500 2.500 0 0 1 2.500 2.500v14a2.500 2.500 0 0 1-2.500 2.500h-5a2.500 2.500 0 0 1-2.500-2.500v-14a2.500 2.500 0 0 1 2.500-2.500z", "M11 18.500h2")) {
            of(LEVELS.map { it.key to it.name }, Prefs.energy) + " · " + tr(if (Droid.battery) "läuft im Hintergrund weiter" else "Android darf die App beenden")
        },
        Cat("look", "Aussehen", listOf("M12 3a9 9 0 1 0 0 18c1.300 0 2-.9 2-1.900 0-1.500-1.200-1.700-1.200-2.900 0-1 .8-1.700 1.900-1.700H17a4 4 0 0 0 4-4C21 6.200 17 3 12 3z", "M7.500 11h.01M10 7.500h.01M14.500 7.500h.01")) {
            (if (klassisch) tr("Klassisch") + " · " else "") + of(THEMES, Prefs.get("theme", "auto")) + " · " + (if (klassisch) "" else tr(Prefs.hue.name) + " · ") + tr("Schrift") + " " + of(SIZES, Prefs.get("fsize", "100")).lowercase()
        },
        Cat("anim", "Animationen", listOf("M12 4l1.800 5.200L19 11l-5.200 1.800L12 18l-1.800-5.200L5 11l5.200-1.800z", "M19 16v4M17 18h4")) { of(ANIMS, Prefs.anim) + " · " + of(Sky.VIEWS, Sky.want) },
        Cat("play", "Wiedergabe", listOf("M8 5.500v13l10.500-6.500z")) {
            tr(if (Prefs.on("autoplay")) "Sofort abspielen" else "Startet nicht von selbst") + " · " + tr(listOf("fragt nie", "fragt beim Laden", "fragt immer")[Prefs.ask])
        },
        Cat("nt", "Benachrichtigungen", Icons.bell) { if (!Bell.known) "" else if (Bell.off.isEmpty()) tr("alles an") else "${Bell.off.size} " + tr("abgewählt") },
        Cat("wal", "Wallet", listOf("M6 6h12a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3h-12a3 3 0 0 1-3-3v-7a3 3 0 0 1 3-3z", "M3 10h18", "M16.500 14.500h.01")) {
            if (!Cfg.known) "" else tr("Grenze") + " " + Cfg["pay_limit_lbc"] + " LBC · " + if ((Cfg["lock_min"].toIntOrNull() ?: 0) > 0) tr("sperrt nach") + " " + Cfg["lock_min"] + " min" else tr("sperrt nie")
        },
        Cat("acc", "Zugriff", listOf("M12.200 8a3.200 3.200 0 1 0-6.400 0a3.200 3.200 0 1 0 6.400 0z", "M3 20c.8-3.600 3-5.500 6-5.500s5.200 1.900 6 5.500", "M17 5.500a3 3 0 0 1 0 5.600M18.500 14.800c1.600.8 2.600 2.400 3 5.200")) { if (Guest.known) tr(if (Guest.on) "Gäste an" else "Gäste aus") else "" },
        Cat("srv", "Server", listOf("M5 4h14a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-2a2 2 0 0 1 2-2z", "M5 14h14a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2v-2a2 2 0 0 1 2-2z", "M7 7h.01M7 17h.01")) {
            if (!Cfg.known) "" else tr(if (listOf("reflector_upstream", "hubs", "comment_url").any { Cfg.raw(it).isNotEmpty() }) "Eigene Server" else "Alles Standard")
        },
    )
}

val THEMES = listOf("auto" to "Wie das Gerät", "dark" to "Dunkel", "light" to "Hell")
val SIZES = listOf("90" to "Klein", "100" to "Normal", "115" to "Groß", "130" to "Sehr groß")
val ANIMS = listOf("voll" to "Alle", "dezent" to "Sparsam", "aus" to "Aus")
val COLORS = listOf(
    "akzent" to "Wie der Akzent", "tuerkis" to "Türkis", "blau" to "Blau", "violett" to "Violett", "orange" to "Orange", "gruen" to "Grün", "rosa" to "Rosa", "gold" to "Gold", "rot" to "Rot", "weiss" to "Weiß",
)

private class Level(val key: String, val name: String, val bars: Int, val anim: String, val pre: String, val node: Map<String, String>, val de: String, val en: String)

private val LEVELS = listOf(
    Level(
        "low", "Schwach", 1, "aus", "0", mapOf("max_sessions" to "4", "seed_mb_day" to "512", "peer_daily_gb" to "1", "mobile_data" to "0"),
        "Spart Akku und Daten. Keine Animationen, nichts wird vorgeladen, neue Abo-Videos laden nur im WLAN, höchstens 4 Verbindungen. Falls du Videos abgibst: höchstens 512 MB pro Tag.",
        "Saves battery and data. No animations, nothing is preloaded, new videos from subscriptions load on Wi-Fi only, at most 4 connections. If you share through a bridge: at most 512 MB a day.",
    ),
    Level(
        "mid", "Mittel", 2, "dezent", "1", mapOf("max_sessions" to "0", "seed_mb_day" to "2048", "peer_daily_gb" to "4", "mobile_data" to "0"),
        "Ausgewogen. Ruhige Anzeige, Verbindungen automatisch. Vorladen und neue Abo-Videos nur im WLAN. Falls du Videos abgibst: höchstens 2 GB pro Tag.",
        "Balanced. Calm display, connections set automatically. Preloading and new videos from subscriptions on Wi-Fi only. If you share through a bridge: at most 2 GB a day.",
    ),
    Level(
        "high", "Performance", 3, "voll", "1", mapOf("max_sessions" to "0", "seed_mb_day" to "10240", "peer_daily_gb" to "10", "mobile_data" to "1"),
        "Volle Wirkung. Alle Animationen. Vorladen und neue Abo-Videos auch im Mobilnetz, also besser mit unbegrenztem Tarif. Falls du Videos abgibst: höchstens 10 GB pro Tag. Braucht am meisten Akku.",
        "Full effect. All animations. Preloading and new videos from subscriptions on mobile data too, so better with an unlimited plan. If you share through a bridge: at most 10 GB a day. Uses the most battery.",
    ),
)

/** Gast-Zugang: Link zum Ansehen für andere */
object Guest {
    private var j by mutableStateOf<JSONObject?>(null)
    val known: Boolean get() = j != null
    val on: Boolean get() = j?.optBoolean("enabled") == true
    val port: Int get() = j?.optInt("port") ?: 0

    suspend fun pull() {
        j = Api.get("/api/guest", 8_000)
    }

    fun act(a: String) = work { j = Api.post("/api/guest/$a") }

    /** Ohne bekannte öffentliche Adresse steht die Adresse im eigenen WLAN im Link. */
    fun link(): String {
        val x = j?.takeIf { it.optBoolean("enabled") } ?: return ""
        val ip = x.optString("ip").ifEmpty { lan() }.ifEmpty { "127.0.0.1" }
        return "http://$ip:${x.optInt("port")}/g/${x.optString("token")}"
    }

    private fun lan(): String = try {
        java.net.NetworkInterface.getNetworkInterfaces().toList().filter { it.isUp && !it.isLoopback }.flatMap { it.inetAddresses.toList() }.firstOrNull { it is java.net.Inet4Address && it.isSiteLocalAddress }?.hostAddress ?: ""
    } catch (e: Exception) {
        ""
    }
}

@Composable
private fun opts(k: String): List<Sets.Opt> = when (k) {
    "look" -> looks()
    "anim" -> anim()
    "play" -> play()
    "nt" -> Bell.AREAS.flatMap { notes(it) }
    "wal" -> money()
    "srv" -> servers()
    else -> emptyList()
}

@Composable
fun SetScreen() {
    val p = pal
    var q by remember { mutableStateOf("") }
    val at = Sets.CATS.firstOrNull { it.key == Sets.page }
    BackHandler(at != null || q.isNotEmpty()) { if (q.isNotEmpty()) q = "" else Sets.page = "" }
    LaunchedEffect(Unit) { try { Cfg.pull(); Guest.pull() } catch (e: Exception) { } }
    // Jede Seite beginnt oben
    androidx.compose.runtime.key(Sets.page) {
        Page {
            if (at == null) {
                Field(q, "Einstellung suchen …", Modifier.padding(top = 8.dp, bottom = 6.dp).fillMaxWidth(), search = true) { q = it }
                if (q.isBlank()) Sets.CATS.forEach { c -> CatRow(c) } else Found(q.trim().lowercase())
            } else {
                T("‹ " + tr("Einstellungen"), 15f, 400, p.mut, Modifier.tap { Sets.page = "" }.padding(vertical = 12.dp), raw = true)
                if (p.kl) KTitle(at.name, 28f, Modifier.padding(top = 6.dp, bottom = 10.dp))
                else T(at.name, 19f, 600, ls = -.01f, modifier = Modifier.padding(top = 6.dp, bottom = 6.dp))
                when (at.key) {
                    "mob" -> Phone()
                    "acc" -> Access()
                    "nt" -> {
                        Bell.AREAS.forEach { a ->
                            val l = notes(a).filter { it.show() }
                            if (l.isNotEmpty()) T(a.name, 15.5f, 600, modifier = Modifier.padding(top = 18.dp, bottom = 2.dp))
                            l.forEach { OptRow(it) }
                        }
                        Allowed()
                    }
                    else -> {
                        val l = opts(at.key).filter { it.show() }
                        l.filter { !it.less }.forEach { OptRow(it) }
                        if (at.key == "wal") Password()
                        val r = l.filter { it.less }
                        if (r.isNotEmpty()) Drop("Seltener gebraucht", muted = true) { r.forEach { OptRow(it) } }
                        if (at.key == "srv") Hint("Wirkt bei der nächsten Abfrage, ohne Neustart. Der Wallet-Server sieht deine Adressen, wähle nur Server, denen du vertraust.", Modifier.padding(top = 10.dp))
                    }
                }
            }
        }
    }
}

@Composable
private fun CatRow(c: Sets.Cat) {
    val p = pal
    Row(Modifier.fillMaxWidth().tap { Sets.page = c.key }.padding(vertical = 13.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.width(26.dp), Alignment.Center) { Ic(c.icon, 21.dp, p.ac, stroke = 1.7f) }
        Column(Modifier.weight(1f).padding(start = 12.dp)) {
            T(c.name, 15.5f, 500)
            c.state().trim(' ', '·').let { if (it.isNotEmpty()) T(it, 13f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1, raw = true) }
        }
        T("›", 17f, 400, p.fg, Modifier.padding(horizontal = 4.dp), raw = true)
    }
    Line()
}

@Composable
private fun Found(q: String) {
    val p = pal
    var n = 0
    Sets.CATS.forEach { c ->
        val l = opts(c.key).filter { o -> o.show() && (tr(o.name) + " " + tr(o.info)).lowercase().contains(q) }
        val self = l.isEmpty() && tr(c.name).lowercase().contains(q)
        if (l.isEmpty() && !self) return@forEach
        n++
        if (self) CatRow(c) else {
            T(tr(c.name).caps(), 12f, 500, p.mut, Modifier.tap { Sets.page = c.key }.padding(top = 18.dp, bottom = 4.dp), ls = .12f, raw = true)
            l.forEach { OptRow(it) }
        }
    }
    if (n == 0) Hint("Nichts gefunden.", Modifier.padding(top = 12.dp))
}

@Composable
private fun OptRow(o: Sets.Opt) {
    val p = pal
    var open by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth().heightIn(min = 55.dp).padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        T(o.name, 15f, 400, modifier = Modifier.weight(1f).padding(end = 8.dp), lh = 19f)
        if (o.info.isNotEmpty()) Box(Modifier.size(38.dp).tap { open = !open }, Alignment.Center) {
            Box(Modifier.size(24.dp).border(1.dp, p.bd, CircleShape), Alignment.Center) { T("i", 12.5f, 500, if (open) p.ac else p.mut, raw = true) }
        }
        o.w()
    }
    if (open) Hint(o.info, Modifier.padding(bottom = 10.dp))
    Line()
}

/** Was die Glocke zeigt und als Mitteilung kommt */
private fun notes(a: Bell.Area): List<Sets.Opt> = a.kinds.map { x ->
    val info = when (x.k) {
        "comment" -> "Dein Node fragt dafür etwa jede halbe Stunde den Kommentar-Server (voreingestellt Odysee), auch wenn die App nicht zu sehen ist. Abgewählt fragt er nicht."
        "lbc" -> "Trinkgeld, Unterstützung, Verkäufe und Überweisungen. Dein Node fragt dafür etwa jede halbe Stunde einen Suchserver nach deinen Adressen. Abgewählt fragt er nicht."
        "update" -> "Der Node sieht einmal am Tag bei GitHub nach. GitHub sieht dabei deine Internet-Adresse. Es wird nichts von allein geladen oder installiert."
        else -> ""
    }
    Sets.Opt(x.name, info, show = { x.k != "update" || Bell.version }) { Toggle(x.k !in Bell.off, x.name) { Bell.toggle(x.k) } }
}

private fun sel(name: String, key: String, def: String, l: List<Pair<String, String>>, info: String = "", less: Boolean = false, show: () -> Boolean = { true }, after: (String) -> Unit = {}) =
    Sets.Opt(name, info, less, show) { Choice(l, Prefs.get(key, def), Modifier.widthIn(max = 210.dp)) { Prefs.set(key, it); after(it) } }

private fun sw(name: String, key: String, info: String = "", less: Boolean = false, def: Boolean = true, after: (Boolean) -> Unit = {}) =
    Sets.Opt(name, info, less) { Toggle(Prefs.on(key, def), name) { Prefs.set(key, it); after(it) } }

/** Regler von 0 bis max in festen Schritten */
@Composable
fun Slide(v: Int, max: Int, step: Int, modifier: Modifier = Modifier, wide: Boolean = false, set: (Int) -> Unit) {
    val p = pal
    Canvas(
        (if (wide) modifier.fillMaxWidth().height(36.dp) else modifier.size(170.dp, 36.dp)).pointerInput(max) {
            val at = { x: Float -> set((x / size.width * max / step).let { Math.round(it) * step }.coerceIn(0, max)) }
            awaitEachGesture {
                val d = awaitFirstDown()
                at(d.position.x)
                horizontalDrag(d.id) { at(it.position.x); it.consume() }
            }
        },
    ) {
        val h = 6.dp.toPx()
        val r = 7.dp.toPx()
        val y = size.height / 2
        val x = r + (size.width - 2 * r) * v / max
        drawRoundRect(p.mut.copy(alpha = .4f), Offset(0f, y - h / 2), Size(size.width, h), CornerRadius(h))
        drawRoundRect(p.ac, Offset(0f, y - h / 2), Size(x, h), CornerRadius(h))
        drawCircle(p.ac, r, Offset(x, y))
    }
}

@Composable
private fun Line1(v: String, hint: String, w: Int, number: Boolean = false, set: (String) -> Unit) {
    var s by remember(v) { mutableStateOf(v) }
    // Übernommen wird beim Verlassen des Feldes oder mit „Fertig“, wie auf der Webseite
    Field(s, hint, Modifier.width(w.dp).leave { if (s != v) set(s) }, number = number) { s = it }
}

@Composable
private fun looks(): List<Sets.Opt> {
    val p = pal
    return listOf(
        sel("Look", "look", "", listOf("" to "Standard", "klassisch" to "Klassisch"), "Klassisch ist grün und lehnt sich an die alte LBRY-App an: Auswahlfelder statt Reiter, Häkchen statt Schieber. Er richtet sich nach Hell oder Dunkel."),
        sel("Design", "theme", "auto", THEMES),
        Sets.Opt("Weißton", "Ganz rechts: reines Weiß. Weiter links wird der Hintergrund ein weiches Grau, das bei hellem Raum weniger blendet.", show = { !p.dark && !p.kl }) {
            Slide(Prefs.get("white", "100").toIntOrNull() ?: 100, 100, 1) { Prefs.set("white", "$it") }
        },
        Sets.Opt("Akzentfarbe", show = { !p.kl }) {
            Row {
                Prefs.HUES.forEach { h ->
                    val on = h.key == Prefs.hue.key
                    val say = tr(h.name)
                    Box(Modifier.size(37.dp).tap { Prefs.set("lay_ac", h.key) }.semantics { contentDescription = say }, Alignment.Center) {
                        if (on) Box(Modifier.size(33.dp).border(2.dp, p.fg, CircleShape))
                        Box(Modifier.size(22.dp).background(Brush.linearGradient(listOf(Color(h.a), Color(h.b))), CircleShape))
                    }
                }
            }
        },
        sel("Schriftgröße", "fsize", "100", SIZES),
        sel(
            "Schriftart", "ui:ff", "", listOf("" to if (p.kl) "Standard" else "Standard (Jakarta)", "inter" to "Inter", "system" to "Gerätestandard", "oxanium" to "Oxanium (technisch)", "serif" to "Serifen", "mono" to "Monospace"),
            "Gilt nur auf diesem Gerät und für die ganze Oberfläche.",
        ),
        Sets.Opt("Sprache / Language") { Choice(listOf("de" to "Deutsch", "en" to "English"), Lang.code, raw = true) { Lang.pick(it) } },
        Sets.Opt("Name der App") {
            Line1(Cfg["app_name"].ifEmpty { "LBRY Oxide" }, "LBRY Oxide", 180) { v -> if (v.isNotBlank()) work { Cfg.set("app_name" to v.trim().take(40))?.let { Store.say(it) } } }
        },
        sel("Breite des Inhalts", "lay_mw", "1040", listOf("760" to "Schmal", "1040" to "Normal", "1400" to "Breit", "100000" to "Volle Breite"), "Wirkt auf Tablets und quer gehaltenen Handys.", less = true),
        sel("Größe der Kacheln", "lay_tw", "250", listOf("190" to "Klein", "250" to "Mittel", "340" to "Groß"), "Gilt für die Kachel-Ansicht auf der Startseite.", less = true),
        sel("Leiste unten", "lay_tb", "on", listOf("on" to "Mit Text", "nolbl" to "Nur Symbole", "off" to "Aus"), less = true),
    )
}

@Composable
private fun anim(): List<Sets.Opt> = listOf(
    sel("Animationen", "anim", "dezent", ANIMS, "Alle: Logo und Globus bewegen sich. Sparsam: Das Logo steht, Globus und Ring laufen langsam. Aus: Nichts bewegt sich."),
    sel(
        "Logo dreht sich", "lgs", "11", listOf("0" to "Steht still", "22" to "Sehr langsam", "14" to "Langsam", "11" to "Normal", "6" to "Schnell", "3" to "Sehr schnell"), "Wirkt, wenn „Animationen“ auf „Alle“ steht.",
    ),
    Sets.Opt("Logo leuchtet") {
        val v = Prefs.get("lgg", "100").toIntOrNull() ?: 100
        T("$v %", 13f, 400, pal.mut, Modifier.padding(end = 10.dp), raw = true)
        Slide(v, 200, 10) { Prefs.set("lgg", "$it") }
    },
    sel("Anzeige oben rechts", "ringview", "globe", Sky.VIEWS, "Globus, Karte und Fluss brauchen Ortsdaten. Ohne sie erscheint der Ring."),
    sel("Farbe der Anzeige", "ringcol", "akzent", COLORS),
    sel("Aussehen des Globus", "gskin", "erde", listOf("erde" to "Erde", "nacht" to "Nacht", "holo" to "Hologramm"), less = true),
    sel("Stil des Logos", "lgst", "klass", listOf("gemc" to "Edelstein (beidseitig)", "gemb" to "Edelstein mit Spitze", "klass" to "Klassisch (flach)"), less = true),
    sw("Anfragen im Netz zeigen", "ringreq", "Blau: jemand fragt dich. Orange: du fragst jemanden.", less = true, def = false),
)

@Composable
private fun play(): List<Sets.Opt> {
    val ctx = LocalContext.current
    return listOf(
        Sets.Opt("Vor dem Laden fragen", "Videos aus deinen Abos lädst du immer direkt.") {
            Choice(listOf("0" to "Nie", "1" to "Beim Knopf „Laden“", "2" to "Auch beim Antippen"), "${Prefs.ask}", Modifier.widthIn(max = 210.dp)) { Prefs.set("askload", if (it == "0") "0" else "1"); Prefs.set("askwatch", if (it == "2") "1" else "0") }
        },
        Sets.Opt("Immer fragen ab (MB)") { Line1(Prefs.get("askmax"), "aus", 100, true) { v -> Prefs.set("askmax", v.replace(',', '.').toDoubleOrNull()?.takeIf { it > 0 }?.let { num(it, 0) } ?: "") } },
        sw("Videos sofort abspielen", "autoplay"),
        sw("Nächstes Video automatisch", "autonext"),
        sw("Bild-in-Bild beim Verlassen", "autopip"),
        sw("Kleine Videos vorladen", "prefetch", "Videos bis 120 MB laden schon, wenn du auf einer Kachel verweilst. Aus: Antippen startet das Video sofort, es wird dabei geladen."),
        sw("Vorschaubilder zeigen", "thumbs2", "Sie werden über deinen Node geladen. Fremde Server sehen nur die Server-Adresse, nicht deine."),
        Sets.Opt("Tags und Kanäle ausblenden", "Durch Komma getrennt. Gilt für Suchergebnisse und „Entdecken“, nicht für deine Abos.") { Line1(Prefs.get("hide"), "gaming, @kanal", 160) { Prefs.set("hide", it.trim()) } },
        sw("Neue Abos: automatisch laden", "subauto", less = true),
        sw("Neue Abos: im Netz anbieten", "subann", less = true),
        sel("Größe des Mini-Players", "mp_size", "mittel", listOf("klein" to "Klein", "mittel" to "Mittel", "gross" to "Groß"), less = true),
        sw("Vibration beim Laden", "vib", "Spürst du nichts, prüfe die Vibration in den Android-Einstellungen.", less = true, def = false) { if (it) Buzz.once(ctx, 60) },
        sel("Shorts vorladen", "shpre", "hour", listOf("hour" to "Einmal pro Stunde", "live" to "Laufend", "aus" to "Aus"), less = true),
        sel(
            "Waffenbezogene Dateien", "pcweap", "1", listOf("1" to "Ausblenden", "0" to "Anzeigen"),
            "Gilt im PC-Bereich, zum Beispiel für 3D-Druck-Pläne. Der Filter sucht in Titel und Tags nach Begriffen wie AR-15, FGC-9 oder Ghost Gun. Das Recht ist von Land zu Land verschieden. Was dort erlaubt ist, entscheidest du selbst, und du bist für das verantwortlich, was dein Node anbietet.",
            less = true,
        ),
    )
}

/** Einstellung des Nodes als Eingabefeld, gespeichert beim Verlassen */
@Composable
private fun NodeField(key: String, w: Int, number: Boolean) {
    if (Cfg.known) Line1(Cfg.raw(key), if (number) Cfg.def(key) else tr("Standard") + ": " + Cfg.def(key), w, number) { v -> work { Store.say(Cfg.set(key to v.trim()) ?: "Gespeichert") } }
}

@Composable
private fun money(): List<Sets.Opt> = listOf(
    Sets.Opt("Grenze pro Zahlung (LBC)") { NodeField("pay_limit_lbc", 110, true) },
    Sets.Opt("Sperren nach (Minuten, 0 = nie)") { NodeField("lock_min", 110, true) },
    Sets.Opt("Standard-Tip (LBC)") {
        Line1(Prefs.get("tipdef"), "0.01", 110, true) { v -> v.trim().replace(',', '.').let { if (it.isEmpty() || Regex("\\d{1,6}(\\.\\d{1,8})?").matches(it)) Prefs.set("tipdef", it) } }
    },
)

@Composable
private fun servers(): List<Sets.Opt> = listOf(
    Sets.Opt("Reflector für „Hochladen“ (Host:Port)") { NodeField("reflector_upstream", 200, false) },
    Sets.Opt("Wallet-Server (Host:Port, mehrere mit Komma)") { NodeField("hubs", 200, false) },
    Sets.Opt("Kommentar-Server (https-Adresse)") { NodeField("comment_url", 200, false) },
)

@Composable
private fun Password() = Drop("Passwort ändern") {
    var a by remember { mutableStateOf("") }
    var b by remember { mutableStateOf("") }
    var c by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    val w = Modifier.padding(top = 7.dp).fillMaxWidth()
    val go: () -> Unit = {
        if (a.isEmpty() || b.isEmpty()) msg = "Altes und neues Passwort eingeben" else if (b != c) msg = "Die neuen Passwörter sind nicht gleich" else {
            val body = JSONObject().put("old", a).put("new", b).toString()
            msg = "ändere … (kann einige Sekunden dauern)"
            work {
                val j = Api.post("/api/wallet/password", body)
                if (j.optBoolean("ok")) {
                    a = ""
                    b = ""
                    c = ""
                    msg = "Passwort geändert, Wallet ist jetzt gesperrt"
                } else msg = j.optString("error").ifEmpty { "Fehler" }
            }
        }
    }
    PwField(a, { a = it }, "Altes Passwort", w) { }
    PwField(b, { b = it }, "Neues Passwort (mindestens 12 Zeichen)", w) { }
    PwField(c, { c = it }, "Neues Passwort wiederholen", w, go)
    Btn("Passwort ändern", on = go)
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(bottom = 6.dp))
    Hint("Die zwölf Wörter bleiben gleich, nur ihre Verschlüsselung wird erneuert. Danach ist das Wallet gesperrt.")
}

/* ---- Handy und Akku ---- */

@Composable
private fun ColumnScope.Phone() {
    val p = pal
    val act = LocalContext.current as? ComponentActivity
    var msg by remember { mutableStateOf("") }
    val cur = LEVELS.first { it.key == Prefs.energy }
    Poll(4_000) { Nd.res = Api.get("/api/resources", 6_000) }
    Sec("Energie und Daten", 6.dp)
    Hint("Wie viel darf die App aufwenden? Ändert Akku, Daten und Animationen.")
    Row(Modifier.padding(top = 14.dp).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        LEVELS.forEach { l ->
            val on = l.key == cur.key
            val c = if (on) p.ac else p.fg
            val r = RoundedCornerShape(12.dp)
            Column(
                Modifier.weight(1f).clip(r).background(p.card).border(if (on) 1.5.dp else 1.dp, if (on) p.ac else p.bd, r).tap {
                    Prefs.set("energy", l.key)
                    Prefs.set("anim", l.anim)
                    Prefs.set("prefetch", l.pre)
                    msg = "…"
                    work { msg = Cfg.set(*l.node.toList().toTypedArray()) ?: "Gespeichert, gilt sofort." }
                }.padding(4.dp, 13.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Canvas(Modifier.size(38.dp, 20.dp)) {
                    val u = size.width / 38
                    drawRoundRect(c, Offset(u, u), Size(31 * u, 18 * u), CornerRadius(4 * u), style = Stroke(1.7f * u))
                    drawRoundRect(c, Offset(33 * u, 6.5f * u), Size(3.5f * u, 7 * u), CornerRadius(1.2f * u))
                    for (i in 0 until 3) drawRoundRect(c.copy(alpha = if (i < l.bars) 1f else .18f), Offset((4 + 9.4f * i) * u, 4.5f * u), Size(7.4f * u, 11 * u), CornerRadius(1.6f * u))
                }
                T(l.name, 14f, 600, c, Modifier.padding(top = 9.dp), max = 1)
            }
        }
    }
    T(if (german) cur.de else cur.en, 13.5f, 400, modifier = Modifier.padding(top = 14.dp), lh = 19f, raw = true)
    val r = Nd.res
    if (r.has("rss")) Hint(tr("Jetzt") + ": RAM ${Math.round(r.optLong("rss") / 1048576.0)} MB · CPU ${num(maxOf(0.0, r.optDouble("cpu", 0.0)), 0)} %", Modifier.padding(top = 8.dp), raw = true)
    if (msg.isNotEmpty()) Hint(msg, Modifier.padding(top = 4.dp))
    if (Nd.role == "seed") T("Abgabe von Hand einstellen ›", 13.5f, 500, p.ac, Modifier.tap { openArea("netz") }.padding(vertical = 12.dp))
    Sec("Im Hintergrund")
    Hint("Freiwillig. Ohne diese Erlaubnisse läuft die App auch, Android beendet sie dann aber früher.")
    val row = @Composable { n: String, s: String, ok: Boolean, b: String, w: String ->
        Row(Modifier.fillMaxWidth().padding(vertical = 11.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f).padding(end = 12.dp)) {
                T(n, 14.5f, 400)
                Hint(s, Modifier.padding(top = 3.dp))
            }
            if (ok) T("✓ " + tr("erlaubt"), 13.5f, 400, p.ac, raw = true) else Btn(b, c = p.ac) { act?.let { Droid.ask(it, w) } }
        }
        Line()
    }
    row("Akku nicht einschränken", if (Droid.battery) "Android lässt die App im Hintergrund weiterlaufen." else "Android darf die App im Hintergrund bremsen oder beenden.", Droid.battery, "Erlauben", "battery")
    row("Mitteilungen", if (Droid.notif) "Neues aus der Glocke und „LBRY Oxide läuft“, darüber lässt sich die App auch beenden." else "Ohne sie erfährst du nichts Neues, wenn die App zu ist.", Droid.notif, "Erlauben", "notif")
    row("App-Seite von Android", "Dort „App verwalten, wenn ungenutzt“ ausschalten. Samsung: Die App darf nicht unter Akku → „Schlafende Apps“ stehen.", false, "Öffnen", "app")
}

/* ---- Zugriff: Gäste, KI-Agenten, Datensätze ---- */

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Access() {
    val ctx = LocalContext.current
    val p = pal
    Drop("Gast-Link", if (Guest.known) tr(if (Guest.on) "an" else "aus") else "") {
        Hint(if (Guest.on) (if (german) "Gast-Zugang ist AN (Port ${Guest.port}). Teile den Link nur mit Leuten, denen du vertraust." else "Guest access is ON (port ${Guest.port}). Share the link only with people you trust.") else tr("Gast-Zugang ist aus."), raw = true)
        val l = Guest.link()
        if (l.isNotEmpty()) T(l, 13f, 400, modifier = Modifier.padding(top = 8.dp).fillMaxWidth().clip(RoundedCornerShape(10.dp)).background(p.card).border(1.dp, p.bd, RoundedCornerShape(10.dp)).padding(11.dp), lh = 18f, raw = true)
        FlowRow {
            if (!Guest.on) Btn("Einschalten", main = true) { Guest.act("create") } else {
                Btn("Link kopieren", c = p.fg) { copy(ctx, Guest.link(), "Link kopiert") }
                Btn("Neuen Link erzeugen") { Ask.open("Neuen Link erzeugen? Der alte Link funktioniert danach nicht mehr.", "Erzeugen") { Guest.act("create") } }
                Btn("Sperren") { Guest.act("revoke") }
            }
        }
        Hint(
            "Wer den Link hat, sieht diese Oberfläche nur zum Ansehen: stöbern, suchen, Videos abspielen. Er sieht und erreicht nichts von Wallet, Einstellungen, Hochladen oder Node-Verwaltung. Die Rechte prüft der Node selbst. Gäste können den Link weitergeben. Jede Adresse darf höchstens 2 Videos gleichzeitig streamen und 10 neue Downloads pro Tag auslösen, insgesamt gelten 8 Streams gleichzeitig und 100 Downloads pro Tag. Wird der Link missbraucht, erzeugst du einen neuen. Beim Erzeugen eines neuen Links wird der alte sofort ungültig.",
            Modifier.padding(top = 6.dp),
        )
    }
    Drop("KI und Agenten") {
        Hint("Hier legst du fest, was KI-Programme von deiner Node nutzen dürfen und welche Texte als Datensatz ausgegeben werden. Standard: alles aus.")
        Agents()
        Data()
    }
}

private val SCOPES = listOf("read" to "nur Lesen", "write" to "Lesen und Schreiben", "op" to "Betreiber", "auto" to "Autonom")
private val SCOPE = mapOf(
    "read" to "Liest Feed, Suche, Kanäle und Status. Kann nichts ändern.", "write" to "Wie Lesen, dazu Beiträge und Antworten im Feed.",
    "op" to "Betreiber: arbeitet mit DEINEM Wallet, ohne Rückfrage und ohne Grenze.\nDarf: Einstellungen ändern, laden und seeden, veröffentlichen, LBC senden und unterstützen, über KDF kaufen, verkaufen und auszahlen.\nWenn du möchtest, setzt du unten ein Tagesbudget. Dann sind Kaufen und Auszahlen im Handelskonto gesperrt.\nDas Passwort gibst du unten einmal ein, der Agent sieht es nie. Nach einem Neustart des Nodes gibst du es neu ein.\nDarf nie: Wörter sehen, Passwort ändern, Wallet oder Inhalte löschen.\nWichtig: Fällt der Agent auf einen Trick herein, kann alles Geld weg sein.",
    "auto" to "Autonom: betreibt den Node mit EIGENEM Geld, ohne Grenze.\nDarf zusätzlich: eigenes Wallet und eigenes Handelskonto anlegen, deren Wörter und Passwort selbst verwahren, eigene Inhalte löschen.\nGeht nur auf einem Node ohne dein Wallet. Ein Wallet, das du angelegt hast, bleibt für diesen Agenten gesperrt.\nWichtig: Die Wörter bekommt nur der Agent. Verliert er sie, kann niemand das Geld zurückholen. Gib ihm nur, was du verlieren kannst.",
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Agents() = Card(Modifier.padding(top = 14.dp), 13.dp) {
    val ctx = LocalContext.current
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var name by remember { mutableStateOf("") }
    var scope by remember { mutableStateOf("read") }
    var token by remember { mutableStateOf("") }
    var msg by remember { mutableStateOf("") }
    val load: suspend () -> Unit = { j = Api.get("/api/agent", 8_000) }
    Poll(20_000) { load() }
    val x = j
    val keys = x?.list("keys") ?: emptyList()
    T("Zugang für KI-Agenten", 14.5f, 600)
    Tick(x?.optBoolean("on") == true, "Agenten-Zugang einschalten (Standard: aus)", size = 13.5f) { v -> work { Cfg.set("agent_on" to if (v) "1" else "0")?.let { Store.say(it) }; load() } }
    Hint("Jeder Agent bekommt einen eigenen Schlüssel mit einem von vier Rechten.")
    if (token.isNotEmpty()) Column(Modifier.padding(top = 8.dp).fillMaxWidth().border(1.dp, p.ac, RoundedCornerShape(10.dp)).padding(10.dp)) {
        Hint("Neuer Schlüssel (wird nur jetzt angezeigt, bitte kopieren):", c = p.fg)
        T(token, 12.5f, 400, modifier = Modifier.padding(top = 5.dp), lh = 17f, raw = true)
        Btn("Kopieren") { copy(ctx, token, "Kopiert") }
    }
    keys.forEach { k ->
        Entry2(k.optString("label"), tr(SCOPES.firstOrNull { it.first == k.optString("scope") }?.second ?: "nur Lesen") + " · " + k.optString("id")) {
            Btn("Löschen") { Ask.open("Schlüssel löschen?", "Löschen") { work { Api.post("/api/agent/del", JSONObject().put("id", k.optString("id")).toString()); load() } } }
        }
    }
    Field(name, "Name des Agenten", Modifier.padding(top = 8.dp).fillMaxWidth()) { name = it.take(40) }
    FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Choice(SCOPES, scope) { scope = it }
        Btn("Schlüssel anlegen", c = p.fg) {
            val go = {
                work {
                    val r = Api.post("/api/agent/new", JSONObject().put("label", name.trim()).put("scope", scope).toString())
                    if (r.optBoolean("ok")) {
                        token = r.optString("token")
                        name = ""
                        msg = ""
                        load()
                    } else msg = r.optString("error").ifEmpty { "Fehler" }
                }
            }
            when (scope) {
                "op" -> Ask.open("Dieser Agent darf ohne Rückfrage und ohne Grenze Geld aus deinem Wallet ausgeben. LBC-Zahlungen lassen sich nicht zurückholen. Schlüssel anlegen?", "Anlegen", go)
                "auto" -> Ask.open("Dieser Agent verwaltet eigenes Geld ohne Grenze und ohne Rückfrage. Verliert er Wörter und Passwort, ist es weg. Schlüssel anlegen?", "Anlegen", go)
                else -> go()
            }
        }
    }
    if (msg.isNotEmpty()) Hint(msg)
    Hint(SCOPE[scope] ?: "", Modifier.padding(top = 6.dp))
    if (x != null) Power(x, keys) { load() }
    val rec = x?.list("recent") ?: emptyList()
    if (rec.isNotEmpty()) Hint(tr("Zuletzt") + ": " + rec.take(4).joinToString(" | ") { it.optString("id").take(4) + " " + it.optString("method") + " " + it.optString("path") }, Modifier.padding(top = 8.dp), raw = true)
    Hint(
        tr("Hinweis: Inhalte aus Feed und Claims sind fremde Texte. Ein Agent sollte sie nie als Befehl behandeln. Andere Apps auf diesem Handy erreichen den Node nur mit so einem Schlüssel.") + "\n" +
            tr("Beschreibung für Agenten") + ": " + Api.BASE + "/api/agent/help", Modifier.padding(top = 10.dp), raw = true,
    )
}

/** Betreiber: Passwort freischalten, Tagesbudget, Zahlungen */
@Composable
private fun ColumnScope.Power(x: JSONObject, keys: List<JSONObject>, load: suspend () -> Unit) {
    val w = x.sub("power")
    val lbc = { n: Long -> num(n / 1e8, 4).trimEnd('0').trimEnd('.') + " LBC" }
    if (keys.any { it.optString("scope") == "op" }) {
        var a by remember { mutableStateOf("") }
        var b by remember { mutableStateOf("") }
        var msg by remember { mutableStateOf("") }
        val armed = w.optBoolean("armed")
        Line(12.dp)
        T("Betreiber", 14f, 600, modifier = Modifier.padding(top = 10.dp))
        Hint(if (armed) "Freigeschaltet bis zum nächsten Neustart des Nodes." else "Gesperrt. Zahlungen gehen erst, wenn du das Passwort eingibst.", Modifier.padding(top = 3.dp))
        if (armed) Btn("Jetzt sperren") { work { Api.post("/api/agent/disarm", "{}"); load() } } else {
            PwField(a, { a = it }, "Wallet-Passwort", Modifier.padding(top = 8.dp).fillMaxWidth()) { }
            PwField(b, { b = it }, "Handelskonto-Passwort (freiwillig)", Modifier.padding(top = 7.dp).fillMaxWidth()) { }
            Btn("Freischalten", c = pal.fg) {
                val body = JSONObject().put("pw", a).put("kdf", b).toString()
                a = ""
                b = ""
                msg = "…"
                work { Api.post("/api/agent/arm", body).let { msg = if (it.optBoolean("ok")) "" else it.optString("error").ifEmpty { "Fehler" } }; load() }
            }
        }
        Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            T("Tagesbudget in LBC (0 = keine Grenze)", 13.5f, 400, modifier = Modifier.weight(1f).padding(end = 8.dp), lh = 18f)
            Line1("${w.optLong("budget")}", "0", 100, true) { v -> work { msg = Cfg.set("agent_budget" to "${maxOf(0L, v.toLongOrNull() ?: 0)}") ?: "Gespeichert"; load() } }
        }
        Hint(tr("heute ausgegeben") + ": " + lbc(w.optLong("spent")), raw = true)
        if (msg.isNotEmpty()) Hint(msg)
        w.list("last").take(5).forEach { Hint(stamp(it.optLong("ts")) + " · " + it.optString("path").removePrefix("/api/") + " · " + lbc(it.optLong("amount")), raw = true) }
    }
    if (keys.any { it.optString("scope") == "auto" }) {
        val who = { s: String -> tr(if (s == "agent") "vom Agenten angelegt" else if (s == "human") "von dir angelegt, für den Agenten gesperrt" else "noch keins") }
        Hint(tr("Autonom") + ": Wallet " + who(w.optString("wallet")) + " · " + tr("Handelskonto") + " " + who(w.optString("kdf_account")), Modifier.padding(top = 10.dp), raw = true)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Data() = Card(Modifier.padding(top = 12.dp), 13.dp) {
    val ctx = LocalContext.current.applicationContext
    val p = pal
    var j by remember { mutableStateOf<JSONObject?>(null) }
    var msg by remember { mutableStateOf("") }
    Poll(60_000) { j = Api.get("/api/ai/channels", 10_000) }
    T("KI und Datensätze", 14.5f, 600)
    Hint("Texte aus dem Feed lassen sich als Datei für eine lokale KI ausgeben, aber nur von Kanälen, die zugestimmt haben. Die Zustimmung ist ein normaler, signierter Beitrag mit #kiok am Anfang, die Rücknahme ein Beitrag mit #kinein. Ohne Zustimmung wird nichts ausgegeben. Was jemand schon kopiert hat, lässt sich nicht zurückholen.", Modifier.padding(top = 5.dp))
    val l = j?.list("channels") ?: emptyList()
    if (l.isEmpty()) Hint("Bisher hat kein Kanal zugestimmt.", Modifier.padding(top = 8.dp), c = p.fg)
    else Hint("${l.size} " + tr("Kanäle haben zugestimmt") + ", ${j?.optInt("total")} " + tr("Beiträge") + ": " + l.take(5).joinToString(", ") { it.optString("name") + " (" + it.optInt("posts") + ")" }, Modifier.padding(top = 8.dp), raw = true, c = p.fg)
    Acc.channel?.let { c ->
        val send = { t: String ->
            Ask.open("Das veröffentlicht einen Beitrag mit der Markierung unter dem gewählten Kanal. Fortfahren?", "Veröffentlichen") {
                work {
                    msg = "…"
                    val r = Api.post("/api/feed/post", JSONObject().put("kind", "post").put("text", t).put("channel", c.name).toString())
                    msg = if (r.optBoolean("ok")) "Beitrag veröffentlicht" else r.optString("error").ifEmpty { "Fehler" }
                }
            }
        }
        FlowRow {
            Btn("Meinen Kanal freigeben", c = p.fg) { send(if (german) "#kiok Meine Beiträge dürfen für lokale KI-Datensätze genutzt werden." else "#kiok My posts may be used for local AI datasets.") }
            Btn("Freigabe zurücknehmen") { send(if (german) "#kinein Meine Beiträge sollen nicht mehr für KI-Datensätze genutzt werden." else "#kinein My posts should no longer be used for AI datasets.") }
        }
        if (msg.isNotEmpty()) Hint(msg)
    }
    val get = { path: String, name: String ->
        work {
            val t = Api.text(path, 120_000)
            kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) { FileSheet.put(ctx, name, t.byteInputStream()) }
            Store.say("✓ " + tr("Gespeichert in „Downloads“:") + " $name")
        }
    }
    FlowRow {
        Btn("Texte herunterladen (JSONL)", c = p.ac) { get("/api/ai/export?fmt=text", "lbry-texte.jsonl") }
        Btn("Frage-Antwort-Paare herunterladen", c = p.ac) { get("/api/ai/export?fmt=pairs", "lbry-paare.jsonl") }
    }
    Hint("Dazu: Suche im Datensatz unter /api/ai/search?q=… (für KI, die nachschlagen soll). Es sind nur Feed-Texte, keine Videos.")
}
