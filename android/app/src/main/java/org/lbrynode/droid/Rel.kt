package org.lbrynode.droid

/** Angaben zu einer Software-Version: lesbarer Block am Ende der Beschreibung, dieselben Regeln wie auf der Webseite. */
data class Rel(
    val text: String = "", val project: String = "", val version: String = "", val os: String = "", val cpu: String = "", val sha: String = "", val source: String = "",
    val type: String = "", val status: String = "", val reason: String = "", val commit: String = "", val mirror: String = "", val changes: String = "", val auto: Boolean = false,
) {
    val gone: Boolean get() = status.equals("withdrawn", true)

    /** Beschreibung mit angehängtem Block */
    fun build(): String {
        fun c(s: String) = s.replace(Regex("\\s+"), " ").trim().take(60)
        val l = ArrayList<String>()
        fun add(k: String, v: String) {
            if (v.isNotEmpty()) l.add("$k: $v")
        }
        l.add(MARK)
        l.add("Project: " + c(project))
        add("Version", c(version))
        add("Type", c(type))
        add("OS", c(os))
        add("CPU", c(cpu))
        add("SHA-256", sha)
        add("Source", source.trim().take(200))
        add("Commit", c(commit))
        add("Mirror", c(mirror))
        add("Status", c(status))
        add("Reason", reason.replace(Regex("\\s+"), " ").trim().take(200))
        if (changes.isNotBlank()) l.add("Changes:\n" + changes.trim())
        return listOf(text.trim(), l.joinToString("\n")).filter { it.isNotEmpty() }.joinToString("\n\n")
    }

    class Guess(val os: String, val cpu: String, val version: String)

    companion object {
        const val MARK = "--- Release ---"
        private val LINE = Regex("^([A-Za-z0-9-]{2,8}):\\s*(.*)$")
        private val HEX = Regex("[0-9a-f]{64}", RegexOption.IGNORE_CASE)
        private val LINK = Regex("https://[a-z0-9.-]+\\.[a-z]{2,}(/[^\\s\"<>]*)?", RegexOption.IGNORE_CASE)

        fun parse(desc: String): Rel? {
            val i = desc.lastIndexOf(MARK)
            if (i < 0 || i > 0 && desc[i - 1] != '\n') return null
            val l = desc.substring(i + MARK.length).replace(Regex("^\\s*\\n"), "").split("\n")
            val m = HashMap<String, String>()
            var changes = ""
            for ((k, s) in l.withIndex()) {
                if (Regex("(?i)^changes:\\s*$").matches(s)) {
                    changes = l.drop(k + 1).joinToString("\n").trim()
                    break
                }
                LINE.matchEntire(s)?.let { x ->
                    val n = x.groupValues[1].lowercase()
                    m[n] = x.groupValues[2].trim().take(if (n == "sha-256") 64 else if (n == "source" || n == "reason") 200 else 60)
                }
            }
            fun g(k: String) = m[k].orEmpty()
            val r = Rel(
                desc.substring(0, i).trim(), g("project"), g("version"), g("os"), g("cpu"), g("sha-256").takeIf { HEX.matches(it) }.orEmpty().lowercase(), g("source").takeIf { LINK.matches(it) }.orEmpty(),
                g("type"), g("status"), g("reason"), g("commit"), g("mirror"), changes,
            )
            return if (r.project.isNotEmpty() && (r.version.isNotEmpty() || r.type.isNotEmpty())) r else null
        }

        private fun ext(n: String) = Regex("\\.([a-z0-9]{1,10})$", RegexOption.IGNORE_CASE).find(n)?.groupValues?.get(1)?.lowercase().orEmpty()

        /** Betriebssystem, Prozessor und Version aus dem Dateinamen */
        fun guess(name: String): Guess {
            val n = name.lowercase()
            val e = ext(n)
            val os = when {
                e in setOf("exe", "msi", "msix", "appx") || Regex("win(dows|32|64)?(?![a-z])").containsMatchIn(n) && "darwin" !in n -> "Windows"
                e == "apk" || "android" in n -> "Android"
                e == "dmg" || e == "pkg" || Regex("mac ?os|darwin|osx").containsMatchIn(n) -> "macOS"
                e in setOf("deb", "rpm", "appimage", "run") || Regex("linux|debian|ubuntu|raspberry").containsMatchIn(n) -> "Linux"
                else -> ""
            }
            val cpu = when {
                Regex("aarch64|arm64").containsMatchIn(n) -> "ARM64"
                Regex("armv7|armhf").containsMatchIn(n) -> "ARM"
                Regex("x86[_-]?64|amd64|x64|win64").containsMatchIn(n) -> "x86-64"
                Regex("i[36]86|x86|win32").containsMatchIn(n) -> "x86"
                else -> ""
            }
            val v = Regex("(?:^|[^0-9a-z])v?(\\d+(?:\\.\\d+){1,3}(?:-(?:alpha|beta|rc)[.0-9]*\\d|-(?:alpha|beta|rc))?)(?![0-9])").find(n.replace(Regex("x86[_-]64"), ""))
            return Guess(os, cpu, v?.groupValues?.get(1).orEmpty())
        }

        private val PROG = setOf("exe", "msi", "msix", "appx", "apk", "dmg", "pkg", "deb", "rpm", "appimage", "flatpak", "run", "jar")
        private val PACK = setOf("zip", "7z", "rar", "gz", "xz", "bz2", "zst", "tgz")
        private val CUT = Regex("(?:^|[\\s_.(-]+)v?\\d+\\.\\d|[-_ .(](?:win(?:dows|32|64)?|linux|mac(?:os)?|osx|android|darwin|x86|x64|amd64|arm\\w*|i[36]86|setup|installer|portable|version)(?![a-z])", RegexOption.IGNORE_CASE)

        /** Projektname aus einem Dateinamen: alles vor Version und System */
        fun cut(s: String): String = s.split(CUT, 2)[0].replace(Regex("[-_\\s]+"), " ").replace(Regex("^[^\\p{L}\\p{N}]+|[^\\p{L}\\p{N}+#]+$"), "").trim()

        /** Ältere Software ohne Angaben: nur, wenn eine Version zu erkennen ist */
        fun auto(file: String, title: String, desc: String): Rel? {
            val e = ext(file)
            val prog = e in PROG
            if (!prog && e !in PACK) return null
            val g = guess(file)
            val t = guess(title)
            val v = g.version.ifEmpty { t.version }
            if (v.isEmpty() || !prog && g.os.isEmpty() && t.os.isEmpty()) return null
            val p = listOf(cut(file), cut(title)).firstOrNull { it.length in 2..60 && it.any { c -> c.isLetter() } } ?: return null
            return Rel(desc.trim(), p, v, g.os.ifEmpty { t.os }, g.cpu.ifEmpty { t.cpu }, auto = true)
        }

        fun of(file: String, title: String, desc: String): Rel? = parse(desc) ?: auto(file, title, desc)

        /** Gleiches Projekt, auch wenn Groß- und Kleinschreibung, Leer- und Bindestriche abweichen */
        fun key(p: String): String = p.lowercase().replace(Regex("[-_\\s]+"), " ").trim()

        /** Versionen vergleichen: Zahlen als Zahlen, eine Vorabversion liegt vor der fertigen */
        fun cmp(a: String, b: String): Int {
            fun sp(v: String): Pair<List<Long>, String> {
                val m = Regex("^v?([0-9.]*)(.*)$", RegexOption.IGNORE_CASE).find(v.trim())!!
                return m.groupValues[1].split(".").filter { it.isNotEmpty() }.map { it.take(15).toLong() } to m.groupValues[2].replace(Regex("^[-+_ ]"), "").lowercase()
            }
            val (x, p) = sp(a)
            val (y, q) = sp(b)
            for (i in 0 until maxOf(x.size, y.size)) {
                val d = (x.getOrNull(i) ?: 0).compareTo(y.getOrNull(i) ?: 0)
                if (d != 0) return d
            }
            return if (p == q) 0 else if (p.isEmpty()) 1 else if (q.isEmpty()) -1 else p.compareTo(q)
        }
    }
}
