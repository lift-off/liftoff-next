package ch.idev.liftoff

import ch.idev.liftoff.core.Airfoils
import ch.idev.liftoff.core.FileException
import ch.idev.liftoff.core.ModelInputs
import ch.idev.liftoff.core.OpenModel
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.sampleModels
import java.nio.ByteBuffer

/** The shipped airfoils and the ones of the user. `Storage` changes their folder. */
object Library {
    lateinit var airfoils: Airfoils
}

/** The Rust code reads only buffers outside the heap. */
fun ByteArray.direct(): ByteBuffer = ByteBuffer.allocateDirect(size).also {
    it.put(this)
    it.flip()
}

/**
 * `file` is the file as it was read. Everything the user changes is in `inputs`, except for airfoils.
 */
data class ModelDocument(val file: OpenModel, val inputs: ModelInputs) {
    private constructor(file: OpenModel) : this(file, file.inputs())

    /** The user renames the file and not the model. So the model follows its file. */
    fun content(fileName: String): ByteArray = explained { file.write(inputs.copy(name = fileName.substringBeforeLast('.'))) }

    fun named(name: String): ModelDocument = copy(inputs = inputs.copy(name = name))

    /** The same content as a model of its own. */
    fun duplicate(): ModelDocument =
        ModelDocument(file.duplicate(), inputs.copy(variants = inputs.variants.map { it.copy(sparBuild = null) }))

    /** A file that the user can change. An unchanged copy serves again. */
    fun ownCopy(folder: ModelFolder): Node {
        val present = folder.root.children().associateBy { it.name }
        for (number in 1..Int.MAX_VALUE) {
            val name = ModelFolder.fileName(if (number == 1) inputs.name else "${inputs.name} $number")
            val file = present[name] ?: return folder.add(duplicate())
            val copy = try {
                read(file.read())
            } catch (_: UserProblem) {
                continue
            }
            if (copy.inputs.copy(name = inputs.name) == inputs) return file
        }
        error("There is always a free number.")
    }

    /** Still as `new()` made it. Then a sample can take its place without loss. */
    val isUntouched: Boolean
        get() {
            val variant = inputs.variants.singleOrNull() ?: return false
            return inputs.description == null && variant == fresh.copy(id = variant.id, name = variant.name)
        }

    companion object {
        private val fresh: Variant by lazy { new().inputs.variants.first() }

        val samples: List<ModelDocument> by lazy { sampleModels(Library.airfoils).map(::ModelDocument) }

        fun sample(name: String): ModelDocument = samples.firstOrNull { it.inputs.name.startsWith(name) } ?: new()

        fun new(): ModelDocument = ModelDocument(OpenModel.newModel(t("New Model"), Library.airfoils))

        fun read(content: ByteArray): ModelDocument = explained { ModelDocument(OpenModel.read(content.direct(), Library.airfoils)) }

        /** From the old Liftoff. */
        fun imported(file: Node): ModelDocument =
            explained { ModelDocument(OpenModel.importOld(file.read().direct(), file.name, Library.airfoils)) }

        private fun <Value> explained(work: () -> Value): Value = try {
            work()
        } catch (problem: FileException) {
            throw UserProblem(problem.text)
        }
    }
}

val FileException.text: String
    get() = when (this) {
        is FileException.Unreadable -> t("Liftoff cannot read this file. It contains something else or is damaged.")
        is FileException.NoWing -> t("The model has no complete wing.")
        is FileException.NewerVersion -> t("The file comes from a newer version of Liftoff.")
        is FileException.Invalid -> t("A value in the model is not valid.")
    }
