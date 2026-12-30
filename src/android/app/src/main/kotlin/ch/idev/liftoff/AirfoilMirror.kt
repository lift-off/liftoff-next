package ch.idev.liftoff

import org.json.JSONObject
import java.io.File

/**
 * The airfoils of the user on this device, because the Rust code cannot read the files of other apps.
 * `sync` brings both folders to the same state.
 */
class AirfoilMirror(val folder: File) {
    private val stateFile = File(folder.path + ".json")

    private data class State(val here: Long, val there: Long)

    /** True if a file here changed. */
    fun sync(root: Node): Boolean {
        folder.mkdirs()
        val before = readState()
        val here = folder.listFiles().orEmpty().filter { it.isFile }.associateBy { it.name }
        val present = root.children().firstOrNull { it.isFolder && it.name == ModelFolder.AIRFOIL_FOLDER_NAME }
        val there = present?.children().orEmpty().filter { !it.isFolder }.associateBy { it.name }.toMutableMap()
        // Without the whole folder, nobody deleted single airfoils.
        val isLost = present == null && before.isNotEmpty()
        var isChanged = false
        val after = mutableMapOf<String, State>()
        for (name in here.keys + there.keys) {
            val own = here[name]
            val other = there[name]
            val known = before[name]
            when {
                own != null && (other == null && (known == null || isLost) || other != null && known != null && own.lastModified() != known.here) -> {
                    val content = own.readBytes()
                    if (other != null) other.write(content) else root.folder(ModelFolder.AIRFOIL_FOLDER_NAME).add(name, content)
                }
                other != null && (own == null && known == null || own != null && (known == null || other.changed != known.there)) -> {
                    val content = other.read()
                    val target = own ?: File(folder, name)
                    if (own == null || !own.readBytes().contentEquals(content)) {
                        DiskNode(target).write(content)
                        isChanged = true
                    }
                }
                own != null && other == null -> {
                    own.delete()
                    isChanged = true
                    continue
                }
                own == null && other != null -> {
                    other.delete()
                    continue
                }
            }
            after[name] = State(0, 0)
        }
        val now = root.children().firstOrNull { it.isFolder && it.name == ModelFolder.AIRFOIL_FOLDER_NAME }?.children().orEmpty().associateBy { it.name }
        writeState(after.keys.associateWith { State(File(folder, it).lastModified(), now[it]?.changed ?: 0) })
        return isChanged
    }

    private fun readState(): Map<String, State> {
        if (!stateFile.exists()) return emptyMap()
        val state = JSONObject(stateFile.readText())
        return state.keys().asSequence().associateWith { state.getJSONArray(it).run { State(getLong(0), getLong(1)) } }
    }

    private fun writeState(state: Map<String, State>) {
        val values = JSONObject()
        for ((name, times) in state) values.put(name, org.json.JSONArray(listOf(times.here, times.there)))
        DiskNode(stateFile).write(values.toString().toByteArray())
    }
}
