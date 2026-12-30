package ch.idev.liftoff

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class OpenFileTest {
    @get:Rule
    val temporary = TemporaryFolder()
    private val folder by lazy { ModelFolder(DiskNode(temporary.root)) }
    private val scope = CoroutineScope(Dispatchers.Default)

    init {
        Core
    }

    private fun ModelDocument.described(text: String) = copy(inputs = inputs.copy(description = text))

    @Test
    fun aChangeIsSavedAndCanBeUndone() = runBlocking {
        val file = OpenFile.open(folder.add(ModelDocument.new(), "A"), scope, isNew = true)
        file.change(file.model.described("Mine"))
        assertTrue(file.canUndo)
        file.rename("B")
        file.close()

        val again = OpenFile.open(folder.files().single(), scope)
        assertEquals("Mine", again.model.inputs.description)
        assertEquals("B", again.name)
    }

    @Test
    fun undoGoesBackAndRedoForward() = runBlocking {
        val file = OpenFile.open(folder.add(ModelDocument.new(), "A"), scope)
        file.change(file.model.described("Mine"))
        file.undo()
        assertNull(file.model.inputs.description)
        file.redo()
        assertEquals("Mine", file.model.inputs.description)
        file.close()
    }

    @Test
    fun nothingStaysOfANewModelThatNobodyChanged() = runBlocking {
        OpenFile.open(folder.add(ModelDocument.new(), "A"), scope, isNew = true).close()
        assertTrue(folder.files().isEmpty())
    }

    @Test
    fun aDamagedFileIsAProblemAndStaysAsItIs() {
        val node = folder.add(ModelDocument.new(), "A")
        node.write("?".toByteArray())
        assertThrows(UserProblem::class.java) { runBlocking { OpenFile.open(node, scope) } }
        assertEquals("?", node.read().decodeToString())
    }

    @Test
    fun aChangeOfAnotherDeviceAppears() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        val file = OpenFile.open(node, scope)
        node.write(ModelDocument.read(node.read()).described("From the tablet").content("A.liftoff"))
        file.lookAgain()
        assertEquals("From the tablet", file.model.inputs.description)
        file.close()
    }

    @Test
    fun changesOnTwoDevicesKeepBothVersions() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        val file = OpenFile.open(node, scope)
        file.change(file.model.described("Mine"))
        node.write(ModelDocument.read(node.read()).described("From the tablet").content("A.liftoff"))
        file.close()
        assertEquals(setOf("Mine", "From the tablet"), folder.files().map { ModelDocument.read(it.read()).inputs.description }.toSet())
    }
}
