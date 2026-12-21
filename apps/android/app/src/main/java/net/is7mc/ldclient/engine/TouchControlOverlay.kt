package net.is7mc.ldclient.engine

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.is7mc.ldclient.Is7mcBg
import net.is7mc.ldclient.Is7mcBorder
import net.is7mc.ldclient.Is7mcCyan
import net.is7mc.ldclient.Is7mcElevated
import net.is7mc.ldclient.Is7mcGold
import net.is7mc.ldclient.Is7mcOrange
import net.is7mc.ldclient.Is7mcSecondary
import net.is7mc.ldclient.Is7mcText
import net.is7mc.ldclient.core.MobileRuntimeConfig
import kotlin.math.roundToInt

private val WireFill = Color(0xFF101824).copy(alpha = 0.34f)
private val WireFillActive = Color(0xFFF5B731).copy(alpha = 0.32f)
private val WireBorder = Color.White.copy(alpha = 0.72f)
private val WireBorderActive = Color(0xFFF5B731).copy(alpha = 0.95f)
private val QuickChatCommands = listOf("/spawn", "/is", "/warp", "/login")

/**
 * Clean-room multi-touch gameplay overlay, 3x3 wireframe D-pad, chat portrait swap bar,
 * virtual mouse overlay, and drag-and-drop HUD editor for IS7MC Android ARM64.
 */
@Composable
fun TouchControlOverlay(
    layout: TouchLayout,
    isEditing: Boolean,
    visible: Boolean,
    onLayoutChange: (TouchLayout) -> Unit,
    onSaveAndExit: () -> Unit,
    onCancel: () -> Unit,
    onButtonAction: (TouchButtonId, Boolean) -> Unit = { _, _ -> },
    onHotbarSelect: (Int) -> Unit = {},
    mobileConfig: MobileRuntimeConfig = MobileRuntimeConfig(),
    telemetryText: String = "FPS: --\nRAM: -- GiB",
    chatModeOpen: Boolean = false,
    isPortraitChat: Boolean = false,
    virtualMouseActive: Boolean = false,
    onToggleChatMode: (Boolean) -> Unit = {},
    onToggleChatPortraitSwap: () -> Unit = {},
    onToggleVirtualMouse: () -> Unit = {},
    onQuickCommand: (String) -> Unit = {},
    onVirtualMouseMove: (Float, Float) -> Unit = { _, _ -> },
    onVirtualMouseClick: (isRightClick: Boolean, pressed: Boolean) -> Unit = { _, _ -> },
    onVirtualMouseScroll: (delta: Int) -> Unit = {},
    onMoveDirection: (forward: Boolean, back: Boolean, left: Boolean, right: Boolean) -> Unit = { _, _, _, _ -> },
    onExportLayoutJson: () -> Unit = {},
    onImportLayoutJson: () -> Unit = {},
) {
    if (!visible && !isEditing && !chatModeOpen) return

    var selectedSlot by remember { mutableIntStateOf(0) }
    var sneakToggled by remember { mutableStateOf(false) }
    var sprintToggled by remember { mutableStateOf(false) }
    var cursorX by remember { mutableFloatStateOf(0.5f) }
    var cursorY by remember { mutableFloatStateOf(0.5f) }
    val density = LocalDensity.current

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val widthPx = with(density) { maxWidth.toPx() }.coerceAtLeast(1f)
        val heightPx = with(density) { maxHeight.toPx() }.coerceAtLeast(1f)

        // Chat Mode overlay: portrait SWAP button, X close button, and quick server commands.
        if (chatModeOpen && !isEditing) {
            Row(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = 14.dp, end = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                WireframeKeyBox(
                    label = "SWAP",
                    width = 62.dp,
                    height = 46.dp,
                    active = isPortraitChat,
                    onClick = onToggleChatPortraitSwap,
                )
                WireframeKeyBox(
                    label = "X",
                    width = 48.dp,
                    height = 46.dp,
                    active = false,
                    onClick = { onToggleChatMode(false) },
                )
            }

            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 12.dp, start = 12.dp, end = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                QuickChatCommands.forEach { cmd ->
                    Surface(
                        onClick = { onQuickCommand(cmd) },
                        shape = RoundedCornerShape(4.dp),
                        color = WireFill,
                        border = BorderStroke(1.dp, WireBorder.copy(alpha = 0.55f)),
                    ) {
                        Text(
                            text = cmd,
                            color = Is7mcGold,
                            fontSize = 12.sp,
                            fontFamily = FontFamily.Monospace,
                            fontWeight = FontWeight.Bold,
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                        )
                    }
                }
            }
            return@BoxWithConstraints
        }

        // Virtual mouse layer (relative drag cursor + action strip for GUIs/chests).
        if (virtualMouseActive && !isEditing) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .pointerInput(mobileConfig.virtualMouseSpeed, widthPx, heightPx) {
                        detectDragGestures { change, drag ->
                            change.consume()
                            val speed = mobileConfig.virtualMouseSpeed.coerceIn(0.4f, 2.5f)
                            val nx = (cursorX + (drag.x * speed) / widthPx).coerceIn(0.02f, 0.98f)
                            val ny = (cursorY + (drag.y * speed) / heightPx).coerceIn(0.02f, 0.98f)
                            cursorX = nx
                            cursorY = ny
                            onVirtualMouseMove(nx, ny)
                        }
                    },
            )

            Box(
                modifier = Modifier
                    .offset {
                        IntOffset(
                            (cursorX * widthPx).roundToInt() - 10,
                            (cursorY * heightPx).roundToInt() - 10,
                        )
                    }
                    .size(20.dp)
                    .background(Is7mcGold.copy(alpha = 0.25f), CircleShape)
                    .border(1.5.dp, Color.White, CircleShape),
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    modifier = Modifier
                        .size(4.dp)
                        .background(Is7mcGold, CircleShape),
                )
            }

            Row(
                modifier = Modifier
                    .align(Alignment.BottomStart)
                    .padding(start = 16.dp, bottom = 14.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                WireframeKeyBox("LMB", 52.dp, 38.dp, false, onClick = {
                    onVirtualMouseClick(false, true)
                    onVirtualMouseClick(false, false)
                })
                WireframeKeyBox("RMB", 52.dp, 38.dp, false, onClick = {
                    onVirtualMouseClick(true, true)
                    onVirtualMouseClick(true, false)
                })
                WireframeKeyBox("SCR↑", 48.dp, 38.dp, false, onClick = { onVirtualMouseScroll(1) })
                WireframeKeyBox("SCR↓", 48.dp, 38.dp, false, onClick = { onVirtualMouseScroll(-1) })
                WireframeKeyBox("EXIT", 52.dp, 38.dp, true, onClick = onToggleVirtualMouse)
            }
        }

        // Gameplay touch controls: 3x3 translucent wireframe D-pad preset vs customizable free-drag layout.
        if (layout.preset == TouchLayoutPreset.TORCH_DPAD && !isEditing) {
            val scale = layout.globalScale.coerceIn(0.65f, 1.45f)
            val hudAlpha = layout.globalOpacity.coerceIn(0.25f, 1.0f)
            val cellSize = 48.dp * scale
            val gap = 4.dp * scale

            // Bottom-left 3x3 wireframe D-Pad grid
            Column(
                modifier = Modifier
                    .align(Alignment.BottomStart)
                    .padding(start = 14.dp, bottom = 22.dp)
                    .alpha(hudAlpha),
                verticalArrangement = Arrangement.spacedBy(gap),
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(gap)) {
                    WireframeHoldCell("SNK", cellSize, sneakToggled) { pressed ->
                        if (mobileConfig.toggleSneak) {
                            if (pressed) {
                                sneakToggled = !sneakToggled
                                onButtonAction(TouchButtonId.SNEAK, sneakToggled)
                            }
                        } else {
                            sneakToggled = pressed
                            onButtonAction(TouchButtonId.SNEAK, pressed)
                        }
                    }
                    WireframeForwardCell(
                        label = "^",
                        size = cellSize,
                        swipeUpSprint = mobileConfig.swipeUpSprint,
                        onPressChange = { pressed ->
                            onMoveDirection(pressed, false, false, false)
                            if (!pressed && !mobileConfig.toggleSprint) {
                                sprintToggled = false
                                onButtonAction(TouchButtonId.SPRINT, false)
                            }
                        },
                        onAutoSprint = {
                            sprintToggled = true
                            onButtonAction(TouchButtonId.SPRINT, true)
                        },
                    )
                    WireframeHoldCell("SPR", cellSize, sprintToggled) { pressed ->
                        if (mobileConfig.toggleSprint) {
                            if (pressed) {
                                sprintToggled = !sprintToggled
                                onButtonAction(TouchButtonId.SPRINT, sprintToggled)
                            }
                        } else {
                            sprintToggled = pressed
                            onButtonAction(TouchButtonId.SPRINT, pressed)
                        }
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(gap)) {
                    WireframeHoldCell("<", cellSize, false) { pressed ->
                        onMoveDirection(false, false, pressed, false)
                    }
                    // Center neutral ring indicator
                    Box(
                        modifier = Modifier
                            .size(cellSize)
                            .background(WireFill.copy(alpha = 0.22f), CircleShape)
                            .border(1.dp, WireBorder.copy(alpha = 0.7f), CircleShape),
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(cellSize * 0.45f)
                                .border(1.dp, WireBorder.copy(alpha = 0.85f), CircleShape),
                        )
                    }
                    WireframeHoldCell(">", cellSize, false) { pressed ->
                        onMoveDirection(false, false, false, pressed)
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(gap)) {
                    WireframeHoldCell("INV", cellSize, false) { pressed ->
                        onButtonAction(TouchButtonId.INVENTORY, pressed)
                    }
                    WireframeHoldCell("v", cellSize, false) { pressed ->
                        onMoveDirection(false, pressed, false, false)
                    }
                    WireframeHoldCell("ESC", cellSize, false) { pressed ->
                        onButtonAction(TouchButtonId.PAUSE, pressed)
                    }
                }
            }

            // Top-right CHAT & optional MOUSE toggle
            Row(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .padding(top = 12.dp, end = 16.dp)
                    .alpha(hudAlpha),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                if (mobileConfig.virtualMouseEnabled) {
                    WireframeKeyBox(
                        label = "MOUSE",
                        width = 62.dp * scale,
                        height = 42.dp * scale,
                        active = virtualMouseActive,
                        onClick = onToggleVirtualMouse,
                    )
                }
                WireframeKeyBox(
                    label = "CHAT",
                    width = 62.dp * scale,
                    height = 42.dp * scale,
                    active = false,
                    onClick = { onToggleChatMode(true) },
                )
            }

            // Mid-right live FPS & RAM telemetry readout
            if (mobileConfig.showPerfHud) {
                Text(
                    text = telemetryText,
                    style = TextStyle(
                        color = Color.White,
                        fontSize = 12.sp,
                        fontFamily = FontFamily.Monospace,
                        fontWeight = FontWeight.Bold,
                        shadow = Shadow(
                            color = Color.Black.copy(alpha = 0.85f),
                            offset = Offset(1f, 1f),
                            blurRadius = 2f,
                        ),
                    ),
                    modifier = Modifier
                        .align(Alignment.CenterEnd)
                        .padding(end = 16.dp, bottom = 52.dp),
                )
            }

            // Bottom-right circular JUMP + square USE + compact ATK
            Row(
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(end = 16.dp, bottom = 26.dp)
                    .alpha(hudAlpha),
                verticalAlignment = Alignment.Bottom,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(56.dp * scale)
                        .background(WireFill, CircleShape)
                        .border(1.dp, WireBorder, CircleShape)
                        .pointerInput(Unit) {
                            detectTapGestures(
                                onPress = {
                                    onButtonAction(TouchButtonId.JUMP, true)
                                    tryAwaitRelease()
                                    onButtonAction(TouchButtonId.JUMP, false)
                                },
                            )
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = "JUMP",
                        color = Color.White,
                        fontSize = 11.sp,
                        fontFamily = FontFamily.Monospace,
                        fontWeight = FontWeight.Bold,
                    )
                }

                Column(
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    WireframeHoldCell("ATK", 48.dp * scale, false) { pressed ->
                        onButtonAction(TouchButtonId.ATTACK, pressed)
                    }
                    WireframeHoldCell("USE", 68.dp * scale, false) { pressed ->
                        onButtonAction(TouchButtonId.USE, pressed)
                    }
                }
            }
        } else {
            // Free-drag customizable button layout (used for DEFAULT_PVP, CLAW_4_FINGER, LEFT_HANDED, and HUD Editor)
            layout.buttons.filter { it.visible }.forEach { btn ->
                val baseDp = if (btn.id == TouchButtonId.MOVE_PAD) 92.dp else 54.dp
                val effectiveScale = (btn.scale * layout.globalScale).coerceIn(0.6f, 2.0f)
                val sizeDp = baseDp * effectiveScale
                val sizePx = with(density) { sizeDp.toPx() }
                val alpha = (btn.opacity * layout.globalOpacity / 0.72f).coerceIn(0.2f, 1.0f)

                val offsetX = (btn.x * widthPx - sizePx / 2f).roundToInt()
                val offsetY = (btn.y * heightPx - sizePx / 2f).roundToInt()

                Box(
                    modifier = Modifier
                        .offset { IntOffset(offsetX, offsetY) }
                        .size(sizeDp)
                        .alpha(alpha)
                        .background(
                            color = when {
                                isEditing -> Is7mcGold.copy(alpha = 0.24f)
                                btn.id == TouchButtonId.ATTACK -> Is7mcOrange.copy(alpha = 0.28f)
                                btn.id == TouchButtonId.MOVE_PAD -> Color.Black.copy(alpha = 0.25f)
                                else -> WireFill
                            },
                            shape = if (btn.id == TouchButtonId.MOVE_PAD || btn.id == TouchButtonId.JUMP) {
                                CircleShape
                            } else {
                                RoundedCornerShape(8.dp)
                            },
                        )
                        .border(
                            width = if (isEditing) 1.5.dp else 1.dp,
                            color = if (isEditing) Is7mcGold else WireBorder,
                            shape = if (btn.id == TouchButtonId.MOVE_PAD || btn.id == TouchButtonId.JUMP) {
                                CircleShape
                            } else {
                                RoundedCornerShape(8.dp)
                            },
                        )
                        .pointerInput(isEditing, btn.id, widthPx, heightPx) {
                            if (isEditing) {
                                detectDragGestures { change, dragAmount ->
                                    change.consume()
                                    val updatedButtons = layout.buttons.map { item ->
                                        if (item.id == btn.id) {
                                            item.copy(
                                                x = (item.x + dragAmount.x / widthPx).coerceIn(0.05f, 0.95f),
                                                y = (item.y + dragAmount.y / heightPx).coerceIn(0.08f, 0.92f),
                                            )
                                        } else {
                                            item
                                        }
                                    }
                                    onLayoutChange(layout.copy(buttons = updatedButtons))
                                }
                            } else {
                                detectTapGestures(
                                    onPress = {
                                        if (btn.id == TouchButtonId.CHAT) {
                                            onToggleChatMode(true)
                                        } else if (btn.id == TouchButtonId.VIRTUAL_MOUSE) {
                                            onToggleVirtualMouse()
                                        } else {
                                            onButtonAction(btn.id, true)
                                            tryAwaitRelease()
                                            onButtonAction(btn.id, false)
                                        }
                                    },
                                )
                            }
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = btn.id.label,
                        color = Is7mcText,
                        fontSize = if (btn.id == TouchButtonId.MOVE_PAD) 12.sp else 11.sp,
                        fontFamily = FontFamily.Monospace,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
        }

        // Compact bottom hotbar strip (slots 1..9)
        if (!isEditing) {
            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 10.dp)
                    .background(Color.Black.copy(alpha = 0.42f), RoundedCornerShape(6.dp))
                    .border(1.dp, Color.White.copy(alpha = 0.25f), RoundedCornerShape(6.dp))
                    .padding(3.dp),
                horizontalArrangement = Arrangement.spacedBy(3.dp),
            ) {
                for (slot in 0 until 9) {
                    val active = slot == selectedSlot
                    Surface(
                        onClick = {
                            selectedSlot = slot
                            onHotbarSelect(slot)
                        },
                        shape = RoundedCornerShape(4.dp),
                        color = if (active) Is7mcGold.copy(alpha = 0.28f) else Color.Transparent,
                        border = BorderStroke(
                            1.dp,
                            if (active) Is7mcGold else Color.White.copy(alpha = 0.14f),
                        ),
                        modifier = Modifier.size(30.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(
                                text = "${slot + 1}",
                                color = if (active) Is7mcGold else Is7mcSecondary,
                                fontSize = 11.sp,
                                fontFamily = FontFamily.Monospace,
                                fontWeight = FontWeight.Bold,
                            )
                        }
                    }
                }
            }
        }

        // Top HUD editor toolbar
        if (isEditing) {
            Surface(
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .padding(top = 10.dp, start = 12.dp, end = 12.dp)
                    .fillMaxWidth(0.95f),
                shape = RoundedCornerShape(14.dp),
                color = Is7mcElevated.copy(alpha = 0.94f),
                border = BorderStroke(1.dp, Is7mcBorder),
            ) {
                Column(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column {
                            Text(
                                text = "CHỈNH SỬA HUD CẢM ỨNG",
                                color = Is7mcGold,
                                fontSize = 13.sp,
                                fontWeight = FontWeight.Black,
                            )
                            Text(
                                text = "Hỗ trợ D-Pad 3×3, 4 ngón Claw & nhập/xuất JSON",
                                color = Is7mcCyan,
                                fontSize = 10.sp,
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                            TouchLayoutPreset.entries.forEach { preset ->
                                FilterChip(
                                    selected = layout.preset == preset,
                                    onClick = { onLayoutChange(defaultTouchLayout(preset)) },
                                    label = { Text(preset.labelVi, fontSize = 10.sp) },
                                )
                            }
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Row(
                            modifier = Modifier.weight(1f),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Text("Cỡ ${(layout.globalScale * 100).roundToInt()}%", color = Is7mcText, fontSize = 11.sp)
                            Slider(
                                value = layout.globalScale,
                                onValueChange = { onLayoutChange(layout.copy(globalScale = it).clamped()) },
                                valueRange = 0.6f..1.5f,
                            )
                        }
                        Row(
                            modifier = Modifier.weight(1f),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Text("Mờ ${(layout.globalOpacity * 100).roundToInt()}%", color = Is7mcText, fontSize = 11.sp)
                            Slider(
                                value = layout.globalOpacity,
                                onValueChange = { onLayoutChange(layout.copy(globalOpacity = it).clamped()) },
                                valueRange = 0.25f..1.0f,
                            )
                        }
                        OutlinedButton(onClick = onImportLayoutJson) {
                            Text("Nhập JSON", fontSize = 10.sp, color = Is7mcText)
                        }
                        OutlinedButton(onClick = onExportLayoutJson) {
                            Text("Xuất JSON", fontSize = 10.sp, color = Is7mcGold)
                        }
                        OutlinedButton(onClick = onCancel) {
                            Text("Đóng", fontSize = 11.sp, color = Is7mcText)
                        }
                        Button(
                            onClick = onSaveAndExit,
                            colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
                        ) {
                            Text("Lưu", fontSize = 11.sp, color = Is7mcBg, fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun WireframeKeyBox(
    label: String,
    width: Dp,
    height: Dp,
    active: Boolean,
    onClick: () -> Unit,
) {
    Box(
        modifier = Modifier
            .size(width = width, height = height)
            .background(if (active) WireFillActive else WireFill, RoundedCornerShape(2.dp))
            .border(1.dp, if (active) WireBorderActive else WireBorder, RoundedCornerShape(2.dp))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = if (active) Is7mcGold else Color.White,
            fontSize = 11.sp,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
        )
    }
}

@Composable
private fun WireframeHoldCell(
    label: String,
    size: Dp,
    active: Boolean,
    onPressChange: (Boolean) -> Unit,
) {
    Box(
        modifier = Modifier
            .size(size)
            .background(if (active) WireFillActive else WireFill, RoundedCornerShape(2.dp))
            .border(1.dp, if (active) WireBorderActive else WireBorder, RoundedCornerShape(2.dp))
            .pointerInput(label) {
                detectTapGestures(
                    onPress = {
                        onPressChange(true)
                        tryAwaitRelease()
                        onPressChange(false)
                    },
                )
            },
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = if (active) Is7mcGold else Color.White,
            fontSize = 11.sp,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
        )
    }
}

@Composable
private fun WireframeForwardCell(
    label: String,
    size: Dp,
    swipeUpSprint: Boolean,
    onPressChange: (Boolean) -> Unit,
    onAutoSprint: () -> Unit,
) {
    var sprintFired by remember { mutableStateOf(false) }
    var dragAccumY by remember { mutableFloatStateOf(0f) }

    Box(
        modifier = Modifier
            .size(size)
            .background(WireFill, RoundedCornerShape(2.dp))
            .border(1.dp, WireBorder, RoundedCornerShape(2.dp))
            .pointerInput(swipeUpSprint) {
                detectDragGestures(
                    onDragStart = {
                        sprintFired = false
                        dragAccumY = 0f
                        onPressChange(true)
                    },
                    onDragEnd = { onPressChange(false) },
                    onDragCancel = { onPressChange(false) },
                    onDrag = { change, drag ->
                        change.consume()
                        if (swipeUpSprint && !sprintFired) {
                            dragAccumY += drag.y
                            if (dragAccumY < -28f) {
                                sprintFired = true
                                onAutoSprint()
                            }
                        }
                    },
                )
            },
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = Color.White,
            fontSize = 13.sp,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
        )
    }
}
