package ch.idev.liftoff

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File

class ModelFolderTest {
    @get:Rule
    val temporary = TemporaryFolder()
    private val folder by lazy { ModelFolder(DiskNode(temporary.newFolder("models"))) }
    private val other by lazy { ModelFolder(DiskNode(temporary.newFolder("other"))) }

    init {
        Core
    }

    private fun new() = ModelDocument.new()
    private fun ModelFolder.names() = files().map { it.name }.toSet()
    private fun ModelFolder.sub(name: String) = ModelFolder(root.folder(name))

    @Test
    fun aNewFileReplacesNoOther() {
        val first = folder.add(new(), "A/B")
        val second = folder.add(new(), "A/B")
        assertEquals("A-B.liftoff", first.name)
        assertEquals("A-B 2.liftoff", second.name)
        assertEquals("A-B 2", ModelDocument.read(second.read()).inputs.name)
    }

    @Test
    fun renamingChangesFileAndModelButReplacesNothing() {
        val file = folder.add(new(), "A")
        folder.add(new(), "B")
        assertThrows(UserProblem::class.java) { ModelFolder.rename(file, "B") }
        val renamed = ModelFolder.rename(file, "C")
        ModelFolder.writeName(renamed)
        assertEquals(setOf("B.liftoff", "C.liftoff"), folder.names())
        assertEquals("C", ModelDocument.read(renamed.read()).inputs.name)
        assertEquals("c.liftoff", ModelFolder.rename(renamed, "c").name)
    }

    @Test
    fun theListHasSubfoldersButNoAirfoils() {
        folder.add(new(), "A")
        folder.sub("Club").add(new(), "B")
        folder.sub(ModelFolder.AIRFOIL_FOLDER_NAME).add(new(), "Airfoil")
        assertEquals(setOf("A.liftoff", "B.liftoff"), folder.names())
    }

    @Test
    fun movingKeepsSubfoldersAndBothModelsWithTheSameName() {
        folder.add(new(), "A")
        folder.sub("Club").add(new(), "B")
        other.add(new(), "A")
        assertTrue(folder.moveModels(other).isEmpty())
        assertTrue(folder.names().isEmpty())
        assertEquals(setOf("A.liftoff", "A 2.liftoff", "B.liftoff"), other.names())
        assertTrue(File((other.root as DiskNode).file, "Club/B.liftoff").exists())
    }

    @Test
    fun movingIntoASubfolderEnds() {
        val inner = folder.sub("Inner")
        folder.add(new(), "A")
        inner.add(new(), "B")
        assertTrue(folder.moveModels(inner).isEmpty())
        assertEquals(setOf("A.liftoff", "B.liftoff"), inner.names())
        assertEquals(inner.names(), folder.names())
    }

    @Test
    fun aListKnowsWhenAFileChangedLater() {
        val file = folder.add(new(), "A") as DiskNode
        val before = folder.files().single()
        file.file.setLastModified(before.changed + 5000)
        assertNotEquals(before.changed, folder.files().single().changed)
    }

    @Test
    fun anUnchangedCopyOfASampleServesAgainAndAChangedOneStays() {
        val first = Core.sample.ownCopy(folder)
        assertEquals(first.name, Core.sample.ownCopy(folder).name)

        val copy = ModelDocument.read(first.read())
        val mine = copy.copy(inputs = copy.inputs.copy(description = "Mine")).content(first.name)
        first.write(mine)

        val second = Core.sample.ownCopy(folder)
        assertNotEquals(first.name, second.name)
        assertTrue(first.read().contentEquals(mine))
        assertEquals(Core.sample.inputs.variants.size, ModelDocument.read(second.read()).inputs.variants.size)
    }
}
