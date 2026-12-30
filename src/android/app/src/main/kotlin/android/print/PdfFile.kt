/** The callbacks of the print adapter can only be made in the package of the system. */
package android.print

import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import kotlinx.coroutines.CompletableDeferred
import java.io.File
import java.io.IOException

/** Lets the adapter write all pages into the file. False if this Android does not allow it. */
suspend fun writePdf(adapter: PrintDocumentAdapter, attributes: PrintAttributes, file: File): Boolean {
    val isDone = CompletableDeferred<Boolean>()
    var target: ParcelFileDescriptor? = null
    try {
        val written = object : PrintDocumentAdapter.WriteResultCallback() {
            override fun onWriteFinished(pages: Array<out PageRange>?) {
                isDone.complete(true)
            }

            override fun onWriteFailed(error: CharSequence?) {
                isDone.complete(false)
            }

            override fun onWriteCancelled() {
                isDone.complete(false)
            }
        }
        val laidOut = object : PrintDocumentAdapter.LayoutResultCallback() {
            override fun onLayoutFinished(info: PrintDocumentInfo?, changed: Boolean) {
                adapter.onWrite(arrayOf(PageRange.ALL_PAGES), target, CancellationSignal(), written)
            }

            override fun onLayoutFailed(error: CharSequence?) {
                isDone.complete(false)
            }

            override fun onLayoutCancelled() {
                isDone.complete(false)
            }
        }
        target = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_WRITE or ParcelFileDescriptor.MODE_CREATE or ParcelFileDescriptor.MODE_TRUNCATE)
        adapter.onStart()
        adapter.onLayout(null, attributes, CancellationSignal(), laidOut, Bundle())
        return isDone.await()
    } catch (_: LinkageError) {
        return false
    } catch (_: IOException) {
        return false
    } finally {
        adapter.onFinish()
        target?.close()
    }
}
