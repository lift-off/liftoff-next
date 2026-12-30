package ch.idev.liftoff

import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.result.contract.ActivityResultContracts
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.launch
import java.io.IOException

/** "Save File" among the apps that can take a shared file. Android has nothing for this itself. */
class SaveActivity : ComponentActivity() {
    private val place = registerForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { target ->
        val source = intent.data
        if (target == null || source == null) return@registerForActivityResult finish()
        lifecycleScope.launch {
            val isSaved = inBackground { copy(source, target) }
            if (!isSaved) Toast.makeText(this@SaveActivity, t("Liftoff cannot reach this file. Please check whether its storage is available."), Toast.LENGTH_LONG).show()
            finish()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) place.launch(intent.getStringExtra(FILE_NAME).orEmpty())
    }

    private fun copy(source: Uri, target: Uri): Boolean = try {
        contentResolver.openInputStream(source)?.use { input -> contentResolver.openOutputStream(target, "wt")?.use { input.copyTo(it) } } != null
    } catch (_: IOException) {
        false
    } catch (_: SecurityException) {
        false
    }

    companion object {
        const val FILE_NAME = "fileName"
    }
}
