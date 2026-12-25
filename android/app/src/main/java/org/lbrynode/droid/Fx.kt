package org.lbrynode.droid

import android.content.Context
import android.graphics.Bitmap
import android.opengl.GLES20
import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.audio.BaseAudioProcessor
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import androidx.media3.common.util.Size
import androidx.media3.common.util.UnstableApi
import androidx.media3.effect.BaseGlShaderProgram
import androidx.media3.effect.BitmapOverlay
import androidx.media3.effect.GlEffect
import androidx.media3.effect.GlShaderProgram
import java.nio.ByteBuffer
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/**
 * Zeit im fertigen Video. Je nach Fassung zählt die Technik die Zeit je Teil neu oder läuft durch. Beim ersten Bild eines Teils zeigt sich,
 * welcher Fall vorliegt.
 */
class Clock(private val startUs: Long) {
    private var add = -1L
    fun at(us: Long): Long {
        if (add < 0) add = if (startUs == 0L || abs(us - startUs) <= us) 0L else startUs
        return us + add
    }
}

/** Farbfilter, dunkler Rand und Ein-/Ausblenden in einem Durchgang auf der Grafikeinheit. */
@OptIn(UnstableApi::class)
class LookFx(private val look: Art.Look, private val clock: Clock?, private val fadeUs: Long, private val totalUs: Long) : GlEffect {
    override fun toGlShaderProgram(context: Context, useHdr: Boolean): GlShaderProgram = Prog(useHdr)

    override fun isNoOp(inputWidth: Int, inputHeight: Int): Boolean = look.key.isEmpty() && fadeUs == 0L

    private inner class Prog(hdr: Boolean) : BaseGlShaderProgram(hdr, 1) {
        private val gl: GlProgram
        private var w = 1
        private var h = 1

        init {
            try {
                gl = GlProgram(VERT, FRAG)
                gl.setBufferAttribute("aFramePosition", GlUtil.getNormalizedCoordinateBounds(), GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE)
            } catch (e: GlUtil.GlException) {
                throw VideoFrameProcessingException(e)
            }
        }

        override fun configure(inputWidth: Int, inputHeight: Int): Size {
            w = inputWidth
            h = inputHeight
            return Size(inputWidth, inputHeight)
        }

        override fun drawFrame(inputTexId: Int, presentationTimeUs: Long) {
            try {
                gl.use()
                gl.setSamplerTexIdUniform("uTex", inputTexId, 0)
                val m = look.m
                gl.setFloatsUniform("uR", floatArrayOf(m[0], m[1], m[2]))
                gl.setFloatsUniform("uG", floatArrayOf(m[3], m[4], m[5]))
                gl.setFloatsUniform("uB", floatArrayOf(m[6], m[7], m[8]))
                gl.setFloatsUniform("uC", floatArrayOf(look.c[0], look.c[1], look.c[2], look.c[3]))
                gl.setFloatUniform("uE", look.c[4])
                gl.setFloatUniform("uDark", if (look.dark) .62f else 0f)
                val s = min(w, h).toFloat()
                gl.setFloatsUniform("uSize", floatArrayOf(w / s, h / s))
                var dim = 1f
                if (fadeUs > 0 && clock != null) {
                    val t = clock.at(presentationTimeUs)
                    dim = min(1f, min(t.toFloat() / fadeUs, (totalUs - t).toFloat() / fadeUs)).coerceAtLeast(0f)
                }
                gl.setFloatUniform("uDim", dim)
                gl.bindAttributesAndUniforms()
                GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
            } catch (e: GlUtil.GlException) {
                throw VideoFrameProcessingException(e, presentationTimeUs)
            }
        }

        override fun release() {
            super.release()
            try {
                gl.delete()
            } catch (e: GlUtil.GlException) {
                throw VideoFrameProcessingException(e)
            }
        }
    }

    private companion object {
        const val VERT = """
attribute vec4 aFramePosition;
varying vec2 vUv;
void main() {
  gl_Position = aFramePosition;
  vUv = vec2(aFramePosition.x * 0.5 + 0.5, aFramePosition.y * 0.5 + 0.5);
}
"""
        const val FRAG = """
precision mediump float;
uniform sampler2D uTex;
uniform vec3 uR;
uniform vec3 uG;
uniform vec3 uB;
uniform vec4 uC;
uniform float uE;
uniform float uDark;
uniform float uDim;
uniform vec2 uSize;
varying vec2 vUv;
float curve(float x) {
  float p = clamp(x, 0.0, 1.0) * 4.0;
  if (p < 1.0) return mix(uC.x, uC.y, p);
  if (p < 2.0) return mix(uC.y, uC.z, p - 1.0);
  if (p < 3.0) return mix(uC.z, uC.w, p - 2.0);
  return mix(uC.w, uE, p - 3.0);
}
void main() {
  vec4 s = texture2D(uTex, vUv);
  vec3 c = vec3(curve(dot(s.rgb, uR)), curve(dot(s.rgb, uG)), curve(dot(s.rgb, uB)));
  float far = length(uSize) * 0.5;
  float d = length((vUv - 0.5) * uSize);
  c *= 1.0 - uDark * clamp((d - 0.3) / (far - 0.3), 0.0, 1.0);
  gl_FragColor = vec4(c * uDim, s.a);
}
"""
    }
}

/** Rahmen, Text, Logo und Untertitel als ein durchsichtiges Bild in Videogröße. Neu gezeichnet wird nur, wenn sich etwas ändert. */
@OptIn(UnstableApi::class)
class ArtOverlay(private val spec: ArtSpec, private val clock: Clock) : BitmapOverlay() {
    private var w = 2
    private var h = 2
    private var key = ""
    private var img: Bitmap? = null

    override fun configure(videoSize: Size) {
        super.configure(videoSize)
        w = videoSize.width
        h = videoSize.height
        img = null
    }

    override fun getBitmap(presentationTimeUs: Long): Bitmap {
        val t = clock.at(presentationTimeUs) / 1e6
        val k = spec.key(t)
        val b = img
        if (b != null && k == key) return b
        key = k
        return Art.picture(w, h, spec, t).also { img = it }
    }
}

/** Lautstärke eines Teils und sanftes Ein- und Ausblenden des Tons. */
@OptIn(UnstableApi::class)
class VolumeFx(private val gain: Float, private val inUs: Long, private val outUs: Long, private val lenUs: Long) : BaseAudioProcessor() {
    private var frames = 0L

    override fun onConfigure(inputAudioFormat: AudioProcessor.AudioFormat): AudioProcessor.AudioFormat {
        if (inputAudioFormat.encoding != C.ENCODING_PCM_16BIT) throw AudioProcessor.UnhandledAudioFormatException(inputAudioFormat)
        return inputAudioFormat
    }

    override fun queueInput(inputBuffer: ByteBuffer) {
        val n = inputBuffer.remaining()
        if (n == 0) return
        val out = replaceOutputBuffer(n)
        val ch = max(1, inputAudioFormat.channelCount)
        val rate = max(1, inputAudioFormat.sampleRate)
        while (inputBuffer.remaining() >= 2 * ch) {
            val t = frames * 1_000_000L / rate
            var g = gain
            if (inUs > 0 && t < inUs) g *= t.toFloat() / inUs
            if (outUs > 0 && t > lenUs - outUs) g *= max(0f, (lenUs - t).toFloat() / outUs)
            repeat(ch) { out.putShort((inputBuffer.short * g).toInt().coerceIn(-32768, 32767).toShort()) }
            frames++
        }
        while (inputBuffer.hasRemaining()) out.put(inputBuffer.get())
        out.flip()
    }

    override fun onFlush() {
        frames = 0
    }

    override fun onReset() {
        frames = 0
    }
}
