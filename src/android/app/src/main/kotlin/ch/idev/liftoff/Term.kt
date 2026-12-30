package ch.idev.liftoff

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

/** A value with its name and an explanation. The keys of the texts are those of the iOS app. */
enum class Term(private val key: String) {
    WINGSPAN("wingspan"), ASPECT_RATIO("aspectRatio"), MASS_WITHOUT_WING("massWithoutWing"), WING_LOADING("wingLoading"), MASS("mass"), AREA("area"),
    BEST_GLIDE_RATIO("bestGlideRatio"),
    AIRFOIL("airfoil"), POSITION("position"), CHORD("chord"), SWEEP_OFFSET("sweepOffset"), THICKNESS("thickness"), SPAR_WIDTH("sparWidth"),
    DISTANCE_FROM_WING("distanceFromWing"), OPENING_ANGLE("openingAngle"), V_TAIL_HORIZONTAL_AREA("vTailHorizontalArea"),
    V_TAIL_VERTICAL_AREA("vTailVerticalArea"), RECOMMENDED_VERTICAL_TAIL("recommendedVerticalTail"),
    STATIC_MARGIN("staticMargin"), LIFT_COEFFICIENT("liftCoefficient"), TAIL_ARM("tailArm"), LOWEST_LIFT_COEFFICIENT("lowestLiftCoefficient"),
    HIGHEST_LIFT_COEFFICIENT("highestLiftCoefficient"),
    CENTER_OF_GRAVITY("centerOfGravity"), STABILITY_LEVEL("stabilityLevel"), NEUTRAL_POINT("neutralPoint"), NEUTRAL_POINT_METHODS("neutralPointMethods"),
    MEAN_AERODYNAMIC_CHORD("meanAerodynamicChord"), CENTER_OF_PRESSURE("centerOfPressure"), DECALAGE("decalage"), ADOPTED_BALANCE("adoptedBalance"),
    SPEED("speed"), REYNOLDS("reynolds"), DRAG_COEFFICIENT("dragCoefficient"), GLIDE_RATIO("glideRatio"), SINK_RATE("sinkRate"),
    PERFORMANCE_INDEX("performanceIndex"),
    START_MODE("startMode"), TRIAL_CENTER_OF_GRAVITY("trialCenterOfGravity"), TRIM_LIFT("trimLift"), FLIGHT_MARGIN("flightMargin"),
    SPAR_LIFT_COEFFICIENT("sparLiftCoefficient"), SPAR_SPEED("sparSpeed"), ROVINGS("rovings"), SPAR_CAP("sparCap"), SHEAR_WEB("shearWeb"),
    SHEAR_WEB_THICKNESS("shearWebThickness"), BENDING_MOMENT("bendingMoment"), SHEAR_FORCE("shearForce"), CORE_SHEAR_CAPACITY("coreShearCapacity"),
    JOINER("joiner"), SHEETING("sheeting");

    val nameKey: String get() = "term.$key"
    val label: String get() = t(nameKey)
    val explanation: String get() = t("$nameKey.explanation")
}

/** The name of a value. A tap explains it. */
@Composable
fun TermLabel(term: Term, modifier: Modifier = Modifier, name: String? = null, style: TextStyle = Type.body) {
    var isExplained by remember { mutableStateOf(false) }
    Box(modifier) {
        Row(
            Modifier.clickable(onClickLabel = t("Explains this value")) { isExplained = true }.padding(vertical = 2.dp),
            Arrangement.spacedBy(4.dp),
            Alignment.CenterVertically,
        ) {
            Text(name ?: term.label, Modifier.weight(1f, fill = false), style = style)
            Icon(Icons.info, null, Modifier.size(14.dp), tint = palette.muted)
        }
        DropdownMenu(
            isExplained,
            { isExplained = false },
            shape = RoundedCornerShape(12.dp),
            containerColor = palette.row,
            border = BorderStroke(1.dp, palette.border),
        ) {
            Column(Modifier.width(300.dp).padding(horizontal = 16.dp, vertical = 8.dp), Arrangement.spacedBy(6.dp)) {
                CompositionLocalProvider(LocalContentColor provides palette.text) {
                    Text(name ?: term.label, style = Type.headline)
                    Text(term.explanation, style = Type.body)
                }
            }
        }
    }
}

/** A calculated value in a list. */
@Composable
fun ResultRow(term: Term, value: String, name: String? = null) {
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        CompositionLocalProvider(LocalContentColor provides palette.muted) { TermLabel(term, Modifier.weight(1f), name) }
        Text(value, fontWeight = FontWeight.SemiBold, style = Type.body.copy(fontFeatureSettings = "tnum"))
    }
}
