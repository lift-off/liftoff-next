package ch.idev.liftoff

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test
import java.io.File

class TextTest {
    private val sources = File(repository, "src/android/app/src/main/kotlin").walk().filter { it.extension == "kt" }.map { it.readText() }.toList()
    private val own = JSONObject(File(repository, "src/android/texts.json").readText())
    private val shared = JSONObject(File(repository, "src/ios/Liftoff/Localizable.xcstrings").readText()).getJSONObject("strings")

    @Test
    fun everyTextIsTranslated() {
        val call = Regex("""\bt\(\s*"((?:[^"\\$]|\\.)*)"""")
        val used = sources.flatMap { call.findAll(it) }.map { it.groupValues[1].replace("\\\"", "\"") }.toSet()
        assertEquals(emptySet<String>(), used.filter { !own.has(it) && !shared.has(it) }.toSet())
        assertEquals("Texts that nobody uses", emptySet<String>(), own.keys().asSequence().toSet() - used)
    }

    @Test
    fun everyTermIsExplained() {
        val keys = Term.entries.flatMap { listOf(it.nameKey, "${it.nameKey}.explanation") }
        assertEquals(emptyList<String>(), keys.filter { !shared.has(it) })
    }
}
