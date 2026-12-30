package ch.idev.liftoff

import android.annotation.SuppressLint
import android.content.Context
import android.os.Handler
import android.os.Looper
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.layout.imePadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.viewinterop.AndroidView
import ch.idev.liftoff.core.CalculationMode
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.util.Locale

/** A page that the app shares with the desktop app. It comes from the app, never from the network. */
enum class WebPage { AIRFOILS, REPORTS, COMPARISON, HELP, WELCOME, CRASH, ABOUT }

/** What the app tells a page. */
data class PageContent(
    val modelName: String = "",
    val calculationMode: CalculationMode = CalculationMode.MODERN,
    /** The name of the report, the page of the help, or a landing. */
    val subject: String = "",
    val isIn3D: Boolean = false,
    /** From `resultsForPages`, or an `AirfoilPlace`. */
    val results: String = "{}",
)

/** For printing. */
class WebPageHandle {
    var view: WebView? = null
}

/**
 * `onMessage` gets "shown" after every change, or what the user asked for in the page.
 * `onQuestion` answers with JSON, see `PageQuestion`.
 */
@Composable
fun WebPageView(
    page: WebPage,
    content: PageContent,
    modifier: Modifier = Modifier,
    isTouchable: Boolean = true,
    handle: WebPageHandle? = null,
    onQuestion: suspend (PageQuestion) -> String = { PageQuestion.CANCELED },
    onMessage: (String) -> Unit = {},
) {
    val scope = rememberCoroutineScope()
    val currentQuestion by rememberUpdatedState(onQuestion)
    val currentMessage by rememberUpdatedState(onMessage)
    /** The system can end the process of a page to save memory. */
    var restarts by remember { mutableIntStateOf(0) }
    val isBlueprint = palette.isDark
    key(page, restarts) {
        AndroidView(
            factory = { context ->
                LiftoffWebView(
                    context, page,
                    onMessage = { currentMessage(it) },
                    onQuestion = { question, answer -> scope.launch { answer(currentQuestion(question)) } },
                    onGone = { restarts++ },
                ).also { view ->
                    handle?.view = view
                    if (!isTouchable) view.ignoreTouches()
                }
            },
            // Without the clip, a web view can paint over the bars around it.
            modifier = (if (isTouchable) modifier.imePadding() else modifier).clipToBounds(),
            onRelease = { view ->
                if (handle?.view == view) handle.view = null
                view.destroy()
            },
            update = { it.show(content, isBlueprint) },
        )
    }
}

@SuppressLint("SetJavaScriptEnabled", "ViewConstructor", "ClickableViewAccessibility")
private class LiftoffWebView(
    context: Context,
    page: WebPage,
    private val onMessage: (String) -> Unit,
    private val onQuestion: (PageQuestion, answer: (String) -> Unit) -> Unit,
    onGone: () -> Unit,
) : WebView(context) {
    private var shown: Pair<PageContent, Boolean>? = null
    private var isLoaded = false
    private var isDestroyed = false

    init {
        // Otherwise the page is only as high as its content.
        layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        settings.javaScriptEnabled = true
        // A report is as wide as its paper. It starts as wide as the screen, and two fingers make it larger.
        settings.useWideViewPort = true
        settings.loadWithOverviewMode = true
        settings.builtInZoomControls = page == WebPage.REPORTS
        settings.displayZoomControls = false
        settings.allowFileAccess = false
        settings.allowContentAccess = false
        setBackgroundColor(android.graphics.Color.TRANSPARENT)
        addJavascriptInterface(Receiver(), "LiftoffApp")
        webViewClient = PageFiles(context, onGone)
        loadUrl("$ORIGIN/${page.name.lowercase()}.html")
    }

    fun show(content: PageContent, isBlueprint: Boolean) {
        val next = content to isBlueprint
        if (next == shown) return
        shown = next
        if (isLoaded) render()
    }

    fun ignoreTouches() = setOnTouchListener { _, _ -> true }

    override fun destroy() {
        isDestroyed = true
        super.destroy()
    }

    private fun render() {
        val (content, isBlueprint) = shown ?: return
        val locale = Locale.getDefault()
        val options = JSONObject()
            .put("language", Texts.language)
            .put("locale", if (locale.language == Texts.language) locale.toLanguageTag() else Texts.language)
            .put("isBlueprint", isBlueprint)
            .put("modelName", content.modelName)
            .put("calculationMode", if (content.calculationMode == CalculationMode.CLASSIC) "classic" else "modern")
            .put("subject", content.subject)
            .put("is3d", content.isIn3D)
        evaluateJavascript("window.show($options, ${JSONObject.quote(content.results)})", null)
    }

    /** The page calls this from another thread, through `bridge.js`. */
    private inner class Receiver {
        private val main = Handler(Looper.getMainLooper())

        @JavascriptInterface
        fun receive(message: String) = onMain {
            if (message == "ready") {
                isLoaded = true
                render()
            } else {
                onMessage(message)
            }
        }

        @JavascriptInterface
        fun ask(id: Int, json: String) = onMain {
            val answer = { text: String -> onMain { evaluateJavascript("window.answerQuestion($id, ${JSONObject.quote(text)})", null) } }
            val question = PageQuestion.of(json)
            if (question == null) answer(PageQuestion.CANCELED) else onQuestion(question, answer)
        }

        private fun onMain(action: () -> Unit) {
            main.post { if (!isDestroyed) action() }
        }
    }

    companion object {
        /** JavaScript modules do not load from files. The address does not exist in the network. */
        const val ORIGIN = "https://liftoff.invalid"
    }
}

/** Gives a page its files from the app. */
private class PageFiles(private val context: Context, private val onGone: () -> Unit) : WebViewClient() {
    override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse {
        val path = request.url.path.orEmpty()
        val type = types[path.substringAfterLast('.')]
        val content = try {
            if (type == null || !request.url.toString().startsWith(LiftoffWebView.ORIGIN)) null else context.assets.open("Pages$path")
        } catch (_: IOException) {
            null
        }
        return if (content == null) WebResourceResponse("text/plain", "utf-8", 404, "Not Found", emptyMap(), null) else WebResourceResponse(type, "utf-8", content)
    }

    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean = !request.url.toString().startsWith(LiftoffWebView.ORIGIN)

    override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
        onGone()
        return true
    }

    private companion object {
        val types = mapOf("html" to "text/html", "js" to "text/javascript", "css" to "text/css", "md" to "text/markdown", "svg" to "image/svg+xml")
    }
}

/** A question of a page for the Rust code. */
class PageQuestion private constructor(val json: String, private val values: JSONObject) {
    val command: String get() = text("command")

    fun text(name: String): String = values.optString(name)

    fun flag(name: String): Boolean = values.optBoolean(name)

    /** The Rust code reads the files itself. */
    fun with(files: List<File>): String = JSONObject(json).put("paths", JSONArray(files.map { it.path })).toString()

    companion object {
        const val CANCELED = """{"value":null}"""

        fun of(json: String): PageQuestion? = try {
            PageQuestion(json, JSONObject(json))
        } catch (_: JSONException) {
            null
        }
    }
}
