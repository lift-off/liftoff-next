package ch.idev.liftoff

import java.io.IOException

/** A problem in the words of the user. */
class UserProblem(override val message: String) : Exception(message)

/** The files behind the list "My Models". Other devices and apps can change them at any time. */
data class ModelFolder(val root: Node) {
    /** The last changed one comes first. */
    fun files(): List<Node> =
        files(root, MAX_DEPTH).sortedWith(compareByDescending<Node> { it.changed }.thenBy { it.key })

    private fun files(folder: Node, depth: Int): List<Node> = folder.children().flatMap { entry ->
        when {
            entry.isFolder -> {
                val isOther = entry.name.startsWith(".") || entry.name == AIRFOIL_FOLDER_NAME
                if (depth > 0 && !isOther) files(entry, depth - 1) else emptyList()
            }
            entry.type == FILE_TYPE -> listOf(entry)
            else -> emptyList()
        }
    }

    fun add(model: ModelDocument, name: String? = null): Node = add(name ?: model.inputs.name, root, model::content)

    /**
     * Moves all models to the other folder, with their subfolders. A file never replaces another one.
     * Gives the names of those that stayed.
     */
    fun moveModels(other: ModelFolder): List<String> = files().mapNotNull { file ->
        try {
            val folders = generateSequence(file.parent) { it.parent }.takeWhile { it.key != root.key }.toList().reversed()
            // The new folder can be inside the old one.
            if (folders.any { it.key == other.root.key }) return@mapNotNull null
            val content = file.read()
            val target = folders.fold(other.root) { folder, next -> folder.folder(next.name) }
            val copy = add(file.stem, target) { content }
            if (!copy.read().contentEquals(content)) return@mapNotNull file.stem
            // The list is in the order of the changes.
            if (copy is DiskNode) copy.file.setLastModified(file.changed)
            file.delete()
            null
        } catch (_: IOException) {
            file.stem
        }
    }

    companion object {
        /** The desktop app has the same folder in its storage. */
        const val AIRFOIL_FOLDER_NAME = "Liftoff airfoils"
        const val FILE_TYPE = "liftoff"

        /** Keeps the search short if the user chooses a large folder. */
        private const val MAX_DEPTH = 3
        private val notInFileNames = Regex("""[/\\:*?"<>|]""")

        /** The name of the file, without characters that Windows does not allow. */
        fun fileName(name: String): String {
            val safe = name.replace(notInFileNames, "-").trim()
            // A dot at the start hides a file.
            return (if (safe.startsWith(".")) "-" + safe.drop(1) else safe) + "." + FILE_TYPE
        }

        /** Writes a new file. Takes a number into the name if another file has it. */
        fun add(name: String, folder: Node, content: (fileName: String) -> ByteArray): Node {
            val taken = folder.children().mapTo(mutableSetOf()) { it.name.lowercase() }
            for (number in 1..Int.MAX_VALUE) {
                val fileName = fileName(if (number == 1) name else "$name $number")
                if (fileName.lowercase() in taken) continue
                try {
                    return folder.add(fileName, content(fileName))
                } catch (_: FileAlreadyExistsException) {
                    continue
                }
            }
            error("There is always a free number.")
        }

        fun duplicate(file: Node, name: String): Node {
            val copy = ModelDocument.read(file.read()).duplicate()
            return add(name, file.parent!!, copy::content)
        }

        /** Replaces no other file. */
        fun rename(file: Node, name: String): Node {
            val target = fileName(name)
            if (target == file.name) return file
            // On a disk that ignores upper and lower case, this can be the same file.
            val isSameFile = target.equals(file.name, ignoreCase = true)
            if (!isSameFile && file.parent?.children().orEmpty().any { it.name.equals(target, ignoreCase = true) }) {
                throw UserProblem(t("There is already a model with the name “%@”.", name))
            }
            return file.rename(target)
        }

        /** The model in the file gets the name of the file too, for the desktop app. */
        fun writeName(file: Node) = file.write(ModelDocument.read(file.read()).content(file.name))
    }
}
