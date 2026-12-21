package net.is7mc.ldclient.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.Is7mcBg
import net.is7mc.ldclient.Is7mcBorder
import net.is7mc.ldclient.Is7mcGold
import net.is7mc.ldclient.Is7mcOrange
import net.is7mc.ldclient.Is7mcSecondary
import net.is7mc.ldclient.Is7mcSuccess
import net.is7mc.ldclient.Is7mcText
import net.is7mc.ldclient.core.AppLanguage
import net.is7mc.ldclient.core.LauncherUiState
import net.is7mc.ldclient.core.ProfileState
import net.is7mc.ldclient.core.TouchControlConfig
import kotlin.math.roundToInt

private enum class SettingsTab { GENERAL, TOUCH, SYSTEM }

@Composable
fun SettingsSheet(
    state: LauncherUiState,
    onSaveProfile: (ProfileState) -> Unit,
    onSetLanguage: (AppLanguage) -> Unit,
    onSaveTouchControls: (TouchControlConfig) -> Unit,
    onClose: () -> Unit,
) {
    val isVi = state.language == AppLanguage.VI
    var activeTab by remember { mutableStateOf(SettingsTab.GENERAL) }
    var renderDist by remember(state.profile) { mutableFloatStateOf(state.profile.renderDistance.toFloat()) }
    var maxFps by remember(state.profile) { mutableFloatStateOf(state.profile.maxFps.toFloat()) }
    var btnScale by remember(state.touchControls) { mutableFloatStateOf(state.touchControls.buttonScale) }
    var hudOpacity by remember(state.touchControls) { mutableFloatStateOf(state.touchControls.hudOpacity) }
    var leftHanded by remember(state.touchControls) { mutableStateOf(state.touchControls.leftHanded) }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 8.dp)
            .navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = if (isVi) "Cài đặt" else "Settings",
            color = Is7mcText,
            fontWeight = FontWeight.Bold,
            fontSize = 18.sp,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            FilterChip(
                selected = activeTab == SettingsTab.GENERAL,
                onClick = { activeTab = SettingsTab.GENERAL },
                label = { Text(if (isVi) "Chung" else "General") },
                modifier = Modifier.weight(1f),
            )
            FilterChip(
                selected = activeTab == SettingsTab.TOUCH,
                onClick = { activeTab = SettingsTab.TOUCH },
                label = { Text(if (isVi) "Cảm ứng" else "Touch") },
                modifier = Modifier.weight(1f),
            )
            FilterChip(
                selected = activeTab == SettingsTab.SYSTEM,
                onClick = { activeTab = SettingsTab.SYSTEM },
                label = { Text(if (isVi) "Hệ thống" else "System") },
                modifier = Modifier.weight(1f),
            )
        }

        when (activeTab) {
            SettingsTab.GENERAL -> {
                Text(
                    text = if (isVi) "Ngôn ngữ" else "Language",
                    color = Is7mcGold,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(
                        selected = state.language == AppLanguage.VI,
                        onClick = { onSetLanguage(AppLanguage.VI) },
                        label = { Text("Tiếng Việt") },
                    )
                    FilterChip(
                        selected = state.language == AppLanguage.EN,
                        onClick = { onSetLanguage(AppLanguage.EN) },
                        label = { Text("English") },
                    )
                }

                Text(
                    text = "${if (isVi) "Tầm nhìn (Chunks)" else "Render Distance"}: ${renderDist.roundToInt()}",
                    color = Is7mcText,
                    fontSize = 13.sp,
                )
                Slider(value = renderDist, onValueChange = { renderDist = it }, valueRange = 2f..20f)

                Text(
                    text = "${if (isVi) "Giới hạn FPS" else "Max FPS"}: ${maxFps.roundToInt()}",
                    color = Is7mcText,
                    fontSize = 13.sp,
                )
                Slider(value = maxFps, onValueChange = { maxFps = it }, valueRange = 30f..144f)

                Button(
                    onClick = {
                        onSaveProfile(
                            state.profile.copy(
                                renderDistance = renderDist.roundToInt(),
                                maxFps = maxFps.roundToInt(),
                            ),
                        )
                    },
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
                ) {
                    Text(if (isVi) "Lưu cấu hình" else "Save settings", color = Is7mcBg, fontWeight = FontWeight.Bold)
                }
            }

            SettingsTab.TOUCH -> {
                Text(
                    text = "${if (isVi) "Kích thước nút" else "Button scale"}: ${(btnScale * 100).roundToInt()}%",
                    color = Is7mcText,
                    fontSize = 13.sp,
                )
                Slider(value = btnScale, onValueChange = { btnScale = it }, valueRange = 0.75f..1.4f)

                Text(
                    text = "${if (isVi) "Độ mờ HUD" else "HUD opacity"}: ${(hudOpacity * 100).roundToInt()}%",
                    color = Is7mcText,
                    fontSize = 13.sp,
                )
                Slider(value = hudOpacity, onValueChange = { hudOpacity = it }, valueRange = 0.3f..1.0f)

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(if (isVi) "Chế độ tay trái" else "Left-handed layout", color = Is7mcText, fontSize = 13.sp)
                    Switch(checked = leftHanded, onCheckedChange = { leftHanded = it })
                }

                Button(
                    onClick = {
                        onSaveTouchControls(TouchControlConfig(btnScale, hudOpacity, leftHanded))
                        onClose()
                    },
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
                ) {
                    Text(if (isVi) "Lưu cảm ứng" else "Save touch controls", color = Is7mcBg, fontWeight = FontWeight.Bold)
                }
            }

            SettingsTab.SYSTEM -> {
                Surface(
                    shape = RoundedCornerShape(12.dp),
                    color = Is7mcBg,
                    border = BorderStroke(1.dp, Is7mcBorder),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(
                        modifier = Modifier.padding(12.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Text(
                            text = when (val b = state.bridge) {
                                is CoreBridge.BridgeAvailability.Loaded ->
                                    "JNI Core: Loaded (schema v${b.schemaVersion})"
                                is CoreBridge.BridgeAvailability.Unavailable ->
                                    "JNI Core: Pending (${b.reason})"
                            },
                            color = if (state.bridge is CoreBridge.BridgeAvailability.Loaded) Is7mcSuccess else Is7mcGold,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Text(
                            text = "Native (M2): ${state.engineReadiness.code}",
                            color = Is7mcSecondary,
                            fontSize = 12.sp,
                        )
                        Text(
                            text = "Target ABI: arm64-v8a · minSdk 26 · targetSdk 36",
                            color = Is7mcSecondary,
                            fontSize = 12.sp,
                        )
                        Text(
                            text = if (isVi) {
                                "Trạng thái: Chưa có bản build APK thực tế trên máy Windows này (thiếu Android SDK/NDK)."
                            } else {
                                "Status: APK build blocked on this host (Android SDK/NDK not installed)."
                            },
                            color = Is7mcSecondary,
                            fontSize = 11.sp,
                        )
                    }
                }
                Button(
                    onClick = onClose,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                ) {
                    Text(if (isVi) "Đóng" else "Close")
                }
            }
        }
    }
}
