package ch.idev.liftoff

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PageTest {
    @Test
    fun everyPageIsInOneArea() {
        val pages = PageArea.entries.flatMap { it.pages }
        assertEquals(ModelPage.entries.size, pages.size)
        assertEquals(ModelPage.entries.toSet(), pages.toSet())
    }

    @Test
    fun theSidebarHasTheAreasOfThePhone() {
        for ((area, pages) in sidebarSections) assertEquals(area.pages.toSet() - ModelPage.AIRFOILS, pages.toSet())
        assertEquals(PageArea.entries, sidebarSections.map { it.first })
    }

    @Test
    fun theBarsFitTheScreen() {
        val screens = listOf(
            411 to 890 to PageNavigation.TABS, 860 to 400 to PageNavigation.TABS_BESIDE, 800 to 1230 to PageNavigation.SIDEBAR,
            1280 to 750 to PageNavigation.SIDEBAR, 400 to 1100 to PageNavigation.TABS,
        )
        for ((size, navigation) in screens) assertEquals("$size", navigation, PageNavigation.of(size.first.dp, size.second.dp))
    }

    @Test
    fun theTourGoesAlongWithThePage() {
        val tour = Tour()
        tour.start()
        tour.follow(ModelPage.SPAR)
        assertEquals(ModelPage.SPAR, tour.step?.page)
        tour.follow(ModelPage.REPORTS)
        assertEquals(TourTarget.Button(ModelPage.REPORTS), tour.step?.target)
        tour.follow(ModelPage.COMPARISON)
        assertEquals(ModelPage.REPORTS, tour.step?.page)
        tour.move(Tour.steps.size)
        assertNull(tour.index)
    }

    @Test
    fun theCardLeavesTheRingFree() {
        val card = Size(320f, 180f)
        val phone = Size(390f, 750f)
        val rings = listOf(Rect(Offset(0f, 700f), Size(70f, 50f)), Rect(Offset(0f, 250f), Size(390f, 440f)), Rect(Offset(10f, 260f), Size(370f, 40f)))
        for (ring in rings) {
            val shown = Rect(Tour.origin(card, ring, phone), card)
            assertFalse("$ring", shown.overlaps(ring))
            assertTrue("$ring", shown.left >= 0 && shown.top >= 0 && shown.right <= phone.width && shown.bottom <= phone.height)
        }
    }
}
