package net.is7mc.ldclient.platform

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.browser.customtabs.CustomTabsIntent

/**
 * Strict HTTPS origin allowlist for opening external links and Microsoft OAuth in Custom Tabs.
 */
object SafeLinks {
    private val ALLOWED_PREFIXES = listOf(
        "https://is7mc.net/",
        "https://www.is7mc.net/",
        "https://discord.com/",
        "https://github.com/ledatvipp/IS7MC-Client",
        "https://login.microsoftonline.com/",
        "https://www.microsoft.com/link",
        "https://microsoft.com/link",
    )

    fun isAllowedUrl(rawUrl: String): Boolean {
        val trimmed = rawUrl.trim()
        if (!trimmed.startsWith("https://")) return false
        return ALLOWED_PREFIXES.any { trimmed.startsWith(it) }
    }

    fun openExternal(context: Context, rawUrl: String): Boolean {
        if (!isAllowedUrl(rawUrl)) return false
        val uri = Uri.parse(rawUrl.trim())
        return try {
            val customTabs = CustomTabsIntent.Builder().setShowTitle(true).build()
            customTabs.launchUrl(context, uri)
            true
        } catch (_: Exception) {
            try {
                val fallback = Intent(Intent.ACTION_VIEW, uri).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                context.startActivity(fallback)
                true
            } catch (_: Exception) {
                false
            }
        }
    }
}
