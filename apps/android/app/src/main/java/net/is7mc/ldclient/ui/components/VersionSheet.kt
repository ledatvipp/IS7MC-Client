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
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.is7mc.ldclient.Is7mcBg
import net.is7mc.ldclient.Is7mcBorder
import net.is7mc.ldclient.Is7mcError
import net.is7mc.ldclient.Is7mcGold
import net.is7mc.ldclient.Is7mcOrange
import net.is7mc.ldclient.Is7mcSecondary
import net.is7mc.ldclient.Is7mcSuccess
import net.is7mc.ldclient.Is7mcText
import net.is7mc.ldclient.core.AppLanguage
import net.is7mc.ldclient.core.ClassicFlavor
import net.is7mc.ldclient.core.EngineKind
import net.is7mc.ldclient.core.ProfileState
import net.is7mc.ldclient.core.PvpPresetId
import net.is7mc.ldclient.core.VersionEntry

@Composable
fun VersionSheet(
    language: AppLanguage,
    profile: ProfileState,
    versions: List<VersionEntry>,
    onApply: (ProfileState) -> Unit,
) {
    val isVi = language == AppLanguage.VI
    var engine by remember(profile) { mutableStateOf(profile.engine) }
    var flavor by remember(profile) { mutableStateOf(profile.flavor) }
    var targetVersion by remember(profile) { mutableStateOf(profile.targetVersion) }
    var pvpPreset by remember(profile) { mutableStateOf(profile.pvpPreset) }

    val availableVersions = remember(engine, versions) {
        versions.filter { it.engine == engine }
    }
    val selectedEntry = availableVersions.firstOrNull { it.version == targetVersion }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 8.dp)
            .navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = if (isVi) "Chọn Engine & Phiên bản" else "Engine & Version",
            color = Is7mcText,
            fontWeight = FontWeight.Bold,
            fontSize = 18.sp,
        )

        // 01 // Engine
        Text("01 // ENGINE", color = Is7mcGold, fontSize = 11.sp, fontWeight = FontWeight.Bold)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            FilterChip(
                selected = engine == EngineKind.NATIVE,
                onClick = {
                    engine = EngineKind.NATIVE
                    targetVersion = versions.firstOrNull { it.engine == EngineKind.NATIVE }?.version ?: "26.4.1"
                },
                label = { Text("IS7 Horizon (Rust)") },
                modifier = Modifier.weight(1f),
            )
            FilterChip(
                selected = engine == EngineKind.CLASSIC,
                onClick = {
                    engine = EngineKind.CLASSIC
                    targetVersion = versions.firstOrNull { it.engine == EngineKind.CLASSIC }?.version ?: "1.21.11"
                },
                label = { Text("Classic Java") },
                modifier = Modifier.weight(1f),
            )
        }

        // 02 // Loader (Classic only)
        if (engine == EngineKind.CLASSIC) {
            Text("02 // LOADER", color = Is7mcGold, fontSize = 11.sp, fontWeight = FontWeight.Bold)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                FilterChip(
                    selected = flavor == ClassicFlavor.OPTIMIZED_FABRIC,
                    onClick = { flavor = ClassicFlavor.OPTIMIZED_FABRIC },
                    label = { Text(if (isVi) "Fabric tối ưu" else "Fabric Boost") },
                    modifier = Modifier.weight(1f),
                )
                FilterChip(
                    selected = flavor == ClassicFlavor.VANILLA,
                    onClick = { flavor = ClassicFlavor.VANILLA },
                    label = { Text("Vanilla") },
                    modifier = Modifier.weight(1f),
                )
            }
        }

        // 03 // Game Version
        Text("03 // VERSION", color = Is7mcGold, fontSize = 11.sp, fontWeight = FontWeight.Bold)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            availableVersions.take(3).forEach { entry ->
                FilterChip(
                    selected = targetVersion == entry.version,
                    onClick = { targetVersion = entry.version },
                    label = { Text(entry.version) },
                )
            }
        }

        if (selectedEntry?.securityBlockedOnline == true) {
            Surface(
                shape = RoundedCornerShape(10.dp),
                color = Is7mcError.copy(alpha = 0.14f),
                border = BorderStroke(1.dp, Is7mcError.copy(alpha = 0.5f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = if (isVi) {
                        "1.21.4 đang tạm khóa vào Online IS7MC do cảnh báo bảo mật ViaVersion."
                    } else {
                        "1.21.4 online join is blocked due to the ViaVersion security advisory."
                    },
                    color = Is7mcText,
                    fontSize = 12.sp,
                    modifier = Modifier.padding(10.dp),
                )
            }
        }

        // 04 // PvP & Boost FPS Preset (for both IS7 Horizon and Fabric)
        if (engine == EngineKind.NATIVE || flavor == ClassicFlavor.OPTIMIZED_FABRIC) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    "04 // PVP & BOOST FPS",
                    color = Is7mcGold,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
                Text(
                    "100% GrimAC Safe",
                    color = Is7mcSuccess,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                PvpPresetId.entries.chunked(2).forEach { pair ->
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                        pair.forEach { preset ->
                            Surface(
                                onClick = { pvpPreset = preset },
                                shape = RoundedCornerShape(10.dp),
                                color = if (pvpPreset == preset) Is7mcOrange.copy(alpha = 0.18f) else Is7mcBg,
                                border = BorderStroke(
                                    1.dp,
                                    if (pvpPreset == preset) Is7mcOrange else Is7mcBorder,
                                ),
                                modifier = Modifier.weight(1f),
                            ) {
                                Column(modifier = Modifier.padding(10.dp)) {
                                    Text(
                                        text = if (isVi) preset.labelVi else preset.labelEn,
                                        color = Is7mcText,
                                        fontSize = 13.sp,
                                        fontWeight = FontWeight.Bold,
                                    )
                                    Text(
                                        text = preset.badge,
                                        color = Is7mcSecondary,
                                        fontSize = 10.sp,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }

        Button(
            onClick = {
                onApply(
                    profile.copy(
                        engine = engine,
                        flavor = flavor,
                        targetVersion = targetVersion,
                        pvpPreset = pvpPreset,
                    ),
                )
            },
            modifier = Modifier
                .fillMaxWidth()
                .height(48.dp),
            shape = RoundedCornerShape(12.dp),
            colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
        ) {
            Text(
                text = if (isVi) "Áp dụng" else "Apply",
                color = Is7mcBg,
                fontWeight = FontWeight.Bold,
            )
        }
    }
}
