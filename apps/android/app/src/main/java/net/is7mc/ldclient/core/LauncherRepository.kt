package net.is7mc.ldclient.core

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.platform.DeviceProbe
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.UUID

/**
 * Single data boundary for the Android shell. All JNI and file I/O execute on [Dispatchers.IO].
 * Uses `CoreBridge` (Rust `LauncherOrchestrator`) when `libis7mc_android_jni.so` is packaged, and
 * persists shell state atomically in app-private storage (`filesDir`) otherwise.
 */
class LauncherRepository(context: Context) {
    private val appContext = context.applicationContext
    private val coreDataDir = File(appContext.filesDir, "is7mc-core")
    private val fallbackFile = File(appContext.filesDir, "android-shell-state.json")

    suspend fun loadInitialState(): LauncherUiState = withContext(Dispatchers.IO) {
        val deviceCaps = DeviceProbe.inspect(appContext)
        val bridgeState = CoreBridge.ensureLoaded()
        if (bridgeState is CoreBridge.BridgeAvailability.Loaded) {
            coreDataDir.mkdirs()
            val initReq = JSONObject()
                .put("command", "init")
                .put("data_dir", coreDataDir.absolutePath)
                .toString()
            val initResp = JSONObject(CoreBridge.dispatchJson(initReq))
            if (initResp.optBoolean("ok", false)) {
                val snap = fetchCoreSnapshot()
                if (snap != null) {
                    return@withContext snap.copy(
                        initialized = true,
                        bridge = bridgeState,
                        touchControls = loadTouchControls(),
                        mobileConfig = loadMobileConfig(),
                        deviceCapabilities = deviceCaps,
                    )
                }
            }
        }
        loadFallbackState(bridgeState).copy(deviceCapabilities = deviceCaps)
    }

    suspend fun createOfflineAccount(current: LauncherUiState, rawName: String): Result<LauncherUiState> =
        withContext(Dispatchers.IO) {
            val valid = validateOfflineName(rawName)
                ?: return@withContext Result.failure(
                    IllegalArgumentException("Tên Offline phải dài 3–16 ký tự (chữ, số, dấu gạch dưới)."),
                )

            if (current.bridge is CoreBridge.BridgeAvailability.Loaded) {
                val req = JSONObject()
                    .put("command", "create_offline_profile")
                    .put("name", valid)
                    .toString()
                val resp = JSONObject(CoreBridge.dispatchJson(req))
                if (!resp.optBoolean("ok", false)) {
                    val key = resp.optJSONObject("error")?.optString("message_key") ?: "error.unknown"
                    return@withContext Result.failure(IllegalStateException(key))
                }
                val createdId = resp.getJSONObject("data").getString("account_id")
                CoreBridge.dispatchJson(
                    JSONObject()
                        .put("command", "select_account")
                        .put("account_id", createdId)
                        .toString(),
                )
                fetchCoreSnapshot()?.let { snap ->
                    return@withContext Result.success(current.withCore(snap))
                }
            }

            val acct = AccountSummary(
                accountId = UUID.randomUUID().toString(),
                kind = AccountKind.OFFLINE,
                displayName = valid,
            )
            val next = current.copy(
                accounts = current.accounts + acct,
                activeAccountId = acct.accountId,
                errorMessage = null,
            )
            saveFallbackState(next)
            Result.success(next)
        }

    suspend fun selectAccount(current: LauncherUiState, accountId: String): LauncherUiState =
        withContext(Dispatchers.IO) {
            if (current.bridge is CoreBridge.BridgeAvailability.Loaded) {
                val req = JSONObject()
                    .put("command", "select_account")
                    .put("account_id", accountId)
                    .toString()
                CoreBridge.dispatchJson(req)
                fetchCoreSnapshot()?.let { snap ->
                    return@withContext current.withCore(snap)
                }
            }
            val next = current.copy(activeAccountId = accountId, errorMessage = null)
            saveFallbackState(next)
            next
        }

    /** Live ping of the IS7MC server through the Rust core; null when the core is not packaged. */
    suspend fun serverStatus(): ServerStatus? = withContext(Dispatchers.IO) {
        if (!CoreBridge.isLoaded()) return@withContext null
        runCatching {
            val resp = JSONObject(
                CoreBridge.dispatchJson(JSONObject().put("command", "get_server_status").toString()),
            )
            val data = resp.optJSONObject("data")
            if (!resp.optBoolean("ok", false) || data == null) return@runCatching null
            ServerStatus(
                online = data.optString("state") == "online",
                playersOnline = if (data.isNull("players_online")) null else data.optInt("players_online"),
                latencyMs = if (data.isNull("latency_ms")) null else data.optInt("latency_ms"),
                checked = data.optString("state") != "unknown",
            )
        }.getOrNull()
    }

    suspend fun removeAccount(current: LauncherUiState, accountId: String): LauncherUiState =
        withContext(Dispatchers.IO) {
            if (current.bridge is CoreBridge.BridgeAvailability.Loaded) {
                val req = JSONObject()
                    .put("command", "remove_account")
                    .put("account_id", accountId)
                    .put("confirm", true)
                    .toString()
                val removed = JSONObject(CoreBridge.dispatchJson(req)).optBoolean("ok", false)
                val snap = fetchCoreSnapshot()
                if (removed && snap != null) return@withContext current.withCore(snap)
                return@withContext current.copy(
                    errorMessage = if (current.language == AppLanguage.VI) {
                        "Không xóa được tài khoản."
                    } else {
                        "Could not remove the account."
                    },
                )
            }
            val next = current.copy(
                accounts = current.accounts.filterNot { it.accountId == accountId },
                activeAccountId = current.activeAccountId.takeIf { it != accountId },
                errorMessage = null,
            )
            saveFallbackState(next)
            next
        }

    suspend fun saveProfile(current: LauncherUiState, nextProfile: ProfileState): LauncherUiState =
        withContext(Dispatchers.IO) {
            if (current.bridge is CoreBridge.BridgeAvailability.Loaded) {
                val patch = JSONObject()
                    .put("engine", nextProfile.engine.wireName)
                    .put("target_version", nextProfile.targetVersion)
                    .put("flavor", nextProfile.flavor.wireName)
                    .put("render_distance", nextProfile.renderDistance)
                    .put("max_fps", nextProfile.maxFps)
                    .put("pvp_preset", nextProfile.pvpPreset.wireName)
                val req = JSONObject()
                    .put("command", "save_profile")
                    .put("profile_id", nextProfile.profileId)
                    .put("expected_generation", current.generation)
                    .put("patch", patch)
                    .toString()
                val saved = JSONObject(CoreBridge.dispatchJson(req)).optBoolean("ok", false)
                fetchCoreSnapshot()?.let { snap ->
                    val notice = when {
                        saved -> null
                        current.language == AppLanguage.VI -> "Không lưu được lựa chọn phiên bản."
                        else -> "Could not save the version choice."
                    }
                    return@withContext current.withCore(snap)
                        .copy(activeSheet = SheetRoute.NONE, statusNotice = notice)
                }
            }
            val next = current.copy(
                profile = nextProfile,
                generation = current.generation + 1,
                activeSheet = SheetRoute.NONE,
            )
            saveFallbackState(next)
            next
        }

    suspend fun setLanguage(current: LauncherUiState, language: AppLanguage): LauncherUiState =
        withContext(Dispatchers.IO) {
            if (current.bridge is CoreBridge.BridgeAvailability.Loaded) {
                CoreBridge.dispatchJson(
                    JSONObject()
                        .put("command", "set_language")
                        .put("language", language.code)
                        .toString(),
                )
            }
            val next = current.copy(language = language)
            saveFallbackState(next)
            next
        }

    suspend fun saveTouchControls(current: LauncherUiState, config: TouchControlConfig): LauncherUiState =
        withContext(Dispatchers.IO) {
            val next = current.copy(touchControls = config)
            saveFallbackState(next)
            next
        }

    suspend fun saveMobileConfig(current: LauncherUiState, config: MobileRuntimeConfig): LauncherUiState =
        withContext(Dispatchers.IO) {
            var safe = config.clamped()
            if (current.bridge is CoreBridge.BridgeAvailability.Loaded) {
                runCatching {
                    val req = JSONObject()
                        .put("command", "save_android_mobile_config")
                        .put("config", safe.toJsonObject())
                        .toString()
                    val resp = JSONObject(CoreBridge.dispatchJson(req))
                    val data = resp.optJSONObject("data")
                    if (resp.optBoolean("ok", false) && data != null) {
                        safe = MobileRuntimeConfig.fromJsonObject(data)
                    }
                }
            }
            val next = current.copy(mobileConfig = safe)
            saveFallbackState(next)
            next
        }

    suspend fun loadTouchLayoutJson(): String = withContext(Dispatchers.IO) {
        if (CoreBridge.isLoaded()) {
            runCatching {
                val resp = JSONObject(
                    CoreBridge.dispatchJson(JSONObject().put("command", "get_touch_layout").toString()),
                )
                val data = resp.optJSONObject("data")
                if (resp.optBoolean("ok", false) && data != null) {
                    return@withContext net.is7mc.ldclient.engine.TouchLayout.fromJsonObject(data).toPrettyJsonString()
                }
            }
        }
        val layoutFile = File(appContext.filesDir, "android-touch-layout.json")
        if (layoutFile.isFile) {
            net.is7mc.ldclient.engine.TouchLayout.fromJsonString(layoutFile.readText()).toPrettyJsonString()
        } else {
            net.is7mc.ldclient.engine.defaultTouchLayout(
                net.is7mc.ldclient.engine.TouchLayoutPreset.TORCH_DPAD,
            ).toPrettyJsonString()
        }
    }

    suspend fun importTouchLayoutJson(raw: String): Result<net.is7mc.ldclient.engine.TouchLayout> =
        withContext(Dispatchers.IO) {
            runCatching {
                val obj = JSONObject(raw)
                val parsed = net.is7mc.ldclient.engine.TouchLayout.fromJsonObject(obj).clamped()
                if (CoreBridge.isLoaded()) {
                    CoreBridge.dispatchJson(
                        JSONObject()
                            .put("command", "save_touch_layout")
                            .put("layout", parsed.toJsonObject())
                            .toString(),
                    )
                }
                val target = File(appContext.filesDir, "android-touch-layout.json")
                val tmp = File(appContext.filesDir, "android-touch-layout.json.tmp")
                tmp.writeText(parsed.toPrettyJsonString())
                if (!tmp.renameTo(target)) {
                    tmp.copyTo(target, overwrite = true)
                    tmp.delete()
                }
                parsed
            }
        }

    private fun LauncherUiState.withCore(snap: LauncherUiState): LauncherUiState = copy(
        generation = snap.generation,
        language = snap.language,
        profile = snap.profile,
        accounts = snap.accounts,
        activeAccountId = snap.activeAccountId,
        errorMessage = null,
    )

    private fun fetchCoreSnapshot(): LauncherUiState? {
        return try {
            val raw = CoreBridge.dispatchJson(JSONObject().put("command", "get_snapshot").toString())
            val resp = JSONObject(raw)
            if (!resp.optBoolean("ok", false)) return null
            val data = resp.getJSONObject("data")
            val settings = data.getJSONObject("settings")
            val profilesArr = data.optJSONArray("profiles") ?: JSONArray()
            val profileObj = if (profilesArr.length() > 0) profilesArr.getJSONObject(0) else null
            val accountsArr = data.optJSONArray("accounts") ?: JSONArray()
            val accounts = buildList {
                for (i in 0 until accountsArr.length()) {
                    val obj = accountsArr.getJSONObject(i)
                    add(
                        AccountSummary(
                            accountId = obj.getString("account_id"),
                            kind = if (obj.optString("kind") == "microsoft") AccountKind.MICROSOFT else AccountKind.OFFLINE,
                            displayName = obj.getString("display_name"),
                        ),
                    )
                }
            }
            val profile = if (profileObj != null) {
                ProfileState(
                    profileId = profileObj.getString("profile_id"),
                    engine = if (profileObj.optString("engine") == "native") EngineKind.NATIVE else EngineKind.CLASSIC,
                    targetVersion = profileObj.optString("target_version", "1.21.11"),
                    flavor = if (profileObj.optString("flavor") == "vanilla") ClassicFlavor.VANILLA else ClassicFlavor.OPTIMIZED_FABRIC,
                    renderDistance = profileObj.optInt("render_distance", 8),
                    maxFps = profileObj.optInt("max_fps", 60),
                    pvpPreset = PvpPresetId.fromWire(profileObj.optString("pvp_preset", "fps-boost")),
                )
            } else {
                ProfileState(profileId = "default-android")
            }
            LauncherUiState(
                initialized = true,
                generation = data.optLong("generation", 1L),
                language = if (settings.optString("language") == "en") AppLanguage.EN else AppLanguage.VI,
                profile = profile,
                accounts = accounts,
                activeAccountId = settings.optString("active_account_id").takeIf { it.isNotBlank() && it != "null" },
            )
        } catch (_: Exception) {
            null
        }
    }

    private fun loadMobileConfig(): MobileRuntimeConfig {
        if (CoreBridge.isLoaded()) {
            try {
                val resp = JSONObject(
                    CoreBridge.dispatchJson(
                        JSONObject().put("command", "get_android_mobile_config").toString(),
                    ),
                )
                val data = resp.optJSONObject("data")
                if (resp.optBoolean("ok", false) && data != null) {
                    return MobileRuntimeConfig.fromJsonObject(data)
                }
            } catch (_: Exception) {
                // Fall through to app-private fallback file.
            }
        }
        return try {
            if (!fallbackFile.exists()) return MobileRuntimeConfig()
            val obj = JSONObject(fallbackFile.readText())
            val mc = obj.optJSONObject("mobileConfig") ?: return MobileRuntimeConfig()
            MobileRuntimeConfig.fromJsonObject(mc)
        } catch (_: Exception) {
            MobileRuntimeConfig()
        }
    }

    private fun loadTouchControls(): TouchControlConfig {
        return try {
            if (!fallbackFile.exists()) return TouchControlConfig()
            val obj = JSONObject(fallbackFile.readText())
            val tc = obj.optJSONObject("touchControls") ?: return TouchControlConfig()
            TouchControlConfig(
                buttonScale = tc.optDouble("buttonScale", 1.0).toFloat().coerceIn(0.75f, 1.4f),
                hudOpacity = tc.optDouble("hudOpacity", 0.72).toFloat().coerceIn(0.3f, 1.0f),
                leftHanded = tc.optBoolean("leftHanded", false),
            )
        } catch (_: Exception) {
            TouchControlConfig()
        }
    }

    private fun loadFallbackState(bridgeState: CoreBridge.BridgeAvailability): LauncherUiState {
        return try {
            if (!fallbackFile.exists()) {
                return LauncherUiState(initialized = true, bridge = bridgeState)
            }
            val obj = JSONObject(fallbackFile.readText())
            val pObj = obj.optJSONObject("profile")
            val tcObj = obj.optJSONObject("touchControls")
            val acctArr = obj.optJSONArray("accounts") ?: JSONArray()
            val accounts = buildList {
                for (i in 0 until acctArr.length()) {
                    val a = acctArr.getJSONObject(i)
                    add(
                        AccountSummary(
                            accountId = a.getString("accountId"),
                            kind = if (a.optString("kind") == "microsoft") AccountKind.MICROSOFT else AccountKind.OFFLINE,
                            displayName = a.getString("displayName"),
                        ),
                    )
                }
            }
            LauncherUiState(
                initialized = true,
                generation = obj.optLong("generation", 1L),
                language = if (obj.optString("language") == "en") AppLanguage.EN else AppLanguage.VI,
                bridge = bridgeState,
                profile = if (pObj != null) {
                    ProfileState(
                        profileId = pObj.optString("profileId", "default-android"),
                        engine = if (pObj.optString("engine") == "native") EngineKind.NATIVE else EngineKind.CLASSIC,
                        targetVersion = pObj.optString("targetVersion", "1.21.11"),
                        flavor = if (pObj.optString("flavor") == "vanilla") ClassicFlavor.VANILLA else ClassicFlavor.OPTIMIZED_FABRIC,
                        renderDistance = pObj.optInt("renderDistance", 8).coerceIn(2, 24),
                        maxFps = pObj.optInt("maxFps", 60).coerceIn(30, 144),
                        pvpPreset = PvpPresetId.fromWire(pObj.optString("pvpPreset", "fps-boost")),
                    )
                } else {
                    ProfileState(profileId = "default-android")
                },
                accounts = accounts,
                activeAccountId = obj.optString("activeAccountId").takeIf { it.isNotBlank() && it != "null" },
                touchControls = if (tcObj != null) {
                    TouchControlConfig(
                        buttonScale = tcObj.optDouble("buttonScale", 1.0).toFloat().coerceIn(0.75f, 1.4f),
                        hudOpacity = tcObj.optDouble("hudOpacity", 0.72).toFloat().coerceIn(0.3f, 1.0f),
                        leftHanded = tcObj.optBoolean("leftHanded", false),
                    )
                } else {
                    TouchControlConfig()
                },
                mobileConfig = obj.optJSONObject("mobileConfig")?.let {
                    MobileRuntimeConfig.fromJsonObject(it)
                } ?: MobileRuntimeConfig(),
            )
        } catch (_: Exception) {
            LauncherUiState(initialized = true, bridge = bridgeState)
        }
    }

    private fun saveFallbackState(state: LauncherUiState) {
        try {
            appContext.filesDir.mkdirs()
            val acctArr = JSONArray().apply {
                state.accounts.forEach { a ->
                    put(
                        JSONObject()
                            .put("accountId", a.accountId)
                            .put("kind", a.kind.wireName)
                            .put("displayName", a.displayName),
                    )
                }
            }
            val root = JSONObject()
                .put("generation", state.generation)
                .put("language", state.language.code)
                .put("activeAccountId", state.activeAccountId ?: JSONObject.NULL)
                .put("accounts", acctArr)
                .put(
                    "profile",
                    JSONObject()
                        .put("profileId", state.profile.profileId)
                        .put("engine", state.profile.engine.wireName)
                        .put("targetVersion", state.profile.targetVersion)
                        .put("flavor", state.profile.flavor.wireName)
                        .put("renderDistance", state.profile.renderDistance)
                        .put("maxFps", state.profile.maxFps)
                        .put("pvpPreset", state.profile.pvpPreset.wireName),
                )
                .put(
                    "touchControls",
                    JSONObject()
                        .put("buttonScale", state.touchControls.buttonScale.toDouble())
                        .put("hudOpacity", state.touchControls.hudOpacity.toDouble())
                        .put("leftHanded", state.touchControls.leftHanded),
                )
                .put("mobileConfig", state.mobileConfig.toJsonObject())
            val tmp = File(appContext.filesDir, "${fallbackFile.name}.tmp")
            tmp.writeText(root.toString())
            if (!tmp.renameTo(fallbackFile)) {
                tmp.copyTo(fallbackFile, overwrite = true)
                tmp.delete()
            }
        } catch (_: Exception) {
            // Keep shell resilient; never crash on transient storage pressure.
        }
    }
}
