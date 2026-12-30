package ch.idev.liftoff

import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.content.pm.LabeledIntent
import android.net.Uri
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.WebView
import androidx.activity.compose.ManagedActivityResultLauncher
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.FileProvider
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.io.IOException
import java.util.UUID

/** For everything that reads files or takes a while. */
suspend fun <Value> inBackground(work: () -> Value): Value = withContext(Dispatchers.IO) { work() }

/** The file dialogs of the system, for code that waits for the answer. */
class FilePicker(private val context: Context) {
    internal lateinit var files: ManagedActivityResultLauncher<Array<String>, List<Uri>>
    internal lateinit var file: ManagedActivityResultLauncher<Array<String>, Uri?>
    internal lateinit var folder: ManagedActivityResultLauncher<Uri?, Uri?>
    private var answer: CompletableDeferred<List<Uri>>? = null

    /** Empty if the user cancels. The system does not know the types of Liftoff, so the user sees all files. */
    suspend fun pickFiles(allowsSeveral: Boolean = false): List<DocumentNode> {
        val chosen = ask { if (allowsSeveral) files.launch(arrayOf("*/*")) else file.launch(arrayOf("*/*")) }
        return inBackground { chosen.mapNotNull { DocumentNode.of(context.contentResolver, it) } }
    }

    suspend fun pickFolder(): Uri? = ask { folder.launch(null) }.firstOrNull()

    /** Copies for the Rust code, which cannot read from other apps. Only one set stays. */
    suspend fun copies(nodes: List<Node>): List<File> = inBackground {
        val target = File(context.cacheDir, "chosen")
        target.deleteRecursively()
        target.mkdirs()
        nodes.mapNotNull { copy(it, target, FOLDER_DEPTH) }
    }

    suspend fun copyOfFolder(uri: Uri): File? =
        inBackground { DocumentNode.ofTree(context.contentResolver, uri) }?.let { copies(listOf(it)).firstOrNull() }

    private fun copy(node: Node, folder: File, depth: Int): File? {
        val target = File(folder, node.name.replace('/', '-'))
        try {
            if (!node.isFolder) {
                target.writeBytes(node.read())
                return target
            }
            target.mkdirs()
            for (child in node.children()) if (if (child.isFolder) depth > 0 else child.type in usefulTypes) copy(child, target, depth - 1)
            return target
        } catch (_: IOException) {
            return null
        }
    }

    private suspend fun ask(launch: () -> Unit): List<Uri> {
        if (answer != null) return emptyList()
        val waiting = CompletableDeferred<List<Uri>>()
        answer = waiting
        try {
            launch()
            return waiting.await()
        } catch (_: ActivityNotFoundException) {
            return emptyList()
        } finally {
            answer = null
        }
    }

    internal fun finish(uris: List<Uri>) {
        answer?.complete(uris)
    }

    private companion object {
        /** As deep as the Rust code looks. */
        const val FOLDER_DEPTH = 3
        val usefulTypes = setOf("mdl", "airfoil", "koo", "dat", "plr", "pef")
    }
}

@Composable
fun rememberFilePicker(): FilePicker {
    val context = LocalContext.current
    val picker = remember { FilePicker(context) }
    picker.files = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments(), picker::finish)
    picker.file = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { picker.finish(listOfNotNull(it)) }
    picker.folder = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { picker.finish(listOfNotNull(it)) }
    return picker
}

/** Gives a file to another app. */
class Share(private val context: Context) {
    operator fun invoke(content: ByteArray, name: String, type: String) = file(name, type).let {
        it.writeBytes(content)
        send(it)
    }

    /** An empty place for a file. The system empties the folder. */
    fun file(name: String, type: String): File {
        val folder = File(context.cacheDir, "shared/${UUID.randomUUID()}").apply { mkdirs() }
        return File(folder, "${name.replace(Regex("""[/\\:]"""), "-")}.$type")
    }

    fun send(file: File) {
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)
        val intent = Intent(Intent.ACTION_SEND)
            .setType(types[file.extension] ?: "application/octet-stream")
            .putExtra(Intent.EXTRA_STREAM, uri)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        // The dialog shows the name of the file with this.
        intent.clipData = ClipData.newRawUri(file.name, uri)
        val save = Intent(context, SaveActivity::class.java)
            .setData(uri)
            .putExtra(SaveActivity.FILE_NAME, file.name)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val saveEntry = LabeledIntent(save, context.packageName, t("Save File"), R.mipmap.ic_launcher)
        context.startActivity(Intent.createChooser(intent, null).putExtra(Intent.EXTRA_INITIAL_INTENTS, arrayOf(saveEntry)))
    }

    private companion object {
        val types = mapOf("pdf" to "application/pdf", "dxf" to "image/vnd.dxf")
    }
}

@Composable
fun rememberShare(): Share {
    val context = LocalContext.current
    return remember(context) { Share(context) }
}

/** The sheets of the reports have their own margins. */
private val a4 = PrintAttributes.Builder()
    .setMediaSize(PrintAttributes.MediaSize.ISO_A4)
    .setResolution(PrintAttributes.Resolution("pdf", "pdf", 600, 600))
    .setMinMargins(PrintAttributes.Margins.NO_MARGINS)
    .build()

fun WebView.print(context: Context, name: String) {
    context.getSystemService(PrintManager::class.java).print(name, createPrintDocumentAdapter(name), a4)
}

/** Writes the page as PDF. False if this Android does not allow it. */
suspend fun WebView.writePdf(file: File): Boolean = android.print.writePdf(createPrintDocumentAdapter(file.name), a4, file)
