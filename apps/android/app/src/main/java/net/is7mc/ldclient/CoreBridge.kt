package net.is7mc.ldclient

/**
 * Versioned JNI bridge matching `crates/android-jni`.
 * Loaded lazily on ARM64 devices once libandroid_jni.so is packaged with Android NDK.
 */
object CoreBridge {
    private var loaded: Boolean = false

    fun tryLoad(): Boolean {
        if (loaded) return true
        return try {
            System.loadLibrary("android_jni")
            loaded = true
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    external fun schemaVersion(): Int
    external fun dispatchJson(requestJson: String): String
}
