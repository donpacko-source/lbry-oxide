package org.lbrynode.droid

import android.Manifest
import android.app.PictureInPictureParams
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.util.Rational
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        // Reihenfolge: erst der Ordner für den Austausch, dann der Node
        Prefs.load(this)
        Lang.load(this)
        BuildInfo.load(this)
        Droid.start(this)
        Api.pictures(this)
        NodeLib.launch(this)
        Play.init(this)
        Store.init(this)
        Studio.init(this)
        Bell.start()
        News.start(this)
        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
        }
        try {
            ContextCompat.startForegroundService(this, Intent(this, NodeService::class.java))
        } catch (e: Exception) {
        }
        setContent {
            Look {
                // Uhr und Symbole der Statusleiste passend zum gewählten Design
                val dark = pal.dark
                // Im klassischen Look ist die Leiste oben immer grün
                val kl = pal.kl
                SideEffect {
                    WindowCompat.getInsetsController(window, window.decorView).run {
                        isAppearanceLightStatusBars = !dark && !kl
                        isAppearanceLightNavigationBars = !dark
                    }
                }
                Root(::bars)
            }
        }
        wish(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        wish(intent)
    }

    private fun wish(i: Intent?) {
        i?.getStringExtra("bell")?.let {
            val c = i.getStringExtra("chan") ?: ""
            i.removeExtra("bell")
            i.removeExtra("chan")
            return Bell.go(it, i.getStringExtra("to") ?: "", c, i.getStringExtra("title") ?: "", i.getStringExtra("note") ?: "")
        }
        i?.getStringExtra("area")?.let {
            i.removeExtra("area")
            return openArea(it.filter { c -> c in 'a'..'z' }.take(12))
        }
        i?.getStringExtra("chan")?.let {
            i.removeExtra("chan")
            return Chan.open(it, i.getStringExtra("title") ?: "")
        }
        val sd = i?.getStringExtra("sd") ?: return
        i.removeExtra("sd")
        if (Studio.open) Studio.leave()
        Chan.close()
        Shorts.leave()
        Play.openLocal(sd, i.getStringExtra("title") ?: "Video")
    }

    /** Vollbild: quer, ohne Statusleiste und Navigationsleiste. */
    private fun bars(full: Boolean) {
        val c = WindowCompat.getInsetsController(window, window.decorView)
        c.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        if (full) c.hide(WindowInsetsCompat.Type.systemBars()) else c.show(WindowInsetsCompat.Type.systemBars())
        requestedOrientation = when {
            !full -> ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
            Play.ratio < 1f -> ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
            else -> ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        }
    }

    /** Home gedrückt, während ein Video läuft: Es läuft klein weiter, wenn das eingestellt ist. */
    override fun onUserLeaveHint() {
        super.onUserLeaveHint()
        if (Build.VERSION.SDK_INT < 26 || !Prefs.on("autopip") || !Play.playing || Studio.open || System.currentTimeMillis() - Play.left < 2_000) return
        if (!packageManager.hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE)) return
        try {
            val r = Rational((Play.ratio.coerceIn(.42f, 2.38f) * 1000).toInt(), 1000)
            enterPictureInPictureMode(PictureInPictureParams.Builder().setAspectRatio(r).build())
        } catch (e: Exception) {
        }
    }

    override fun onPictureInPictureModeChanged(on: Boolean, c: Configuration) {
        super.onPictureInPictureModeChanged(on, c)
        Play.pip = on
    }

    override fun onResume() {
        super.onResume()
        Store.visible = true
        if (Shorts.open && Chan.id.isEmpty() && Shorts.items.isNotEmpty()) Shorts.Tubes.show(Shorts.cur)
        Droid.watch(this)
    }

    override fun onPause() {
        Droid.unwatch()
        super.onPause()
    }

    override fun onStop() {
        Store.visible = false
        Play.pause()
        Studio.exo?.pause()
        Shorts.Tubes.pause()
        super.onStop()
    }
}

@Composable
private fun Root(bars: (Boolean) -> Unit) {
    val p = pal
    val grid = rememberLazyGridState()
    LaunchedEffect(Play.full) { bars(Play.full) }
    if (Play.pip && Play.item != null) {
        Box(Modifier.fillMaxSize().background(Color.Black)) { Video(Modifier.fillMaxSize(), false) }
        return
    }
    if (Play.full && Play.item != null) {
        BackHandler { Play.full = false }
        Box(Modifier.fillMaxSize().background(Color.Black)) { Video(Modifier.fillMaxSize(), true) }
        return
    }
    Box(
        (if (p.kl) Modifier.fillMaxSize().background(Brush.verticalGradient(0f to KL_BAR, .5f to KL_BAR, .5f to p.foot, 1f to p.foot)) else Modifier.fillMaxSize())
            .let { if (p.kl) it.windowInsetsPadding(WindowInsets.safeDrawing).background(p.bg) else it.background(p.bg).windowInsetsPadding(WindowInsets.safeDrawing) },
    ) {
        val player = Play.item != null && !Play.min
        val shorts = Shorts.open && Chan.id.isEmpty() && !player && !Studio.open
        BackHandler(Feed.query.isNotEmpty() && Store.area.isEmpty() && !Shorts.open && !Studio.open) { Feed.search("") }
        Column(Modifier.fillMaxSize()) {
            if (!shorts) {
                Head()
                ViewerBand()
            }
            Box(Modifier.weight(1f).widthIn(max = (Prefs.get("lay_mw", "1040").toIntOrNull() ?: 1040).dp).fillMaxWidth().align(Alignment.CenterHorizontally)) {
                when {
                    Studio.open -> StudioScreen()
                    player -> {
                        BackHandler { Play.min = true }
                        PlayerScreen()
                    }
                    Chan.id.isNotEmpty() -> ChannelScreen()
                    Shorts.open -> ShortsScreen()
                    Store.area == "videos" -> LibraryScreen()
                    Store.area == "subs" -> SubsScreen()
                    Store.area == "medien" -> MediaScreen()
                    Store.area == "feed" -> PostsScreen()
                    Store.area == "node" -> NodeScreen()
                    Store.area == "speicher" -> DiskScreen()
                    Store.area == "traffic" -> FlowScreen()
                    Store.area == "blobs" -> BlobScreen()
                    Store.area == "netz" -> NetScreen()
                    Store.area == "mitmachen" -> JoinScreen()
                    Store.area == "settings" -> SetScreen()
                    Store.area == "wallet" -> WalletScreen()
                    Store.area == "kanal" -> MineScreen()
                    Store.area == "upload" -> MakerScreen()
                    else -> StartScreen(grid)
                }
                if (Play.item != null && Play.min && !shorts && !Studio.open && Posts.play.isEmpty()) MiniPlayer(Modifier.align(Alignment.BottomCenter))
                if (Acc.menu) AccMenu()
                Note(Modifier.align(Alignment.BottomCenter))
            }
            BottomBar()
        }
        if (!player) SideHandle()
        if (Feed.sheet) FilterSheet()
        Store.more?.let { ItemMenu(it) }
        if (Chan.menu) ChannelMenu(Chan.id, Chan.name) { Chan.menu = false }
        if (Pins.pick) PinPick()
        Pins.ask?.let { PinAsk(it) }
        Proj.at?.let { ProjScreen(it) }
        FileSheet.item?.let { FileScreen(it) }
        Reader.item?.let { ReaderScreen(it) }
        if (Lists.show) ListsSheet()
        Posts.reacts?.let { ReactsSheet(it) }
        if (Posts.sheet == "info") FeedInfo { Posts.sheet = "" }
        if (Posts.sheet == "mod") ModSheet { Posts.sheet = "" }
        Watch.cur?.let { WatchSheet(it) }
        OdLive.show?.let { OdSheet(it) }
        if (Air.open) AirSheet()
        Posts.write?.let { WriteSheet(it) }
        Posts.block?.let { BlockSheet(it) }
        Who.item?.let { WhoSheet(it) }
        Tip.to?.let { TipDialog(it) }
        WalletLayer()
        Pay.item?.let { PayDialog(it) }
        if (Gone.item != null) GoneDialog()
        BellSheet()
        if (Acc.login) LoginDialog()
        LoadAsk.now?.let { LoadDialog(it) }
        SkyDialog()
        if (Store.side) SideMenu()
        PopLayer()
        AskLayer()
    }
    Box(Modifier.fillMaxSize()) {
        PicsLayer()
    }
}
