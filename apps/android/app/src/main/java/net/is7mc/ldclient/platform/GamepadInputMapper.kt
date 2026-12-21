package net.is7mc.ldclient.platform

import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import kotlin.math.hypot

enum class ActiveInputSource {
    TOUCH,
    MOUSE,
    KEYBOARD,
    GAMEPAD,
}

data class GamepadAxesSnapshot(
    val moveX: Float = 0f,
    val moveY: Float = 0f,
    val lookX: Float = 0f,
    val lookY: Float = 0f,
    val leftTrigger: Float = 0f,
    val rightTrigger: Float = 0f,
    val dpadX: Float = 0f,
    val dpadY: Float = 0f,
)

/**
 * Translates Android USB/Bluetooth controller events into normalized axes with radial deadzone.
 */
object GamepadInputMapper {
    const val DEFAULT_DEADZONE: Float = 0.15f

    fun isGamepadDevice(device: InputDevice?): Boolean {
        if (device == null) return false
        val src = device.sources
        val hasPad = (src and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD
        val hasStick = (src and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
        return hasPad || hasStick
    }

    fun applyRadialDeadzone(x: Float, y: Float, deadzone: Float = DEFAULT_DEADZONE): Pair<Float, Float> {
        val mag = hypot(x.toDouble(), y.toDouble()).toFloat()
        if (mag <= deadzone || mag <= 0.0001f) {
            return 0f to 0f
        }
        val clampedMag = mag.coerceAtMost(1f)
        val scaled = ((clampedMag - deadzone) / (1f - deadzone)).coerceIn(0f, 1f)
        val factor = scaled / mag
        return (x * factor) to (y * factor)
    }

    fun mapMotionEvent(event: MotionEvent, deadzone: Float = DEFAULT_DEADZONE): GamepadAxesSnapshot {
        val rawMoveX = event.getAxisValue(MotionEvent.AXIS_X)
        val rawMoveY = event.getAxisValue(MotionEvent.AXIS_Y)
        val (moveX, moveY) = applyRadialDeadzone(rawMoveX, rawMoveY, deadzone)

        val rawLookX = event.getAxisValue(MotionEvent.AXIS_Z)
            .takeIf { kotlin.math.abs(it) > 0.01f }
            ?: event.getAxisValue(MotionEvent.AXIS_RX)
        val rawLookY = event.getAxisValue(MotionEvent.AXIS_RZ)
            .takeIf { kotlin.math.abs(it) > 0.01f }
            ?: event.getAxisValue(MotionEvent.AXIS_RY)
        val (lookX, lookY) = applyRadialDeadzone(rawLookX, rawLookY, deadzone)

        val lt = event.getAxisValue(MotionEvent.AXIS_LTRIGGER)
            .coerceAtLeast(event.getAxisValue(MotionEvent.AXIS_BRAKE))
            .coerceIn(0f, 1f)
        val rt = event.getAxisValue(MotionEvent.AXIS_RTRIGGER)
            .coerceAtLeast(event.getAxisValue(MotionEvent.AXIS_GAS))
            .coerceIn(0f, 1f)

        return GamepadAxesSnapshot(
            moveX = moveX,
            moveY = moveY,
            lookX = lookX,
            lookY = lookY,
            leftTrigger = lt,
            rightTrigger = rt,
            dpadX = event.getAxisValue(MotionEvent.AXIS_HAT_X).coerceIn(-1f, 1f),
            dpadY = event.getAxisValue(MotionEvent.AXIS_HAT_Y).coerceIn(-1f, 1f),
        )
    }

    fun detectSource(event: KeyEvent): ActiveInputSource? {
        return when {
            isGamepadDevice(event.device) -> ActiveInputSource.GAMEPAD
            event.source and InputDevice.SOURCE_KEYBOARD == InputDevice.SOURCE_KEYBOARD ->
                ActiveInputSource.KEYBOARD
            else -> null
        }
    }
}
