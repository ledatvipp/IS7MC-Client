package net.is7mc.ldclient

import net.is7mc.ldclient.core.AndroidRenderer
import net.is7mc.ldclient.core.MobileRuntimeConfig
import net.is7mc.ldclient.core.PvpPresetId
import net.is7mc.ldclient.core.validateOfflineName
import net.is7mc.ldclient.engine.TouchButtonId
import net.is7mc.ldclient.engine.TouchLayout
import net.is7mc.ldclient.engine.TouchLayoutPreset
import net.is7mc.ldclient.engine.defaultTouchLayout
import net.is7mc.ldclient.platform.CrashReporter
import net.is7mc.ldclient.platform.GameFileManager
import net.is7mc.ldclient.platform.GamepadInputMapper
import net.is7mc.ldclient.platform.SafeLinks
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AndroidCoreContractTest {
    @Test
    fun offlineNameValidationEnforcesBoundsAndCharset() {
        assertNull(validateOfflineName("ab"))
        assertNull(validateOfflineName("bad name"))
        assertNull(validateOfflineName("too_long_player_name_123"))
        assertEquals("IS7_Player", validateOfflineName("  IS7_Player  "))
    }

    @Test
    fun pvpPresetWireRoundTripFallsBackSafely() {
        assertEquals(PvpPresetId.PVP_FPS, PvpPresetId.fromWire("pvp-fps"))
        assertEquals(PvpPresetId.PVP_PRO, PvpPresetId.fromWire("pvp-pro"))
        assertEquals(PvpPresetId.FPS_BOOST, PvpPresetId.fromWire("unknown"))
    }

    @Test
    fun touchLayoutJsonRoundTripClampsOutOfRangeValues() {
        val raw = """
            {
              "preset": "claw-4-finger",
              "global_scale": 9.0,
              "global_opacity": 0.05,
              "buttons": [
                { "id": "attack", "x": 1.5, "y": -0.2, "scale": 4.0, "opacity": 0.01, "visible": true }
              ]
            }
        """.trimIndent()
        val parsed = TouchLayout.fromJsonString(raw)
        assertEquals(TouchLayoutPreset.CLAW_4_FINGER, parsed.preset)
        assertEquals(2.0f, parsed.globalScale, 0.001f)
        assertEquals(0.2f, parsed.globalOpacity, 0.001f)
        val attack = parsed.buttons.first { it.id == TouchButtonId.ATTACK }
        assertEquals(1.0f, attack.x, 0.001f)
        assertEquals(0.0f, attack.y, 0.001f)
        assertEquals(2.0f, attack.scale, 0.001f)
        assertEquals(0.2f, attack.opacity, 0.001f)

        val rebuilt = TouchLayout.fromJsonObject(parsed.toJsonObject())
        assertEquals(parsed.preset, rebuilt.preset)
        assertNotNull(defaultTouchLayout(TouchLayoutPreset.LEFT_HANDED).buttons.firstOrNull())
    }

    @Test
    fun torchDpadPresetAndPrettyJsonRoundTripWork() {
        val torch = defaultTouchLayout(TouchLayoutPreset.TORCH_DPAD)
        assertEquals(TouchLayoutPreset.TORCH_DPAD, torch.preset)
        assertTrue(torch.buttons.any { it.id == TouchButtonId.VIRTUAL_MOUSE })
        val reparsed = TouchLayout.fromJsonString(torch.toPrettyJsonString())
        assertEquals(TouchLayoutPreset.TORCH_DPAD, reparsed.preset)
    }

    @Test
    fun mobileRuntimeConfigClampsBoundsAndMapsRenderers() {
        val raw = org.json.JSONObject()
            .put("renderer", "VULKAN")
            .put("resolution_scale", 25)
            .put("gyro_enabled", true)
            .put("gyro_sensitivity", 8.0)
            .put("virtual_mouse_speed", 0.05)
        val parsed = MobileRuntimeConfig.fromJsonObject(raw)
        assertEquals(AndroidRenderer.VULKAN, parsed.renderer)
        assertEquals(50, parsed.resolutionScale)
        assertTrue(parsed.gyroEnabled)
        assertEquals(3.0f, parsed.gyroSensitivity, 0.001f)
        assertEquals(0.4f, parsed.virtualMouseSpeed, 0.001f)
        assertEquals(AndroidRenderer.AUTO, AndroidRenderer.fromWire("directx"))
    }

    @Test
    fun gamepadRadialDeadzoneZeroesJitterAndNormalizesFullThrow() {
        val (dx0, dy0) = GamepadInputMapper.applyRadialDeadzone(0.08f, -0.05f, 0.15f)
        assertEquals(0f, dx0, 0.0001f)
        assertEquals(0f, dy0, 0.0001f)

        val (dx1, dy1) = GamepadInputMapper.applyRadialDeadzone(1.0f, 0f, 0.15f)
        assertEquals(1.0f, dx1, 0.001f)
        assertEquals(0f, dy1, 0.001f)
    }

    @Test
    fun safeLinksAllowlistBlocksHttpAndUntrustedHosts() {
        assertTrue(SafeLinks.isAllowedUrl("https://www.is7mc.net/"))
        assertTrue(SafeLinks.isAllowedUrl("https://github.com/ledatvipp/IS7MC-Client"))
        assertTrue(SafeLinks.isAllowedUrl("https://login.microsoftonline.com/consumers/oauth2"))
        assertFalse(SafeLinks.isAllowedUrl("http://www.is7mc.net/"))
        assertFalse(SafeLinks.isAllowedUrl("https://evil.example.com/phish"))
    }

    @Test
    fun zipEntryGuardBlocksTraversalAndAbsolutePaths() {
        assertTrue(GameFileManager.isSafeZipEntryName("assets/minecraft/textures/block/stone.png"))
        assertFalse(GameFileManager.isSafeZipEntryName("../evil.jar"))
        assertFalse(GameFileManager.isSafeZipEntryName("/etc/passwd"))
        assertFalse(GameFileManager.isSafeZipEntryName("C:\\Windows\\system32\\cmd.exe"))
        assertFalse(GameFileManager.isSafeZipEntryName("packs/../../escape.txt"))
    }

    @Test
    fun crashReporterRedactsTokensEmailsAndPrivatePaths() {
        val input = "Authorization: abc.def.ghi user=player@example.com path=/data/user/0/net.is7mc.ldclient/files"
        val out = CrashReporter.redactSensitiveText(input)
        assertFalse(out.contains("abc.def.ghi"))
        assertFalse(out.contains("player@example.com"))
        assertFalse(out.contains("/data/user/0/net.is7mc.ldclient"))
        assertTrue(out.contains("[REDACTED]"))
        assertTrue(out.contains("[REDACTED_EMAIL]"))
    }
}
