package net.is7mc.ldclient

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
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

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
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
                    onSetLanguage = vm::setLanguage,
                    onSaveTouchControls = vm::saveTouchControls,
                    onOpenHudEditor = {
                        startActivity(EngineHostActivity.createHudEditorIntent(this))
                    },
                    onImportResourcePack = {
                        pickResourcePack.launch(arrayOf("application/zip", "application/octet-stream"))
                    },
                    onShareDiagnostics = {
                        val file = CrashReporter.latestReportFile(this)
                            ?: CrashReporter.writeManualDiagnosticsSnapshot(
                                this,
                                buildString {
                                    appendLine("IS7MC Android Diagnostics (v0.9.0)")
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
