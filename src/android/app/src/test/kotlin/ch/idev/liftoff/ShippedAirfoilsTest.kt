package ch.idev.liftoff

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.io.IOException

class ShippedAirfoilsTest {
    @get:Rule
    val temporary = TemporaryFolder()
    private val folder by lazy { File(temporary.root, "airfoils") }
    private val before = run {
        Core
        Library.airfoils
    }
    private var isFull = false
    private var count = 0

    @After
    fun restoreLibrary() {
        Library.airfoils = before
    }

    private fun airfoils(version: String = "1") = ShippedAirfoils(folder, version, File(temporary.root, "own")) { target ->
        count++
        target.mkdirs()
        if (isFull) throw IOException("full")
    }

    @Test
    fun everyVersionUnpacksOnce() {
        airfoils().run {
            assertTrue(prepare())
            assertFalse(prepare())
        }
        assertTrue(airfoils().prepare())
        assertEquals(1, count)
        airfoils("2").prepare()
        assertEquals(2, count)
    }

    @Test
    fun aFullStorageStopsNothingAndTheNextTimeWorks() {
        isFull = true
        val airfoils = airfoils()
        assertTrue(airfoils.prepare())
        assertFalse(airfoils.areComplete)
        ModelDocument.new()
        isFull = false
        assertTrue(airfoils.prepare())
        assertTrue(airfoils.areComplete)
    }
}
