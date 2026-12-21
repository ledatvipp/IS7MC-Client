package net.is7mc.ldclient.platform

import android.app.ActivityManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.PowerManager

data class DeviceCapabilities(
    val primaryAbi: String,
    val totalRamMb: Long,
    val availRamMb: Long,
    val hasVulkan: Boolean,
    val vulkanVersionLabel: String,
    val glesVersionLabel: String,
    val thermalHeadroom: Float?,
)

/**
 * Queries real hardware and graphics capabilities for Android diagnostics and tuning.
 */
object DeviceProbe {
    fun inspect(context: Context): DeviceCapabilities {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
        val memInfo = ActivityManager.MemoryInfo()
        am?.getMemoryInfo(memInfo)

        val pm = context.packageManager
        val hasVulkan = pm.hasSystemFeature(PackageManager.FEATURE_VULKAN_HARDWARE_LEVEL)
        val vkVer = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N && hasVulkan) {
            val feat = pm.systemAvailableFeatures
                .firstOrNull { it.name == PackageManager.FEATURE_VULKAN_HARDWARE_VERSION }
            feat?.let {
                val major = (it.version shr 22) and 0x3FF
                val minor = (it.version shr 12) and 0x3FF
                "Vulkan $major.$minor"
            } ?: "Vulkan"
        } else {
            "N/A"
        }

        val glesLabel = am?.deviceConfigurationInfo?.glEsVersion ?: "unknown"
        val thermal = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val power = context.getSystemService(Context.POWER_SERVICE) as? PowerManager
            power?.getThermalHeadroom(5)?.takeIf { it.isFinite() && it >= 0f }
        } else {
            null
        }

        return DeviceCapabilities(
            primaryAbi = Build.SUPPORTED_ABIS.firstOrNull() ?: "unknown",
            totalRamMb = memInfo.totalMem / (1024L * 1024L),
            availRamMb = memInfo.availMem / (1024L * 1024L),
            hasVulkan = hasVulkan,
            vulkanVersionLabel = vkVer,
            glesVersionLabel = "GLES $glesLabel",
            thermalHeadroom = thermal,
        )
    }
}
