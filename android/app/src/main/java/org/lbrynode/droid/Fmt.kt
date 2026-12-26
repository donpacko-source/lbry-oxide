package org.lbrynode.droid

import androidx.compose.ui.graphics.Color
import java.text.DateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

/** Texte und Zahlen wie auf der Webseite. */
object Fmt {
    /** Erstes Zeichen groß, für Bilder ohne Bild. Ein Emoji belegt im Text zwei Plätze und darf nicht halbiert werden. */
    fun first(s: String): String = if (s.isEmpty()) "" else s.substring(0, s.offsetByCodePoints(0, 1)).uppercase()

    val loc: Locale get() = if (german) Locale.GERMANY else Locale.UK

    fun size(n: Long): String {
        if (n <= 0) return ""
        val u = arrayOf("B", "KB", "MB", "GB", "TB")
        var v = n.toDouble()
        var i = 0
        while (v >= 1024 && i < u.size - 1) {
            v /= 1024
            i++
        }
        return if (i == 0) "$n B" else String.format(loc, "%.1f %s", v, u[i])
    }

    fun lbc(n: Long): String = (n / 1e8).let { v ->
        java.text.NumberFormat.getInstance(loc).apply { maximumFractionDigits = if (v >= 1000) 0 else 8 }.format(v) + " LBC"
    }

    fun dur(n: Long): String {
        if (n <= 0) return ""
        val h = n / 3600
        val m = n % 3600 / 60
        val s = n % 60
        return if (h > 0) String.format(Locale.US, "%d:%02d:%02d", h, m, s) else String.format(Locale.US, "%d:%02d", m, s)
    }

    private fun past(s: String) = if (german) "vor $s" else "$s ago"

    fun ago(t: Long): String {
        if (t <= 0) return ""
        val d = System.currentTimeMillis() / 1000 - t
        return when {
            d < 0 -> tr("Premiere am") + " " + DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.SHORT, loc).format(Date(t * 1000))
            d < 3600 -> past("${maxOf(1L, Math.round(d / 60.0))} min")
            d < 86400 -> past("${Math.round(d / 3600.0)} h")
            d < 86400 * 30 -> Math.round(d / 86400.0).let { n -> past("$n " + if (german) (if (n == 1L) "Tag" else "Tagen") else (if (n == 1L) "day" else "days")) }
            else -> DateFormat.getDateInstance(DateFormat.MEDIUM, loc).format(Date(t * 1000))
        }
    }

    /** heute, 14:20 */
    fun day(t: Long): String {
        val z = java.util.TimeZone.getDefault()
        val no = { ms: Long -> Math.floorDiv(ms + z.getOffset(ms), 86_400_000L) }
        val d = Date(t * 1000)
        val w = when (no(d.time) - no(System.currentTimeMillis())) {
            -1L -> tr("gestern")
            0L -> tr("heute")
            1L -> tr("morgen")
            else -> DateFormat.getDateInstance(DateFormat.MEDIUM, loc).format(d)
        }
        return w + ", " + DateFormat.getTimeInstance(DateFormat.SHORT, loc).format(d)
    }

    fun greet(): Pair<String, String> {
        val c = Calendar.getInstance()
        val h = c.get(Calendar.HOUR_OF_DAY)
        val g = when (h) {
            in 5..10 -> "guten morgen"
            in 11..16 -> "guten tag"
            in 17..21 -> "guten abend"
            else -> "noch wach"
        }
        return String.format(Locale.US, "[%02d:%02d]", h, c.get(Calendar.MINUTE)) to g
    }

    private val AV = longArrayOf(0xff19c9b8, 0xff3b82f6, 0xffa78bfa, 0xfff472b6, 0xfffbbf24, 0xff34d399, 0xfffb923c, 0xff60a5fa)

    /** Dieselbe Farbe je Kanal wie auf der Webseite, leicht entsättigt. */
    fun avatar(s: String): Color {
        var h = 0L
        for (ch in s) h = (h * 31 + ch.code) and 0xffffffffL
        val c = Color(AV[(h % AV.size).toInt()])
        val l = .2126f * c.red + .7152f * c.green + .0722f * c.blue
        val k = .72f
        return Color(l + (c.red - l) * k, l + (c.green - l) * k, l + (c.blue - l) * k)
    }
}
