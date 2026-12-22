package net.is7mc.ldclient

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.getValue
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.repeatOnLifecycle
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import net.is7mc.ldclient.engine.EngineHostActivity
import net.is7mc.ldclient.platform.CrashReporter
import net.is7mc.ldclient.platform.SafeLinks
import net.is7mc.ldclient.ui.LauncherViewModel
import net.is7mc.ldclient.ui.components.HomeScreen

class MainActivity : ComponentActivity() {
    private val vm: LauncherViewModel by viewModels()

    private val pickResourcePack = registerForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            vm.importResourcePack(uri)
        }
    }

    private val importTouchLayout = registerForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            vm.importTouchLayoutJson(uri)
        }
    }

    private val exportTouchLayout = registerForActivityResult(
        ActivityResultContracts.CreateDocument("application/json"),
    ) { uri ->
        if (uri != null) {
            lifecycleScope.launch {
                val json = vm.exportTouchLayoutJsonString()
                runCatching {
                    contentResolver.openOutputStream(uri)?.bufferedWriter()?.use {
                        it.write(json)
                    }
                }
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        lifecycleScope.launch {
            // Only ping while the launcher is on screen.
            repeatOnLifecycle(Lifecycle.State.STARTED) {
                while (true) {
                    vm.refreshServerStatus()
                    delay(30_000)
                }
            }
        }
        setContent {
            val state by vm.uiState.collectAsStateWithLifecycle()
            Is7mcTheme {
                HomeScreen(
                    state = state,
                    onPlayClick = vm::onPlayClicked,
                    onOpenSheet = vm::openSheet,
                    onCloseSheet = vm::closeSheet,
                    onDismissNotice = vm::dismissNotice,
                    onSaveProfile = vm::saveProfile,
                    onCreateOfflineAccount = vm::createOfflineAccount,
                    onSelectAccount = vm::selectAccount,
                    onRemoveAccount = vm::removeAccount,
                    onSetLanguage = vm::setLanguage,
                    onSaveTouchControls = vm::saveTouchControls,
                    onSaveMobileConfig = vm::saveMobileConfig,
                    onOpenHudEditor = {
                        startActivity(EngineHostActivity.createHudEditorIntent(this))
                    },
                    onImportTouchLayout = {
                        importTouchLayout.launch(arrayOf("application/json", "text/plain"))
                    },
                    onExportTouchLayout = {
                        exportTouchLayout.launch("is7mc-touch-layout.json")
                    },
                    onImportResourcePack = {
                        pickResourcePack.launch(arrayOf("application/zip", "application/octet-stream"))
                    },
                    onShareDiagnostics = {
                        val file = CrashReporter.latestReportFile(this)
                            ?: CrashReporter.writeManualDiagnosticsSnapshot(
                                this,
                                buildString {
                                    appendLine("IS7MC Android Diagnostics (v${BuildConfig.VERSION_NAME})")
                                    appendLine("Bridge: ${state.bridge}")
                                    appendLine("Engine: ${state.profile.engine.wireName} ${state.profile.targetVersion}")
                                    val caps = state.deviceCapabilities
                                    if (caps != null) {
                                        appendLine("ABI: ${caps.primaryAbi}")
                                        appendLine("RAM: ${caps.availRamMb}/${caps.totalRamMb} MiB")
                                        appendLine("Graphics: ${caps.vulkanVersionLabel} / ${caps.glesVersionLabel}")
                                    }
                                },
                            )
                        CrashReporter.shareReport(this, file)
                    },
                    onOpenExternal = { url -> SafeLinks.openExternal(this, url) },
                )
            }
        }
    }
}
