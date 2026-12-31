package ch.idev.liftoff

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import androidx.core.net.toUri
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.io.File
import java.io.IOException

/** Where the models and airfoils of the user are. */
@Stable
class Storage(private val context: Context, private val airfoils: ShippedAirfoils) {
    enum class Place { DEVICE, FOLDER }

    var place by mutableStateOf(Place.DEVICE)
        private set
    /** `null` until the app has looked. */
    var folder by mutableStateOf<ModelFolder?>(null)
        private set
    /** The chosen place cannot be reached. Until it is back, the models are on the device. */
    var isMissing by mutableStateOf(false)
        private set

    /** Set when some of the shipped airfoils are missing. */
    var problem by mutableStateOf<String?>(null)

    private val access = Mutex()
    private val preferences = context.getSharedPreferences("storage", Context.MODE_PRIVATE)
    private val deviceFolder = ModelFolder(DiskNode(deviceFolder(context)))

    suspend fun find() = access.withLock {
        val isNewLibrary = withContext(Dispatchers.IO) { airfoils.prepare() }
        if (!airfoils.areComplete) problem = t("Liftoff cannot set up all airfoils. Please check whether this device has free storage.")
        val chosen = preferences.getString(FOLDER_KEY, null)?.toUri()
        place = if (chosen == null) Place.DEVICE else Place.FOLDER
        val found = if (chosen == null) deviceFolder else withContext(Dispatchers.IO) { folder(chosen) }
        isMissing = found == null
        val next = found ?: deviceFolder
        if (isNewLibrary || next.root.key != folder?.root?.key) withContext(Dispatchers.IO) { useAirfoils(next) }
        folder = next
    }

    /** Copies the airfoils of the user there. The models stay, see `ModelFolder.moveModels`. */
    suspend fun changeToDevice() {
        if (!withContext(Dispatchers.IO) { moveAirfoils(deviceFolder) }) throw UserProblem(cannotWrite)
        preferences.edit { remove(FOLDER_KEY) }
        place = Place.DEVICE
        folder = deviceFolder
        isMissing = false
    }

    /** To a folder from the file dialog. The old folder stays accessible, because the user can still move the models. */
    suspend fun change(chosen: Uri) {
        val found = withContext(Dispatchers.IO) {
            try {
                context.contentResolver.takePersistableUriPermission(chosen, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                folder(chosen)?.takeIf(::moveAirfoils)
            } catch (_: SecurityException) {
                null
            }
        } ?: throw UserProblem(cannotWrite)
        preferences.edit { putString(FOLDER_KEY, chosen.toString()) }
        place = Place.FOLDER
        folder = found
        isMissing = false
    }

    private val cannotWrite get() = t("Liftoff cannot write there. Please choose another place.")

    private fun folder(uri: Uri): ModelFolder? = DocumentNode.ofTree(context.contentResolver, uri)?.let(::ModelFolder)

    /** Takes over new airfoils from there, and brings new ones of the user there. */
    fun syncAirfoils(folder: ModelFolder) {
        if (folder.root is DiskNode) {
            Library.airfoils.useOwnFolder(airfoilFolder(folder).path)
        } else if (mirror(folder).sync(folder.root)) {
            Library.airfoils.useOwnFolder(airfoilFolder(folder).path)
        }
    }

    private fun useAirfoils(folder: ModelFolder) {
        if (folder.root !is DiskNode) {
            try {
                mirror(folder).sync(folder.root)
            } catch (_: IOException) {
                // The airfoils from the last time are still here.
            }
        }
        Library.airfoils.useOwnFolder(airfoilFolder(folder).path)
    }

    private fun moveAirfoils(folder: ModelFolder): Boolean = try {
        if (folder.root !is DiskNode) mirror(folder).sync(folder.root)
        val isMoved = Library.airfoils.moveOwnFolder(airfoilFolder(folder).path)
        if (isMoved && folder.root !is DiskNode) mirror(folder).sync(folder.root)
        isMoved
    } catch (_: IOException) {
        false
    }

    private fun mirror(folder: ModelFolder) = AirfoilMirror(airfoilFolder(folder))

    private fun airfoilFolder(folder: ModelFolder): File = when (val root = folder.root) {
        is DiskNode -> File(root.file, ModelFolder.AIRFOIL_FOLDER_NAME)
        else -> File(context.noBackupFilesDir, "airfoils of ${Integer.toHexString(root.key.hashCode())}")
    }

    companion object {
        private const val FOLDER_KEY = "folder"

        fun deviceFolder(context: Context): File = File(context.filesDir, "Models").apply { mkdirs() }
    }
}
