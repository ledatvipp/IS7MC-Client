package net.is7mc.ldclient.ui.components

import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.Dp
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.delay
import net.is7mc.ldclient.BuildConfig
import net.is7mc.ldclient.Is7mcBg
import net.is7mc.ldclient.Is7mcBorder
import net.is7mc.ldclient.Is7mcCyan
import net.is7mc.ldclient.Is7mcElevated
import net.is7mc.ldclient.Is7mcError
import net.is7mc.ldclient.Is7mcGold
import net.is7mc.ldclient.Is7mcOrange
import net.is7mc.ldclient.Is7mcSecondary
import net.is7mc.ldclient.Is7mcSuccess
import net.is7mc.ldclient.Is7mcSurface
import net.is7mc.ldclient.Is7mcText
import net.is7mc.ldclient.R
import net.is7mc.ldclient.core.AccountKind
import net.is7mc.ldclient.core.AccountSummary
import net.is7mc.ldclient.core.AppLanguage
import net.is7mc.ldclient.core.ClassicFlavor
import net.is7mc.ldclient.core.EngineKind
import net.is7mc.ldclient.core.LauncherUiState
import net.is7mc.ldclient.core.MobileRuntimeConfig
import net.is7mc.ldclient.core.ProfileState
import net.is7mc.ldclient.core.SheetRoute
import net.is7mc.ldclient.core.TouchControlConfig

private const val SERVER_ADDRESS = "is7mc.net"
private val HERO_WORDS_VI = listOf("sinh tồn", "chơi cùng bạn bè", "xây đảo trời", "so tài PvP")
private val HERO_WORDS_EN = listOf("survive", "play with friends", "build sky islands", "fight PvP")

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
    onRemoveAccount: (String) -> Unit,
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

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .background(Brush.verticalGradient(listOf(Color(0xFF111726), Is7mcBg, Is7mcBg)))
            .safeDrawingPadding(),
    ) {
        // Two columns only when both fit; a narrow split-screen window stays stacked.
        val wide = maxWidth > maxHeight && maxWidth >= 560.dp
        val screenHeight = maxHeight
        val contentWidth = if (wide) minOf(maxWidth, 960.dp) else minOf(maxWidth, 520.dp)
        val titleSize = ((if (wide) contentWidth / 2 else contentWidth).value * 0.115f).coerceIn(30f, 52f)

        Column(
            modifier = Modifier
                .align(Alignment.TopCenter)
                .width(contentWidth)
                .verticalScroll(rememberScrollState())
                .heightIn(min = screenHeight)
                .padding(horizontal = if (wide) 24.dp else 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.SpaceBetween,
        ) {
            TopBar(state.activeAccount, isVi, contentWidth) { onOpenSheet(SheetRoute.ACCOUNT) }
            if (wide) {
                Row(
                    modifier = Modifier.padding(vertical = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(24.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Hero(isVi, titleSize, Modifier.weight(1f))
                    ActionDock(state, isVi, onPlayClick, onOpenSheet, onDismissNotice, Modifier.weight(1f))
                }
            } else {
                Hero(isVi, titleSize, Modifier.padding(vertical = 24.dp))
                ActionDock(state, isVi, onPlayClick, onOpenSheet, onDismissNotice, Modifier)
            }
        }
    }

    if (state.activeSheet != SheetRoute.NONE) {
        ModalBottomSheet(
            onDismissRequest = onCloseSheet,
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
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
                    onRemoveAccount = onRemoveAccount,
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

@Composable
private fun TopBar(account: AccountSummary?, isVi: Boolean, width: Dp, onAccountClick: () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(modifier = Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
            Image(
                painter = painterResource(R.drawable.is7mc_logo),
                contentDescription = null,
                modifier = Modifier.size(44.dp),
            )
            Spacer(Modifier.width(10.dp))
            Column {
                Text("IS7MC", color = Is7mcText, fontWeight = FontWeight.Black, fontSize = fixedSp(22f), maxLines = 1)
                Text("v${BuildConfig.VERSION_NAME}", color = Is7mcSecondary, fontSize = 11.sp)
            }
        }
        AccountPill(account, isVi, width * 0.3f, onAccountClick)
    }
}

@Composable
private fun AccountPill(account: AccountSummary?, isVi: Boolean, textWidth: Dp, onClick: () -> Unit) {
    val accent = when (account?.kind) {
        AccountKind.MICROSOFT -> Is7mcSuccess
        AccountKind.OFFLINE -> Is7mcGold
        null -> Is7mcCyan
    }
    val shape = RoundedCornerShape(18.dp)
    Surface(
        onClick = onClick,
        shape = shape,
        color = Color(0xFF151B29),
        border = BorderStroke(
            1.dp,
            Brush.verticalGradient(listOf(Color.White.copy(alpha = 0.2f), accent.copy(alpha = 0.45f))),
        ),
        modifier = Modifier.shadow(14.dp, shape, ambientColor = accent, spotColor = accent),
    ) {
        Row(
            modifier = Modifier.padding(start = 7.dp, end = 10.dp, top = 7.dp, bottom = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(36.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .background(accent.copy(alpha = 0.18f)),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = account?.displayName?.take(1)?.uppercase() ?: "?",
                    color = accent,
                    fontWeight = FontWeight.Black,
                    fontSize = 16.sp,
                )
            }
            Column(modifier = Modifier.widthIn(max = minOf(textWidth, 180.dp))) {
                Text(
                    text = when (account?.kind) {
                        AccountKind.MICROSOFT -> "MICROSOFT"
                        AccountKind.OFFLINE -> "OFFLINE"
                        null -> if (isVi) "TÀI KHOẢN" else "ACCOUNT"
                    },
                    color = accent,
                    fontSize = 9.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 1.sp,
                    maxLines = 1,
                )
                Text(
                    text = account?.displayName ?: if (isVi) "Đăng nhập" else "Sign in",
                    color = Is7mcText,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Icon(Icons.Filled.KeyboardArrowDown, contentDescription = null, tint = Is7mcSecondary)
        }
    }
}

@Composable
private fun Hero(isVi: Boolean, titleSize: Float, modifier: Modifier) {
    val words = if (isVi) HERO_WORDS_VI else HERO_WORDS_EN
    var index by remember { mutableIntStateOf(0) }
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    LaunchedEffect(words, lifecycle) {
        // Stop animating (and waking the CPU) while the app is in the background.
        lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
            while (true) {
                delay(2600)
                index = (index + 1) % words.size
            }
        }
    }

    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            text = "IS7MC NETWORK",
            color = Is7mcCyan,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 2.sp,
        )
        Text(
            text = "IS7MC\nLAUNCHER",
            color = Is7mcGold,
            fontSize = fixedSp(titleSize),
            lineHeight = fixedSp(titleSize * 1.05f),
            fontWeight = FontWeight.Black,
        )
        Text(
            text = if (isVi) "NƠI ĐỂ" else "A PLACE TO",
            color = Is7mcText,
            fontSize = 18.sp,
            fontWeight = FontWeight.Bold,
        )
        AnimatedContent(
            targetState = words[index % words.size],
            transitionSpec = {
                (slideInVertically { it } + fadeIn()) togetherWith (slideOutVertically { -it } + fadeOut())
            },
            label = "hero-word",
        ) { word ->
            Text(
                text = word.uppercase(),
                color = Is7mcOrange,
                fontSize = 22.sp,
                fontWeight = FontWeight.Black,
            )
        }
    }
}

@Composable
private fun ActionDock(
    state: LauncherUiState,
    isVi: Boolean,
    onPlayClick: () -> Unit,
    onOpenSheet: (SheetRoute) -> Unit,
    onDismissNotice: () -> Unit,
    modifier: Modifier,
) {
    val clipboard = LocalClipboardManager.current
    var copied by remember { androidx.compose.runtime.mutableStateOf(false) }
    LaunchedEffect(copied) {
        if (copied) {
            delay(1800)
            copied = false
        }
    }
    val engineName = when (state.profile.engine) {
        EngineKind.NATIVE -> "IS7 Horizon"
        EngineKind.CLASSIC ->
            if (state.profile.flavor == ClassicFlavor.OPTIMIZED_FABRIC) "Fabric" else "Vanilla"
    }
    val preset = if (isVi) state.profile.pvpPreset.labelVi else state.profile.pvpPreset.labelEn

    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(10.dp)) {
        state.statusNotice?.let { notice ->
            Surface(
                onClick = onDismissNotice,
                shape = RoundedCornerShape(14.dp),
                color = Is7mcOrange.copy(alpha = 0.14f),
                border = BorderStroke(1.dp, Is7mcOrange.copy(alpha = 0.5f)),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(notice, color = Is7mcText, fontSize = 13.sp, modifier = Modifier.padding(12.dp))
            }
        }

        val playShape = RoundedCornerShape(16.dp)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .shadow(16.dp, playShape, ambientColor = Is7mcOrange, spotColor = Is7mcOrange)
                .clip(playShape)
                .background(Brush.horizontalGradient(listOf(Is7mcGold, Is7mcOrange)))
                .clickable(onClick = onPlayClick)
                .heightIn(min = 60.dp)
                .padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.PlayArrow, contentDescription = null, tint = Is7mcBg)
            Spacer(Modifier.width(6.dp))
            Text(
                text = if (isVi) "CHƠI NGAY" else "PLAY NOW",
                color = Is7mcBg,
                fontWeight = FontWeight.Black,
                fontSize = 19.sp,
            )
        }

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Surface(
                onClick = { onOpenSheet(SheetRoute.VERSION) },
                shape = RoundedCornerShape(14.dp),
                color = Is7mcElevated,
                border = BorderStroke(1.dp, Is7mcBorder),
                modifier = Modifier
                    .weight(1f)
                    .heightIn(min = 60.dp),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "$engineName · ${state.profile.targetVersion}",
                            color = Is7mcText,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Bold,
                        )
                        Text(preset, color = Is7mcSecondary, fontSize = 11.sp)
                    }
                    Icon(Icons.Filled.KeyboardArrowDown, contentDescription = null, tint = Is7mcGold)
                }
            }
            Surface(
                onClick = { onOpenSheet(SheetRoute.SETTINGS) },
                shape = RoundedCornerShape(14.dp),
                color = Is7mcElevated,
                border = BorderStroke(1.dp, Is7mcBorder),
                modifier = Modifier.size(60.dp),
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        Icons.Filled.Settings,
                        contentDescription = if (isVi) "Cài đặt" else "Settings",
                        tint = Is7mcText,
                    )
                }
            }
        }

        Surface(
            onClick = {
                clipboard.setText(AnnotatedString(SERVER_ADDRESS))
                copied = true
            },
            shape = RoundedCornerShape(14.dp),
            color = Is7mcSurface,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 14.dp, vertical = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(7.dp)
                        .background(
                            when {
                                !state.serverStatus.checked -> Is7mcCyan
                                state.serverStatus.online -> Is7mcSuccess
                                else -> Is7mcError
                            },
                            CircleShape,
                        ),
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(SERVER_ADDRESS, color = Is7mcText, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    val status = state.serverStatus
                    if (status.checked) {
                        val line = if (status.online) {
                            listOfNotNull(
                                status.playersOnline?.let { "$it ${if (isVi) "người chơi" else "players"}" },
                                status.latencyMs?.let { "$it ms" },
                            ).joinToString(" · ").ifEmpty { "online" }
                        } else {
                            if (isVi) "Không kết nối được" else "Unreachable"
                        }
                        Text(line, color = Is7mcSecondary, fontSize = 11.sp)
                    }
                }
                Text(
                    text = when {
                        copied -> if (isVi) "ĐÃ CHÉP" else "COPIED"
                        else -> if (isVi) "CHÉP IP" else "COPY IP"
                    },
                    color = if (copied) Is7mcSuccess else Is7mcGold,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
        }
    }
}

/** Display type that follows the system font size only up to 15%, so headings never push controls off screen. */
@Composable
private fun fixedSp(size: Float): TextUnit {
    val scale = LocalDensity.current.fontScale
    return (size * minOf(scale, 1.15f) / scale).sp
}
