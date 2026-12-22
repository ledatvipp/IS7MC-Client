package net.is7mc.ldclient.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.Is7mcBg
import net.is7mc.ldclient.Is7mcBorder
import net.is7mc.ldclient.Is7mcCyan
import net.is7mc.ldclient.Is7mcElevated
import net.is7mc.ldclient.Is7mcGold
import net.is7mc.ldclient.Is7mcOrange
import net.is7mc.ldclient.Is7mcSecondary
import net.is7mc.ldclient.Is7mcSuccess
import net.is7mc.ldclient.Is7mcSurface
import net.is7mc.ldclient.Is7mcText
import net.is7mc.ldclient.core.AppLanguage
import net.is7mc.ldclient.core.ClassicFlavor
import net.is7mc.ldclient.core.EngineKind
import net.is7mc.ldclient.core.LauncherUiState
import net.is7mc.ldclient.core.MobileRuntimeConfig
import net.is7mc.ldclient.core.ProfileState
import net.is7mc.ldclient.core.SheetRoute
import net.is7mc.ldclient.core.TouchControlConfig

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeScreen(
    state: LauncherUiState,
    onPlayClick: () -> Unit,
    onOpenSheet: (SheetRoute) -> Unit,
    onCloseSheet: () -> Unit,
    onDismissNotice: () -> Unit,
    onSaveProfile: (ProfileState) -> Unit,
    onCreateOfflineAccount: (String) -> Unit,
    onSelectAccount: (String) -> Unit,
    onSetLanguage: (AppLanguage) -> Unit,
    onSaveTouchControls: (TouchControlConfig) -> Unit,
    onSaveMobileConfig: (MobileRuntimeConfig) -> Unit,
    onOpenHudEditor: () -> Unit,
    onImportTouchLayout: () -> Unit,
    onExportTouchLayout: () -> Unit,
    onImportResourcePack: () -> Unit,
    onShareDiagnostics: () -> Unit,
    onOpenExternal: (String) -> Unit,
) {
    val isVi = state.language == AppLanguage.VI
    val activeAccount = state.activeAccount
    val engineSummary = when (state.profile.engine) {
        EngineKind.NATIVE -> "IS7 Horizon · ${state.profile.targetVersion}"
        EngineKind.CLASSIC -> {
            val flv = if (state.profile.flavor == ClassicFlavor.OPTIMIZED_FABRIC) "Fabric" else "Vanilla"
            "Classic $flv · ${state.profile.targetVersion}"
        }
    }
    val presetSummary = if (isVi) state.profile.pvpPreset.labelVi else state.profile.pvpPreset.labelEn

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Brush.verticalGradient(listOf(Is7mcBg, Is7mcSurface, Is7mcBg)))
            .safeDrawingPadding()
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        // Top bar + Dynamic Island account pill
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column {
                Text(
                    text = "IS7MC",
                    color = Is7mcGold,
                    fontWeight = FontWeight.Black,
                    fontSize = 18.sp,
                    letterSpacing = 1.2.sp,
                )
                Text(
                    text = "v0.10.1 · ARM64",
                    color = Is7mcSecondary,
                    fontSize = 10.sp,
                )
            }

            Surface(
                onClick = { onOpenSheet(SheetRoute.ACCOUNT) },
                shape = RoundedCornerShape(999.dp),
                color = Is7mcElevated,
                border = BorderStroke(1.dp, if (activeAccount != null) Is7mcBorder else Is7mcOrange.copy(alpha = 0.6f)),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .background(
                                if (activeAccount != null) Is7mcSuccess else Is7mcOrange,
                                CircleShape,
                            ),
                    )
                    Text(
                        text = activeAccount?.displayName ?: if (isVi) "Chọn tài khoản" else "Sign in",
                        color = Is7mcText,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }

        // Hero block
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                text = "IS7MC NETWORK // ANDROID",
                color = Is7mcCyan,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 1.4.sp,
            )
            Text(
                text = "IS7MC\nLAUNCHER",
                color = Is7mcGold,
                fontSize = 42.sp,
                lineHeight = 40.sp,
                fontWeight = FontWeight.Black,
                fontStyle = FontStyle.Italic,
            )
            Text(
                text = if (state.serverStatus.checked && state.serverStatus.online) {
                    "is7mc.net · ${state.serverStatus.latencyMs ?: "--"}ms"
                } else {
                    "is7mc.net · SkyBlock · Survival · Tu Tiên · BoxPvP"
                },
                color = Is7mcSecondary,
                fontSize = 13.sp,
            )

            // Honest status strip (no fake launch states)
            Surface(
                shape = RoundedCornerShape(12.dp),
                color = Is7mcElevated,
                border = BorderStroke(1.dp, Is7mcBorder),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = when (state.bridge) {
                            is CoreBridge.BridgeAvailability.Loaded ->
                                if (isVi) "Rust Core JNI: Đã kết nối" else "Rust Core JNI: Ready"
                            is CoreBridge.BridgeAvailability.Unavailable ->
                                if (isVi) "Shell Ready · Chờ SDK/NDK" else "Shell Ready · SDK/NDK pending"
                        },
                        color = if (state.bridge is CoreBridge.BridgeAvailability.Loaded) Is7mcSuccess else Is7mcGold,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                    )
                    Text(
                        text = if (state.profile.engine == EngineKind.NATIVE) "M2" else "M3",
                        color = Is7mcSecondary,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }

            state.statusNotice?.let { notice ->
                Surface(
                    onClick = onDismissNotice,
                    shape = RoundedCornerShape(10.dp),
                    color = Is7mcOrange.copy(alpha = 0.14f),
                    border = BorderStroke(1.dp, Is7mcOrange.copy(alpha = 0.5f)),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = notice,
                        color = Is7mcText,
                        fontSize = 12.sp,
                        modifier = Modifier.padding(12.dp),
                    )
                }
            }
        }

        // Bottom 3-action thumb dock (>= 48dp touch targets)
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Surface(
                onClick = { onOpenSheet(SheetRoute.VERSION) },
                shape = RoundedCornerShape(12.dp),
                color = Is7mcSurface,
                border = BorderStroke(1.dp, Is7mcBorder),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column {
                        Text(
                            text = engineSummary,
                            color = Is7mcText,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Text(
                            text = "Preset: $presetSummary · 100% Anti-Cheat Safe",
                            color = Is7mcSecondary,
                            fontSize = 11.sp,
                        )
                    }
                    Text(
                        text = if (isVi) "ĐỔI" else "EDIT",
                        color = Is7mcGold,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }

            Button(
                onClick = onPlayClick,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp),
                shape = RoundedCornerShape(14.dp),
                colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
            ) {
                Text(
                    text = if (isVi) "▶  CHƠI NGAY" else "▶  PLAY NOW",
                    color = Is7mcBg,
                    fontWeight = FontWeight.Black,
                    fontSize = 18.sp,
                    letterSpacing = 0.6.sp,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedButton(
                    onClick = { onOpenSheet(SheetRoute.VERSION) },
                    modifier = Modifier
                        .weight(1f)
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                    border = BorderStroke(1.dp, Is7mcBorder),
                ) {
                    Text(if (isVi) "Phiên bản" else "Version", color = Is7mcText)
                }
                OutlinedButton(
                    onClick = { onOpenSheet(SheetRoute.SETTINGS) },
                    modifier = Modifier
                        .weight(1f)
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                    border = BorderStroke(1.dp, Is7mcBorder),
                ) {
                    Text(if (isVi) "Cài đặt" else "Settings", color = Is7mcText)
                }
            }
            Spacer(modifier = Modifier.height(2.dp))
        }
    }

    if (state.activeSheet != SheetRoute.NONE) {
        ModalBottomSheet(
            onDismissRequest = onCloseSheet,
            containerColor = Is7mcSurface,
        ) {
            when (state.activeSheet) {
                SheetRoute.VERSION -> VersionSheet(
                    language = state.language,
                    profile = state.profile,
                    versions = state.versions,
                    onApply = onSaveProfile,
                )
                SheetRoute.ACCOUNT -> AccountSheet(
                    language = state.language,
                    accounts = state.accounts,
                    activeAccountId = state.activeAccountId,
                    errorMessage = state.errorMessage,
                    onCreateOffline = onCreateOfflineAccount,
                    onSelectAccount = onSelectAccount,
                    onClose = onCloseSheet,
                )
                SheetRoute.SETTINGS -> SettingsSheet(
                    state = state,
                    onSaveProfile = onSaveProfile,
                    onSetLanguage = onSetLanguage,
                    onSaveTouchControls = onSaveTouchControls,
                    onSaveMobileConfig = onSaveMobileConfig,
                    onOpenHudEditor = onOpenHudEditor,
                    onImportTouchLayout = onImportTouchLayout,
                    onExportTouchLayout = onExportTouchLayout,
                    onImportResourcePack = onImportResourcePack,
                    onShareDiagnostics = onShareDiagnostics,
                    onOpenExternal = onOpenExternal,
                    onClose = onCloseSheet,
                )
                SheetRoute.NONE -> Unit
            }
        }
    }
}
