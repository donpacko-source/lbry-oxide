package org.lbrynode.droid

import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.MediaRecorder
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import android.util.DisplayMetrics
import android.view.WindowManager
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import java.io.File
import kotlin.math.max
import kotlin.math.min

/** Bildschirmaufnahme. Läuft als Dienst mit Mitteilung, damit man dabei andere Apps benutzen kann. */
class Rec : Service() {
    private var rec: MediaRecorder? = null
    private var proj: MediaProjection? = null
    private var show: VirtualDisplay? = null
    private var file: File? = null
    private var scene: Scene? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(i: Intent?, flags: Int, startId: Int): Int {
        if (i == null || i.action == "stop") {
            finish("")
            return START_NOT_STICKY
        }
        if (on) return START_NOT_STICKY
        val mic = i.getBooleanExtra("mic", false)
        try {
            val m = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
            if (Build.VERSION.SDK_INT >= 26) m.createNotificationChannel(NotificationChannel("rec", tr("Bildschirmaufnahme"), NotificationManager.IMPORTANCE_LOW))
            val end = PendingIntent.getService(this, 7, Intent(this, Rec::class.java).setAction("stop"), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            val n = NotificationCompat.Builder(this, "rec").setSmallIcon(R.drawable.ic_stat).setContentTitle(tr("Bildschirm wird aufgenommen")).setContentText(tr("Antippen beendet die Aufnahme"))
                .setOngoing(true).setUsesChronometer(true).setContentIntent(end).addAction(0, tr("Aufnahme beenden"), end).build()
            var type = if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION else 0
            if (Build.VERSION.SDK_INT >= 30 && mic) type = type or ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
            if (Build.VERSION.SDK_INT >= 30 && i.getBooleanExtra("cam", false)) type = type or ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA
            ServiceCompat.startForeground(this, 7, n, type)
            begin(i, mic)
        } catch (e: Exception) {
            finish(tr("Aufnahme nicht möglich") + ": " + (e.message ?: e.javaClass.simpleName).take(160))
        }
        return START_NOT_STICKY
    }

    private fun begin(i: Intent, mic: Boolean) {
        val data = (if (Build.VERSION.SDK_INT >= 33) i.getParcelableExtra("data", Intent::class.java) else @Suppress("DEPRECATION") i.getParcelableExtra("data")) ?: throw CutError("Nicht freigegeben.")
        val p = (getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager).getMediaProjection(i.getIntExtra("code", Activity.RESULT_OK), data)
        proj = p
        val d = DisplayMetrics()
        @Suppress("DEPRECATION")
        (getSystemService(WINDOW_SERVICE) as WindowManager).defaultDisplay.getRealMetrics(d)
        val short = i.getIntExtra("h", 720)
        val k = min(1f, short.toFloat() / min(d.widthPixels, d.heightPixels))
        // Durch 16 teilbar: Damit kommen alle Prozessoren zurecht
        val w = max(16, (d.widthPixels * k).toInt() / 16 * 16)
        val h = max(16, (d.heightPixels * k).toInt() / 16 * 16)
        val f = File(Studio.dir.apply { mkdirs() }, "." + Studio.stamp() + ".mp4")
        file = f
        val r = if (Build.VERSION.SDK_INT >= 31) MediaRecorder(this) else @Suppress("DEPRECATION") MediaRecorder()
        rec = r
        if (mic) r.setAudioSource(MediaRecorder.AudioSource.MIC)
        r.setVideoSource(MediaRecorder.VideoSource.SURFACE)
        r.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
        r.setVideoEncoder(MediaRecorder.VideoEncoder.H264)
        r.setVideoSize(w, h)
        r.setVideoFrameRate(30)
        r.setVideoEncodingBitRate(if (short >= 1080) 8_000_000 else 4_000_000)
        if (mic) {
            r.setAudioEncoder(MediaRecorder.AudioEncoder.AAC)
            r.setAudioSamplingRate(48_000)
            r.setAudioEncodingBitRate(128_000)
        }
        r.setOutputFile(f.path)
        r.prepare()
        p.registerCallback(object : MediaProjection.Callback() {
            override fun onStop() = finish("")
        }, Handler(Looper.getMainLooper()))
        // Mit Kamera in der Ecke geht das Bild erst durch die Szene, sonst direkt in die Aufnahme
        val to = if (i.getBooleanExtra("cam", false)) {
            val s = Scene(this, w, h, r.surface) { e -> Handler(Looper.getMainLooper()).post { finish(tr(e)) } }
            scene = s
            s.open(true, Cam(this, true, 360))
        } else r.surface
        show = p.createVirtualDisplay("lbrynode", w, h, d.densityDpi, DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, to, null, null)
        r.start()
        scene?.start(0)
        since = SystemClock.elapsedRealtime()
        on = true
    }

    private fun finish(err: String) {
        val r = rec
        val p = proj
        val f = file
        rec = null
        proj = null
        file = null
        var ok = r != null && on
        if (ok) try {
            r?.stop()
        } catch (e: Exception) {
            ok = false
        }
        r?.release()
        scene?.close()
        scene = null
        show?.release()
        show = null
        p?.stop()
        if (r != null || err.isNotEmpty()) {
            on = false
            if (ok && f != null) Studio.recorded(f) else {
                f?.delete()
                Studio.msg = err.ifEmpty { "Es wurde nichts aufgenommen." }
            }
        }
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        if (rec != null) finish("")
        super.onDestroy()
    }

    companion object {
        var on by mutableStateOf(false)
            private set
        var since = 0L
            private set

        fun start(c: Context, code: Int, data: Intent, mic: Boolean, h: Int, cam: Boolean) =
            ContextCompat.startForegroundService(c, Intent(c, Rec::class.java).putExtra("code", code).putExtra("data", data).putExtra("mic", mic).putExtra("h", h).putExtra("cam", cam))

        fun stop(c: Context) {
            c.startService(Intent(c, Rec::class.java).setAction("stop"))
        }
    }
}
