package ch.idev.liftoff

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import ch.idev.liftoff.core.ImportNote
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.io.IOException
import kotlin.time.Duration.Companion.seconds

/** The open model and its file. It saves itself and takes over the changes of other devices. */
@Stable
class OpenFile private constructor(
    private var node: Node,
    /** For a new file if Liftoff may not see the folder of this one. */
    private val modelFolder: Node,
    model: ModelDocument,
    private var saved: ByteArray,
    /** Nothing stays of a new model or a sample that the user only looked at. */
    private val isNew: Boolean,
    /** What the user should know after an import. */
    val notes: List<ImportNote>,
    private val scope: CoroutineScope,
) {
    /** The model has the name of its file. */
    var model by mutableStateOf(model.named(node.stem))
        private set
    /** Another device or app deleted the file. */
    var isGone by mutableStateOf(false)
        private set
    var problem by mutableStateOf<String?>(null)
    /** Another device changed the model at the same time. Its version has this name. */
    var otherVersion by mutableStateOf<String?>(null)

    private val undone = mutableStateListOf<ModelDocument>()
    private val done = mutableStateListOf<ModelDocument>()
    private var isChanged = false
    private var isRenamed = false
    private var waiting: Job? = null
    private val access = Mutex()

    val name: String get() = model.inputs.name
    val canUndo: Boolean get() = done.isNotEmpty()
    val canRedo: Boolean get() = undone.isNotEmpty()

    /** One step to undo. */
    fun change(new: ModelDocument) {
        if (new == model) return
        done += model
        undone.clear()
        show(new)
    }

    fun undo() = step(done, undone)

    fun redo() = step(undone, done)

    private fun step(from: MutableList<ModelDocument>, to: MutableList<ModelDocument>) {
        val next = from.removeLastOrNull() ?: return
        to += model
        show(next)
    }

    private fun show(new: ModelDocument) {
        model = new.named(name)
        isChanged = true
        waiting?.cancel()
        waiting = scope.launch {
            delay(1.seconds)
            // Once it began, a new change must not stop it.
            scope.launch { save() }
        }
    }

    suspend fun rename(typed: String) {
        val name = typed.trim()
        if (name.isEmpty() || name == this.name) return
        try {
            access.withLock { node = withContext(Dispatchers.IO) { ModelFolder.rename(node, name) } }
            model = model.named(node.stem)
            isRenamed = true
            isChanged = true
            save()
        } catch (reason: Exception) {
            problem = reason.explanation
        }
    }

    suspend fun save() = access.withLock {
        if (!isChanged || isGone) return@withLock
        val model = model
        isChanged = false
        try {
            withContext(Dispatchers.IO) {
                val content = model.content(node.name)
                val present = node.again()?.read()
                if (present != null && !present.contentEquals(saved) && !present.contentEquals(content)) {
                    keep(present)
                    saved = present
                }
                if (present == null) {
                    node = restored(model)
                    saved = node.read()
                } else {
                    node.write(content)
                    saved = content
                }
            }
            this.model = this.model.named(node.stem)
        } catch (reason: Exception) {
            isChanged = true
            problem = reason.explanation
        }
    }

    /** The user is still working on the model, so its changes must not get lost. */
    private fun restored(model: ModelDocument): Node =
        node.parent?.add(node.name, model.content(node.name)) ?: ModelFolder.add(node.stem, modelFolder, model::content)

    private fun keep(other: ByteArray) {
        val content = try {
            ModelDocument.read(other).duplicate()::content
        } catch (_: UserProblem) {
            // Damaged or from a newer Liftoff.
            { _: String -> other }
        }
        otherVersion = ModelFolder.add("$name (${t("other device")})", node.parent ?: modelFolder, content).stem
    }

    /** When the app comes back to the front. The steps to undo belong to the old state. */
    suspend fun lookAgain() {
        if (isChanged) return save()
        access.withLock {
            try {
                val content = withContext(Dispatchers.IO) { node.again()?.read() }
                if (content == null) {
                    isGone = true
                } else if (!content.contentEquals(saved)) {
                    model = withContext(Dispatchers.IO) { ModelDocument.read(content) }.named(node.stem)
                    saved = content
                    done.clear()
                    undone.clear()
                }
            } catch (reason: Exception) {
                problem = reason.explanation
            }
        }
    }

    /** False if the last changes are not saved. Then `problem` has the reason. */
    suspend fun close(): Boolean {
        waiting?.cancel()
        if (isNew && !isRenamed && done.isEmpty() && undone.isEmpty() && !isChanged) {
            access.withLock {
                withContext(Dispatchers.IO) {
                    try {
                        if (node.read().contentEquals(saved)) node.delete()
                    } catch (_: IOException) {
                        // The file stays. That is no loss.
                    }
                }
            }
        } else {
            save()
        }
        return !isChanged || isGone
    }

    companion object {
        suspend fun open(node: Node, modelFolder: Node, scope: CoroutineScope, isNew: Boolean = false, notes: List<ImportNote> = emptyList()): OpenFile =
            withContext(Dispatchers.IO) {
                val content = node.read()
                OpenFile(node, modelFolder, ModelDocument.read(content), content, isNew, notes, scope)
            }
    }
}

val Exception.explanation: String
    get() = if (this is UserProblem) message else t("Liftoff cannot reach this file. Please check whether its storage is available.")
