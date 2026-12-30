package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlin.math.max
import kotlin.math.min

/** What a hint of the tour can point to. */
sealed interface TourTarget {
    data object Results : TourTarget
    data object Wingspan : TourTarget
    /** Everything beside the drawing. */
    data object Values : TourTarget
    data object Name : TourTarget
    /** In the bar with the pages. */
    data class Button(val page: ModelPage) : TourTarget
}

/** Hints beside the real controls, on every page of a model. The app stays usable all the time. */
@Stable
class Tour {
    /** The step belongs to this page. Without one, it fits every page. */
    class Step(val page: ModelPage?, val target: TourTarget?, val title: String, val text: String)

    var index by mutableStateOf<Int?>(null)
        private set

    /** Where the targets are on the screen, in pixels. */
    val places = mutableStateMapOf<TourTarget, Rect>()

    val step: Step? get() = index?.let { steps[it] }

    fun start() {
        index = 0
    }

    fun stop() {
        index = null
    }

    fun move(count: Int) {
        index = index?.let { it + count }?.takeIf { it in steps.indices }
    }

    /** Goes along when the user opens another page. */
    fun follow(page: ModelPage) {
        val present = step?.page ?: return
        if (present == page) return
        val next = steps.indexOfFirst { it.page == page }
        if (next >= 0) index = next
    }

    /** The user did what the hint asks for. */
    suspend fun wingspanChanged() {
        if (step?.target != TourTarget.Wingspan) return
        val before = index
        delay(500)
        if (index == before) move(1)
    }

    companion object {
        /** In the present language. */
        val steps: List<Step> get() {
            fun button(page: ModelPage) = TourTarget.Button(page)
            return listOf(
                Step(ModelPage.DESIGN, button(ModelPage.DESIGN), t("This is the design"), t("It is the first step for every model. You only set the rough sizes, Liftoff suggests the rest. Then you refine everything on the other pages.")),
                Step(ModelPage.DESIGN, TourTarget.Name, t("Give your model a name"), t("Tap the name to change it. You can do this at any time.")),
                Step(ModelPage.DESIGN, TourTarget.Wingspan, t("Change the wingspan"), t("For example, type 3000 and tap “Done”. The model grows with it.")),
                Step(ModelPage.DESIGN, TourTarget.Results, t("The results are here"), t("They follow every change. Measure the center of gravity from the leading edge at the wing root.")),
                Step(ModelPage.FORM, TourTarget.Values, t("Shape: wing and tail"), t("Drag the points in the drawing or type the sizes here. This is where breaks and sweep come in.")),
                Step(ModelPage.BALANCE, TourTarget.Values, t("Balance: where the center of gravity belongs"), t("Choose a level here. “Safe” is good-natured, “Speed” is for experienced pilots.")),
                Step(ModelPage.PERFORMANCE, null, t("Performance: how well it glides"), t("The curves show how fast the model sinks and how far it gets.")),
                Step(ModelPage.TEST_FLIGHT, TourTarget.Values, t("Test flight: fly before you build"), t("Move the center of gravity, the decalage and the weight and see what happens. Your model does not change. It may even crash.")),
                Step(ModelPage.SPAR, TourTarget.Values, t("Spar: what carries the wing"), t("Enter the spar width for each section and choose the material. Liftoff calculates how much of it the spar needs.")),
                Step(ModelPage.WING_JOINER, TourTarget.Values, t("Joiner: if the wing comes apart"), t("A rod connects the wing halves. Choose round or rectangular, Liftoff calculates the size it needs.")),
                Step(ModelPage.REPORTS, button(ModelPage.REPORTS), t("Reports"), t("“Reports” prints the plan and the numbers for your workshop.")),
                Step(ModelPage.AIRFOILS, button(ModelPage.AIRFOILS), t("Airfoils"), t("“Airfoils” lets you search and compare airfoils. The first screen has them too, without a model.")),
                Step(null, null, t("If something is new to you"), t("“i” next to a number explains it. “?” at the top opens the help about what you see. You can start this tour again in the menu “⋮”.")),
            )
        }

        /** In points. Never on the ring, as long as there is room for both. */
        fun origin(card: Size, ring: Rect?, area: Size): Offset {
            val margin = 12f
            val gap = 14f
            fun clamped(x: Float, y: Float) = Offset(max(margin, min(x, area.width - card.width - margin)), max(margin, min(y, area.height - card.height - margin)))
            if (ring == null || ring.isEmpty) return clamped((area.width - card.width) / 2, margin)
            val x = ring.center.x - card.width / 2
            val isAtTheSide = ring.right + gap + card.width + margin <= area.width
            return when {
                isAtTheSide && ring.left < 40 -> clamped(ring.right + gap, ring.top)
                ring.top - gap - card.height >= margin -> clamped(x, ring.top - gap - card.height)
                ring.bottom + gap + card.height + margin <= area.height -> clamped(x, ring.bottom + gap)
                ring.left - gap - card.width >= margin -> clamped(ring.left - gap - card.width, ring.top)
                else -> clamped(if (isAtTheSide) ring.right + gap else x, area.height)
            }
        }
    }
}

/** `null` where nothing can be a target, such as on a hidden page. */
val LocalTour = compositionLocalOf<Tour?> { null }

/** Tells the tour where this is. Lists scroll to it. */
@Composable
fun Modifier.tourTarget(target: TourTarget): Modifier {
    val tour = LocalTour.current ?: return this
    val requester = remember { BringIntoViewRequester() }
    val isShown = tour.step?.target == target
    LaunchedEffect(isShown) { if (isShown) requester.bringIntoView() }
    DisposableEffect(tour, target) { onDispose { tour.places.remove(target) } }
    return bringIntoViewRequester(requester).onGloballyPositioned { tour.places[target] = it.boundsInRoot() }
}

/** The card and the ring of the current step. The hint waits while the user types. */
@Composable
fun TourHint(tour: Tour, isHidden: Boolean, modifier: Modifier = Modifier, finish: () -> Unit) {
    val index = tour.index ?: return
    if (isHidden) return
    val step = Tour.steps[index]
    var origin by remember { mutableStateOf(Offset.Zero) }
    var cardSize by remember { mutableStateOf(Size.Zero) }
    val density = LocalDensity.current.density
    BoxWithConstraints(modifier.fillMaxSize().onGloballyPositioned { origin = it.positionInRoot() }) {
        val area = Size(maxWidth.value, maxHeight.value)
        val ring = step.target?.let { tour.places[it] }?.translate(-origin.x, -origin.y)?.let {
            val whole = Rect(it.left / density - 4, it.top / density - 3, it.right / density + 4, it.bottom / density + 3)
            whole.intersect(Rect(2f, 2f, area.width - 2, area.height - 2)).takeUnless(Rect::isEmpty)
        }
        if (ring != null) {
            // The bars are as blue as the ring.
            val isOnBar = step.target is TourTarget.Button || step.target == TourTarget.Name
            val color = if (isOnBar) Color.White else palette.accent
            Box(Modifier.offset(ring.left.dp, ring.top.dp).size(ring.width.dp, ring.height.dp).border(3.dp, color, RoundedCornerShape(11.dp)))
        }
        val place = Tour.origin(cardSize, ring, area)
        TourCard(
            tour, step, index,
            Modifier
                .offset(place.x.dp, place.y.dp)
                // The first place is a guess, because the size is not known yet.
                .alpha(if (cardSize == Size.Zero) 0f else 1f)
                .width(minOf(320.dp, maxWidth - 24.dp))
                .onSizeChanged { cardSize = Size(it.width / density, it.height / density) },
            finish,
        )
    }
}

@Composable
private fun TourCard(tour: Tour, step: Tour.Step, index: Int, modifier: Modifier, finish: () -> Unit) {
    val isLast = index == Tour.steps.size - 1
    val shape = RoundedCornerShape(14.dp)
    Column(
        modifier
            .shadow(12.dp, shape)
            .background(palette.row)
            .border(1.dp, palette.border, shape)
            // A tap on the card must not reach the page below.
            .pointerInput(Unit) {}
            .padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = 8.dp),
        Arrangement.spacedBy(4.dp),
    ) {
        Text(t("%lld of %lld", index + 1, Tour.steps.size), color = palette.muted, style = Type.caption)
        Text(step.title, Modifier.semantics { heading() }, style = Type.headline)
        Text(step.text)
        Row(Modifier.fillMaxWidth().padding(top = 6.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            if (!isLast) LinkButton(t("End Tour"), onClick = tour::stop)
            Spacer(Modifier.weight(1f))
            if (index > 0) ControlBox({ tour.move(-1) }) { Text(t("Back")) }
            Box(
                Modifier
                    .clip(controlShape)
                    .background(palette.accent)
                    .clickable(role = Role.Button) {
                        tour.move(1)
                        if (isLast) finish()
                    }
                    .heightIn(min = 36.dp)
                    .padding(horizontal = 14.dp),
                Alignment.Center,
            ) { Text(if (isLast) t("Done") else t("Continue"), color = palette.row, fontWeight = FontWeight.SemiBold) }
        }
    }
}
