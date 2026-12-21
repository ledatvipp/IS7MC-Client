package net.is7mc.ldclient.engine

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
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
import kotlin.math.roundToInt

/**
 * Multi-touch gameplay overlay and drag-and-drop HUD editor for Android ARM64.
 * Automatically hides gameplay buttons when external mouse/keyboard/gamepad input is active.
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
) {
    if (!visible && !isEditing) return

    var selectedSlot by remember { mutableIntStateOf(0) }
    val density = LocalDensity.current

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val widthPx = with(density) { maxWidth.toPx() }.coerceAtLeast(1f)
        val heightPx = with(density) { maxHeight.toPx() }.coerceAtLeast(1f)

        // Gameplay touch buttons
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
                            else -> Color(0xFF0E121B).copy(alpha = 0.58f)
                        },
                        shape = if (btn.id == TouchButtonId.MOVE_PAD || btn.id == TouchButtonId.JUMP) {
                            CircleShape
                        } else {
                            RoundedCornerShape(14.dp)
                        },
                    )
                    .border(
                        width = if (isEditing) 1.5.dp else 1.dp,
                        color = if (isEditing) Is7mcGold else Color.White.copy(alpha = 0.32f),
                        shape = if (btn.id == TouchButtonId.MOVE_PAD || btn.id == TouchButtonId.JUMP) {
                            CircleShape
                        } else {
                            RoundedCornerShape(14.dp)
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
                            detectDragGestures(
                                onDragStart = { onButtonAction(btn.id, true) },
                                onDragEnd = { onButtonAction(btn.id, false) },
                                onDragCancel = { onButtonAction(btn.id, false) },
                                onDrag = { change, _ -> change.consume() },
                            )
                        }
                    },
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = btn.id.label,
                    color = Is7mcText,
                    fontSize = if (btn.id == TouchButtonId.MOVE_PAD) 12.sp else 11.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
        }

        // Compact bottom hotbar strip (slots 1..9)
        if (!isEditing) {
            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 12.dp)
                    .background(Color.Black.copy(alpha = 0.45f), RoundedCornerShape(10.dp))
                    .border(1.dp, Color.White.copy(alpha = 0.2f), RoundedCornerShape(10.dp))
                    .padding(4.dp),
                horizontalArrangement = Arrangement.spacedBy(3.dp),
            ) {
                for (slot in 0 until 9) {
                    val active = slot == selectedSlot
                    Surface(
                        onClick = {
                            selectedSlot = slot
                            onHotbarSelect(slot)
                        },
                        shape = RoundedCornerShape(6.dp),
                        color = if (active) Is7mcGold.copy(alpha = 0.28f) else Color.Transparent,
                        border = BorderStroke(
                            1.dp,
                            if (active) Is7mcGold else Color.White.copy(alpha = 0.14f),
                        ),
                        modifier = Modifier.size(32.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(
                                text = "${slot + 1}",
                                color = if (active) Is7mcGold else Is7mcSecondary,
                                fontSize = 11.sp,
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
                    .padding(top = 12.dp, start = 16.dp, end = 16.dp)
                    .fillMaxWidth(0.9f),
                shape = RoundedCornerShape(14.dp),
                color = Is7mcElevated.copy(alpha = 0.94f),
                border = BorderStroke(1.dp, Is7mcBorder),
            ) {
                Column(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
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
                                text = "Kéo từng nút để đặt vị trí · 100% tương thích 4 ngón Claw",
                                color = Is7mcCyan,
                                fontSize = 10.sp,
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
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
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Row(
                            modifier = Modifier.weight(1f),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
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
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Text("Mờ ${(layout.globalOpacity * 100).roundToInt()}%", color = Is7mcText, fontSize = 11.sp)
                            Slider(
                                value = layout.globalOpacity,
                                onValueChange = { onLayoutChange(layout.copy(globalOpacity = it).clamped()) },
                                valueRange = 0.25f..1.0f,
                            )
                        }
                        OutlinedButton(
                            onClick = { onLayoutChange(defaultTouchLayout(layout.preset)) },
                        ) {
                            Text("Đặt lại", fontSize = 11.sp, color = Is7mcText)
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
