package ch.idev.liftoff

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.CapBuild
import ch.idev.liftoff.core.RovingBuild
import ch.idev.liftoff.core.SparStation
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.WingSparCap
import kotlin.math.max

/** To check off the rovings while the user lays them. */
@Composable
fun SparBuildSheet(model: ModelEditor, stations: List<SparStation>, build: RovingBuild, close: () -> Unit) {
    var shownCap by remember { mutableIntStateOf(build.caps.indexOfFirst { it.laidCount < build.countPerCap }.coerceAtLeast(0)) }
    /** Chosen by the user. Otherwise it is the longest one that is missing. */
    var chosenCut by remember { mutableStateOf<Int?>(null) }
    val cap = build.caps[shownCap]
    fun missing(cut: Int) = if (cut in build.cuts.indices) build.missingRovings(cut, cap, model.variant) else 0
    val shownCut = chosenCut?.takeIf { missing(it) > 0 } ?: build.cuts.indices.firstOrNull { missing(it) > 0 }
    val haptic = LocalHapticFeedback.current

    fun lay(cut: Int) {
        if (missing(cut) <= 0) return
        chosenCut = cut
        haptic.performHapticFeedback(HapticFeedbackType.Confirm)
        model.variant = model.variant.withRoving(build.cuts[cut].lengthMm, cap.cap, build.cuts)
    }

    val warning = @Composable { ChangeWarning(build) { model.variant = model.variant.withConfirmedCuts(build.cuts) } }
    val caps = @Composable {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            for (pair in build.caps.indices.chunked(2)) {
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    for (index in pair) {
                        CapButton(build.caps[index], build.countPerCap, index == shownCap, Modifier.weight(1f)) {
                            shownCap = index
                            chosenCut = null
                        }
                    }
                }
            }
        }
    }
    val next = @Composable {
        NextRoving(shownCut?.let { build.cuts[it].lengthMm }, build.countPerCap.toInt() - cap.laidCount.toInt(), model.variant.laidMm(cap.cap).isNotEmpty(), { shownCut?.let(::lay) }) {
            chosenCut = null
            model.variant = model.variant.withoutLastRoving(cap.cap)
        }
    }
    val cuts = @Composable {
        CutList(build, cap, shownCut, ::lay) { cut ->
            chosenCut = cut
            model.variant = model.variant.withoutRoving(cap.laidMm[cut].last(), cap.cap)
        }
    }

    SheetStack(t("Build the spar"), close, isLarge = true) { modifier ->
        val view = LocalView.current
        DisposableEffect(view) {
            view.keepScreenOn = true
            onDispose { view.keepScreenOn = false }
        }
        BoxWithConstraints(modifier) {
            if (maxWidth >= 640.dp) {
                Row {
                    Cards(Modifier.weight(1f).fillMaxHeight()) {
                        warning()
                        caps()
                        next()
                        LaidChart(stations, cap)
                    }
                    Cards(Modifier.weight(1f).fillMaxHeight()) { cuts() }
                }
            } else {
                Column {
                    Cards(Modifier.fillMaxWidth().weight(1f)) {
                        warning()
                        caps()
                        LaidChart(stations, cap)
                        cuts()
                    }
                    Separator()
                    Column(Modifier.background(palette.row).navigationBarsPadding().padding(horizontal = 14.dp, vertical = 10.dp)) { next() }
                }
            }
        }
    }
}

@Composable
private fun ChangeWarning(build: RovingBuild, confirm: () -> Unit) {
    if (!build.isChanged) return
    Column(Modifier.border(1.dp, palette.problem, RoundedCornerShape(10.dp)).padding(12.dp), Arrangement.spacedBy(10.dp)) {
        Text(t("The model has changed since you started. The spar now needs other rovings, and the list is already new."))
        val unused = build.caps.sumOf { it.unusedMm.size }
        if (unused == 1) {
            Text(t("1 laid roving no longer counts: it is too short or one too many."))
        } else if (unused > 1) {
            Text(t("%lld laid rovings no longer count: they are too short or too many.", unused))
        }
        WideButton(t("Got it"), onClick = confirm)
    }
}

@Composable
private fun CapButton(cap: CapBuild, count: UInt, isShown: Boolean, modifier: Modifier, choose: () -> Unit) {
    val isComplete = cap.laidCount >= count
    val shape = RoundedCornerShape(10.dp)
    Column(
        modifier
            .clip(shape)
            .background(palette.row)
            .border(if (isShown) 2.dp else 1.dp, if (isShown) palette.accent else palette.border, shape)
            .selectable(isShown, role = Role.Tab, onClick = choose)
            .padding(12.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(cap.cap.label, Modifier.weight(1f), maxLines = 1)
            Text(
                if (isComplete) t("Done") else progress(cap.laidCount.toInt(), count.toInt()),
                color = if (isComplete) palette.accent else palette.text,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
            )
        }
        LinearProgressIndicator({ cap.laidCount.toFloat() / max(1, count.toInt()) }, Modifier.fillMaxWidth(), color = palette.accent, trackColor = palette.control, drawStopIndicator = {})
    }
}

/** The large button, to hit with sticky fingers. */
@Composable
private fun NextRoving(lengthMm: Double?, missing: Int, canTakeBack: Boolean, lay: () -> Unit, takeBack: () -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .alpha(if (lengthMm == null) 0.45f else 1f)
            .clip(RoundedCornerShape(14.dp))
            .background(palette.accent)
            .clickable(lengthMm != null, role = Role.Button, onClick = lay)
            .heightIn(min = 108.dp)
            .padding(8.dp),
        Arrangement.Center,
        Alignment.CenterHorizontally,
    ) {
        if (lengthMm == null) {
            Text(t("This cap is done"), color = palette.row, style = Type.number)
        } else {
            Text(t("Next, from the center"), color = palette.row, style = Type.footnote)
            Text(lengthMm.text(unit = "mm"), color = palette.row, style = Type.largeTitle)
            Text(t("Laid"), color = palette.row, style = Type.headline)
        }
    }
    Row(Modifier.fillMaxWidth().padding(top = 8.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
        Text(if (missing == 1) t("1 roving is missing") else if (missing > 1) t("%lld rovings are missing", missing) else "", Modifier.weight(1f))
        ControlBox(if (canTakeBack) takeBack else null, Modifier.alpha(if (canTakeBack) 1f else 0.45f)) { Text(t("Take back the last one")) }
    }
}

/** What each station needs, filled as far as it is laid. */
@Composable
private fun LaidChart(stations: List<SparStation>, cap: CapBuild) {
    val highest = stations.maxOf { it.rovingCount.toFloat() }.coerceAtLeast(1f)
    CardSection(t("Rovings per cap, every 100 mm from the center")) {
        row {
            Column(Modifier.padding(vertical = 6.dp), Arrangement.spacedBy(4.dp)) {
                Row(Modifier.height(110.dp), Arrangement.spacedBy(2.dp), Alignment.Bottom) {
                    stations.forEachIndexed { index, station ->
                        val laid by animateFloatAsState(cap.laidAtStations[index].toFloat() / highest, label = "laid")
                        val description = "${station.positionMm.text(unit = "mm")}: ${progress(cap.laidAtStations[index].toInt(), station.rovingCount.toInt())}"
                        Box(Modifier.weight(1f).fillMaxHeight().semantics { contentDescription = description }, Alignment.BottomCenter) {
                            Box(Modifier.fillMaxWidth().fillMaxHeight(station.rovingCount.toFloat() / highest).background(palette.control))
                            Box(Modifier.fillMaxWidth().fillMaxHeight(laid).background(palette.accent))
                        }
                    }
                }
                Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
                    Text("0", color = palette.muted, style = Type.caption)
                    Text(stations.last().positionMm.text(unit = "mm"), color = palette.muted, style = Type.caption)
                }
            }
        }
    }
}

@Composable
private fun CutList(build: RovingBuild, cap: CapBuild, shownCut: Int?, lay: (Int) -> Unit, takeBack: (Int) -> Unit) {
    val meters = build.caps.size * build.cuts.sumOf { it.lengthMm * it.count.toDouble() } / 1000
    CardSection(t("Rovings to cut per cap"), below = {
        Note(t("For all four caps together: %lld rovings, %@ m", build.caps.size * build.countPerCap.toInt(), meters.text(1)))
        Note(t("Length from the center for one wing half, without extra. If the spar runs through the center, cut the rovings twice as long. Calculated with 24,000 filaments. With 12,000 you need twice as many."))
    }) {
        build.cuts.forEachIndexed { index, cut ->
            row {
                val laid = cap.laidMm[index].size
                val length = cut.lengthMm.text(unit = "mm")
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    Row(
                        Modifier.weight(1f).clickable(role = Role.Button) { lay(index) }.heightIn(min = 44.dp),
                        Arrangement.spacedBy(10.dp),
                        Alignment.CenterVertically,
                    ) {
                        CheckMark(isComplete = laid >= cut.count.toInt(), isNext = index == shownCut)
                        Text(length, Modifier.weight(1f), fontWeight = if (index == shownCut) FontWeight.Bold else null)
                        Text(progress(laid, cut.count.toInt()), color = palette.muted)
                    }
                    IconBox(Icons.remove, t("Take back one with %@", length), Modifier.alpha(if (laid == 0) 0.45f else 1f)) { if (laid > 0) takeBack(index) }
                }
            }
        }
    }
}

@Composable
private fun CheckMark(isComplete: Boolean, isNext: Boolean) {
    Box(
        Modifier
            .size(22.dp)
            .background(if (isComplete) palette.accent else palette.row, CircleShape)
            .border(1.8.dp, if (isComplete || isNext) palette.accent else palette.muted, CircleShape),
        Alignment.Center,
    ) {
        if (isComplete) Icon(Icons.check, null, Modifier.size(16.dp), tint = palette.row)
    }
}

private fun progress(laid: Int, count: Int) = t("%lld of %lld", laid, count)

private val WingSparCap.label: String
    get() = when (this) {
        WingSparCap.LEFT_UPPER -> t("Left upper")
        WingSparCap.LEFT_LOWER -> t("Left lower")
        WingSparCap.RIGHT_UPPER -> t("Right upper")
        WingSparCap.RIGHT_LOWER -> t("Right lower")
    }

val RovingBuild.laidInAllCaps: Int get() = caps.sumOf { it.laidCount.toInt() }

/** How many rovings of this cut may still be laid. Results can be one step behind quick taps. */
fun RovingBuild.missingRovings(cut: Int, cap: CapBuild, laid: Variant): Int {
    val known = cap.laidMm.sumOf { it.size } + cap.unusedMm.size
    val pending = laid.laidMm(cap.cap).drop(known).count { it == cuts[cut].lengthMm }
    return cuts[cut].count.toInt() - cap.laidMm[cut].size - pending
}
