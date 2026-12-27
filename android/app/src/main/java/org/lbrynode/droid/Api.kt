package org.lbrynode.droid

import android.content.Context
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.datasource.ResolvingDataSource
import coil.Coil
import coil.ImageLoader
import coil.ImageLoaderFactory
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.security.SecureRandom

/** Dieselbe Schnittstelle, die auch die Webseite benutzt: der Node auf 127.0.0.1. */
object Api {
    val BASE = "http://127.0.0.1:${NodeLib.UI_PORT}"

    /**
     * Zugangsschlüssel, bei jedem Start neu. Auf Android kann jede App 127.0.0.1 ansprechen. Der Node antwortet nur mit diesem Schlüssel,
     * sonst könnte eine fremde App ihn bedienen, solange die Wallet offen ist.
     */
    val key: String = ByteArray(32).also { SecureRandom().nextBytes(it) }.joinToString("") { "%02x".format(it) }

    /** Kopfzeile mit dem Schlüssel. Sie geht nur an den eigenen Node, nie an eine Adresse im Netz. */
    fun auth(u: String): Map<String, String> = if (u.startsWith("$BASE/")) mapOf("Authorization" to "Bearer $key") else emptyMap()

    fun open(u: String): HttpURLConnection = (URL(u).openConnection() as HttpURLConnection).apply { auth(u).forEach { (k, v) -> setRequestProperty(k, v) } }

    /** Datenquelle für die Player */
    fun source(connect: Int, read: Int): DataSource.Factory =
        ResolvingDataSource.Factory(DefaultHttpDataSource.Factory().setConnectTimeoutMs(connect).setReadTimeoutMs(read)) { it.withAdditionalHeaders(auth(it.uri.toString())) }

    /** Bilder lädt Coil, auch die liegen beim Node. */
    fun pictures(c: Context) {
        val app = c.applicationContext
        Coil.setImageLoader(
            ImageLoaderFactory {
                ImageLoader.Builder(app).okHttpClient {
                    OkHttpClient.Builder().addInterceptor { x ->
                        val r = x.request().newBuilder()
                        auth(x.request().url.toString()).forEach { (k, v) -> r.header(k, v) }
                        x.proceed(r.build())
                    }.build()
                }.build()
            },
        )
    }

    fun enc(s: String): String = URLEncoder.encode(s, "UTF-8").replace("+", "%20")

    suspend fun get(path: String, timeout: Int = 60_000): JSONObject = call("GET", path, null, timeout)

    suspend fun post(path: String, body: String = ""): JSONObject = call("POST", path, body, 60_000)

    /** Handel: Der Node verlangt dafür eine eigene Kopfzeile, die fremde Webseiten nicht senden können. */
    suspend fun trade(path: String, body: JSONObject = JSONObject()): JSONObject = JSONObject(raw("POST", path, body.toString(), 120_000, trade = true))

    /** Antwort unverändert, zum Beispiel für Listen ohne Hülle. */
    suspend fun text(path: String, timeout: Int = 30_000): String = raw("GET", path, null, timeout)

    /** Rohdaten schicken, zum Beispiel ein Bild. */
    suspend fun bytes(path: String, type: String, data: ByteArray): JSONObject = JSONObject(raw("POST", path, null, 60_000, type, data))

    private suspend fun call(method: String, path: String, body: String?, timeout: Int): JSONObject =
        raw(method, path, body, timeout).let { withContext(Dispatchers.Default) { JSONObject(it) } }

    private suspend fun raw(method: String, path: String, body: String?, timeout: Int, type: String = "application/json", data: ByteArray? = body?.toByteArray(), trade: Boolean = false): String =
        withContext(Dispatchers.IO) {
            val c = open(BASE + path)
            try {
                c.requestMethod = method
                c.connectTimeout = 4_000
                c.readTimeout = timeout
                if (data != null) {
                    c.doOutput = true
                    c.setRequestProperty("Content-Type", type)
                    if (trade) c.setRequestProperty("X-Trade", "1")
                    c.outputStream.use { it.write(data) }
                }
                val s = if (c.responseCode < 400) c.inputStream else c.errorStream
                s.bufferedReader().use { it.readText() }
            } finally {
                c.disconnect()
            }
        }
}

/** Ein Eintrag aus dem Netz, so wie ihn der Node liefert. */
data class Item(
    val claim: String,
    val name: String,
    val kind: String,
    val title: String,
    val desc: String,
    val url: String,
    val sd: String,
    val size: Long,
    val media: String,
    val file: String,
    val duration: Long,
    val release: Long,
    val thumb: String,
    val local: Boolean,
    val channelId: String,
    val channel: String,
    val fee: Boolean,
    val videos: Int,
    val tags: List<String> = emptyList(),
    val amount: Long = 0,
    val support: Long = 0,

    /** Prüfsumme der ganzen Datei, vom Kanal unterschrieben. sig 1: Unterschrift geprüft und gültig. */
    val hash: String = "",
    val sig: Int = 0,
) {
    val head: String get() = title.ifBlank { name }
    val isText: Boolean get() = media.startsWith("text/")

    fun json(): JSONObject = JSONObject().put("claim_id", claim).put("name", name).put("kind", kind).put("title", title)
        .put("url", url).put("sd_hash", sd).put("size", size).put("media_type", media).put("duration", duration)
        .put("release_time", release).put("thumbnail", thumb).put("channel_id", channelId)

    /** Alles, was eine Karte zeigt, für die Liste vom letzten Mal. */
    fun card(): JSONObject = json().put("amount", amount).put("effective_amount", amount + support).put("file_name", file).put("local", local).also {
        if (fee) it.put("fee", JSONObject())
    }

    companion object {
        fun of(j: JSONObject, chan: String = "", chanId: String = ""): Item {
            val url = j.optString("url")
            val bare = url.removePrefix("lbry://")
            val fromUrl = if (bare.indexOf('/') > 0) clean(bare.substringBefore('/')) else ""
            if (j.has("channel_thumb")) Chans.learn(j.optString("channel_id"), j.optString("channel_thumb"))
            return Item(
                claim = j.optString("claim_id"),
                name = j.optString("name"),
                kind = j.optString("kind"),
                title = j.optString("title"),
                desc = j.optString("description"),
                url = url,
                sd = j.optString("sd_hash"),
                size = j.optLong("size"),
                media = j.optString("media_type"),
                file = j.optString("file_name"),
                duration = j.optDouble("duration", 0.0).let { if (it.isNaN()) 0L else it.toLong() },
                release = j.optLong("release_time"),
                thumb = j.optString("thumbnail"),
                local = j.optBoolean("local"),
                channelId = j.optString("channel_id").ifBlank { chanId },
                channel = fromUrl.ifBlank { chan },
                fee = j.optJSONObject("fee") != null,
                videos = j.optInt("videos"),
                tags = j.optJSONArray("tags")?.let { a -> (0 until a.length()).map { a.optString(it) } } ?: emptyList(),
                amount = j.optLong("amount"),
                support = maxOf(0, j.optLong("effective_amount") - j.optLong("amount")),
                hash = j.optString("file_hash"),
                sig = j.optInt("sig"),
            )
        }

        fun list(a: JSONArray?, chan: String = "", chanId: String = ""): List<Item> =
            if (a == null) emptyList() else (0 until a.length()).mapNotNull { i -> a.optJSONObject(i)?.let { of(it, chan, chanId) } }

        fun clean(n: String): String = n.removePrefix("lbry://").removePrefix("@").substringBefore('#').substringBefore(':')
    }
}
