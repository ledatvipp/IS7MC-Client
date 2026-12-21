package net.is7mc.ldclient.ui

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import net.is7mc.ldclient.core.AppLanguage
import net.is7mc.ldclient.core.LauncherRepository
import net.is7mc.ldclient.core.LauncherUiState
import net.is7mc.ldclient.core.MobileRuntimeConfig
import net.is7mc.ldclient.core.ProfileState
import net.is7mc.ldclient.core.SheetRoute
import net.is7mc.ldclient.core.TouchControlConfig
import net.is7mc.ldclient.platform.CrashReporter
import net.is7mc.ldclient.platform.GameFileManager

class LauncherViewModel(application: Application) : AndroidViewModel(application) {
    private val repository = LauncherRepository(application)
    private val _uiState = MutableStateFlow(LauncherUiState())
    val uiState: StateFlow<LauncherUiState> = _uiState.asStateFlow()

    init {
        CrashReporter.install(application)
        viewModelScope.launch {
            _uiState.value = repository.loadInitialState()
        }
    }

    fun openSheet(route: SheetRoute) {
        _uiState.update { it.copy(activeSheet = route, errorMessage = null, statusNotice = null) }
    }

    fun closeSheet() {
        _uiState.update { it.copy(activeSheet = SheetRoute.NONE, errorMessage = null) }
    }

    fun dismissNotice() {
        _uiState.update { it.copy(statusNotice = null, errorMessage = null) }
    }

    fun onPlayClicked() {
        val current = _uiState.value
        if (current.activeAccount == null) {
            _uiState.update {
                it.copy(
                    activeSheet = SheetRoute.ACCOUNT,
                    statusNotice = if (it.language == AppLanguage.VI) {
                        "Vui lòng chọn tài khoản trước khi vào game."
                    } else {
                        "Please select an account before launching."
                    },
                )
            }
            return
        }
        val readinessMsg = when (current.engineReadiness) {
            net.is7mc.ldclient.core.EngineReadiness.M2_HORIZON_ANDROID_PENDING ->
                if (current.language == AppLanguage.VI) {
                    "IS7 Horizon ARM64 đang ở giai đoạn M2 (cần cross-compile Vulkan engine + kiểm thử thiết bị thật)."
                } else {
                    "IS7 Horizon ARM64 is gated on M2 (Vulkan engine cross-compile & real-device QA)."
                }
            net.is7mc.ldclient.core.EngineReadiness.M3_CLASSIC_ANDROID_JVM_PENDING ->
                if (current.language == AppLanguage.VI) {
                    "Classic Android đang ở giai đoạn M3 (cần tích hợp Java ARM64 runtime bridge)."
                } else {
                    "Classic Android is gated on M3 (Java ARM64 runtime bridge integration)."
                }
        }
        _uiState.update { it.copy(statusNotice = readinessMsg) }
    }

    fun createOfflineAccount(rawName: String) {
        viewModelScope.launch {
            val res = repository.createOfflineAccount(_uiState.value, rawName)
            res.onSuccess { updated ->
                _uiState.value = updated.copy(errorMessage = null)
            }.onFailure { err ->
                _uiState.update { it.copy(errorMessage = err.message ?: "Không thể tạo tài khoản.") }
            }
        }
    }

    fun selectAccount(accountId: String) {
        viewModelScope.launch {
            _uiState.value = repository.selectAccount(_uiState.value, accountId)
        }
    }

    fun saveProfile(nextProfile: ProfileState) {
        viewModelScope.launch {
            _uiState.value = repository.saveProfile(_uiState.value, nextProfile)
        }
    }

    fun setLanguage(language: AppLanguage) {
        viewModelScope.launch {
            _uiState.value = repository.setLanguage(_uiState.value, language)
        }
    }

    fun saveTouchControls(config: TouchControlConfig) {
        viewModelScope.launch {
            _uiState.value = repository.saveTouchControls(_uiState.value, config)
        }
    }

    fun saveMobileConfig(config: MobileRuntimeConfig) {
        viewModelScope.launch {
            _uiState.value = repository.saveMobileConfig(_uiState.value, config)
        }
    }

    suspend fun exportTouchLayoutJsonString(): String = repository.loadTouchLayoutJson()

    fun importTouchLayoutJson(uri: Uri) {
        viewModelScope.launch {
            val raw = runCatching {
                getApplication<Application>().contentResolver
                    .openInputStream(uri)?.bufferedReader()?.use { it.readText() }
            }.getOrNull()
            if (raw.isNullOrBlank()) {
                _uiState.update {
                    it.copy(
                        errorMessage = if (it.language == AppLanguage.VI) {
                            "Không thể đọc file bố cục JSON."
                        } else {
                            "Unable to read layout JSON file."
                        },
                    )
                }
                return@launch
            }
            val result = repository.importTouchLayoutJson(raw)
            result.onSuccess { layout ->
                _uiState.update {
                    it.copy(
                        statusNotice = if (it.language == AppLanguage.VI) {
                            "Đã nhập bố cục HUD: ${layout.preset.labelVi}"
                        } else {
                            "Imported HUD layout: ${layout.preset.labelEn}"
                        },
                        errorMessage = null,
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(errorMessage = err.message ?: "File JSON bố cục không hợp lệ.")
                }
            }
        }
    }

    fun importResourcePack(uri: Uri) {
        viewModelScope.launch {
            val fileName = "pack-${System.currentTimeMillis()}.zip"
            val result = GameFileManager.importResourcePackZip(getApplication(), uri, fileName)
            result.onSuccess { file ->
                _uiState.update {
                    it.copy(
                        statusNotice = if (it.language == AppLanguage.VI) {
                            "Đã kiểm tra an toàn & nhập Resource Pack: ${file.name}"
                        } else {
                            "Verified & imported Resource Pack: ${file.name}"
                        },
                        errorMessage = null,
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(errorMessage = err.message ?: "Không thể nhập Resource Pack.")
                }
            }
        }
    }
}
