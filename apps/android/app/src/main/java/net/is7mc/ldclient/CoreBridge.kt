package net.is7mc.ldclient

/**
 * Versioned JNI bridge wrapping `is7mc_android_jni` (`is7mc_jni_bridge.c` -> `crates/android-jni`).
 * Fails closed to [BridgeAvailability.Unavailable] when the ARM64 `.so` has not been built yet.
 */
object CoreBridge {
    sealed interface BridgeAvailability {
        data class Loaded(val schemaVersion: Int) : BridgeAvailability
        data class Unavailable(val reason: String) : BridgeAvailability
    }

    @Volatile
    private var state: BridgeAvailability? = null

    fun ensureLoaded(): BridgeAvailability {
        state?.let { return it }
        synchronized(this) {
            state?.let { return it }
            val result = try {
                System.loadLibrary("is7mc_android_jni")
                BridgeAvailability.Loaded(nativeSchemaVersion())
            } catch (err: UnsatisfiedLinkError) {
                BridgeAvailability.Unavailable(err.message ?: "libis7mc_android_jni.so missing")
            } catch (err: SecurityException) {
                BridgeAvailability.Unavailable(err.message ?: "native library load denied")
            }
            state = result
            return result
        }
    }

    fun isLoaded(): Boolean = ensureLoaded() is BridgeAvailability.Loaded

    fun dispatchJson(requestJson: String): String {
        check(isLoaded()) { "Native core bridge is not loaded" }
        return nativeDispatchJson(requestJson)
    }

    @JvmStatic
    private external fun nativeSchemaVersion(): Int

    @JvmStatic
    private external fun nativeDispatchJson(requestJson: String): String
}
