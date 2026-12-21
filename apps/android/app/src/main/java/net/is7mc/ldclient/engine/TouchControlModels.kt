package net.is7mc.ldclient.engine

import org.json.JSONArray
import org.json.JSONObject

enum class TouchButtonId(val wireId: String, val label: String) {
    MOVE_PAD("move_pad", "MOVE"),
    ATTACK("attack", "ATK"),
    USE("use", "USE"),
    JUMP("jump", "JMP"),
    SNEAK("sneak", "SNK"),
    SPRINT("sprint", "SPR"),
    INVENTORY("inventory", "INV"),
    PAUSE("pause", "II"),
    CHAT("chat", "CHAT"),
    ZOOM("zoom", "ZOOM"),
    PERSPECTIVE("perspective", "F5"),
    DROP("drop", "Q"),
    VIRTUAL_MOUSE("virtual_mouse", "MOUSE"),
    ;

    companion object {
        fun fromWire(raw: String): TouchButtonId? = entries.firstOrNull { it.wireId == raw }
    }
}

enum class TouchLayoutPreset(val wireName: String, val labelVi: String, val labelEn: String) {
    TORCH_DPAD("torch-dpad", "D-Pad 3×3", "3×3 D-Pad"),
    DEFAULT_PVP("default-pvp", "PvP Mặc Định", "Default PvP"),
    CLAW_4_FINGER("claw-4-finger", "4 Ngón Claw", "4-Finger Claw"),
    LEFT_HANDED("left-handed", "Tay Trái", "Left-Handed"),
    ;

    companion object {
        fun fromWire(raw: String?): TouchLayoutPreset =
            entries.firstOrNull { it.wireName == raw } ?: TORCH_DPAD
    }
}

data class TouchButtonPlacement(
    val id: TouchButtonId,
    val x: Float,
    val y: Float,
    val scale: Float = 1.0f,
    val opacity: Float = 0.72f,
    val visible: Boolean = true,
) {
    fun clamped(): TouchButtonPlacement = copy(
        x = x.coerceIn(0f, 1f),
        y = y.coerceIn(0f, 1f),
        scale = scale.coerceIn(0.5f, 2.0f),
        opacity = opacity.coerceIn(0.2f, 1.0f),
    )
}

data class TouchLayout(
    val preset: TouchLayoutPreset = TouchLayoutPreset.TORCH_DPAD,
    val globalScale: Float = 1.0f,
    val globalOpacity: Float = 0.72f,
    val buttons: List<TouchButtonPlacement> = defaultTouchLayout(TouchLayoutPreset.TORCH_DPAD).buttons,
) {
    fun clamped(): TouchLayout = copy(
        globalScale = globalScale.coerceIn(0.5f, 2.0f),
        globalOpacity = globalOpacity.coerceIn(0.2f, 1.0f),
        buttons = buttons.map { it.clamped() },
    )

    fun toJsonObject(): JSONObject {
        val safe = clamped()
        val arr = JSONArray()
        safe.buttons.forEach { btn ->
            arr.put(
                JSONObject()
                    .put("id", btn.id.wireId)
                    .put("x", btn.x.toDouble())
                    .put("y", btn.y.toDouble())
                    .put("scale", btn.scale.toDouble())
                    .put("opacity", btn.opacity.toDouble())
                    .put("visible", btn.visible),
            )
        }
        return JSONObject()
            .put("preset", safe.preset.wireName)
            .put("global_scale", safe.globalScale.toDouble())
            .put("global_opacity", safe.globalOpacity.toDouble())
            .put("buttons", arr)
    }

    fun toPrettyJsonString(): String = toJsonObject().toString(2)

    companion object {
        fun fromJsonString(raw: String): TouchLayout {
            return try {
                fromJsonObject(JSONObject(raw))
            } catch (_: Exception) {
                defaultTouchLayout(TouchLayoutPreset.TORCH_DPAD)
            }
        }

        fun fromJsonObject(obj: JSONObject): TouchLayout {
            val preset = TouchLayoutPreset.fromWire(obj.optString("preset", null))
            val globalScale = obj.optDouble("global_scale", 1.0).toFloat()
            val globalOpacity = obj.optDouble("global_opacity", 0.72).toFloat()
            val rawButtons = obj.optJSONArray("buttons")
            val parsed = buildList {
                if (rawButtons != null) {
                    for (i in 0 until rawButtons.length()) {
                        val b = rawButtons.optJSONObject(i) ?: continue
                        val id = TouchButtonId.fromWire(b.optString("id")) ?: continue
                        add(
                            TouchButtonPlacement(
                                id = id,
                                x = b.optDouble("x", 0.5).toFloat(),
                                y = b.optDouble("y", 0.5).toFloat(),
                                scale = b.optDouble("scale", 1.0).toFloat(),
                                opacity = b.optDouble("opacity", 0.72).toFloat(),
                                visible = b.optBoolean("visible", true),
                            ).clamped(),
                        )
                    }
                }
            }
            val finalButtons = parsed.ifEmpty { defaultTouchLayout(preset).buttons }
            return TouchLayout(
                preset = preset,
                globalScale = globalScale,
                globalOpacity = globalOpacity,
                buttons = finalButtons,
            ).clamped()
        }
    }
}

fun defaultTouchLayout(preset: TouchLayoutPreset): TouchLayout {
    val base = listOf(
        TouchButtonPlacement(TouchButtonId.MOVE_PAD, 0.14f, 0.72f, scale = 1.25f),
        TouchButtonPlacement(TouchButtonId.ATTACK, 0.86f, 0.56f, scale = 1.15f),
        TouchButtonPlacement(TouchButtonId.USE, 0.75f, 0.65f, scale = 1.05f),
        TouchButtonPlacement(TouchButtonId.JUMP, 0.88f, 0.78f, scale = 1.1f),
        TouchButtonPlacement(TouchButtonId.SNEAK, 0.76f, 0.84f, scale = 0.95f),
        TouchButtonPlacement(TouchButtonId.SPRINT, 0.14f, 0.44f, scale = 0.9f),
        TouchButtonPlacement(TouchButtonId.INVENTORY, 0.66f, 0.88f, scale = 0.85f),
        TouchButtonPlacement(TouchButtonId.PAUSE, 0.94f, 0.10f, scale = 0.85f),
        TouchButtonPlacement(TouchButtonId.CHAT, 0.85f, 0.10f, scale = 0.85f),
        TouchButtonPlacement(TouchButtonId.ZOOM, 0.76f, 0.22f, scale = 0.85f),
        TouchButtonPlacement(TouchButtonId.PERSPECTIVE, 0.86f, 0.22f, scale = 0.85f),
        TouchButtonPlacement(TouchButtonId.DROP, 0.66f, 0.72f, scale = 0.8f),
        TouchButtonPlacement(TouchButtonId.VIRTUAL_MOUSE, 0.94f, 0.22f, scale = 0.85f),
    )
    val adjusted = when (preset) {
        TouchLayoutPreset.TORCH_DPAD -> base.map { btn ->
            when (btn.id) {
                TouchButtonId.MOVE_PAD -> btn.copy(x = 0.13f, y = 0.66f, scale = 1.25f)
                TouchButtonId.CHAT -> btn.copy(x = 0.93f, y = 0.11f, scale = 0.9f)
                TouchButtonId.VIRTUAL_MOUSE -> btn.copy(x = 0.83f, y = 0.11f, scale = 0.85f)
                TouchButtonId.JUMP -> btn.copy(x = 0.82f, y = 0.79f, scale = 1.05f)
                TouchButtonId.USE -> btn.copy(x = 0.92f, y = 0.74f, scale = 1.1f)
                TouchButtonId.ATTACK -> btn.copy(x = 0.92f, y = 0.56f, scale = 0.9f)
                else -> btn
            }
        }
        TouchLayoutPreset.DEFAULT_PVP -> base
        TouchLayoutPreset.CLAW_4_FINGER -> base.map { btn ->
            when (btn.id) {
                TouchButtonId.ATTACK -> btn.copy(x = 0.84f, y = 0.24f, scale = 1.15f)
                TouchButtonId.USE -> btn.copy(x = 0.73f, y = 0.24f, scale = 1.05f)
                TouchButtonId.SPRINT -> btn.copy(x = 0.16f, y = 0.24f, scale = 0.95f)
                TouchButtonId.JUMP -> btn.copy(x = 0.88f, y = 0.74f, scale = 1.15f)
                TouchButtonId.SNEAK -> btn.copy(x = 0.76f, y = 0.74f, scale = 1.0f)
                else -> btn
            }
        }
        TouchLayoutPreset.LEFT_HANDED -> base.map { btn ->
            btn.copy(x = (1f - btn.x).coerceIn(0.05f, 0.95f))
        }
    }
    return TouchLayout(preset = preset, buttons = adjusted)
}
