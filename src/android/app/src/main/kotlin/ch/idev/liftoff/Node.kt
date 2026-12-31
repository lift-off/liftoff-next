package ch.idev.liftoff

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.OpenableColumns
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException

/** A file or folder, on this device or in another app. Every access can take a while. */
interface Node {
    /** Different for every file. */
    val key: String
    val name: String
    val isFolder: Boolean
    /** In milliseconds since 1970. */
    val changed: Long
    /** `null` for a file that the user opened directly in another app. */
    val parent: Node?

    fun children(): List<Node>
    fun read(): ByteArray
    fun write(content: ByteArray)
    /** Fails if the name is taken. */
    fun add(name: String, content: ByteArray): Node
    /** Makes it if it is missing. */
    fun folder(name: String): Node
    fun rename(name: String): Node
    fun delete()
    /** With the present name and time. `null` if it is gone. Fails if the storage cannot be reached. */
    fun again(): Node?
}

data class DiskNode(val file: File) : Node {
    override val key: String get() = file.path
    override val name: String get() = file.name
    override val isFolder: Boolean get() = file.isDirectory
    override val changed: Long = file.lastModified()
    override val parent: Node? get() = file.parentFile?.let(::DiskNode)

    override fun children(): List<Node> = file.listFiles().orEmpty().map(::DiskNode)

    override fun read(): ByteArray = file.readBytes()

    /** The old content stays until the new one is complete. */
    override fun write(content: ByteArray) {
        val fresh = File(file.path + ".new")
        fresh.writeBytes(content)
        if (!fresh.renameTo(file)) throw IOException("cannot replace ${file.name}")
    }

    override fun add(name: String, content: ByteArray): Node {
        file.mkdirs()
        val target = File(file, name)
        if (!target.createNewFile()) throw FileAlreadyExistsException(target)
        return DiskNode(target).apply { write(content) }
    }

    override fun folder(name: String): Node = DiskNode(File(file, name).apply { mkdirs() })

    override fun rename(name: String): Node {
        val target = File(file.parentFile, name)
        if (!file.renameTo(target)) throw IOException("cannot rename ${file.name}")
        return DiskNode(target)
    }

    override fun delete() {
        if (!file.delete()) throw IOException("cannot delete ${file.name}")
    }

    override fun again(): Node? = takeIf { file.exists() }
}

/** In another app. The name and the time are from the moment when Liftoff asked for them. */
class DocumentNode private constructor(
    private val resolver: ContentResolver,
    private val uri: Uri,
    override val parent: DocumentNode?,
    override val name: String,
    override val isFolder: Boolean,
    override val changed: Long,
) : Node {
    override val key: String get() = uri.toString()

    override fun children(): List<Node> {
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(uri, DocumentsContract.getDocumentId(uri))
        // Without an answer, it could look as if the user deleted everything.
        return query(resolver, children) { id, name, type, changed ->
            DocumentNode(resolver, DocumentsContract.buildDocumentUriUsingTree(uri, id), this, name, type == Document.MIME_TYPE_DIR, changed)
        } ?: throw IOException("no answer")
    }

    override fun read(): ByteArray =
        reporting { resolver.openInputStream(uri)?.use { it.readBytes() } } ?: throw FileNotFoundException(name)

    override fun write(content: ByteArray) {
        reporting { resolver.openOutputStream(uri, "wt")?.use { it.write(content) } } ?: throw FileNotFoundException(name)
    }

    override fun add(name: String, content: ByteArray): Node {
        if (children().any { it.name.equals(name, ignoreCase = true) }) throw FileAlreadyExistsException(File(name))
        return create(name, "application/octet-stream").apply { write(content) }
    }

    override fun folder(name: String): Node =
        children().firstOrNull { it.isFolder && it.name == name } ?: create(name, Document.MIME_TYPE_DIR)

    private fun create(name: String, type: String): DocumentNode {
        val made = reporting { DocumentsContract.createDocument(resolver, uri, type, name) } ?: throw IOException("cannot create $name")
        return of(resolver, made, this) ?: throw FileNotFoundException(name)
    }

    override fun rename(name: String): Node {
        // Without an answer, the address stays the same.
        val renamed = reporting { DocumentsContract.renameDocument(resolver, uri, name) } ?: uri
        return of(resolver, renamed, parent) ?: throw FileNotFoundException(name)
    }

    override fun delete() {
        if (!reporting { DocumentsContract.deleteDocument(resolver, uri) }) throw IOException("cannot delete $name")
    }

    override fun again(): Node? = try {
        find(resolver, uri, parent)
    } catch (problem: IOException) {
        // For a file in a chosen folder, the system also reports an error if the file is gone.
        if (parent == null || parent.children().any { it.key == key }) throw problem
        null
    }

    companion object {
        /** `null` if it is gone or Liftoff may not see it. */
        fun of(resolver: ContentResolver, uri: Uri, parent: DocumentNode? = null): DocumentNode? = try {
            find(resolver, uri, parent)
        } catch (_: IOException) {
            null
        }

        private fun find(resolver: ContentResolver, uri: Uri, parent: DocumentNode?): DocumentNode? =
            query(resolver, uri) { _, name, type, changed ->
                DocumentNode(resolver, uri, parent, name, type == Document.MIME_TYPE_DIR, changed)
            }?.firstOrNull()

        /** A file that another app gives to Liftoff. Such an app often knows only the name. */
        fun received(resolver: ContentResolver, uri: Uri): DocumentNode? {
            if (uri.scheme != ContentResolver.SCHEME_CONTENT) return null
            val name = reporting {
                resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
            }
            return DocumentNode(resolver, uri, null, name ?: uri.lastPathSegment.orEmpty().substringAfterLast('/'), false, 0)
        }

        /** The folder that the user chose. */
        fun ofTree(resolver: ContentResolver, tree: Uri): DocumentNode? =
            of(resolver, DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree)))

        /** `null` without an answer. The system does this for a file that is gone. */
        private fun <Value> query(resolver: ContentResolver, uri: Uri, read: (String, String, String?, Long) -> Value): List<Value>? = reporting {
            val columns = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_LAST_MODIFIED)
            resolver.query(uri, columns, null, null, null)?.use { rows ->
                buildList {
                    while (rows.moveToNext()) add(read(rows.getString(0), rows.getString(1).orEmpty(), rows.getString(2), rows.getLong(3)))
                }
            }
        }

        /** Other apps report problems with all kinds of exceptions. */
        private fun <Value> reporting(access: () -> Value): Value = try {
            access()
        } catch (problem: IOException) {
            throw problem
        } catch (problem: RuntimeException) {
            throw IOException(problem.message, problem)
        }
    }
}

val Node.stem: String get() = name.substringBeforeLast('.')

val Node.type: String get() = name.substringAfterLast('.', "").lowercase()
