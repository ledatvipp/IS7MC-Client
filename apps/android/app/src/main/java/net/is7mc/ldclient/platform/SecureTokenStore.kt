package net.is7mc.ldclient.platform

import android.content.Context
import android.content.SharedPreferences
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey

/**
 * Hardware-backed secret store for Microsoft OAuth tokens on Android.
 * Fails closed to null/false when Keystore initialization fails instead of writing plaintext.
 */
class SecureTokenStore(context: Context) {
    private val prefs: SharedPreferences? = try {
        val masterKey = MasterKey.Builder(context.applicationContext)
            .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
            .build()
        EncryptedSharedPreferences.create(
            context.applicationContext,
            PREFS_FILE,
            masterKey,
            EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
            EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
        )
    } catch (_: Exception) {
        null
    }

    val isAvailable: Boolean
        get() = prefs != null

    fun putToken(accountKey: String, secret: String): Boolean {
        val store = prefs ?: return false
        return store.edit().putString(keyFor(accountKey), secret).commit()
    }

    fun getToken(accountKey: String): String? = prefs?.getString(keyFor(accountKey), null)

    fun deleteToken(accountKey: String) {
        prefs?.edit()?.remove(keyFor(accountKey))?.apply()
    }

    private fun keyFor(accountKey: String): String = "acct_${accountKey.trim()}"

    private companion object {
        const val PREFS_FILE = "is7mc_secure_tokens"
    }
}
