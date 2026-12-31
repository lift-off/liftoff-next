package ch.idev.liftoff

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.IOException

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
        val file = OpenFile.open(folder.add(ModelDocument.new(), "A"), folder.root, scope, isNew = true)
        file.change(file.model.described("Mine"))
        assertTrue(file.canUndo)
        file.rename("B")
        assertTrue(file.close())

        val again = OpenFile.open(folder.files().single(), folder.root, scope)
        assertEquals("Mine", again.model.inputs.description)
        assertEquals("B", again.name)
    }

    @Test
    fun undoGoesBackAndRedoForward() = runBlocking {
        val file = OpenFile.open(folder.add(ModelDocument.new(), "A"), folder.root, scope)
        file.change(file.model.described("Mine"))
        file.undo()
        assertNull(file.model.inputs.description)
        file.redo()
        assertEquals("Mine", file.model.inputs.description)
        assertTrue(file.close())
    }

    @Test
    fun nothingStaysOfANewModelThatNobodyChanged() = runBlocking {
        OpenFile.open(folder.add(ModelDocument.new(), "A"), folder.root, scope, isNew = true).close()
        assertTrue(folder.files().isEmpty())
    }

    @Test
    fun aNewModelThatTheUserOnlyRenamedStays() = runBlocking {
        val file = OpenFile.open(folder.add(ModelDocument.new(), "A"), folder.root, scope, isNew = true)
        file.rename("B")
        assertTrue(file.close())
        assertEquals("B.liftoff", folder.files().single().name)
    }

    @Test
    fun aDamagedFileIsAProblemAndStaysAsItIs() {
        val node = folder.add(ModelDocument.new(), "A")
        node.write("?".toByteArray())
        assertThrows(UserProblem::class.java) { runBlocking { OpenFile.open(node, folder.root, scope) } }
        assertEquals("?", node.read().decodeToString())
    }

    @Test
    fun aChangeOfAnotherDeviceAppears() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        val file = OpenFile.open(node, folder.root, scope)
        node.write(ModelDocument.read(node.read()).described("From the tablet").content("A.liftoff"))
        file.lookAgain()
        assertEquals("From the tablet", file.model.inputs.description)
        assertTrue(file.close())
    }

    @Test
    fun changesOnTwoDevicesKeepBothVersions() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        val file = OpenFile.open(node, folder.root, scope)
        file.change(file.model.described("Mine"))
        node.write(ModelDocument.read(node.read()).described("From the tablet").content("A.liftoff"))
        assertTrue(file.close())
        assertEquals(setOf("Mine", "From the tablet"), folder.files().map { ModelDocument.read(it.read()).inputs.description }.toSet())
    }

    /** A file from the file dialog. Liftoff may not see its folder. */
    private class ChosenFile(private val file: Node) : Node by file {
        override val parent: Node? get() = null
        override fun again(): Node? = file.again()?.let(::ChosenFile)
    }

    private fun chosen(): Node = ChosenFile(DiskNode(temporary.newFolder("elsewhere")).add("B.liftoff", ModelDocument.new().content("B.liftoff")))

    @Test
    fun theOtherVersionOfAFileWithoutFolderGoesToTheModels() = runBlocking {
        val node = chosen()
        val file = OpenFile.open(node, folder.root, scope)
        file.change(file.model.described("Mine"))
        node.write(ModelDocument.read(node.read()).described("From the tablet").content("B.liftoff"))
        assertTrue(file.close())
        assertEquals("Mine", ModelDocument.read(node.read()).inputs.description)
        val other = folder.root.children().single { !it.isFolder }
        assertEquals("From the tablet", ModelDocument.read(other.read()).inputs.description)
        assertEquals(other.stem, file.otherVersion)
    }

    @Test
    fun anUnreadableOtherVersionStaysAsItIs() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        val file = OpenFile.open(node, folder.root, scope)
        file.change(file.model.described("Mine"))
        node.write("?".toByteArray())
        assertTrue(file.close())
        assertEquals("Mine", ModelDocument.read(node.read()).inputs.description)
        assertEquals("?", folder.files().single { it.name != "A.liftoff" }.read().decodeToString())
    }

    @Test
    fun aDeletedFileWithoutFolderComesBackAmongTheModels() = runBlocking {
        val node = chosen()
        folder.add(ModelDocument.new(), "B")
        val file = OpenFile.open(node, folder.root, scope)
        file.change(file.model.described("Mine"))
        node.delete()
        assertTrue(file.close())
        assertEquals("B 2", file.name)
        assertEquals("Mine", ModelDocument.read(DiskNode(temporary.root.resolve("B 2.liftoff")).read()).inputs.description)
        assertNull(file.otherVersion)
    }

    @Test
    fun aStorageOutOfReachIsNoDeletedFile() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        val unreachable = object : Node by node {
            override val parent: Node? get() = null
            override fun again(): Node = throw IOException("offline")
        }
        val file = OpenFile.open(unreachable, folder.root, scope)
        file.lookAgain()
        assertFalse(file.isGone)
        file.change(file.model.described("Mine"))
        assertFalse(file.close())
        assertEquals("A.liftoff", folder.files().single().name)
    }

    @Test
    fun aFailedSaveIsReportedAndKeepsOneCopyOfTheOtherVersion() = runBlocking {
        val node = folder.add(ModelDocument.new(), "A")
        var isFull = true
        val limited = object : Node by node {
            override fun again(): Node = this
            override fun write(content: ByteArray) = if (isFull) throw IOException("full") else node.write(content)
        }
        val file = OpenFile.open(limited, folder.root, scope)
        file.change(file.model.described("Mine"))
        node.write(ModelDocument.read(node.read()).described("From the tablet").content("A.liftoff"))
        assertFalse(file.close())
        assertNotNull(file.problem)
        isFull = false
        assertTrue(file.close())
        assertEquals(listOf("From the tablet", "Mine"), folder.files().map { ModelDocument.read(it.read()).inputs.description }.sortedBy { it })
    }
}
