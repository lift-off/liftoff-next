package ch.idev.liftoff

import android.database.MatrixCursor
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import android.provider.DocumentsProvider
import java.io.File
import java.io.FileNotFoundException

/** Shows the models of this device in the Files app and in the file dialogs of other apps. */
class ModelsProvider : DocumentsProvider() {
    private val folder: File get() = Storage.deviceFolder(context!!).canonicalFile

    override fun onCreate(): Boolean = true

    override fun queryRoots(projection: Array<String>?) = MatrixCursor(projection ?: rootColumns).apply {
        newRow()
            .add(Root.COLUMN_ROOT_ID, "models")
            .add(Root.COLUMN_DOCUMENT_ID, ROOT)
            .add(Root.COLUMN_TITLE, "Liftoff")
            .add(Root.COLUMN_ICON, R.mipmap.ic_launcher)
            .add(Root.COLUMN_FLAGS, Root.FLAG_LOCAL_ONLY or Root.FLAG_SUPPORTS_CREATE or Root.FLAG_SUPPORTS_IS_CHILD)
    }

    override fun queryDocument(id: String, projection: Array<String>?) =
        MatrixCursor(projection ?: documentColumns).apply { add(file(id)) }

    override fun queryChildDocuments(id: String, projection: Array<String>?, order: String?) =
        MatrixCursor(projection ?: documentColumns).apply {
            file(id).listFiles().orEmpty().forEach { add(it) }
            setNotificationUri(context!!.contentResolver, children(id))
        }

    override fun openDocument(id: String, mode: String, signal: CancellationSignal?): ParcelFileDescriptor =
        ParcelFileDescriptor.open(file(id), ParcelFileDescriptor.parseMode(mode))

    override fun createDocument(parentId: String, type: String, name: String): String {
        val parent = file(parentId)
        val (stem, end) = if ('.' in name) name.substringBeforeLast('.') to ".${name.substringAfterLast('.')}" else name to ""
        val target = generateSequence(1) { it + 1 }.map { child(parent, if (it == 1) name else "$stem $it$end") }.first { !it.exists() }
        if (!(if (type == Document.MIME_TYPE_DIR) target.mkdir() else target.createNewFile())) throw FileNotFoundException(name)
        return changed(target)
    }

    override fun renameDocument(id: String, name: String): String {
        val file = changeable(id)
        val target = child(file.parentFile!!, name)
        if (target.exists() || !file.renameTo(target)) throw FileNotFoundException(name)
        return changed(target)
    }

    override fun deleteDocument(id: String) {
        val file = changeable(id)
        if (!file.deleteRecursively()) throw FileNotFoundException(id)
        changed(file)
    }

    override fun isChildDocument(parentId: String, id: String): Boolean = file(id).startsWith(file(parentId))

    /** The id is the path inside the folder. Other apps must not leave it. */
    private fun file(id: String): File {
        val file = File(folder, id.removePrefix(ROOT)).canonicalFile
        if (!file.startsWith(folder)) throw FileNotFoundException(id)
        return file
    }

    private fun changeable(id: String): File = file(id).also { if (it == folder) throw FileNotFoundException(id) }

    private fun child(parent: File, name: String): File = File(parent, name.replace('/', '-')).also { if (name == "..") throw FileNotFoundException(name) }

    private fun id(file: File): String = ROOT + file.relativeTo(folder).path

    private fun changed(file: File): String {
        context!!.contentResolver.notifyChange(children(id(file.parentFile!!)), null)
        return id(file)
    }

    private fun children(id: String) = DocumentsContract.buildChildDocumentsUri("${context!!.packageName}.models", id)

    private fun MatrixCursor.add(file: File) {
        val flags = when {
            file == folder -> Document.FLAG_DIR_SUPPORTS_CREATE
            file.isDirectory -> Document.FLAG_DIR_SUPPORTS_CREATE or Document.FLAG_SUPPORTS_DELETE or Document.FLAG_SUPPORTS_RENAME
            else -> Document.FLAG_SUPPORTS_WRITE or Document.FLAG_SUPPORTS_DELETE or Document.FLAG_SUPPORTS_RENAME
        }
        newRow()
            .add(Document.COLUMN_DOCUMENT_ID, id(file))
            .add(Document.COLUMN_DISPLAY_NAME, if (file == folder) "Liftoff" else file.name)
            .add(Document.COLUMN_MIME_TYPE, if (file.isDirectory) Document.MIME_TYPE_DIR else "application/octet-stream")
            .add(Document.COLUMN_LAST_MODIFIED, file.lastModified())
            .add(Document.COLUMN_SIZE, file.length())
            .add(Document.COLUMN_FLAGS, flags)
    }

    private companion object {
        /** An empty id would not be valid. */
        const val ROOT = "models:"
        val rootColumns = arrayOf(Root.COLUMN_ROOT_ID, Root.COLUMN_DOCUMENT_ID, Root.COLUMN_TITLE, Root.COLUMN_ICON, Root.COLUMN_FLAGS)
        val documentColumns = arrayOf(
            Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_LAST_MODIFIED, Document.COLUMN_SIZE, Document.COLUMN_FLAGS,
        )
    }
}
