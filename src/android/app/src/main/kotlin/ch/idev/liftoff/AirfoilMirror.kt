package ch.idev.liftoff

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject
import java.io.File

/**
 * The airfoils of the user on this device, because the Rust code cannot read the files of other apps.
 * `sync` brings both folders to the same state.
 */
class AirfoilMirror(val folder: File) {
    private val stateFile = File(folder.path + ".json")

    /** When both files last changed, as of the last `sync`. */
    private data class State(val here: Long, val there: Long)

    /**
     * True if a file here changed. A file that one side deleted goes only if the other side did not
     * change it. If both sides changed it, the version from there gets a name of its own.
     */
    fun sync(root: Node): Boolean {
        val before = readState()
        val present = root.airfoilFolder()
        // Without the whole folder, nobody deleted single airfoils.
        val isLostHere = !folder.exists()
        val isLostThere = present == null
        folder.mkdirs()
        val here = folder.listFiles().orEmpty().filter { it.isFile }.associateBy { it.name }
        val there = present?.children().orEmpty().filter { !it.isFolder }.associateBy { it.name }
        val target by lazy { root.folder(ModelFolder.AIRFOIL_FOLDER_NAME) }
        // The times from before the copying, so that the next `sync` sees a change during this one.
        val hereTimes = here.mapValues { it.value.lastModified() }.toMutableMap()
        val thereTimes = there.mapValues { it.value.changed }.toMutableMap()
        val writtenThere = mutableSetOf<String>()
        var isChanged = false

        fun writeHere(name: String, content: ByteArray) {
            val file = File(folder, name)
            DiskNode(file).write(content)
            hereTimes[name] = file.lastModified()
            isChanged = true
        }

        fun writeThere(name: String, content: ByteArray) {
            there[name]?.write(content) ?: target.add(name, content)
            writtenThere += name
        }

        for (name in here.keys + there.keys) {
            val own = here[name]
            val other = there[name]
            val known = before[name]
            val isNewHere = own != null && hereTimes[name] != known?.here
            val isNewThere = other != null && other.changed != known?.there
            when {
                own != null && other != null -> {
                    if (!isNewHere && !isNewThere) continue
                    val content = own.readBytes()
                    val otherContent = other.read()
                    if (content.contentEquals(otherContent)) continue
                    if (isNewHere && isNewThere) {
                        versionOfOtherDevice(name, otherContent, here, there.keys)?.let { (copyName, copy) ->
                            writeHere(copyName, copy)
                            writeThere(copyName, copy)
                        }
                    }
                    if (isNewHere) writeThere(name, content) else writeHere(name, otherContent)
                }
                own != null -> if (isNewHere || isLostThere) {
                    writeThere(name, own.readBytes())
                } else {
                    own.delete()
                    hereTimes -= name
                    isChanged = true
                }
                other != null -> if (isNewThere || isLostHere) {
                    writeHere(name, other.read())
                } else {
                    other.delete()
                    thereTimes -= name
                }
            }
        }
        if (writtenThere.isNotEmpty()) {
            for (file in root.airfoilFolder()?.children().orEmpty()) if (file.name in writtenThere) thereTimes[file.name] = file.changed
        }
        writeState(hereTimes.mapValues { (name, time) -> State(time, thereTimes[name] ?: 0) })
        return isChanged
    }

    private fun Node.airfoilFolder(): Node? = children().firstOrNull { it.isFolder && it.name == ModelFolder.AIRFOIL_FOLDER_NAME }

    /**
     * File name and content. The library takes the name of an airfoil from the content.
     * `null` if it is already here, because the last `sync` failed on its way.
     */
    private fun versionOfOtherDevice(fileName: String, content: ByteArray, here: Map<String, File>, there: Set<String>): Pair<String, ByteArray>? {
        val file = File(fileName)
        for (number in 1..Int.MAX_VALUE) {
            val suffix = " (${t("other device")})" + if (number == 1) "" else " $number"
            val name = "${file.nameWithoutExtension}$suffix.${file.extension}"
            val renamed = try {
                JSONObject(content.decodeToString()).run { put("name", getString("name") + suffix) }.toString().toByteArray()
            } catch (_: JSONException) {
                content
            }
            if (here[name]?.readBytes()?.contentEquals(renamed) == true) return null
            if ((here.keys + there).none { it.equals(name, ignoreCase = true) }) return name to renamed
        }
        error("There is always a free number.")
    }

    private fun readState(): Map<String, State> {
        if (!stateFile.exists()) return emptyMap()
        return try {
            val state = JSONObject(stateFile.readText())
            state.keys().asSequence().associateWith { state.getJSONArray(it).run { State(getLong(0), getLong(1)) } }
        } catch (_: JSONException) {
            // Without a state, `sync` deletes nothing.
            emptyMap()
        }
    }

    private fun writeState(state: Map<String, State>) {
        val values = JSONObject()
        for ((name, times) in state) values.put(name, JSONArray(listOf(times.here, times.there)))
        DiskNode(stateFile).write(values.toString().toByteArray())
    }
}
