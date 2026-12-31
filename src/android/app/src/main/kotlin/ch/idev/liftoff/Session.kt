package ch.idev.liftoff

import android.content.Context
import android.net.Uri
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import ch.idev.liftoff.core.Airfoils
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.launch
import java.io.File
import java.io.IOException

/** What the user wants to open. */
sealed interface OpenRequest {
    data class Own(val file: Node) : OpenRequest
    /** Chosen in the file dialog. Liftoff changes the file where it is. */
    data class Chosen(val file: DocumentNode) : OpenRequest
    /** From another app, which often gives only a copy. */
    data class Received(val uri: Uri) : OpenRequest
    data object New : OpenRequest
    /** The sample itself never changes. */
    data class Sample(val model: ModelDocument) : OpenRequest
}

/** The list of models or the open model. It lives as long as the app, not only as long as its window. */
@Stable
class Session(private val context: Context) {
    val settings = Settings(context)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val airfoilsAreReady = scope.async(Dispatchers.IO) { unpackAirfoils() }
    val storage = Storage(context, airfoilsAreReady)
    val shelf = ModelShelf(storage)

    var file by mutableStateOf<OpenFile?>(null)
        private set
    var isBusy by mutableStateOf(false)
        private set
    var problem by mutableStateOf<String?>(null)
    /** The open model could not be saved, so it stays open until the user decides. */
    var isCloseBlocked by mutableStateOf(false)
    /** Like in `OpenFile`, for a model that is closed. */
    var otherVersion by mutableStateOf<String?>(null)

    private var isTourRequested = false

    /** The next model that opens starts the tour. */
    fun requestTour() {
        isTourRequested = true
    }

    fun takeTourRequest(): Boolean = isTourRequested.also { isTourRequested = false }

    fun open(request: OpenRequest) = whileBusy {
        try {
            if (storage.folder == null) storage.find()
            val folder = storage.folder ?: return@whileBusy
            val next = file(request, folder)
            if (file?.close() == false) {
                isCloseBlocked = true
                next.close()
                return@whileBusy
            }
            show(next)
        } catch (reason: Exception) {
            problem = reason.explanation
            isTourRequested = false
        }
    }

    private suspend fun file(request: OpenRequest, folder: ModelFolder): OpenFile = when (request) {
        is OpenRequest.Own -> OpenFile.open(request.file, folder.root, scope)
        OpenRequest.New -> added(folder, isNew = true) { ModelDocument.new() }
        is OpenRequest.Sample -> OpenFile.open(inBackground { request.model.ownCopy(folder) }, folder.root, scope, isNew = true)
        is OpenRequest.Chosen ->
            if (request.file.type == OLD_FILE_TYPE) added(folder) { ModelDocument.imported(request.file) } else OpenFile.open(request.file, folder.root, scope)
        is OpenRequest.Received -> {
            val received = inBackground { DocumentNode.received(context.contentResolver, request.uri) } ?: throw IOException("the file is gone")
            if (received.type == OLD_FILE_TYPE) {
                added(folder) { ModelDocument.imported(received) }
            } else {
                added(folder, received.stem) { ModelDocument.read(received.read()) }
            }
        }
    }

    private suspend fun added(folder: ModelFolder, name: String? = null, isNew: Boolean = false, model: () -> ModelDocument): OpenFile {
        val (node, notes) = inBackground {
            val made = model()
            folder.add(made, name) to made.file.notes()
        }
        return OpenFile.open(node, folder.root, scope, isNew, notes)
    }

    fun close() = whileBusy {
        val closed = file ?: return@whileBusy
        if (closed.close()) {
            show(null)
            shelf.refresh()
        } else {
            isCloseBlocked = true
        }
    }

    fun closeWithoutSaving() = whileBusy {
        isCloseBlocked = false
        show(null)
        shelf.refresh()
    }

    private fun show(next: OpenFile?) {
        otherVersion = file?.otherVersion
        file = next
    }

    /** Moves the models that the import wrote into a folder of the app. */
    fun takeOver(imported: File) {
        scope.launch {
            val folder = storage.folder ?: return@launch
            if (inBackground { ModelFolder(DiskNode(imported)).run { files().isNotEmpty() && moveModels(folder).isEmpty() } }) shelf.refresh()
        }
    }

    fun rename(name: String) {
        scope.launch { file?.rename(name) }
    }

    /** The app comes to the front. Other devices can have changed the files. */
    fun resume() {
        scope.launch { file?.lookAgain() ?: shelf.refresh() }
    }

    fun pause() {
        scope.launch { file?.save() }
    }

    private fun whileBusy(work: suspend () -> Unit) {
        if (isBusy) return
        isBusy = true
        scope.launch {
            try {
                work()
            } finally {
                isBusy = false
            }
        }
    }

    /** The Rust code reads the airfoils from a folder. Every update of the app brings its own. */
    private fun unpackAirfoils() {
        val shipped = File(context.noBackupFilesDir, "airfoils")
        val mark = File(shipped, ".complete")
        val update = context.packageManager.getPackageInfo(context.packageName, 0).lastUpdateTime.toString()
        if (!mark.exists() || mark.readText() != update) {
            shipped.deleteRecursively()
            unpack("airfoils", shipped)
            mark.writeText(update)
        }
        val airfoils = Airfoils(shipped.path, File(Storage.deviceFolder(context), ModelFolder.AIRFOIL_FOLDER_NAME).path)
        airfoils.load()
        Library.airfoils = airfoils
    }

    private fun unpack(asset: String, target: File) {
        val children = context.assets.list(asset).orEmpty()
        if (children.isEmpty()) {
            context.assets.open(asset).use { source -> target.outputStream().use(source::copyTo) }
            return
        }
        target.mkdirs()
        for (child in children) unpack("$asset/$child", File(target, child))
    }

    private companion object {
        const val OLD_FILE_TYPE = "mdl"
    }
}
