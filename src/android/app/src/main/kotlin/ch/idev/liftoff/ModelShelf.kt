package ch.idev.liftoff

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.solidOf
import ch.idev.liftoff.core.wingspanMm
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.io.IOException

/** A model in the list "My Models". Without a picture, the file is damaged or from a newer Liftoff. */
class OwnModel(
    val file: Node,
    /** Only the name. `null` for a model that is directly in the storage. */
    val folder: String?,
    val picture: ModelPicture?,
) {
    val key: String get() = file.key
    val name: String get() = file.stem

    fun isOf(other: Node): Boolean = file.name == other.name && file.changed == other.changed
}

/** What a card shows of a model. */
class ModelPicture(val solid: Solid, val wingspanMm: Double, val variantCount: Int) {
    companion object {
        fun of(document: ModelDocument): ModelPicture {
            val variant = document.inputs.variants[0]
            val complete = document.file.calculate(variant, document.inputs.calculationMode ?: CalculationMode.MODERN).complete
            return ModelPicture(solidOf(complete), wingspanMm(variant), document.inputs.variants.size)
        }
    }
}

/** All models in the storage. */
@Stable
class ModelShelf(private val storage: Storage) {
    /** `null` until the app has looked. */
    var models by mutableStateOf<List<OwnModel>?>(null)
        private set

    private val access = Mutex()

    /** When the app comes to the front, and after every change. */
    suspend fun refresh() = access.withLock {
        storage.find()
        val folder = storage.folder ?: return@withLock
        val known = models.orEmpty().associateBy { it.key }
        models = withContext(Dispatchers.IO) {
            try {
                storage.syncAirfoils(folder)
            } catch (_: IOException) {
                // Next time.
            }
            val files = try {
                folder.files()
            } catch (_: IOException) {
                emptyList()
            }
            files.map { file ->
                known[file.key]?.takeIf { it.isOf(file) }
                    ?: OwnModel(file, file.parent?.takeIf { it.key != folder.root.key }?.name, picture(file))
            }
        }
    }

    private fun picture(file: Node): ModelPicture? = try {
        ModelPicture.of(ModelDocument.read(file.read()))
    } catch (_: UserProblem) {
        null
    } catch (_: IOException) {
        null
    }
}
