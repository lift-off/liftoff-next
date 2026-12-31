package ch.idev.liftoff

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.io.IOException

class AirfoilMirrorTest {
    @get:Rule
    val temporary = TemporaryFolder()
    private val here by lazy { File(temporary.root, "here") }
    private val root by lazy { temporary.newFolder("storage") }
    private val there by lazy { File(root, ModelFolder.AIRFOIL_FOLDER_NAME) }
    private val otherName = "A (${t("other device")})"

    private fun sync() = AirfoilMirror(here).sync(DiskNode(root))

    private fun airfoil(name: String, description: String) =
        JSONObject().put("format", "liftoff-airfoil").put("name", name).put("description", description).toString()

    private var time = 1_000_000_000_000

    /** Every change has a time of its own, also if the test is faster than the clock of the disk. */
    private fun File.change(content: String) {
        parentFile!!.mkdirs()
        writeText(content)
        time += 10_000
        setLastModified(time)
    }

    private fun File.contents() = listFiles().orEmpty().associate { it.name to it.readText() }

    private fun assertBoth(expected: Map<String, String>) {
        assertEquals(expected, here.contents())
        assertEquals(expected, there.contents())
        assertFalse("A second time, nothing is left to do.", sync())
        assertEquals(expected, here.contents())
        assertEquals(expected, there.contents())
    }

    private fun synced(vararg names: String) {
        for (name in names) File(here, name).change(name)
        sync()
        assertBoth(names.associateWith { it })
    }

    @Test
    fun newAirfoilsReachTheOtherSide() {
        File(here, "A").change("a")
        File(there, "B").change("b")
        assertTrue(sync())
        assertBoth(mapOf("A" to "a", "B" to "b"))
    }

    @Test
    fun aChangeReachesTheOtherSide() {
        synced("A", "B")
        File(here, "A").change("new here")
        File(there, "B").change("new there")
        assertTrue(sync())
        assertBoth(mapOf("A" to "new here", "B" to "new there"))
    }

    @Test
    fun anAirfoilThatOneSideDeletedDisappears() {
        synced("A", "B", "C")
        File(here, "A").delete()
        File(there, "B").delete()
        assertTrue(sync())
        assertBoth(mapOf("C" to "C"))
    }

    @Test
    fun aChangeCountsMoreThanADeletion() {
        synced("A", "B")
        File(here, "A").change("new here")
        File(there, "A").delete()
        File(here, "B").delete()
        File(there, "B").change("new there")
        sync()
        assertBoth(mapOf("A" to "new here", "B" to "new there"))
    }

    @Test
    fun changesOnBothSidesKeepBothVersions() {
        synced("A.liftoff")
        File(here, "A.liftoff").change(airfoil("A", "here"))
        File(there, "A.liftoff").change(airfoil("A", "there"))
        assertTrue(sync())
        assertEquals(setOf("A.liftoff", "$otherName.liftoff"), here.list()!!.toSet())
        assertEquals("here", JSONObject(File(here, "A.liftoff").readText()).getString("description"))
        val other = JSONObject(File(here, "$otherName.liftoff").readText())
        assertEquals("there", other.getString("description"))
        assertEquals(otherName, other.getString("name"))
        assertBoth(here.contents())
    }

    @Test
    fun aSecondConflictTakesTheNextNumber() {
        synced("A.liftoff")
        for (number in 1..2) {
            File(here, "A.liftoff").change("here $number")
            File(there, "A.liftoff").change("there $number")
            sync()
        }
        assertBoth(mapOf("A.liftoff" to "here 2", "$otherName.liftoff" to "there 1", "$otherName 2.liftoff" to "there 2"))
    }

    /** Every new file in it fails. */
    private class FullFolder(private val node: Node) : Node by node {
        override fun children() = node.children().map(::FullFolder)
        override fun folder(name: String) = FullFolder(node.folder(name))
        override fun add(name: String, content: ByteArray): Node = throw IOException("full")
    }

    @Test
    fun aFailedSyncLeavesOnlyOneCopy() {
        synced("A.liftoff")
        File(here, "A.liftoff").change(airfoil("A", "here"))
        File(there, "A.liftoff").change(airfoil("A", "there"))
        repeat(2) { assertThrows(IOException::class.java) { AirfoilMirror(here).sync(FullFolder(DiskNode(root))) } }
        sync()
        assertEquals(setOf("A.liftoff", "$otherName.liftoff"), here.list()!!.toSet())
        assertBoth(here.contents())
    }

    @Test
    fun theSameChangeOnBothSidesIsNoConflict() {
        synced("A")
        File(here, "A").change("same")
        File(there, "A").change("same")
        assertFalse(sync())
        assertBoth(mapOf("A" to "same"))
    }

    @Test
    fun aDamagedStateDeletesNothing() {
        synced("A")
        File(here.path + ".json").writeText("{")
        File(here, "B").change("B")
        sync()
        assertBoth(mapOf("A" to "A", "B" to "B"))
    }

    @Test
    fun aMissingFolderDeletesNothing() {
        synced("A")
        there.deleteRecursively()
        sync()
        assertBoth(mapOf("A" to "A"))
        here.deleteRecursively()
        sync()
        assertBoth(mapOf("A" to "A"))
    }
}
