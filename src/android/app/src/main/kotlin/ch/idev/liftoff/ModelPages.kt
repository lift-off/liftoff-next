package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.wingspanMm

/** The views of a model, in the order of the desktop app. */
enum class ModelPage(val icon: ImageVector, /** Its page in the help. */ val helpSubject: String) {
    DESIGN(Icons.design, "quick-design"),
    FORM(Icons.form, "shape"),
    BALANCE(Icons.balance, "center-of-gravity"),
    PERFORMANCE(Icons.performance, "performance"),
    TEST_FLIGHT(Icons.testFlight, "test-flight"),
    AIRFOILS(Icons.airfoils, "airfoils"),
    SPAR(Icons.spar, "spar"),
    WING_JOINER(Icons.wingJoiner, "wing-joiner"),
    COMPARISON(Icons.comparison, "files#compare"),
    REPORTS(Icons.reports, "reports");

    val label: String
        get() = when (this) {
            DESIGN -> t("Design")
            FORM -> t("Shape")
            BALANCE -> t("Balance")
            PERFORMANCE -> t("Performance")
            TEST_FLIGHT -> t("Test Flight")
            AIRFOILS -> t("Airfoils")
            SPAR -> t("Spar")
            WING_JOINER -> t("Joiner")
            COMPARISON -> t("Compare")
            REPORTS -> t("Reports")
        }

    companion object {
        /** The first page of the help, for everything outside a model. */
        const val FIRST_HELP_SUBJECT = "first-steps"

        /** These keep their state while the user looks at another page. */
        val lasting = listOf(DESIGN, TEST_FLIGHT)
    }
}

/** Where the user changes the page. */
enum class PageNavigation(val barWidth: Dp) {
    /** The areas in a bar below, the pages of the area above. For a phone. */
    TABS(0.dp),
    /** The same with the areas at the side. For a phone on its side. */
    TABS_BESIDE(96.dp),
    /** The sidebar of the desktop app. */
    SIDEBAR(200.dp);

    companion object {
        fun of(width: Dp, height: Dp): PageNavigation =
            if (width <= minOf(700.dp, height)) TABS else if (height < 500.dp) TABS_BESIDE else SIDEBAR
    }
}

/** The room for a page. */
class Layout(
    /** The page is wider than high. */
    val isDrawingBeside: Boolean,
    /** Without a keyboard, so that typing does not move the drawing. */
    val height: Dp,
)

val LocalLayout = compositionLocalOf { Layout(isDrawingBeside = false, height = 600.dp) }

/** The pages with their bars in the blue of a blueprint. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ModelPages(model: ModelEditor, tour: Tour, close: () -> Unit, rename: (String) -> Unit) {
    var page by remember { mutableStateOf(ModelPage.DESIGN) }
    val isTyping = WindowInsets.isImeVisible

    LaunchedEffect(tour.step?.page) { tour.step?.page?.let { page = it } }
    LaunchedEffect(page) { tour.follow(page) }
    LaunchedEffect(tour) {
        var last: Double? = null
        snapshotFlow { wingspanMm(model.savedVariant) }.collect {
            if (last != null) tour.wingspanChanged()
            last = it
        }
    }

    CompositionLocalProvider(LocalTour provides tour) {
        BoxWithConstraints(Modifier.fillMaxSize().background(Palette.rail).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))) {
            val navigation = PageNavigation.of(maxWidth, maxHeight)
            val layout = Layout(maxWidth - navigation.barWidth > maxHeight, maxHeight)
            CompositionLocalProvider(LocalLayout provides layout) {
                if (navigation == PageNavigation.TABS) {
                    Column {
                        PhoneBar(model, page, close, rename, tour::start)
                        PagePicker(page) { page = it }
                        val aboveBar = if (isTyping) Modifier else Modifier.consumeWindowInsets(WindowInsets.navigationBars)
                        Pages(model, page, Modifier.weight(1f).then(aboveBar)) { page = it }
                        // The keyboard needs the room.
                        if (!isTyping) {
                            Edge(Modifier.fillMaxWidth().height(1.dp))
                            AreaBar(page, isBeside = false, Modifier.fillMaxWidth()) { page = it }
                        }
                    }
                } else {
                    Row {
                        if (navigation == PageNavigation.SIDEBAR) {
                            ModelSidebar(model, page, close, rename, Modifier.width(navigation.barWidth)) { page = it }
                        } else {
                            AreaBar(page, isBeside = true, Modifier.width(navigation.barWidth)) { page = it }
                        }
                        Edge(Modifier.fillMaxHeight().width(1.dp))
                        Column {
                            if (navigation == PageNavigation.SIDEBAR) {
                                TabletBar(model, page, tour::start)
                            } else {
                                PhoneBar(model, page, close, rename, tour::start)
                                PagePicker(page) { page = it }
                            }
                            Pages(model, page, Modifier.weight(1f)) { page = it }
                        }
                    }
                }
            }
            TourHint(tour, isHidden = isTyping, Modifier.windowInsetsPadding(WindowInsets.safeDrawing)) { page = ModelPage.DESIGN }
        }
    }
}

/** In the dark, the drawing is as blue as the bars. */
@Composable
private fun Edge(modifier: Modifier) = Box(modifier.background(Color.White.copy(alpha = 0.18f)))

@Composable
private fun Pages(model: ModelEditor, page: ModelPage, modifier: Modifier, open: (ModelPage) -> Unit) {
    val visited = remember { mutableSetOf<ModelPage>() }
    visited += page
    val tour = LocalTour.current
    Box(modifier.fillMaxWidth().background(palette.page)) {
        for (lasting in ModelPage.lasting) {
            if (lasting !in visited) continue
            key(lasting) {
                val isShown = lasting == page
                CompositionLocalProvider(LocalTour provides tour.takeIf { isShown }) {
                    Box(if (isShown) Modifier.fillMaxSize() else Modifier.fillMaxSize().hidden()) { Content(model, lasting, isShown, open) }
                }
            }
        }
        if (page !in ModelPage.lasting) key(page) { Content(model, page, true, open) }
    }
}

/** Not drawn, not touchable, and silent for screen readers. */
private fun Modifier.hidden(): Modifier = drawWithContent {}
    .clearAndSetSemantics {}
    .pointerInput(Unit) {
        awaitPointerEventScope {
            while (true) awaitPointerEvent(PointerEventPass.Initial).changes.forEach { it.consume() }
        }
    }

@Composable
private fun Content(model: ModelEditor, page: ModelPage, isShown: Boolean, open: (ModelPage) -> Unit) {
    when (page) {
        ModelPage.DESIGN -> DesignPage(model)
        ModelPage.FORM -> FormPage(model)
        ModelPage.BALANCE -> BalancePage(model)
        ModelPage.PERFORMANCE -> PerformancePage(model)
        ModelPage.TEST_FLIGHT -> TestFlightPage(model, isShown)
        ModelPage.AIRFOILS -> AirfoilsPage(Modifier.fillMaxSize(), model, AirfoilPlace.wholeWing(model.variant)) { open(ModelPage.DESIGN) }
        ModelPage.SPAR -> SparPage(model)
        ModelPage.WING_JOINER -> WingJoinerPage(model)
        ModelPage.COMPARISON -> ComparisonPage(model)
        ModelPage.REPORTS -> ReportsPage(model)
    }
}
