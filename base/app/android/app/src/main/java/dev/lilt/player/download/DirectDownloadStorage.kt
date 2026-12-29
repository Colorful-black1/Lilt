package dev.lilt.player.download

import android.content.ContentValues
import android.content.Context
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.MediaStore
import dev.lilt.player.library.DEFAULT_DOWNLOAD_PATH
import dev.lilt.player.library.DownloadDestination
import dev.lilt.player.library.buildDirectDownloadFileName
import dev.lilt.player.library.inferDownloadExtension
import dev.lilt.player.library.mimeTypeForExtension
import dev.lilt.player.library.parseExternalStorageDocId
import dev.lilt.player.library.uniqueDirectDownloadFileName
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

class DirectDownloadHttpException(val status: Int) : Exception("HTTP $status")

class DirectDownloadContentException(val reason: String) : Exception(reason)

data class DownloadedMeta(
    val contentType: String?,
    val contentDisposition: String?,
)

data class SavedDownload(
    val fileName: String,
    val folder: String?,
    val location: String,
    val inLibrary: Boolean,
)

object DirectDownloadIo {
    private const val MAX_REDIRECTS = 5
    private const val MAX_BYTES = 300L * 1024 * 1024

    /**
     * Downloads [request] into [target] with the site session's Referer/UA and
     * the captured URL's own cookies. Throws on HTTP/content errors so the
     * service can present a localized message.
     */
    fun downloadToTemp(
        request: DirectDownloadRequest,
        target: File,
        shouldCancel: () -> Boolean,
        onProgress: (received: Long, total: Long?) -> Unit,
    ): DownloadedMeta {
        val initialHost = runCatching { URL(request.url).host }.getOrNull()
        var current = request.url
        var redirects = 0
        target.parentFile?.mkdirs()
        while (true) {
            if (shouldCancel()) throw InterruptedException("cancelled")
            val connection = (URL(current).openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                connectTimeout = 15_000
                readTimeout = 45_000
                instanceFollowRedirects = false
                setRequestProperty("Accept", "audio/*,*/*;q=0.8")
                setRequestProperty(
                    "User-Agent",
                    request.userAgent.ifBlank { "Mozilla/5.0 (Linux; Android) Lilt" },
                )
                if (request.pageUrl.isNotBlank()) {
                    setRequestProperty("Referer", request.pageUrl)
                }
                if (request.cookie.isNotBlank() &&
                    runCatching { URL(current).host }.getOrNull().equals(initialHost, ignoreCase = true)
                ) {
                    setRequestProperty("Cookie", request.cookie)
                }
            }
            try {
                val status = connection.responseCode
                if (status in 300..399 && status != 304) {
                    val location = connection.getHeaderField("Location")
                        ?: throw DirectDownloadHttpException(status)
                    connection.disconnect()
                    redirects += 1
                    if (redirects > MAX_REDIRECTS) throw DirectDownloadContentException("too_many_redirects")
                    current = URL(URL(current), location).toString()
                    continue
                }
                if (status !in 200..299) throw DirectDownloadHttpException(status)
                val contentType = connection.contentType?.substringBefore(';')?.trim()?.lowercase()
                if (contentType != null && (
                    contentType.startsWith("text/") ||
                        contentType.contains("html") ||
                        contentType.contains("json") ||
                        contentType.contains("xml")
                    )
                ) {
                    throw DirectDownloadContentException("not_audio")
                }
                val contentLength = connection.contentLengthLong.takeIf { it > 0L }
                if (contentLength != null && contentLength > MAX_BYTES) {
                    throw DirectDownloadContentException("too_large")
                }
                var received = 0L
                var lastReport = 0L
                try {
                    connection.inputStream.use { input ->
                        target.outputStream().use { output ->
                            val buffer = ByteArray(64 * 1024)
                            while (true) {
                                if (shouldCancel()) throw InterruptedException("cancelled")
                                val count = input.read(buffer)
                                if (count < 0) break
                                if (count == 0) continue
                                output.write(buffer, 0, count)
                                received += count
                                if (received > MAX_BYTES) throw DirectDownloadContentException("too_large")
                                val now = System.currentTimeMillis()
                                if (now - lastReport >= 150L) {
                                    lastReport = now
                                    onProgress(received, contentLength)
                                }
                            }
                            output.flush()
                        }
                    }
                    if (received <= 0L) throw DirectDownloadContentException("empty")
                    rejectHtmlPayload(target)
                    onProgress(received, contentLength ?: received)
                } catch (error: Throwable) {
                    target.delete()
                    throw error
                }
                return DownloadedMeta(contentType, connection.getHeaderField("Content-Disposition"))
            } finally {
                connection.disconnect()
            }
        }
    }

    private fun rejectHtmlPayload(file: File) {
        val head = ByteArray(512)
        val count = runCatching { file.inputStream().use { it.read(head) } }.getOrDefault(-1)
        if (count <= 0) return
        val text = String(head, 0, count, Charsets.ISO_8859_1).trim().lowercase()
        if (
            text.startsWith("<!doctype html") ||
            text.startsWith("<html") ||
            text.startsWith("{\"code\"") ||
            text.startsWith("{\"error")
        ) {
            throw DirectDownloadContentException("not_audio")
        }
    }

    fun saveDownloadedFile(
        context: Context,
        tempFile: File,
        destination: DownloadDestination,
        title: String,
        artist: String,
        sourceUrl: String,
        contentType: String?,
        contentDisposition: String?,
    ): SavedDownload {
        val extension = inferDownloadExtension(sourceUrl, contentType, contentDisposition)
        val mime = mimeTypeForExtension(extension)
        val baseName = buildDirectDownloadFileName(artist, title, extension)
        val target = resolveTarget(context, destination)
        if (target is ResolvedTarget.MediaStore) {
            return try {
                saveViaMediaStore(context, tempFile, target, baseName, mime, title, artist)
            } catch (error: Exception) {
                val tree = destination.treeUri?.takeIf { it.isNotBlank() }
                if (tree != null) {
                    saveViaTree(
                        context,
                        tempFile,
                        ResolvedTarget.Tree(Uri.parse(tree), destination.label),
                        baseName,
                        mime,
                    )
                } else {
                    throw error
                }
            }
        }
        return when (target) {
            is ResolvedTarget.MediaStore -> throw IOException("Unsupported media target")
            is ResolvedTarget.Tree -> saveViaTree(
                context,
                tempFile,
                target,
                baseName,
                mime,
            )
            is ResolvedTarget.Legacy -> saveViaLegacy(context, tempFile, target, baseName, mime)
        }
    }

    private sealed interface ResolvedTarget {
        data class MediaStore(
            val volumeName: String,
            val relativePath: String,
            val label: String,
        ) : ResolvedTarget

        data class Tree(val treeUri: Uri, val label: String) : ResolvedTarget
        data class Legacy(val relativePath: String, val label: String) : ResolvedTarget
    }

    private fun resolveTarget(context: Context, destination: DownloadDestination): ResolvedTarget {
        val treeString = destination.treeUri?.takeIf { it.isNotBlank() }
        if (treeString != null) {
            val treeUri = Uri.parse(treeString)
            val treeDocId = runCatching { DocumentsContract.getTreeDocumentId(treeUri) }.getOrNull()
            val external = parseExternalStorageDocId(treeDocId)
            if (external != null) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && external.relativePath.isNotEmpty()) {
                    return ResolvedTarget.MediaStore(
                        volumeName = mediaVolumeFor(context, external.volume),
                        relativePath = external.relativePath,
                        label = destination.label.ifBlank { external.relativePath },
                    )
                }
                return ResolvedTarget.Tree(treeUri, destination.label)
            }
            return ResolvedTarget.Tree(treeUri, destination.label)
        }
        val relative = destination.path.replace('\\', '/').trim('/')
            .ifEmpty { DEFAULT_DOWNLOAD_PATH }
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            ResolvedTarget.MediaStore(
                MediaStore.VOLUME_EXTERNAL_PRIMARY,
                relative,
                destination.label.ifBlank { relative },
            )
        } else {
            ResolvedTarget.Legacy(relative, destination.label.ifBlank { relative })
        }
    }

    private fun mediaVolumeFor(context: Context, docVolume: String): String {
        if (docVolume.equals("primary", ignoreCase = true)) return MediaStore.VOLUME_EXTERNAL_PRIMARY
        val names = runCatching { MediaStore.getExternalVolumeNames(context) }.getOrDefault(emptySet())
        return names.firstOrNull { it.equals(docVolume, ignoreCase = true) } ?: docVolume.lowercase()
    }

    private fun mediaStoreFolder(relativePath: String): String =
        relativePath.replace('\\', '/').trim('/')

    private fun saveViaMediaStore(
        context: Context,
        tempFile: File,
        target: ResolvedTarget.MediaStore,
        baseName: String,
        mime: String,
        title: String,
        artist: String,
    ): SavedDownload {
        val resolver = context.contentResolver
        val collection = MediaStore.Audio.Media.getContentUri(target.volumeName)
        val relative = mediaStoreFolder(target.relativePath).let { if (it.isEmpty()) "" else "$it/" }
        val existing = mutableSetOf<String>()
        runCatching {
            resolver.query(
                collection,
                arrayOf(MediaStore.Audio.Media.DISPLAY_NAME),
                "${MediaStore.Audio.Media.RELATIVE_PATH} = ?",
                arrayOf(relative),
                null,
            )?.use { cursor ->
                while (cursor.moveToNext()) cursor.getString(0)?.let { existing += it }
            }
        }
        val fileName = uniqueDirectDownloadFileName(baseName, existing)
        val values = ContentValues().apply {
            put(MediaStore.Audio.Media.DISPLAY_NAME, fileName)
            put(MediaStore.Audio.Media.MIME_TYPE, mime)
            put(MediaStore.Audio.Media.RELATIVE_PATH, relative)
            put(MediaStore.Audio.Media.TITLE, title.ifBlank { baseName.substringBeforeLast('.') })
            put(MediaStore.Audio.Media.ARTIST, artist)
            put(MediaStore.Audio.Media.IS_MUSIC, 1)
            put(MediaStore.Audio.Media.IS_PENDING, 1)
        }
        val uri = resolver.insert(collection, values) ?: throw IOException("Could not create media entry")
        try {
            resolver.openOutputStream(uri, "w")?.use { output ->
                tempFile.inputStream().use { input -> input.copyTo(output) }
            } ?: throw IOException("Could not open media output")
            val done = ContentValues().apply { put(MediaStore.Audio.Media.IS_PENDING, 0) }
            resolver.update(uri, done, null, null)
            return SavedDownload(
                fileName = fileName,
                folder = mediaStoreFolder(target.relativePath),
                location = target.label,
                inLibrary = true,
            )
        } catch (error: Throwable) {
            runCatching { resolver.delete(uri, null, null) }
            throw error
        }
    }

    private fun queryTreeChildren(context: Context, treeUri: Uri, treeDocId: String): Set<String> {
        val names = mutableSetOf<String>()
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, treeDocId)
        runCatching {
            context.contentResolver.query(
                childrenUri,
                arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                while (cursor.moveToNext()) cursor.getString(0)?.let { names += it }
            }
        }
        return names
    }

    private fun treeDisplayName(context: Context, documentUri: Uri): String? {
        var name: String? = null
        runCatching {
            context.contentResolver.query(
                documentUri,
                arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst()) name = cursor.getString(0)
            }
        }
        return name
    }

    private fun saveViaTree(
        context: Context,
        tempFile: File,
        target: ResolvedTarget.Tree,
        baseName: String,
        mime: String,
    ): SavedDownload {
        val resolver = context.contentResolver
        val treeUri = target.treeUri
        val treeDocId = runCatching { DocumentsContract.getTreeDocumentId(treeUri) }.getOrNull()
            ?: throw IOException("Tree permission is missing")
        val parentDocument = DocumentsContract.buildDocumentUriUsingTree(treeUri, treeDocId)
        val taken = queryTreeChildren(context, treeUri, treeDocId).toMutableSet()
        var candidate = uniqueDirectDownloadFileName(baseName, taken)
        var createdUri: Uri? = null
        var actualName = candidate
        for (attempt in 0 until 60) {
            val document = DocumentsContract.createDocument(resolver, parentDocument, mime, candidate)
            if (document != null) {
                createdUri = document
                actualName = treeDisplayName(context, document) ?: candidate
                break
            }
            taken += candidate
            candidate = uniqueDirectDownloadFileName(baseName, taken)
        }
        val documentUri = createdUri ?: throw IOException("Could not create document")
        try {
            resolver.openOutputStream(documentUri, "w")?.use { output ->
                tempFile.inputStream().use { input -> input.copyTo(output) }
            } ?: throw IOException("Could not open document output")
            val docId = runCatching { DocumentsContract.getDocumentId(documentUri) }.getOrNull()
            val external = parseExternalStorageDocId(docId)
            val realPath = external?.let { externalRealPath(context, it.volume, it.relativePath) }
            val folder = external?.relativePath?.substringBeforeLast('/', "")
                ?.trim('/')
                ?.takeIf { it.isNotEmpty() }
                ?: external?.relativePath?.substringBeforeLast('/', "")?.trim('/')
            val scanned = if (realPath != null) {
                runCatching {
                    MediaScannerConnection.scanFile(context, arrayOf(realPath), arrayOf(mime), null)
                    true
                }.getOrDefault(false)
            } else {
                false
            }
            return SavedDownload(
                fileName = actualName,
                folder = folder,
                location = target.label,
                inLibrary = scanned,
            )
        } catch (error: Throwable) {
            runCatching { resolver.delete(documentUri, null, null) }
            throw error
        }
    }

    private fun externalRealPath(context: Context, volume: String, relativePath: String): String? {
        val relative = relativePath.replace('\\', '/').trim('/')
        if (relative.isEmpty()) return null
        val root = if (volume.equals("primary", ignoreCase = true)) {
            Environment.getExternalStorageDirectory()
        } else {
            val roots = runCatching {
                context.getExternalFilesDirs(null).filterNotNull()
                    .map { it.absolutePath.substringBefore("/Android/") }
            }.getOrDefault(emptyList())
            val matched = roots.firstOrNull { it.endsWith("/$volume", ignoreCase = true) }
            File(matched ?: "/storage/$volume")
        }
        return File(root, relative).absolutePath
    }

    private fun saveViaLegacy(
        context: Context,
        tempFile: File,
        target: ResolvedTarget.Legacy,
        baseName: String,
        mime: String,
    ): SavedDownload {
        val directory = File(Environment.getExternalStorageDirectory(), target.relativePath)
        if (!directory.exists() && !directory.mkdirs()) {
            throw IOException("Could not create download folder")
        }
        val existing = directory.list()?.toSet().orEmpty()
        val fileName = uniqueDirectDownloadFileName(baseName, existing)
        val destination = File(directory, fileName)
        tempFile.copyTo(destination, overwrite = false)
        runCatching {
            MediaScannerConnection.scanFile(context, arrayOf(destination.absolutePath), arrayOf(mime), null)
        }
        return SavedDownload(
            fileName = fileName,
            folder = mediaStoreFolder(target.relativePath),
            location = target.label,
            inLibrary = true,
        )
    }
}
