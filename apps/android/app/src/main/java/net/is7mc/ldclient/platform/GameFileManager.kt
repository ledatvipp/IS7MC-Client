package net.is7mc.ldclient.platform

import android.content.ContentValues
import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.util.zip.ZipInputStream

/**
 * Safe SAF importer for resource/shader packs and MediaStore exporter for screenshots.
 */
object GameFileManager {
    private const val MAX_ZIP_ENTRIES = 4096
    private const val MAX_TOTAL_BYTES = 256L * 1024L * 1024L

    fun isSafeZipEntryName(entryName: String): Boolean {
        if (entryName.isBlank()) return false
        val normalized = entryName.replace('\\', '/')
        if (normalized.startsWith("/")) return false
        if (normalized.length >= 2 && normalized[1] == ':') return false
        val parts = normalized.split('/')
        return parts.none { it == ".." }
    }

    suspend fun importResourcePackZip(
        context: Context,
        sourceUri: Uri,
        targetName: String,
    ): Result<File> = withContext(Dispatchers.IO) {
        val safeName = targetName
            .replace(Regex("[^A-Za-z0-9._-]"), "_")
            .trim('_')
            .ifBlank { "pack.zip" }
            .let { if (it.endsWith(".zip", ignoreCase = true)) it else "$it.zip" }

        val packsDir = File(context.filesDir, "is7mc-core/instances/default/game/resourcepacks")
        packsDir.mkdirs()
        val tmpFile = File(packsDir, ".$safeName.tmp")
        val finalFile = File(packsDir, safeName)

        try {
            val resolver = context.contentResolver
            resolver.openInputStream(sourceUri)?.use { input ->
                tmpFile.outputStream().use { output ->
                    val buffer = ByteArray(16 * 1024)
                    var copied = 0L
                    while (true) {
                        val read = input.read(buffer)
                        if (read <= 0) break
                        copied += read
                        if (copied > MAX_TOTAL_BYTES) {
                            throw IllegalStateException("Pack vượt giới hạn 256 MiB.")
                        }
                        output.write(buffer, 0, read)
                    }
                }
            } ?: return@withContext Result.failure(IllegalStateException("Không thể đọc tệp đã chọn."))

            // Validate central entries against traversal attacks before committing.
            ZipInputStream(tmpFile.inputStream().buffered()).use { zis ->
                var entryCount = 0
                while (true) {
                    val entry = zis.nextEntry ?: break
                    entryCount++
                    if (entryCount > MAX_ZIP_ENTRIES) {
                        throw IllegalStateException("Tệp zip chứa quá nhiều mục (>$MAX_ZIP_ENTRIES).")
                    }
                    if (!isSafeZipEntryName(entry.name)) {
                        throw IllegalStateException("Phát hiện đường dẫn không an toàn trong tệp zip.")
                    }
                    zis.closeEntry()
                }
                if (entryCount == 0) {
                    throw IllegalStateException("Tệp zip rỗng hoặc không hợp lệ.")
                }
            }

            if (!tmpFile.renameTo(finalFile)) {
                tmpFile.copyTo(finalFile, overwrite = true)
                tmpFile.delete()
            }
            Result.success(finalFile)
        } catch (err: Exception) {
            tmpFile.delete()
            Result.failure(err)
        }
    }

    suspend fun saveScreenshotToGallery(
        context: Context,
        bitmap: Bitmap,
        fileName: String,
    ): Result<Uri> = withContext(Dispatchers.IO) {
        try {
            val values = ContentValues().apply {
                put(MediaStore.Images.Media.DISPLAY_NAME, "$fileName.png")
                put(MediaStore.Images.Media.MIME_TYPE, "image/png")
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    put(
                        MediaStore.Images.Media.RELATIVE_PATH,
                        "${Environment.DIRECTORY_PICTURES}/IS7MC",
                    )
                    put(MediaStore.Images.Media.IS_PENDING, 1)
                }
            }
            val resolver = context.contentResolver
            val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
                ?: return@withContext Result.failure(IllegalStateException("Không thể tạo mục MediaStore."))
            resolver.openOutputStream(uri)?.use { out ->
                bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                values.clear()
                values.put(MediaStore.Images.Media.IS_PENDING, 0)
                resolver.update(uri, values, null, null)
            }
            Result.success(uri)
        } catch (err: Exception) {
            Result.failure(err)
        }
    }
}
