package org.lbrynode.droid

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONObject

class Comment(val id: String, val who: String, val whoId: String, val text: String, val time: Long, val likes: Int, val dislikes: Int, val parent: String)

/** Kommentare unter einem Video oder Kanal: lesen, schreiben, antworten, bewerten. */
class Talk(val claim: String, val author: String) {
    val list = mutableStateListOf<Comment>()
    var total by mutableStateOf(-1)
    var note by mutableStateOf("lade …")
    var more by mutableStateOf(false)
    var top by mutableStateOf(false)
    var reply by mutableStateOf<Comment?>(null)
    var msg by mutableStateOf("")

    /** Die Wallet ist gesperrt: Passwort abfragen und danach [retry] ausführen */
    var retry by mutableStateOf<(() -> Unit)?>(null)
    val mine = mutableStateMapOf<String, String>()
    val open = mutableStateMapOf<String, Boolean>()
    private var page = 0

    fun load(again: Boolean = false) {
        if (again) {
            page = 0
            list.clear()
        }
        val n = page + 1
        Store.scope.launch {
            try {
                val j = Api.get("/api/comments?claim_id=$claim&page=$n", 30_000)
                if (!j.optBoolean("ok")) {
                    note = j.optString("error", "Fehler")
                    return@launch
                }
                page = n
                val a = j.optJSONArray("items")
                val l = (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }.map { c ->
                    Comment(
                        c.optString("id"), Item.clean(c.optString("channel_name")).ifBlank { "anonym" }, c.optString("channel_id"), c.optString("text"), c.optLong("time"),
                        c.optInt("likes"), c.optInt("dislikes"), c.optString("parent_id"),
                    )
                }
                val have = list.map { it.id }.toHashSet()
                list.addAll(l.filter { it.id !in have })
                total = j.optInt("total_items")
                more = n < j.optInt("total_pages")
                note = if (list.isEmpty()) "Noch keine Kommentare." else ""
            } catch (e: Exception) {
                note = "Kommentar-Server nicht erreichbar"
            }
        }
    }

    private suspend fun post(path: String, o: JSONObject): JSONObject = Api.post("/api/comments/$path", o.toString())

    fun send(text: String, done: () -> Unit) {
        val ch = Acc.channel?.name ?: return
        if (text.isBlank()) {
            msg = "Bitte einen Text schreiben"
            return
        }
        msg = "sende …"
        Store.scope.launch {
            try {
                val j = post("create", JSONObject().put("channel", ch).put("claim_id", claim).put("text", text.trim()).put("parent_id", reply?.id ?: ""))
                if (!j.optBoolean("ok")) return@launch fail(j.optString("error", "Fehler")) { send(text, done) }
                msg = "Gesendet."
                reply = null
                done()
                load(true)
            } catch (e: Exception) {
                msg = "Unklar, ob gesendet (keine Antwort). Lade die Kommentare neu."
            }
        }
    }

    private fun fail(e: String, again: () -> Unit) {
        msg = e
        if ("gesperrt" in e) retry = again
    }

    fun react(c: Comment, kind: String) {
        val ch = Acc.channel?.name
        if (ch == null) {
            Store.say("Zum Reagieren brauchst du einen Kanal")
            return
        }
        val old = mine[c.id]
        val act = if (old == kind) (if (kind == "like") "unlike" else "undislike") else kind
        val i = list.indexOfFirst { it.id == c.id }
        if (old == kind) mine.remove(c.id) else mine[c.id] = kind
        fun add(k: String) = (if (mine[c.id] == k) 1 else 0) - (if (old == k) 1 else 0)
        val n = Comment(c.id, c.who, c.whoId, c.text, c.time, maxOf(0, c.likes + add("like")), maxOf(0, c.dislikes + add("dislike")), c.parent)
        if (i >= 0) list[i] = n
        Store.scope.launch {
            val e = try {
                val j = post("react", JSONObject().put("channel", ch).put("comment_id", c.id).put("action", act))
                if (j.optBoolean("ok")) return@launch
                j.optString("error", "Fehler")
            } catch (e: Exception) {
                "nicht erreichbar"
            }
            if (old == null) mine.remove(c.id) else mine[c.id] = old
            val k = list.indexOfFirst { it.id == c.id }
            if (k >= 0) list[k] = c
            fail(e) { react(c, kind) }
        }
    }

    /** In Anzeigereihenfolge: Antworten stehen unter ihrem Kommentar, ab der dritten zugeklappt. */
    fun rows(): List<Pair<Comment, Int>> {
        val kids = list.filter { it.parent.isNotEmpty() }.groupBy { it.parent }
        val ids = list.map { it.id }.toHashSet()
        val o = ArrayList<Pair<Comment, Int>>()
        list.filter { it.parent.isEmpty() }.let { l -> if (top) l.sortedWith(compareByDescending<Comment> { it.likes }.thenByDescending { it.time }) else l }.forEach { c ->
            val k = kids[c.id].orEmpty().sortedBy { it.time }
            o.add(c to 0)
            (if (open[c.id] == true) k else k.take(2)).forEach { o.add(it to 1) }
            if (open[c.id] != true && k.size > 2) o.add(c to -(k.size - 2))
        }
        list.filter { it.parent.isNotEmpty() && it.parent !in ids }.forEach { o.add(it to 1) }
        return o
    }

    fun kids(id: String) = list.count { it.parent == id }
}

/** Die Kommentare als Teil einer Liste. */
fun LazyListScope.talk(t: Talk) {
    item(key = "talkhead") { TalkHead(t) }
    items(t.rows(), key = { (c, n) -> c.id + if (n < 0) "+" else "" }) { (c, n) ->
        if (n < 0) {
            T(tr("weitere Antworten anzeigen") + " (${-n})", 13f, 500, pal.mut, Modifier.padding(start = 38.dp, bottom = 12.dp).tap { t.open[c.id] = true }.padding(vertical = 6.dp))
        } else CommentRow(t, c, n == 1)
    }
    if (t.more) item(key = "talkmore") { T("Mehr laden", 14f, 500, modifier = Modifier.tap { t.load() }.padding(vertical = 10.dp)) }
}

@Composable
private fun TalkHead(t: Talk) {
    val p = pal
    var s by remember(t) { mutableStateOf("") }
    val r = RoundedCornerShape(10.dp)
    Column(Modifier.fillMaxWidth().padding(bottom = 10.dp)) {
        if (Acc.channel != null) {
            t.reply?.let { c ->
                T(tr("Antwort an") + " ${c.who} " + tr("(zum Abbrechen hier tippen)"), 12.5f, 400, p.mut, Modifier.tap { t.reply = null }.padding(vertical = 6.dp))
            }
            BasicTextField(
                s, { s = it.take(2000) }, Modifier.fillMaxWidth().clip(r).background(p.soft).border(1.dp, p.bd, r).padding(12.dp, 11.dp), textStyle = look(14f, 400, p.fg, lh = 20f),
                cursorBrush = SolidColor(p.ac), minLines = 2, maxLines = 6,
                decorationBox = { inner ->
                    Box {
                        if (s.isEmpty()) T("Kommentar schreiben", 14f, 400, p.mut)
                        inner()
                    }
                },
            )
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                T(Item.clean(Acc.channel?.name ?: ""), 12.5f, 400, p.mut, Modifier.weight(1f), max = 1, raw = true)
                T("Senden", 14f, 500, modifier = Modifier.tap { t.send(s) { s = "" } }.padding(10.dp))
            }
        }
        if (t.msg.isNotEmpty()) T(t.msg, 13.5f, 400, p.mut, Modifier.padding(vertical = 6.dp), lh = 19f)
        t.retry?.let { go -> Unlock(t, go) }
        if (t.list.isNotEmpty()) {
            Tabs(listOf("new" to "Neueste", "top" to "Beliebt"), if (t.top) "top" else "new") { t.top = it == "top" }
        } else if (t.note.isNotEmpty()) T(t.note, 15f, 400, modifier = Modifier.padding(top = 4.dp), lh = 21f)
    }
}

@Composable
private fun Unlock(t: Talk, go: () -> Unit) {
    var pw by remember { mutableStateOf("") }
    val run = {
        val s = pw
        pw = ""
        Store.scope.launch {
            val e = Acc.unlock(s)
            if (e != null) t.msg = e else {
                t.retry = null
                t.msg = ""
                go()
            }
        }
        Unit
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        PwField(pw, { pw = it }, "Wallet-Passwort", Modifier.weight(1f), run)
        T("Entsperren", 14f, 500, modifier = Modifier.tap(run).padding(12.dp, 10.dp))
    }
}

@Composable
private fun CommentRow(t: Talk, c: Comment, reply: Boolean) {
    val p = pal
    var full by remember(c.id) { mutableStateOf(false) }
    val long = c.text.length > 380 || c.text.count { it == '\n' } > 6
    Row(Modifier.fillMaxWidth().padding(start = if (reply) 28.dp else 0.dp, bottom = 12.dp)) {
        Avatar(c.who, 28.dp, Chans.img[c.whoId])
        Column(Modifier.padding(start = 10.dp)) {
            Row(Modifier.tap { Reader.close(); Chan.open(c.whoId, c.who) }, verticalAlignment = Alignment.CenterVertically) {
                T(c.who + " ›", 12f, 500, p.mut, Modifier.weight(1f, false), max = 1, raw = true)
                if (c.whoId.isNotEmpty() && c.whoId == t.author) T("Autor", 10.5f, 600, p.ac, Modifier.padding(start = 6.dp))
                T(" · " + Fmt.ago(c.time), 12f, 400, p.mut, max = 1, raw = true)
            }
            T(c.text, 14f, 400, p.fg, Modifier.padding(top = 3.dp), lh = 19.5f, raw = true, max = if (long && !full) 7 else Int.MAX_VALUE)
            if (long) T(if (full) "Weniger" else "Mehr", 13f, 500, p.mut, Modifier.tap { full = !full }.padding(vertical = 5.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Pill(Icons.heart, c.likes, t.mine[c.id] == "like") { t.react(c, "like") }
                Pill(Icons.nope, c.dislikes, t.mine[c.id] == "dislike") { t.react(c, "dislike") }
                if (!reply && Acc.channel != null) Pill(Icons.msg, t.kids(c.id), false) { t.reply = c }
            }
        }
    }
}

@Composable
private fun Pill(d: List<String>, n: Int, on: Boolean, act: () -> Unit) {
    val c = if (on) pal.ac else pal.mut
    Row(Modifier.tap(act).padding(end = 16.dp, top = 5.dp, bottom = 5.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(20.dp), Alignment.Center) { Ic(d, 16.dp, c, stroke = 1.8f) }
        if (n > 0) T("$n", 12f, 500, c, Modifier.padding(start = 4.dp), raw = true)
    }
}
