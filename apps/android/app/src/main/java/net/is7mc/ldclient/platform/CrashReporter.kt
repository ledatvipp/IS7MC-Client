package net.is7mc.ldclient.platform

import android.content.Context
import android.content.Intent
import androidx.core.content.FileProvider
import java.io.File
import java.io.PrintWriter
import java.io.StringWriter
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Installs a lightweight uncaught exception handler that persists redacted crash logs locally
 * inside `filesDir/crash-reports/` and exposes safe sharing through FileProvider.
 */
object CrashReporter {
    private const val CRASH_DIR = "crash-reports"
    private const val MAX_REPORTS = 5
    private val TOKEN_REGEX = Regex("(?i)(bearer|token|access_token|refresh_token|authorization)\\s*[:=]\\s*[A-Za-z0-9._\\-]+")
    private val EMAIL_REGEX = Regex("[A-Za-z0-9._%+\\-]+@[A-Za-z0-9.\\-]+\\.[A-Za-z]{2,}")
    private val USER_PATH_REGEX = Regex("/data/user/\\d+/[^\\s/]+")

    @Volatile
    private var installed = false

    fun install(context: Context) {
        if (installed) return
        synchronized(this) {
            if (installed) return
            val appCtx = context.applicationContext
            val previous = Thread.getDefaultUncaughtExceptionHandler()
            Thread.setDefaultUncaughtExceptionHandler { thread, throwable ->
                runCatching { writeReport(appCtx, thread.name, throwable) }
                previous?.uncaughtException(thread, throwable)
            }
            installed = true
        }
    }

    fun redactSensitiveText(raw: String): String {
        return raw
            .replace(TOKEN_REGEX) { "${it.groupValues[1]}=[REDACTED]" }
            .replace(EMAIL_REGEX, "[REDACTED_EMAIL]")
            .replace(USER_PATH_REGEX, "/data/user/[ID]/[APP]")
    }

    fun latestReportFile(context: Context): File? {
        val dir = File(context.filesDir, CRASH_DIR)
        return dir.listFiles()?.filter { it.isFile }?.maxByOrNull { it.lastModified() }
    }

    fun writeManualDiagnosticsSnapshot(context: Context, summary: String): File {
        val dir = File(context.filesDir, CRASH_DIR).apply { mkdirs() }
        pruneOldReports(dir)
        val file = File(dir, "diag-${timestamp()}.txt")
        file.writeText(redactSensitiveText(summary))
        return file
    }

    fun shareReport(context: Context, file: File): Boolean {
        return try {
            val uri = FileProvider.getUriForFile(
                context,
                "${context.packageName}.fileprovider",
                file,
            )
            val intent = Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_STREAM, uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            context.startActivity(Intent.createChooser(intent, "Chia sẻ báo cáo IS7MC"))
            true
        } catch (_: Exception) {
            false
        }
    }

    private fun writeReport(context: Context, threadName: String, error: Throwable) {
        val dir = File(context.filesDir, CRASH_DIR).apply { mkdirs() }
        pruneOldReports(dir)
        val sw = StringWriter()
        error.printStackTrace(PrintWriter(sw))
        val body = buildString {
            appendLine("IS7MC Android Crash Report (Redacted)")
            appendLine("Time: ${timestamp()}")
            appendLine("Thread: $threadName")
            appendLine()
            appendLine(sw.toString())
        }
        File(dir, "crash-${timestamp()}.txt").writeText(redactSensitiveText(body))
    }

    private fun pruneOldReports(dir: File) {
        val files = dir.listFiles()?.filter { it.isFile }?.sortedByDescending { it.lastModified() }
            ?: return
        files.drop(MAX_REPORTS - 1).forEach { it.delete() }
    }

    private fun timestamp(): String =
        SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(Date())
}
