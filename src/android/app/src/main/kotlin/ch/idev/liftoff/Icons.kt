package ch.idev.liftoff

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.dp

/** Line icons in the style of the desktop app. */
object Icons {
    val airfoils = page("M3 15C5 7 14 7 31 16C20 17 6 20 3 15Z")
    val balance = page("M17 4a9 9 0 1 0 .01 0M17 4V22M8 13H26")
    val comparison = page("M4 4H14V22H4ZM20 4H30V22H20ZM4 10H14M20 10H30M4 16H14M20 16H30")
    val design = page("M3 21L24 3L30 8L10 23H3ZM19 7L25 12")
    val form = page("M2 8L32 4V13L2 20Z")
    val models = page("M5 3H15V11H5ZM19 3H29V11H19ZM5 15H15V23H5ZM19 15H29V23H19Z")
    val performance = page("M4 2V23H32M7 20C12 2 20 4 31 17")
    val reports = page("M10 3H20L25 8V23H10ZM20 3V8H25M14 13H21M14 18H21")
    val spar = page("M8 4H26V9H8ZM8 17H26V22H8ZM14 9V17M20 9V17")
    val testFlight = page("M2 6C10 6 10 16 18 14C23 13 25 10 32 11M25 6L32 11L25 16M2 23H32")
    val wingJoiner = page("M2 6H13V20H2ZM21 6H32V20H21ZM8 13H26")

    val add = line("M12 5V19M5 12H19")
    val appearance = line("M12 3a9 9 0 1 0 .01 0M12 3V21M15 4V20M18 6V18")
    val back = line("M14.5 5L7.5 12L14.5 19")
    val check = line("M5 12.5L10 17.5L19 7")
    val copy = line("M8 8H20V20H8ZM16 8V4H4V16H8")
    val delete = line("M4 7H20M9 7V4H15V7M6 7L7 20H17L18 7M10 11V16M14 11V16")
    val device = line("M7 3H17V21H7ZM11 18H13")
    val down = line("M6 9L12 15L18 9")
    val external = line("M8 16L17 7M9 7H17V15")
    val feedback = line("M4 5H20V16H11L7 20V16H4Z")
    val folder = line("M3 6H10L12 8H21V19H3Z")
    val forward = line("M9.5 5L16.5 12L9.5 19")
    val help = line("M12 3a9 9 0 1 0 .01 0M9.5 9.5C9.5 6.5 14.5 6.5 14.5 9.5C14.5 11.5 12 11.5 12 13.8M12 16.6V16.8")
    val import = line("M12 4V15M7.5 10.5L12 15L16.5 10.5M4 14V20H20V14")
    val info = line("M12 3a9 9 0 1 0 .01 0M12 11V16.5M12 7.6V7.8")
    val mail = line("M3 6H21V18H3ZM3 7L12 13.5L21 7")
    val mode = line("M5 4H19V20H5ZM8.5 8H15.5M8.5 12.5H9M12 12.5H12.5M15 12.5H15.5M8.5 16H9M12 16H12.5M15 16H15.5")
    val more = line("M12 5V5.2M12 12V12.2M12 19V19.2", width = 2.6f)
    val printer = line("M7 9V4H17V9M7 17H4V9H20V17H17M7 14H17V20H7Z")
    val redo = line("M15 4L19.5 8.5L15 13M19 8.5H10A5.5 5.5 0 0 0 10 19.5H13")
    val remove = line("M5 12H19")
    val rename = line("M4 20L5 15.5L16.5 4L20 7.5L8.5 19ZM14 6.5L17.5 10")
    val reset = line("M5 4V9H10M5.5 9A8 8 0 1 1 4.3 14")
    val ruler = line("M3 8H21V16H3ZM7 8V11.5M11 8V12.5M15 8V11.5M19 8V11.5")
    val scale = line("M12 4V20M8 20H16M5 7H19M5 7L2.5 13H7.5ZM19 7L16.5 13H21.5Z")
    val share = line("M18 4a2 2 0 1 0 .01 0M6 10a2 2 0 1 0 .01 0M18 16a2 2 0 1 0 .01 0M8 11L16 7M8 13L16 17")
    val tour = line("M12 3V21M12 5H18L20.5 7.5L18 10H12M12 11H6L3.5 13.5L6 16H12")
    val undo = line("M9 4L4.5 8.5L9 13M5 8.5H14A5.5 5.5 0 0 1 14 19.5H11")
    val unfold = line("M7.5 9.5L12 5L16.5 9.5M7.5 14.5L12 19L16.5 14.5")
    val variants = line("M4 9L12 5L20 9L12 13ZM4 13L12 17L20 13")
    val warning = line("M12 4L21.5 20H2.5ZM12 10V14.5M12 17.2V17.4")
    val welcome = line("M12 3a9 9 0 1 0 .01 0M8 13.5C9.5 17 14.5 17 16 13.5M9 9V9.4M15 9V9.4")

    private fun page(path: String) = icon(path, 34f, 26f, 1.9f)

    private fun line(path: String, width: Float = 1.8f) = icon(path, 24f, 24f, width)

    private fun icon(path: String, width: Float, height: Float, lineWidth: Float): ImageVector =
        ImageVector.Builder(defaultWidth = width.dp, defaultHeight = height.dp, viewportWidth = width, viewportHeight = height)
            .addPath(
                pathData = addPathNodes(path),
                stroke = SolidColor(Color.Black),
                strokeLineWidth = lineWidth,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            )
            .build()
}
