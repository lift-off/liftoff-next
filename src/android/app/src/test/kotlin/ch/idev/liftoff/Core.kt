package ch.idev.liftoff

import ch.idev.liftoff.core.Airfoils
import java.io.File
import kotlin.io.path.createTempDirectory

val repository = File(System.getProperty("liftoff.repository")!!)

/** The airfoils as in the app. Every test class needs them before its first model. */
object Core {
    init {
        Library.airfoils = Airfoils(File(repository, "data/airfoils").path, createTempDirectory().toString()).also { it.load() }
    }

    val sample: ModelDocument get() = ModelDocument.samples[0]
}
