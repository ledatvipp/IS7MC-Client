package net.is7mc.ldclient.core

import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.platform.DeviceCapabilities
import org.json.JSONObject

enum class AppLanguage(val code: String) {
    VI("vi"),
    EN("en"),
}

enum class EngineKind(val wireName: String) {
    NATIVE("native"),
    CLASSIC("classic"),
}

enum class ClassicFlavor(val wireName: String) {
    VANILLA("vanilla"),
    OPTIMIZED_FABRIC("optimized-fabric"),
}

enum class PvpPresetId(
    val wireName: String,
    val labelVi: String,
    val labelEn: String,
    val badge: String,
) {
    FPS_BOOST("fps-boost", "Boost FPS", "FPS Boost", "NHẸ NHẤT"),
    PVP_FPS("pvp-fps", "PvP + FPS", "PvP + FPS", "PHỔ BIẾN"),
    PVP_PRO("pvp-pro", "PvP Pro", "PvP Pro", "FULL 1:1"),
    VANILLA_CLEAN("vanilla-clean", "Gốc", "Clean", "VANILLA"),
    ;

    companion object {
        fun fromWire(raw: String?): PvpPresetId =
            entries.firstOrNull { it.wireName == raw } ?: FPS_BOOST
    }
}

enum class AccountKind(val wireName: String) {
    MICROSOFT("microsoft"),
    OFFLINE("offline"),
}

data class AccountSummary(
    val accountId: String,
    val kind: AccountKind,
    val displayName: String,
)

data class ProfileState(
    val profileId: String,
    val engine: EngineKind = EngineKind.CLASSIC,
    val targetVersion: String = "1.21.11",
    val flavor: ClassicFlavor = ClassicFlavor.OPTIMIZED_FABRIC,
    val renderDistance: Int = 8,
    val maxFps: Int = 60,
    val pvpPreset: PvpPresetId = PvpPresetId.FPS_BOOST,
)

data class VersionEntry(
    val version: String,
    val engine: EngineKind,
    val channel: String,
    val securityBlockedOnline: Boolean = false,
)

data class ServerStatus(
    val host: String = "is7mc.net",
    val online: Boolean = false,
    val playersOnline: Int? = null,
    val latencyMs: Int? = null,
    val checked: Boolean = false,
)

enum class EngineReadiness(val code: String, val ready: Boolean) {
    M2_HORIZON_ANDROID_PENDING("M2_HORIZON_ANDROID_PENDING", false),
    M3_CLASSIC_ANDROID_JVM_PENDING("M3_CLASSIC_ANDROID_JVM_PENDING", false),
}

enum class AndroidRenderer(val wireName: String, val label: String, val noteVi: String, val noteEn: String) {
    AUTO("auto", "Auto", "Tự chọn theo GPU", "Auto-select by GPU"),
    VULKAN("vulkan", "Vulkan", "Ưu tiên IS7 Horizon", "Best for IS7 Horizon"),
    ZINK("zink", "Zink", "OpenGL trên Vulkan", "OpenGL over Vulkan"),
    GL4ES("gl4es", "GL4ES", "Tương thích rộng", "Broad compatibility"),
    LTW("ltw", "LTW", "Mobile GL mới", "Modern mobile GL"),
    ;

    companion object {
        fun fromWire(raw: String?): AndroidRenderer {
            val norm = raw?.trim()?.lowercase()
            return entries.firstOrNull { it.wireName == norm } ?: AUTO
        }
    }
}

data class MobileRuntimeConfig(
    val renderer: AndroidRenderer = AndroidRenderer.AUTO,
    val resolutionScale: Int = 85,
    val gyroEnabled: Boolean = false,
    val gyroSensitivity: Float = 1.0f,
    val virtualMouseEnabled: Boolean = true,
    val virtualMouseSpeed: Float = 1.0f,
    val swipeUpSprint: Boolean = true,
    val toggleSneak: Boolean = true,
    val toggleSprint: Boolean = true,
    val showPerfHud: Boolean = true,
) {
    fun clamped(): MobileRuntimeConfig = copy(
        resolutionScale = resolutionScale.coerceIn(50, 100),
        gyroSensitivity = if (gyroSensitivity.isFinite()) gyroSensitivity.coerceIn(0.2f, 3.0f) else 1.0f,
        virtualMouseSpeed = if (virtualMouseSpeed.isFinite()) virtualMouseSpeed.coerceIn(0.4f, 2.5f) else 1.0f,
    )

    fun toJsonObject(): JSONObject {
        val safe = clamped()
        return JSONObject()
            .put("renderer", safe.renderer.wireName)
            .put("resolution_scale", safe.resolutionScale)
            .put("gyro_enabled", safe.gyroEnabled)
            .put("gyro_sensitivity", safe.gyroSensitivity.toDouble())
            .put("virtual_mouse_enabled", safe.virtualMouseEnabled)
            .put("virtual_mouse_speed", safe.virtualMouseSpeed.toDouble())
            .put("swipe_up_sprint", safe.swipeUpSprint)
            .put("toggle_sneak", safe.toggleSneak)
            .put("toggle_sprint", safe.toggleSprint)
            .put("show_perf_hud", safe.showPerfHud)
    }

    companion object {
        fun fromJsonObject(obj: JSONObject): MobileRuntimeConfig = MobileRuntimeConfig(
            renderer = AndroidRenderer.fromWire(obj.optString("renderer", "auto")),
            resolutionScale = obj.optInt("resolution_scale", 85),
            gyroEnabled = obj.optBoolean("gyro_enabled", false),
            gyroSensitivity = obj.optDouble("gyro_sensitivity", 1.0).toFloat(),
            virtualMouseEnabled = obj.optBoolean("virtual_mouse_enabled", true),
            virtualMouseSpeed = obj.optDouble("virtual_mouse_speed", 1.0).toFloat(),
            swipeUpSprint = obj.optBoolean("swipe_up_sprint", true),
            toggleSneak = obj.optBoolean("toggle_sneak", true),
            toggleSprint = obj.optBoolean("toggle_sprint", true),
            showPerfHud = obj.optBoolean("show_perf_hud", true),
        ).clamped()
    }
}

data class TouchControlConfig(
    val buttonScale: Float = 1.0f,
    val hudOpacity: Float = 0.72f,
    val leftHanded: Boolean = false,
)

enum class SheetRoute {
    NONE,
    VERSION,
    ACCOUNT,
    SETTINGS,
}

data class LauncherUiState(
    val initialized: Boolean = false,
    val generation: Long = 1L,
    val language: AppLanguage = AppLanguage.VI,
    val bridge: CoreBridge.BridgeAvailability = CoreBridge.BridgeAvailability.Unavailable("Pending init"),
    val profile: ProfileState = ProfileState(profileId = "default-android"),
    val accounts: List<AccountSummary> = emptyList(),
    val activeAccountId: String? = null,
    val versions: List<VersionEntry> = defaultAndroidCatalog(),
    val serverStatus: ServerStatus = ServerStatus(),
    val touchControls: TouchControlConfig = TouchControlConfig(),
    val mobileConfig: MobileRuntimeConfig = MobileRuntimeConfig(),
    val deviceCapabilities: DeviceCapabilities? = null,
    val activeSheet: SheetRoute = SheetRoute.NONE,
    val statusNotice: String? = null,
    val errorMessage: String? = null,
) {
    val activeAccount: AccountSummary?
        get() = accounts.firstOrNull { it.accountId == activeAccountId }

    val engineReadiness: EngineReadiness
        get() = when (profile.engine) {
            EngineKind.NATIVE -> EngineReadiness.M2_HORIZON_ANDROID_PENDING
            EngineKind.CLASSIC -> EngineReadiness.M3_CLASSIC_ANDROID_JVM_PENDING
        }
}

fun defaultAndroidCatalog(): List<VersionEntry> = listOf(
    VersionEntry("26.4.1", EngineKind.NATIVE, "release"),
    VersionEntry("1.21.11", EngineKind.NATIVE, "release"),
    VersionEntry("1.21.11", EngineKind.CLASSIC, "release"),
    VersionEntry("1.21.5", EngineKind.CLASSIC, "release"),
    VersionEntry("1.21.4", EngineKind.CLASSIC, "release", securityBlockedOnline = true),
)

private val OFFLINE_NAME_REGEX = Regex("^[A-Za-z0-9_]{3,16}$")

fun validateOfflineName(raw: String): String? {
    val trimmed = raw.trim()
    return if (OFFLINE_NAME_REGEX.matches(trimmed)) trimmed else null
}
