package ch.idev.liftoff

import android.app.Application
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput

class LiftoffApplication : Application() {
    lateinit var session: Session
        private set

    override fun onCreate() {
        super.onCreate()
        Texts.load(this)
        session = Session(this)
    }

    /** The user can change the language while the app runs. */
    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        Texts.load(this)
    }
}

val Context.session: Session get() = (applicationContext as LiftoffApplication).session

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // The bars of the app are always dark blue.
        val style = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
        enableEdgeToEdge(style, style)
        if (savedInstanceState == null) receive(intent)
        setContent { Root(session) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        receive(intent)
    }

    private fun receive(intent: Intent) {
        val uri = if (intent.action == Intent.ACTION_VIEW) intent.data else null
        if (uri != null) session.open(OpenRequest.Received(uri))
    }

    override fun onStart() {
        super.onStart()
        session.resume()
    }

    override fun onStop() {
        super.onStop()
        session.pause()
    }
}

@Composable
private fun Root(session: Session) {
    val file = session.file
    // The first screen is always a blueprint.
    LiftoffTheme(isDark = file == null || session.settings.appearance.isDark) {
        Box(Modifier.fillMaxSize().then(if (session.isBusy) Modifier.waiting() else Modifier)) {
            if (file == null) StartScreen(session) else ModelScreen(session, file)
        }
        session.problem?.let { Message(it) { session.problem = null } }
        session.storage.problem?.let { Message(it) { session.storage.problem = null } }
        session.otherVersion?.let { OtherVersionMessage(it) { session.otherVersion = null } }
    }
}

/** Takes no touches while the app opens or closes a model. */
private fun Modifier.waiting(): Modifier = pointerInput(Unit) {
    awaitPointerEventScope {
        while (true) awaitPointerEvent(PointerEventPass.Initial).changes.forEach { it.consume() }
    }
}
