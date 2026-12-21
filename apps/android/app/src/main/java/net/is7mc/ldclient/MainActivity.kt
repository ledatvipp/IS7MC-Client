package net.is7mc.ldclient

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import net.is7mc.ldclient.ui.LauncherViewModel
import net.is7mc.ldclient.ui.components.HomeScreen

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val vm: LauncherViewModel = viewModel()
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
                )
            }
        }
    }
}
