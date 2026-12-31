package ch.idev.liftoff

import ch.idev.liftoff.core.Airfoils
import java.io.File
import java.io.IOException

/**
 * The Rust code reads the airfoils of the app from a folder. Every update of the app brings its own.
 * `unpack` writes them there.
 */
class ShippedAirfoils(private val folder: File, private val version: String, private val ownFolder: File, private val unpack: (File) -> Unit) {
    private val mark = File(folder, ".complete")

    /** False if the storage is full, for example. The app then runs with the airfoils that are there. */
    var areComplete = false
        private set

    /** Fills `Library`, and tries again after a failure. True if the library is a new one. */
    fun prepare(): Boolean {
        if (areComplete) return false
        areComplete = try {
            if (!mark.exists() || mark.readText() != version) {
                folder.deleteRecursively()
                unpack(folder)
                mark.writeText(version)
            }
            true
        } catch (_: IOException) {
            false
        }
        Library.airfoils = Airfoils(folder.path, ownFolder.path).apply { load() }
        return true
    }
}
