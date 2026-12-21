package net.is7mc.ldclient.platform

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import kotlin.math.abs

/**
 * Lifecycle-safe gyroscope camera look helper for mobile gameplay.
 * Clean-room implementation using standard Android [Sensor.TYPE_GYROSCOPE].
 * Always pair [start] in `onResume` with [stop] in `onPause`/`onDestroy`.
 */
class GyroscopeLookController(
    context: Context,
    private val onLookDeltaDeg: (yawDeltaDeg: Float, pitchDeltaDeg: Float) -> Unit,
) : SensorEventListener {
    private val sensorManager: SensorManager? =
        context.applicationContext.getSystemService(Context.SENSOR_SERVICE) as? SensorManager
    private val gyroSensor: Sensor? = sensorManager?.getDefaultSensor(Sensor.TYPE_GYROSCOPE)

    private var registered = false
    private var lastTimestampNs = 0L

    @Volatile
    var sensitivity: Float = 1.0f
        set(value) {
            field = value.coerceIn(0.2f, 3.0f)
        }

    val isSupported: Boolean
        get() = gyroSensor != null

    fun start(): Boolean {
        val manager = sensorManager ?: return false
        val sensor = gyroSensor ?: return false
        if (registered) return true
        lastTimestampNs = 0L
        registered = manager.registerListener(this, sensor, SensorManager.SENSOR_DELAY_GAME)
        return registered
    }

    fun stop() {
        if (!registered) return
        sensorManager?.unregisterListener(this)
        registered = false
        lastTimestampNs = 0L
    }

    override fun onSensorChanged(event: SensorEvent) {
        if (event.sensor.type != Sensor.TYPE_GYROSCOPE) return
        val ts = event.timestamp
        if (lastTimestampNs == 0L) {
            lastTimestampNs = ts
            return
        }
        val dtSec = ((ts - lastTimestampNs) * NS_TO_SEC).coerceIn(0f, MAX_DT_SEC)
        lastTimestampNs = ts
        if (dtSec <= 0f) return

        val rawPitch = event.values[0]
        val rawYaw = event.values[1]
        val filteredYaw = if (abs(rawYaw) < DEADZONE_RAD_S) 0f else rawYaw
        val filteredPitch = if (abs(rawPitch) < DEADZONE_RAD_S) 0f else rawPitch
        if (filteredYaw == 0f && filteredPitch == 0f) return

        val scale = RAD_TO_DEG * dtSec * sensitivity
        onLookDeltaDeg(-filteredYaw * scale, -filteredPitch * scale)
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) {
        // No-op: accuracy drops are mitigated by deadzone filtering.
    }

    companion object {
        private const val NS_TO_SEC = 1e-9f
        private const val MAX_DT_SEC = 0.05f
        private const val DEADZONE_RAD_S = 0.015f
        private const val RAD_TO_DEG = 57.29578f
    }
}
