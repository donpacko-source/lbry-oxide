package org.lbrynode.droid

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.SurfaceTexture
import android.media.projection.MediaProjectionConfig
import android.media.projection.MediaProjectionManager
import android.net.Uri
import android.os.Build
import android.view.Surface
import android.view.TextureView
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.abs
import kotlin.math.max

private val R8 = RoundedCornerShape(8.dp)
private val R12 = RoundedCornerShape(12.dp)
private val RED = Color(0xffd9534f)

/** Flacher Knopf wie auf der Webseite: nur Schrift, Hauptknöpfe heller. */
@Composable
private fun Knob(s: String, main: Boolean = false, on: Boolean = true, c: Color? = null, size: Float = 14f, act: () -> Unit) {
    val p = pal
    T(
        s, size, if (main) 500 else 400, (c ?: if (main) p.fg else p.mut).copy(alpha = if (on) 1f else .4f),
        Modifier.clip(R8).tap { if (on) act() }.padding(10.dp, 9.dp), max = 1,
    )
}

@Composable
private fun Rule(top: Dp = 12.dp) = Box(Modifier.padding(top = top).fillMaxWidth().height(1.dp).background(pal.bd))

/** Auswahl in einer Reihe, das Gewählte ist umrandet. */
@Composable
fun <V> Pick(label: String, all: List<Pair<V, String>>, on: V, act: (V) -> Unit) {
    val p = pal
    T(label, 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 5.dp))
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(2.dp, 3.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        all.forEach { (k, n) ->
            val sel = k == on
            T(n, 13f, 400, if (sel) p.fg else p.mut, Modifier.clip(R8).border(2.dp, if (sel) p.ac else Color.Transparent, R8).tap { act(k) }.padding(12.dp, 8.dp), max = 1)
        }
    }
}

@Composable
fun Colors(label: String, on: Int, act: (Int) -> Unit) {
    val p = pal
    T(label, 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 5.dp))
    Row(Modifier.padding(2.dp, 3.dp), horizontalArrangement = Arrangement.spacedBy(9.dp)) {
        Art.COLORS.forEach { c ->
            Box(Modifier.size(34.dp).border(2.dp, if (c == on) p.ac else Color.Transparent, CircleShape).padding(1.dp).background(Color(c), CircleShape).border(1.dp, p.bd, CircleShape).tap { act(c) })
        }
    }
}

@Composable
private fun Check(s: String, on: Boolean, act: () -> Unit) {
    val p = pal
    Row(Modifier.fillMaxWidth().padding(top = 6.dp).tap(act).padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(18.dp).background(if (on) p.ac else p.soft, RoundedCornerShape(5.dp)).border(1.dp, if (on) p.ac else p.mut.copy(alpha = .5f), RoundedCornerShape(5.dp)), Alignment.Center) {
            if (on) Ic(listOf("M5 12.5l4.5 4.5L19 7.5"), 13.dp, Color(0xff041014), stroke = 3f)
        }
        T(s, 14f, 400, modifier = Modifier.padding(start = 9.dp), lh = 19f)
    }
}

@Composable
private fun Radio(title: String, text: String, on: Boolean, act: () -> Unit) {
    val p = pal
    Row(Modifier.fillMaxWidth().padding(top = 10.dp).tap(act)) {
        Box(Modifier.padding(top = 1.dp).size(17.dp).border(if (on) 5.dp else 1.dp, if (on) p.ac else p.mut, CircleShape))
        Column(Modifier.padding(start = 11.dp)) {
            T(title, 14f, 700)
            T(text, 14f, 400, p.mut, Modifier.padding(top = 3.dp), lh = 20f)
        }
    }
}

@Composable
private fun Field(v: String, set: (String) -> Unit, hint: String, modifier: Modifier = Modifier, lines: Int = 1, maxLen: Int = 300) {
    val p = pal
    val say = tr(hint)
    BasicTextField(
        v, { set(it.take(maxLen)) }, modifier.clip(R12).background(p.soft).border(1.dp, p.bd, R12).padding(12.dp, 11.dp).semantics { contentDescription = say },
        textStyle = look(14f, 400, p.fg, lh = 20f), cursorBrush = SolidColor(p.ac), singleLine = lines == 1, minLines = lines, maxLines = if (lines == 1) 1 else 6,
        decorationBox = { inner ->
            Box {
                if (v.isEmpty()) T(hint, 14f, 400, p.mut, lh = 20f)
                inner()
            }
        },
    )
}

/** Zeitfeld: übernimmt beim Verlassen oder mit „Fertig“, bei Unsinn bleibt der alte Wert. */
@Composable
private fun TimeField(v: Double, w: Dp = 92.dp, set: (Double) -> Unit) {
    val p = pal
    val focus = LocalFocusManager.current
    var s by remember(v) { mutableStateOf(Studio.clock(v)) }
    var had by remember { mutableStateOf(false) }
    val take = {
        val t = Studio.parse(s)
        if (t != null && abs(t - v) > .04) set(t)
        s = Studio.clock(v)
    }
    BasicTextField(
        s, { s = it.take(12) },
        Modifier.width(w).onFocusChanged {
            if (had && !it.isFocused) take()
            had = it.isFocused
        }.clip(R12).background(p.soft).border(1.dp, p.bd, R12).padding(10.dp, 9.dp),
        textStyle = look(14f, 400, p.fg), singleLine = true, cursorBrush = SolidColor(p.ac),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Text, imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
    )
}

@Composable
private fun Fold(title: String, open: Boolean, flip: () -> Unit, content: @Composable () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(top = 8.dp).tap(flip).padding(vertical = 7.dp), verticalAlignment = Alignment.CenterVertically) {
        T(if (open) "▼" else "▶", 10f, 400)
        T(title, 14f, 400, modifier = Modifier.padding(start = 7.dp))
    }
    if (open) content()
}

private fun day(t: Long): String = SimpleDateFormat(if (german) "dd.MM., HH:mm" else "MM/dd, hh:mm a", if (german) Locale.GERMANY else Locale.US).format(Date(t * 1000))

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun StudioScreen() {
    val p = pal
    BackHandler { Studio.leave() }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = Side)) {
        T(
            "‹ Creator", 14f, 400, p.mut,
            Modifier.padding(top = 10.dp).tap {
                Studio.leave()
                openArea("upload")
            }.padding(vertical = 10.dp),
        )
        T(tr("Studio").uppercase(), 12f, 500, p.mut, Modifier.padding(top = 12.dp), ls = .12f)
        T("Schneide, teile und verbinde deine Videos vor dem Veröffentlichen. Gerechnet wird hier auf dem Handy. Das Original bleibt unverändert.", 14f, 400, p.mut, Modifier.padding(top = 10.dp), lh = 20f)
        Files()
        Sources()
        if (Studio.msg.isNotEmpty()) T(Studio.msg, 14f, 400, p.mut, Modifier.padding(top = 6.dp), lh = 20f)
        if (Studio.clips.isNotEmpty()) {
            var design by remember { mutableStateOf(false) }
            Preview(design && Studio.exact)
            Parts()
            Rule(14.dp)
            T("Ergebnis", 16f, 700, modifier = Modifier.padding(top = 12.dp))
            Radio("Schnell", "Fertig in Sekunden und ohne Qualitätsverlust. Ein Teil kann etwas früher beginnen, weil nur an bestimmten Bildern geschnitten werden kann.", !Studio.exact) {
                Studio.exact = false
                Studio.key()
            }
            Radio("Genau", "Schneidet auf das Bild genau und gleicht verschiedene Videos an. Das Video wird neu berechnet und braucht deutlich länger.", Studio.exact) {
                Studio.exact = true
                Studio.key()
            }
            if (Studio.exact) Exact(design) { design = !design }
            Field(Studio.title, { Studio.title = it }, "Name der neuen Datei (optional)", Modifier.padding(top = 12.dp).fillMaxWidth(), maxLen = 100)
            Box(Modifier.padding(top = 8.dp)) { Knob("Video erstellen", true, !Studio.busy) { Studio.make() } }
        }
        Result()
        Gap(40.dp)
    }
}

@Composable
private fun Files() {
    val p = pal
    val l = Studio.files
    var more by remember { mutableStateOf(false) }
    var sure by remember { mutableStateOf("") }
    LaunchedEffect(sure) {
        if (sure.isNotEmpty()) {
            delay(4_000)
            sure = ""
        }
    }
    T(tr("Dateien auf dem Node") + if (l.isNullOrEmpty()) "" else " (${l.size})", 16f, 700, modifier = Modifier.padding(top = 16.dp, bottom = 6.dp))
    if (l == null) return T("lade …", 14f, 400, p.mut)
    if (l.isEmpty()) T("Keine Videodatei da. Hole zuerst eine von deinem Handy.", 14f, 400, p.mut, lh = 20f)
    (if (more) l else l.take(5)).forEach { x ->
        Box(Modifier.fillMaxWidth().height(1.dp).background(p.bd))
        Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                BasicText(x.name, style = look(16f, 400, p.fg, lh = 21f), maxLines = 3)
                val s = if (x.busy) tr("wird gerade vorbereitet") else if (x.done) tr("schon vorbereitet") else ""
                T(listOf(Fmt.size(x.size), if (x.time > 0) day(x.time) else "", s).filter { it.isNotEmpty() }.joinToString(" · "), 14f, 400, p.mut, Modifier.padding(top = 2.dp))
            }
            Knob(if (Studio.clips.isEmpty()) "Bearbeiten" else "Anhängen", true, !Studio.busy) { Studio.add(x.name) }
            Knob(if (sure == x.name) "Wirklich?" else "Löschen", on = !x.busy && !Studio.busy, c = if (sure == x.name) RED else null) {
                if (sure == x.name) {
                    sure = ""
                    Studio.delete(x.name)
                } else sure = x.name
            }
        }
    }
    if (l.size > 5) Knob(if (more) "Weniger zeigen" else "Alle zeigen") { more = !more }
    if (Studio.others > 0) T(tr("Dateien, die kein Video und kein Ton sind, findest du unter „Hochladen“") + ": ${Studio.others}", 14f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 20f)
}

/** Video holen, Kamera, Bildschirmaufnahme. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Sources() {
    val p = pal
    val ctx = LocalContext.current
    var box by remember { mutableStateOf(false) }
    var mic by remember { mutableStateOf(true) }
    var face by remember { mutableStateOf(false) }
    var high by remember { mutableIntStateOf(720) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { if (it != null) Studio.bring(it) }
    val cam = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        val f = Shot.file
        Shot.file = null
        if (f != null) if (f.length() > 1000) Studio.recorded(f) else f.delete()
    }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val d = r.data
        if (r.resultCode == Activity.RESULT_OK && d != null) {
            box = false
            try {
                Rec.start(ctx, r.resultCode, d, mic && granted(ctx), high, face && granted(ctx, Manifest.permission.CAMERA))
            } catch (e: Exception) {
                Studio.msg = "Aufnahme nicht möglich"
            }
        }
    }
    val go = {
        val m = ctx.getSystemService(Context.MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        ask.launch(if (Build.VERSION.SDK_INT >= 34) m.createScreenCaptureIntent(MediaProjectionConfig.createConfigForDefaultDisplay()) else m.createScreenCaptureIntent())
    }
    val perm = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
        if (mic && !granted(ctx)) {
            mic = false
            Studio.msg = "Ohne Freigabe für das Mikrofon wird ohne Ton aufgenommen."
        }
        if (face && !granted(ctx, Manifest.permission.CAMERA)) {
            face = false
            Studio.msg = "Kamera oder Mikrofon nicht freigegeben, es läuft nur der Bildschirm."
        }
        go()
    }
    val film = {
        try {
            Studio.dir.mkdirs()
            val f = File(Studio.dir, "." + Studio.stamp() + ".mp4")
            Shot.file = f
            val u: Uri = FileProvider.getUriForFile(ctx, ctx.packageName + ".dateien", f)
            cam.launch(Intent(android.provider.MediaStore.ACTION_VIDEO_CAPTURE).putExtra(android.provider.MediaStore.EXTRA_OUTPUT, u).addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_READ_URI_PERMISSION))
        } catch (e: Exception) {
            Shot.file = null
            Studio.msg = "Auf diesem Handy wurde keine Kamera-App gefunden."
        }
    }
    // Weil die App für Live selbst die Kamera benutzt, verlangt Android die Freigabe auch für die Kamera-App
    val lens = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { if (it) film() else Studio.msg = "Kamera nicht freigegeben." }
    FlowRow(Modifier.padding(top = 8.dp)) {
        Knob("Video vom Handy holen", true, !Studio.busy) { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.VideoOnly)) }
        Knob("Filmen", on = !Studio.busy && !Rec.on) { if (granted(ctx, Manifest.permission.CAMERA)) film() else lens.launch(Manifest.permission.CAMERA) }
        Knob("Bildschirm aufnehmen", on = !Studio.busy) { box = !box }
    }
    if (Rec.on) {
        var secs by remember { mutableIntStateOf(0) }
        LaunchedEffect(Unit) {
            while (true) {
                secs = ((android.os.SystemClock.elapsedRealtime() - Rec.since) / 1000).toInt()
                delay(500)
            }
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            T("● " + Fmt.dur(secs.toLong()), 14f, 600, RED, Modifier.padding(start = 10.dp, end = 6.dp))
            Knob("Aufnahme beenden", true) { Rec.stop(ctx) }
        }
    } else if (box) {
        Column(Modifier.fillMaxWidth().padding(top = 8.dp).border(1.dp, p.bd, R12).padding(14.dp)) {
            T("Bildschirm aufnehmen", 15f, 700)
            T("Android fragt gleich nach der Freigabe. Danach kannst du andere Apps öffnen, beendet wird über die Mitteilung oder hier. Aufgenommen wird der Ton vom Mikrofon, nicht der Ton anderer Apps.", 14f, 400, p.mut, Modifier.padding(top = 6.dp), lh = 20f)
            Pick("Qualität", listOf(720 to "Normal (720p)", 1080 to "Hoch (1080p)"), high) { high = it }
            Check("Mikrofon aufnehmen", mic) { mic = !mic }
            Check("Bildschirm mit Kamera in der Ecke", face) { face = !face }
            Knob("Aufnahme starten", true) {
                val need = listOfNotNull(if (mic) Manifest.permission.RECORD_AUDIO else null, if (face) Manifest.permission.CAMERA else null).filter { !granted(ctx, it) }
                if (need.isEmpty()) go() else perm.launch(need.toTypedArray())
            }
        }
    }
}

/** Datei, in die die Kamera-App gerade schreibt. */
private object Shot {
    var file: File? = null
}

private fun granted(c: Context, p: String = Manifest.permission.RECORD_AUDIO) = ContextCompat.checkSelfPermission(c, p) == PackageManager.PERMISSION_GRANTED

/** Bild des Players. Der Schnitt nimmt hier auch das Standbild für die Gestaltung ab. */
@SuppressLint("ClickableViewAccessibility")
@Composable
private fun Preview(design: Boolean) {
    val k = Studio.current ?: return
    var tex by remember { mutableStateOf<TextureView?>(null) }
    var frames by remember { mutableIntStateOf(0) }
    val conf = LocalConfiguration.current
    if (k.meta.video) {
        val ratio = (k.meta.w.toFloat() / max(1, k.meta.h)).coerceIn(.3f, 4f)
        val h = minOf((conf.screenWidthDp - 24) / ratio, conf.screenHeightDp * .46f)
        Box(Modifier.padding(top = 10.dp).fillMaxWidth().clip(R12).background(Color.Black).tap { Studio.toggle() }, Alignment.Center) {
            AndroidView(
                factory = { c ->
                    TextureView(c).apply {
                        surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                            private var s: Surface? = null

                            override fun onSurfaceTextureAvailable(st: SurfaceTexture, w: Int, h: Int) {
                                s = Surface(st).also { Studio.exo?.setVideoSurface(it) }
                            }

                            override fun onSurfaceTextureSizeChanged(st: SurfaceTexture, w: Int, h: Int) {}

                            override fun onSurfaceTextureDestroyed(st: SurfaceTexture): Boolean {
                                Studio.exo?.clearVideoSurface(s)
                                s?.release()
                                s = null
                                return true
                            }

                            override fun onSurfaceTextureUpdated(st: SurfaceTexture) {
                                if (!Studio.playing) frames++
                            }
                        }
                        tex = this
                    }
                },
                modifier = Modifier.height(h.dp).aspectRatio(ratio, true),
                onRelease = { tex = null },
            )
        }
    }
    LaunchedEffect(frames, Studio.playing, design, k) {
        if (!design || Studio.playing) return@LaunchedEffect
        delay(80)
        val m = k.meta
        val f = 720f / max(m.w, m.h).coerceAtLeast(1)
        val t = tex
        if (t != null && t.isAvailable) t.getBitmap(max(1, (m.w * f).toInt()), max(1, (m.h * f).toInt()))?.let { Studio.still = it }
    }
    Timeline(k)
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Knob(if (Studio.playing) "❚❚" else "▶", size = 13f) { Studio.toggle() }
        T(Studio.clock(Studio.pos), 14f, 400, pal.mut, Modifier.width(66.dp).padding(start = 4.dp))
        Knob("Anfang hier", size = 13f) { Studio.start(Studio.pos) }
        Knob("Ende hier", size = 13f) { Studio.end(Studio.pos) }
        Knob("Hier teilen", size = 13f) { Studio.split() }
    }
    Row(Modifier.padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        T("Von", 14f, 400, pal.mut)
        TimeField(k.a) { Studio.start(it) }
        T("Bis", 14f, 400, pal.mut)
        TimeField(k.b) { Studio.end(it) }
    }
    T(Studio.keyNote, 14f, 400, pal.mut, Modifier.padding(top = 6.dp).heightIn(min = 18.dp))
}

@Composable
private fun Timeline(k: Clip) {
    val p = pal
    Canvas(
        Modifier.padding(top = 10.dp).fillMaxWidth().height(44.dp).clip(RoundedCornerShape(10.dp)).background(p.soft).border(1.dp, p.bd, RoundedCornerShape(10.dp))
            .pointerInput(k) {
                awaitEachGesture {
                    val d = awaitFirstDown()
                    val w = size.width.toFloat().coerceAtLeast(1f)
                    val dur = k.meta.dur
                    val xa = (k.a / dur * w).toFloat()
                    val xb = (k.b / dur * w).toFloat()
                    val r = 22.dp.toPx()
                    val da = abs(d.position.x - xa)
                    val db = abs(d.position.x - xb)
                    val what = if (da <= r && da <= db) 0 else if (db <= r) 1 else 2
                    val put = { x: Float ->
                        val t = (x / w).coerceIn(0f, 1f) * dur
                        when (what) {
                            0 -> {
                                Studio.start(t)
                                Studio.seek(k.a)
                            }
                            1 -> {
                                Studio.end(t)
                                Studio.seek(max(k.a, k.b - .05))
                            }
                            else -> Studio.seek(t)
                        }
                    }
                    d.consume()
                    if (what == 2) put(d.position.x)
                    drag(d.id) {
                        it.consume()
                        put(it.position.x)
                    }
                }
            },
    ) {
        val xa = (k.a / k.meta.dur * size.width).toFloat()
        val xb = (k.b / k.meta.dur * size.width).toFloat()
        val x = (Studio.pos / k.meta.dur * size.width).toFloat().coerceIn(0f, size.width)
        val b = 4.dp.toPx()
        drawRect(Color(0x472e9e5b), Offset(xa, 0f), Size(max(0f, xb - xa), size.height))
        drawRect(p.ac, Offset(xa.coerceIn(0f, size.width - b), 0f), Size(b, size.height))
        drawRect(p.ac, Offset((xb - b).coerceIn(0f, size.width - b), 0f), Size(b, size.height))
        drawRect(p.fg, Offset(x - 1.dp.toPx(), 0f), Size(2.dp.toPx(), size.height))
    }
}

@Composable
private fun Parts() {
    val p = pal
    Row(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        T("Deine Teile", 16f, 700, modifier = Modifier.weight(1f))
        T(tr("Gesamtlänge") + " " + Studio.clock(Studio.total), 14f, 400, p.mut)
    }
    Studio.clips.forEachIndexed { i, x ->
        val on = i == Studio.cur
        Box(Modifier.fillMaxWidth().height(1.dp).background(p.bd))
        Row(Modifier.fillMaxWidth().tap { Studio.go(i) }.padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
            T("${i + 1}", 14f, 400, p.mut, Modifier.width(18.dp))
            Column(Modifier.weight(1f)) {
                BasicText(x.name, style = look(16f, if (on) 600 else 400, if (on) p.ac else p.fg), maxLines = 1, overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis)
                T(Studio.clock(x.a) + " – " + Studio.clock(x.b) + " · " + Studio.clock(x.b - x.a), 14f, 400, p.mut, Modifier.padding(top = 2.dp))
            }
            Knob("▲", on = i > 0) { Studio.move(i, -1) }
            Knob("▼", on = i < Studio.clips.size - 1) { Studio.move(i, 1) }
            Knob("✕") { Studio.drop(i) }
        }
    }
    Knob("Alles ansehen", size = 13f) { Studio.playAll() }
}

@Composable
private fun Exact(design: Boolean, flip: () -> Unit) {
    val video = Studio.clips.any { it.meta.video }
    Column(Modifier.padding(start = 26.dp)) {
        if (video) {
            Pick("Größe", listOf(0 to "Wie im Original", 1080 to "Höchstens 1080p", 720 to "Höchstens 720p", 480 to "Höchstens 480p"), Studio.height) { Studio.height = it }
            Check("Hochformat für Shorts (Seiten werden abgeschnitten)", Studio.vertical) { Studio.vertical = !Studio.vertical }
        }
        Check("Lautstärke angleichen", Studio.loud) { Studio.loud = !Studio.loud }
        if (video) {
            Fold("Filter, Rahmen, Text und Logo", design, flip) { Design() }
            var subs by remember { mutableStateOf(false) }
            Fold(tr("Untertitel") + if (Studio.art.subs.isEmpty()) "" else " (${Studio.art.subs.size})", subs, { subs = !subs }) { Subs() }
        }
        Pick("Blenden", listOf(0f to "Ohne", .5f to "Kurz ein und aus (0,5 s)", 1.5f to "Weich ein und aus (1,5 s)"), Studio.fade) { Studio.fade = it }
    }
}

/** Das aktuelle Bild mit allem, was darauf kommt. */
@Composable
private fun Shown() {
    val still = Studio.still
    val art = Studio.art
    val look = Studio.look
    val vert = Studio.vertical
    val high = Studio.height
    val t = if (Studio.playing) -1.0 else Studio.outTime
    val img by produceState<Bitmap?>(null, still, art, look, vert, high, t) {
        if (still != null && t >= 0) value = withContext(Dispatchers.Default) {
            val b = Studio.fit(still, 720)
            val o = if (look.isEmpty()) b else Art.tint(b, Art.look(look))
            if (!art.empty) android.graphics.Canvas(o).drawBitmap(Art.picture(o.width, o.height, art, t), 0f, 0f, null)
            o
        }
    }
    val h = LocalConfiguration.current.screenHeightDp * .44f
    img?.let {
        Box(Modifier.fillMaxWidth().padding(top = 10.dp), Alignment.Center) {
            Image(it.asImageBitmap(), null, Modifier.heightIn(max = h.dp).aspectRatio(it.width.toFloat() / it.height, it.height > it.width).clip(RoundedCornerShape(10.dp)))
        }
    }
    T(if (img == null) "lade …" else "Vorschau des aktuellen Bildes", 11f, 400, pal.mut, Modifier.fillMaxWidth().padding(top = 4.dp), align = androidx.compose.ui.text.style.TextAlign.Center)
}

/** Reihe kleiner Vorschaubilder für Filter oder Rahmen. */
@Composable
private fun Tiles(label: String, all: List<Pair<String, String>>, on: String, key: Any, draw: (Bitmap, String) -> Bitmap, act: (String) -> Unit) {
    val p = pal
    val still = Studio.still
    val vert = Studio.vertical
    val l by produceState<List<Bitmap>>(emptyList(), still, key, vert) {
        if (still != null) value = withContext(Dispatchers.Default) { all.map { (k, _) -> draw(Studio.fit(still, 200), k) } }
    }
    T(label, 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 5.dp))
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(2.dp, 3.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        all.forEachIndexed { i, (k, n) ->
            Column(Modifier.clip(R8).border(2.dp, if (k == on) p.ac else Color.Transparent, R8).tap { act(k) }.padding(5.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Box(Modifier.size(80.dp, 45.dp).clip(RoundedCornerShape(6.dp)).background(Color.Black), Alignment.Center) {
                    l.getOrNull(i)?.let { Image(it.asImageBitmap(), null, Modifier.fillMaxSize()) }
                }
                T(n, 11f, 400, p.mut, Modifier.padding(top = 4.dp), max = 1)
            }
        }
    }
}

@Composable
private fun Design() {
    val p = pal
    val a = Studio.art
    Shown()
    Tiles("Filter", Art.LOOKS.map { it.key to it.name }, Studio.look, 0, { b, k -> if (k.isEmpty()) b else Art.tint(b, Art.look(k)) }) { Studio.look = it }
    Tiles("Rahmen", Art.FRAMES, a.frame, a.frameColor, { b, k ->
        Art.frame(android.graphics.Canvas(b), b.width.toFloat(), b.height.toFloat(), k, a.frameColor)
        b
    }) { Studio.art = Studio.art.copy(frame = it) }
    Colors("Rahmenfarbe", a.frameColor) { Studio.art = Studio.art.copy(frameColor = it) }
    Field(a.text, { Studio.art = Studio.art.copy(text = it) }, "Text im Video (optional)", Modifier.padding(top = 12.dp).fillMaxWidth(), 2, 160)
    Pick("Text zeigen", listOf(0 to "Die ganze Zeit", 3 to "Erste 3 Sekunden", 5 to "Erste 5 Sekunden", 10 to "Erste 10 Sekunden"), a.secs) { Studio.art = Studio.art.copy(secs = it) }
    T("Schrift", 14f, 400, p.mut, Modifier.padding(top = 12.dp, bottom = 5.dp))
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(2.dp, 3.dp), horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        Art.FONTS.forEach { (k, n) ->
            val sel = k == a.font
            val f = remember(k) { FontFamily(Art.face(k)) }
            BasicText(
                n, Modifier.clip(R8).border(2.dp, if (sel) p.ac else Color.Transparent, R8).tap { Studio.art = Studio.art.copy(font = k) }.padding(12.dp, 8.dp),
                style = TextStyle(color = if (sel) p.fg else p.mut, fontSize = 17.sp, fontFamily = f), maxLines = 1,
            )
        }
    }
    Pick("Schriftgröße", listOf(50f to "Klein", 90f to "Mittel", 140f to "Groß"), a.size) { Studio.art = Studio.art.copy(size = it) }
    Pick("Textstil", Art.STYLES, a.style) { Studio.art = Studio.art.copy(style = it) }
    Colors("Textfarbe", a.color) { Studio.art = Studio.art.copy(color = it) }
    Pick("Höhe", listOf("top" to "Oben", "middle" to "Mitte", "bottom" to "Unten"), a.ay) { Studio.art = Studio.art.copy(ay = it) }
    Pick("Ausrichtung", listOf("left" to "Links", "center" to "Mitte", "right" to "Rechts"), a.ax) { Studio.art = Studio.art.copy(ax = it) }
    Rule(14.dp)
    T("Eigenes Logo", 14f, 700, modifier = Modifier.padding(top = 12.dp))
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { if (it != null) Studio.logo(it) }
    Row(Modifier.padding(top = 4.dp)) {
        Knob("Bild wählen …") { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }
        if (a.logo != null) Knob("Entfernen") { Studio.logo(null) }
    }
    if (a.logo != null) {
        Pick("Ecke", listOf("tl" to "Oben links", "tr" to "Oben rechts", "bl" to "Unten links", "br" to "Unten rechts"), a.logoPos) { Studio.art = Studio.art.copy(logoPos = it) }
        Pick("Größe", listOf(.09f to "Klein", .14f to "Mittel", .22f to "Groß"), a.logoSize) { Studio.art = Studio.art.copy(logoSize = it) }
    }
}

@Composable
private fun Subs() {
    val p = pal
    val a = Studio.art
    var t by remember { mutableStateOf("") }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { if (it != null) Studio.srt(it) }
    Field(t, { t = it }, "Text des Untertitels", Modifier.padding(top = 10.dp).fillMaxWidth(), 2, 300)
    Row(Modifier.padding(top = 6.dp)) {
        Knob("An dieser Stelle einfügen", true, size = 13f) { if (Studio.subHere(t)) t = "" }
        Knob("SRT-Datei laden …", size = 13f) { pick.launch(arrayOf("*/*")) }
    }
    T("Die Zeiten gelten für das fertige Video. Schneide deshalb zuerst und setze die Untertitel danach. Sie werden fest ins Bild geschrieben.", 14f, 400, p.mut, Modifier.padding(top = 8.dp), lh = 20f)
    if (a.subs.isEmpty()) return
    Pick("Schriftgröße", listOf(34f to "Klein", 46f to "Mittel", 62f to "Groß"), a.subSize) { Studio.art = Studio.art.copy(subSize = it) }
    Pick("Textstil", Art.STYLES, a.subStyle) { Studio.art = Studio.art.copy(subStyle = it) }
    Colors("Textfarbe", a.subColor) { Studio.art = Studio.art.copy(subColor = it) }
    LazyColumn(Modifier.fillMaxWidth().padding(top = 8.dp).heightIn(max = 260.dp)) {
        itemsIndexed(a.subs) { i, x ->
            Row(Modifier.fillMaxWidth().padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                TimeField(x.a, 74.dp) { v -> if (v < x.b) Studio.subs(Studio.art.subs.toMutableList().also { it[i] = x.copy(a = v) }) }
                TimeField(x.b, 74.dp) { v -> if (v > x.a) Studio.subs(Studio.art.subs.toMutableList().also { it[i] = x.copy(b = v) }) }
                SubText(x) { v -> Studio.subs(Studio.art.subs.toMutableList().also { it[i] = x.copy(text = v) }) }
                Knob("✕") { Studio.subs(Studio.art.subs.filterIndexed { n, _ -> n != i }) }
            }
        }
    }
}

@Composable
private fun RowScope.SubText(x: Sub, set: (String) -> Unit) {
    val p = pal
    var s by remember(x) { mutableStateOf(x.text) }
    var had by remember { mutableStateOf(false) }
    BasicTextField(
        s, { s = it.take(300) },
        Modifier.weight(1f).onFocusChanged {
            if (had && !it.isFocused && s != x.text) if (s.isBlank()) s = x.text else set(s.trim())
            had = it.isFocused
        }.clip(R12).background(p.soft).border(1.dp, p.bd, R12).padding(10.dp, 9.dp),
        textStyle = look(14f, 400, p.fg), maxLines = 3, cursorBrush = SolidColor(p.ac),
    )
}

@Composable
private fun Result() {
    val p = pal
    if (Studio.busy) {
        Row(Modifier.fillMaxWidth().padding(top = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            T(tr("Video wird erstellt") + " … ${(Studio.pct * 100).toInt()} %", 14f, 400, modifier = Modifier.weight(1f))
            Knob("Abbrechen") { Studio.cancel() }
        }
        Box(Modifier.fillMaxWidth().padding(top = 6.dp).height(6.dp).clip(CircleShape).background(p.soft)) {
            Box(Modifier.fillMaxWidth(Studio.pct.coerceIn(.01f, 1f)).height(6.dp).background(p.ac))
        }
        if (Studio.left.isNotEmpty()) T(tr("noch etwa") + " " + Studio.left, 14f, 400, p.mut, Modifier.padding(top = 5.dp))
        return
    }
    if (Studio.bad.isNotEmpty()) T(Studio.bad, 14f, 400, if (Studio.bad == "Abgebrochen") p.mut else RED, Modifier.padding(top = 12.dp), lh = 20f)
    val m = Studio.made ?: return
    Row(Modifier.padding(top = 12.dp)) {
        T("✓ " + tr("Fertig") + ": ", 14f, 700, p.ac)
        T(m.name + " · " + Fmt.size(m.size) + " · " + Studio.clock(Studio.madeSecs), 14f, 400, lh = 19f)
    }
    Row(Modifier.padding(top = 4.dp)) {
        Knob("Zum Veröffentlichen vorbereiten", true, size = 13f) { Studio.publish(m.name) }
        Knob("Ergebnis öffnen", size = 13f) {
            Studio.clips.clear()
            Studio.cur = -1
            Studio.made = null
            Studio.add(m.name)
        }
    }
}
