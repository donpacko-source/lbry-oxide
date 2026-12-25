package org.lbrynode.droid

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.SurfaceTexture
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CaptureRequest
import android.hardware.display.DisplayManager
import android.opengl.EGL14
import android.opengl.EGLConfig
import android.opengl.EGLContext
import android.opengl.EGLDisplay
import android.opengl.EGLExt
import android.opengl.EGLSurface
import android.opengl.GLES11Ext
import android.opengl.GLES20
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.util.Range
import android.util.Size
import android.view.Display
import android.view.Surface
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/** Eine Kamera: welche, welches Bildmaß, und wie ihr Bild gedreht ist */
class Cam(c: Context, val front: Boolean, short: Int) {
    val id: String
    val size: Size
    private val turned: Boolean

    /** Maß des aufrechten Bildes, wenn das Handy normal gehalten wird */
    val w get() = if (turned) size.height else size.width
    val h get() = if (turned) size.width else size.height
    private val man = c.getSystemService(Context.CAMERA_SERVICE) as CameraManager
    private var dev: CameraDevice? = null
    private var ses: CameraCaptureSession? = null
    private var gone = false

    init {
        val all = man.cameraIdList
        val want = if (front) CameraCharacteristics.LENS_FACING_FRONT else CameraCharacteristics.LENS_FACING_BACK
        id = all.firstOrNull { man.getCameraCharacteristics(it).get(CameraCharacteristics.LENS_FACING) == want } ?: all.firstOrNull() ?: throw CutError("Keine Kamera gefunden.")
        val k = man.getCameraCharacteristics(id)
        turned = (k.get(CameraCharacteristics.SENSOR_ORIENTATION) ?: 90) % 180 != 0
        // Möglichst 16:9 und nicht größer als gebraucht
        size = k.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)?.getOutputSizes(SurfaceTexture::class.java)
            ?.minByOrNull { abs(min(it.width, it.height) - short) + 900 * abs(max(it.width, it.height).toFloat() / min(it.width, it.height) - 16 / 9f) } ?: Size(1280, 720)
    }

    @SuppressLint("MissingPermission")
    fun open(to: Surface, h: Handler, bad: (String) -> Unit) = man.openCamera(id, object : CameraDevice.StateCallback() {
        override fun onOpened(d: CameraDevice) {
            if (gone) return d.close()
            dev = d
            try {
                @Suppress("DEPRECATION")
                d.createCaptureSession(listOf(to), object : CameraCaptureSession.StateCallback() {
                    override fun onConfigured(s: CameraCaptureSession) {
                        if (gone) return
                        ses = s
                        try {
                            val r = d.createCaptureRequest(CameraDevice.TEMPLATE_RECORD)
                            r.addTarget(to)
                            r.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_VIDEO)
                            man.getCameraCharacteristics(id).get(CameraCharacteristics.CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES)
                                ?.filter { it.upper == 30 }?.minByOrNull { it.lower }?.let { r.set(CaptureRequest.CONTROL_AE_TARGET_FPS_RANGE, Range(it.lower, it.upper)) }
                            s.setRepeatingRequest(r.build(), null, h)
                        } catch (e: Exception) {
                            if (!gone) bad("Die Kamera antwortet nicht.")
                        }
                    }

                    override fun onConfigureFailed(s: CameraCaptureSession) = bad("Die Kamera antwortet nicht.")
                }, h)
            } catch (e: Exception) {
                bad("Die Kamera antwortet nicht.")
            }
        }

        override fun onDisconnected(d: CameraDevice) {
            d.close()
            if (!gone) bad("Die Kamera wurde von einer anderen App übernommen.")
        }

        override fun onError(d: CameraDevice, e: Int) {
            d.close()
            if (!gone) bad("Die Kamera antwortet nicht.")
        }
    }, h)

    fun close() {
        gone = true
        try {
            ses?.close()
        } catch (e: Exception) {
        }
        dev?.close()
        ses = null
        dev = null
    }
}

/**
 * Setzt das Bild zusammen: Bildschirm oder Kamera groß, dazu wahlweise die Kamera rund in der Ecke.
 * Ausgegeben wird auf die Fläche eines Encoders und, wenn die Seite offen ist, auf die Vorschau.
 */
class Scene(c: Context, private val w: Int, private val h: Int, private val out: Surface, private val fps: Int = 30, private val bad: (String) -> Unit) {
    private class In(val tex: Int, val st: SurfaceTexture, val s: Surface) {
        val m = FloatArray(16)

        @Volatile
        var fresh = false
        var seen = false
    }

    private val t = HandlerThread("szene").apply { start() }
    val h1 = Handler(t.looper)
    private val screen = (c.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager).getDisplay(Display.DEFAULT_DISPLAY)
    private var dpy: EGLDisplay = EGL14.EGL_NO_DISPLAY
    private var ctx: EGLContext = EGL14.EGL_NO_CONTEXT
    private lateinit var conf: EGLConfig
    private var enc: EGLSurface = EGL14.EGL_NO_SURFACE
    private var pre: EGLSurface = EGL14.EGL_NO_SURFACE
    private var preS: Surface? = null
    private var prog = 0
    private var main: In? = null
    private var small: In? = null
    private var big: Cam? = null
    private var corner: Cam? = null
    private var next = 0L

    /** Nullpunkt der Zeit, derselbe wie beim Ton */
    var t0 = 0L
    private var on = false
    private val vert: FloatBuffer = ByteBuffer.allocateDirect(96).order(ByteOrder.nativeOrder()).asFloatBuffer()

    private fun <T> run(f: () -> T): T {
        var r: Result<T>? = null
        val l = CountDownLatch(1)
        h1.post {
            r = runCatching(f)
            l.countDown()
        }
        if (!l.await(8, TimeUnit.SECONDS)) throw CutError("Die Aufnahme antwortet nicht.")
        return r!!.getOrThrow()
    }

    /** Öffnet die Flächen. Liefert die, auf die der Bildschirm gezeichnet werden soll, oder null. */
    fun open(withScreen: Boolean, cam: Cam?): Surface? = run {
        dpy = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY)
        EGL14.eglInitialize(dpy, null, 0, null, 0)
        val l = arrayOfNulls<EGLConfig>(1)
        val n = IntArray(1)
        EGL14.eglChooseConfig(dpy, intArrayOf(EGL14.EGL_RED_SIZE, 8, EGL14.EGL_GREEN_SIZE, 8, EGL14.EGL_BLUE_SIZE, 8, EGL14.EGL_RENDERABLE_TYPE, EGL14.EGL_OPENGL_ES2_BIT, EGLExt.EGL_RECORDABLE_ANDROID, 1, EGL14.EGL_NONE), 0, l, 0, 1, n, 0)
        conf = l[0] ?: throw CutError("Keine passende Grafik gefunden.")
        ctx = EGL14.eglCreateContext(dpy, conf, EGL14.EGL_NO_CONTEXT, intArrayOf(EGL14.EGL_CONTEXT_CLIENT_VERSION, 2, EGL14.EGL_NONE), 0)
        enc = EGL14.eglCreateWindowSurface(dpy, conf, out, intArrayOf(EGL14.EGL_NONE), 0)
        if (!EGL14.eglMakeCurrent(dpy, enc, enc, ctx)) throw CutError("Keine passende Grafik gefunden.")
        prog = program()
        if (withScreen) main = input(w, h)
        if (cam != null) {
            val i = input(cam.size.width, cam.size.height)
            if (withScreen) {
                small = i
                corner = cam
            } else {
                main = i
                big = cam
            }
            cam.open(i.s, h1, bad)
        }
        if (withScreen) main!!.s else null
    }

    fun start(at: Long) {
        t0 = at
        on = true
        next = SystemClock.uptimeMillis()
        h1.post(::tick)
    }

    /** Vorschau auf eine Fläche der App, null: keine mehr */
    fun preview(s: Surface?) {
        h1.post {
            if (dpy == EGL14.EGL_NO_DISPLAY || s == preS) return@post
            EGL14.eglMakeCurrent(dpy, enc, enc, ctx)
            if (pre != EGL14.EGL_NO_SURFACE) EGL14.eglDestroySurface(dpy, pre)
            pre = EGL14.EGL_NO_SURFACE
            preS = s
            if (s != null && s.isValid) pre = try {
                EGL14.eglCreateWindowSurface(dpy, conf, s, intArrayOf(EGL14.EGL_NONE), 0) ?: EGL14.EGL_NO_SURFACE
            } catch (e: IllegalArgumentException) {
                EGL14.EGL_NO_SURFACE
            }
            // Die Vorschau darf die Aufnahme nie aufhalten, auch wenn die App gerade nicht zu sehen ist
            if (pre != EGL14.EGL_NO_SURFACE && EGL14.eglMakeCurrent(dpy, pre, pre, ctx)) EGL14.eglSwapInterval(dpy, 0)
            EGL14.eglMakeCurrent(dpy, enc, enc, ctx)
        }
    }

    private fun input(bw: Int, bh: Int): In {
        val a = IntArray(1)
        GLES20.glGenTextures(1, a, 0)
        GLES20.glBindTexture(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, a[0])
        GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_LINEAR)
        GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_LINEAR)
        val st = SurfaceTexture(a[0])
        st.setDefaultBufferSize(bw, bh)
        val i = In(a[0], st, Surface(st))
        st.setOnFrameAvailableListener({ i.fresh = true }, h1)
        return i
    }

    private fun tick() {
        if (!on) return
        try {
            listOfNotNull(main, small).forEach {
                if (it.fresh) {
                    it.fresh = false
                    it.st.updateTexImage()
                    it.st.getTransformMatrix(it.m)
                    it.seen = true
                }
            }
            if (main?.seen == true) {
                draw(enc, w, h)
                EGLExt.eglPresentationTimeANDROID(dpy, enc, max(0, System.nanoTime() - t0))
                EGL14.eglSwapBuffers(dpy, enc)
                if (pre != EGL14.EGL_NO_SURFACE && Store.visible) {
                    val a = IntArray(2)
                    EGL14.eglQuerySurface(dpy, pre, EGL14.EGL_WIDTH, a, 0)
                    EGL14.eglQuerySurface(dpy, pre, EGL14.EGL_HEIGHT, a, 1)
                    draw(pre, a[0], a[1])
                    if (!EGL14.eglSwapBuffers(dpy, pre)) {
                        EGL14.eglMakeCurrent(dpy, enc, enc, ctx)
                        EGL14.eglDestroySurface(dpy, pre)
                        pre = EGL14.EGL_NO_SURFACE
                        preS = null
                    }
                }
            }
        } catch (e: Exception) {
            on = false
            return bad("Die Aufnahme antwortet nicht.")
        }
        // Kommt das Gerät nicht mit, werden Bilder ausgelassen statt gestaut
        next = max(next + 1000 / fps, SystemClock.uptimeMillis() + 2)
        h1.postAtTime(::tick, next)
    }

    private fun draw(to: EGLSurface, vw: Int, vh: Int) {
        EGL14.eglMakeCurrent(dpy, to, to, ctx)
        GLES20.glViewport(0, 0, vw, vh)
        GLES20.glClearColor(0f, 0f, 0f, 1f)
        GLES20.glClear(GLES20.GL_COLOR_BUFFER_BIT)
        val r = when (screen?.rotation) {
            Surface.ROTATION_90 -> 90
            Surface.ROTATION_180 -> 180
            Surface.ROTATION_270 -> 270
            else -> 0
        }
        val a = main!!
        val c = big
        if (c == null) quad(a, w.toFloat(), h.toFloat(), 0, false, vw, vh, null)
        else {
            val side = r % 180 != 0
            quad(a, (if (side) c.h else c.w).toFloat(), (if (side) c.w else c.h).toFloat(), r, c.front, vw, vh, null)
        }
        val k = corner
        val s = small
        if (k != null && s != null && s.seen) {
            val side = r % 180 != 0
            // Rund unten rechts, gespiegelt wie im Spiegel: So kennt man sich
            val d = min(vw, vh) * .26f
            val m = d * .12f
            quad(s, (if (side) k.h else k.w).toFloat(), (if (side) k.w else k.h).toFloat(), r, false, vw, vh, floatArrayOf(vw - m - d / 2, m + d / 2, d / 2))
        }
    }

    /** round: Mitte und Halbmesser in Bildpunkten von unten links, sonst wird das ganze Bild eingepasst */
    private fun quad(i: In, iw: Float, ih: Float, turn: Int, flip: Boolean, vw: Int, vh: Int, round: FloatArray?) {
        val f = min(vw / iw, vh / ih)
        val cx = if (round != null) round[0] / vw * 2 - 1 else 0f
        val cy = if (round != null) round[1] / vh * 2 - 1 else 0f
        val hx = if (round != null) round[2] / vw * 2 else iw * f / vw
        val hy = if (round != null) round[2] / vh * 2 else ih * f / vh
        val q = min(iw, ih)
        val ux = if (round != null) q / iw else 1f
        val uy = if (round != null) q / ih else 1f
        vert.clear()
        for ((x, y) in listOf(-1f to -1f, 1f to -1f, -1f to 1f, 1f to 1f)) {
            var u = (if (flip) -x else x) / 2 * ux
            var v = y / 2 * uy
            // Das Bild gegen die Drehung des Bildschirms zurückdrehen
            repeat(turn / 90) {
                val z = u
                u = v
                v = -z
            }
            vert.put(cx + x * hx).put(cy + y * hy).put(u + .5f).put(v + .5f).put(x).put(y)
        }
        GLES20.glUseProgram(prog)
        GLES20.glActiveTexture(GLES20.GL_TEXTURE0)
        GLES20.glBindTexture(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, i.tex)
        GLES20.glUniform1i(GLES20.glGetUniformLocation(prog, "t"), 0)
        GLES20.glUniform1f(GLES20.glGetUniformLocation(prog, "rund"), if (round != null) 1f else 0f)
        GLES20.glUniformMatrix4fv(GLES20.glGetUniformLocation(prog, "m"), 1, false, i.m, 0)
        listOf("p" to 0, "u" to 2, "o" to 4).forEach { (n, at) ->
            val k = GLES20.glGetAttribLocation(prog, n)
            vert.position(at)
            GLES20.glVertexAttribPointer(k, 2, GLES20.GL_FLOAT, false, 24, vert)
            GLES20.glEnableVertexAttribArray(k)
        }
        if (round != null) {
            GLES20.glEnable(GLES20.GL_BLEND)
            GLES20.glBlendFunc(GLES20.GL_SRC_ALPHA, GLES20.GL_ONE_MINUS_SRC_ALPHA)
        }
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
        GLES20.glDisable(GLES20.GL_BLEND)
    }

    private fun program(): Int {
        fun sh(k: Int, s: String): Int {
            val i = GLES20.glCreateShader(k)
            GLES20.glShaderSource(i, s)
            GLES20.glCompileShader(i)
            val ok = IntArray(1)
            GLES20.glGetShaderiv(i, GLES20.GL_COMPILE_STATUS, ok, 0)
            if (ok[0] == 0) throw CutError("Shader: " + GLES20.glGetShaderInfoLog(i))
            return i
        }

        val g = GLES20.glCreateProgram()
        GLES20.glAttachShader(g, sh(GLES20.GL_VERTEX_SHADER, "attribute vec2 p;attribute vec2 u;attribute vec2 o;uniform mat4 m;varying vec2 a;varying vec2 b;void main(){gl_Position=vec4(p,0.,1.);a=(m*vec4(u,0.,1.)).xy;b=o;}"))
        GLES20.glAttachShader(
            g,
            sh(
                GLES20.GL_FRAGMENT_SHADER,
                "#extension GL_OES_EGL_image_external : require\nprecision mediump float;uniform samplerExternalOES t;uniform float rund;varying vec2 a;varying vec2 b;" +
                    "void main(){vec4 c=vec4(texture2D(t,a).rgb,1.);if(rund>.5){float r=length(b);c.rgb=mix(c.rgb,vec3(1.),.85*smoothstep(.95,.965,r));c.a=1.-smoothstep(.98,1.,r);}gl_FragColor=c;}",
            ),
        )
        GLES20.glLinkProgram(g)
        return g
    }

    fun close() {
        on = false
        big?.close()
        corner?.close()
        h1.post {
            listOfNotNull(main, small).forEach {
                it.s.release()
                it.st.release()
            }
            if (dpy != EGL14.EGL_NO_DISPLAY) {
                EGL14.eglMakeCurrent(dpy, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_CONTEXT)
                if (pre != EGL14.EGL_NO_SURFACE) EGL14.eglDestroySurface(dpy, pre)
                if (enc != EGL14.EGL_NO_SURFACE) EGL14.eglDestroySurface(dpy, enc)
                if (ctx != EGL14.EGL_NO_CONTEXT) EGL14.eglDestroyContext(dpy, ctx)
                EGL14.eglReleaseThread()
                dpy = EGL14.EGL_NO_DISPLAY
            }
            t.quitSafely()
        }
    }
}
