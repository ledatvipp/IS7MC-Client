package net.is7mc.ldclient.core

import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.platform.DeviceCapabilities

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
