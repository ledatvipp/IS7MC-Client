package net.is7mc.ldclient.engine

import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.os.Bundle
import android.view.Choreographer
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.widget.FrameLayout
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.ViewCompositionStrategy
import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.Is7mcTheme
import net.is7mc.ldclient.core.MobileRuntimeConfig
import net.is7mc.ldclient.platform.ActiveInputSource
import net.is7mc.ldclient.platform.GamepadInputMapper
import net.is7mc.ldclient.platform.GyroscopeLookController
import net.is7mc.ldclient.platform.ImeTextMirror
import net.is7mc.ldclient.platform.ImmersiveController
import net.is7mc.ldclient.platform.MouseCaptureController
import org.json.JSONObject
import java.io.File
import java.util.Locale

/**
 * Isolated full-screen host Activity for M2 (Horizon Vulkan) and M3 (Classic Android JVM).
 * Supports `EXTRA_EDIT_HUD_ONLY = true`, 3x3 wireframe D-pad, chat portrait SWAP mode,
 * virtual mouse mode, gyroscope camera look, live FPS/RAM readout, and SAF layout JSON I/O.
 */
class EngineHostActivity : ComponentActivity(), SurfaceHolder.Callback {
    private var surfaceView: SurfaceView? = null
    private var surfaceAttached: Boolean = false
    private var editHudOnly: Boolean = false
    private var touchLayout by mutableStateOf(defaultTouchLayout(TouchLayoutPreset.TORCH_DPAD))
    private var mobileConfig by mutableStateOf(MobileRuntimeConfig())
    private var activeInput by mutableStateOf(ActiveInputSource.TOUCH)
    private var chatModeOpen by mutableStateOf(false)
    private var isPortraitChat by mutableStateOf(false)
    private var virtualMouseActive by mutableStateOf(false)
    private var telemetryText by mutableStateOf("FPS: --\nRAM: -- GiB")

    private var frameCount = 0
    private var lastSampleNs = 0L
    private var samplingActive = false

    private val frameCallback = object : Choreographer.FrameCallback {
        override fun doFrame(frameTimeNanos: Long) {
            if (!samplingActive) return
            if (lastSampleNs == 0L) {
                lastSampleNs = frameTimeNanos
            }
            frameCount++
            val elapsedNs = frameTimeNanos - lastSampleNs
            if (elapsedNs >= 1_000_000_000L) {
                val fps = ((frameCount * 1_000_000_000L) / elapsedNs).toInt().coerceAtLeast(0)
                val rt = Runtime.getRuntime()
                val usedBytes = (rt.totalMemory() - rt.freeMemory()).coerceAtLeast(0L)
                val usedGib = usedBytes.toDouble() / (1024.0 * 1024.0 * 1024.0)
                telemetryText = String.format(Locale.US, "FPS: %d\nRAM: %.2f GiB", fps, usedGib)
                frameCount = 0
                lastSampleNs = frameTimeNanos
            }
            Choreographer.getInstance().postFrameCallback(this)
        }
    }

    private val importLayoutLauncher = registerForActivityResult(
        ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            runCatching {
                contentResolver.openInputStream(uri)?.bufferedReader()?.use { it.readText() }
            }.getOrNull()?.let { raw ->
                runCatching { TouchLayout.fromJsonString(raw).clamped() }.onSuccess { imported ->
                    touchLayout = imported
                    persistLayout(imported)
                }.onFailure {
                    Toast.makeText(this, "File bố cục không hợp lệ / Invalid layout file", Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    private val exportLayoutLauncher = registerForActivityResult(
        ActivityResultContracts.CreateDocument("application/json"),
    ) { uri ->
        if (uri != null) {
            runCatching {
                contentResolver.openOutputStream(uri)?.bufferedWriter()?.use {
                    it.write(touchLayout.toPrettyJsonString())
                }
            }
        }
    }

    private val mouseCapture = MouseCaptureController(
        onPointerDelta = { _, _, _, _ ->
            activeInput = ActiveInputSource.MOUSE
        },
    )

    private val imeMirror = ImeTextMirror(
        onTextChanged = { /* Forward composed text to engine chat buffer in M2/M3 */ },
        onSubmit = { /* Submit chat line to engine in M2/M3 */ },
    )

    private lateinit var gyroController: GyroscopeLookController

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        ImmersiveController.apply(this)

        editHudOnly = intent?.getBooleanExtra(EXTRA_EDIT_HUD_ONLY, false) ?: false
        touchLayout = loadPersistedLayout()
        mobileConfig = loadPersistedMobileConfig()

        gyroController = GyroscopeLookController(this) { _, _ ->
            // M2/M3: Forward yaw/pitch deltas into engine camera input queue.
        }.apply {
            sensitivity = mobileConfig.gyroSensitivity
        }

        val root = FrameLayout(this)
        val surface = SurfaceView(this).apply {
            holder.addCallback(this@EngineHostActivity)
        }
        surfaceView = surface
        root.addView(surface)

        mouseCapture.attach(surface)
        imeMirror.attachTo(root)

        val overlay = ComposeView(this).apply {
            setViewCompositionStrategy(ViewCompositionStrategy.DisposeOnViewTreeLifecycleDestroyed)
            setContent {
                Is7mcTheme {
                    TouchControlOverlay(
                        layout = touchLayout,
                        isEditing = editHudOnly,
                        visible = editHudOnly || activeInput == ActiveInputSource.TOUCH,
                        onLayoutChange = { touchLayout = it },
                        onSaveAndExit = {
                            persistLayout(touchLayout)
                            finish()
                        },
                        onCancel = { finish() },
                        onButtonAction = { id, pressed ->
                            if (pressed && id == TouchButtonId.CHAT && !editHudOnly) {
                                openChatMode()
                            }
                        },
                        mobileConfig = mobileConfig,
                        telemetryText = telemetryText,
                        chatModeOpen = chatModeOpen,
                        isPortraitChat = isPortraitChat,
                        virtualMouseActive = virtualMouseActive,
                        onToggleChatMode = { open ->
                            if (open) openChatMode() else closeChatMode()
                        },
                        onToggleChatPortraitSwap = { toggleChatPortraitSwap() },
                        onToggleVirtualMouse = { virtualMouseActive = !virtualMouseActive },
                        onQuickCommand = { cmd ->
                            imeMirror.setText("$cmd ")
                        },
                        onExportLayoutJson = {
                            exportLayoutLauncher.launch("is7mc-touch-layout.json")
                        },
                        onImportLayoutJson = {
                            importLayoutLauncher.launch(arrayOf("application/json", "text/plain"))
                        },
                    )
                }
            }
        }
        root.addView(overlay)
        setContentView(root)
    }

    private fun openChatMode() {
        chatModeOpen = true
        imeMirror.showKeyboard()
    }

    private fun closeChatMode() {
        chatModeOpen = false
        imeMirror.hideKeyboard()
        if (isPortraitChat) {
            isPortraitChat = false
            requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        }
    }

    private fun toggleChatPortraitSwap() {
        isPortraitChat = !isPortraitChat
        requestedOrientation = if (isPortraitChat) {
            ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
        } else {
            ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            ImmersiveController.apply(this)
        }
    }

    override fun onResume() {
        super.onResume()
        if (!editHudOnly) {
            mouseCapture.requestCapture()
            if (mobileConfig.gyroEnabled && gyroController.isSupported) {
                gyroController.sensitivity = mobileConfig.gyroSensitivity
                gyroController.start()
            }
        }
        if (mobileConfig.showPerfHud && !samplingActive) {
            samplingActive = true
            frameCount = 0
            lastSampleNs = 0L
            Choreographer.getInstance().postFrameCallback(frameCallback)
        }
    }

    override fun onPause() {
        samplingActive = false
        Choreographer.getInstance().removeFrameCallback(frameCallback)
        gyroController.stop()
        mouseCapture.releaseCapture()
        super.onPause()
    }

    override fun dispatchTouchEvent(ev: MotionEvent): Boolean {
        activeInput = ActiveInputSource.TOUCH
        return super.dispatchTouchEvent(ev)
    }

    override fun dispatchGenericMotionEvent(ev: MotionEvent): Boolean {
        if (GamepadInputMapper.isGamepadDevice(ev.device)) {
            activeInput = ActiveInputSource.GAMEPAD
            GamepadInputMapper.mapMotionEvent(ev)
            return true
        }
        return super.dispatchGenericMotionEvent(ev)
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        GamepadInputMapper.detectSource(event)?.let { src ->
            if (!editHudOnly) activeInput = src
        }
        return super.dispatchKeyEvent(event)
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        surfaceAttached = true
        // M2/M3: Attach native ANativeWindow / EGL surface here once engine binaries are verified.
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (!surfaceAttached || width <= 0 || height <= 0) return
        // M2/M3: Forward swapchain resize safely on the render thread.
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceAttached = false
        // M2/M3: Block until native renderer releases ANativeWindow before returning.
    }

    override fun onDestroy() {
        samplingActive = false
        Choreographer.getInstance().removeFrameCallback(frameCallback)
        gyroController.stop()
        mouseCapture.detach()
        imeMirror.detach()
        surfaceView?.holder?.removeCallback(this)
        surfaceView = null
        ImmersiveController.restore(this)
        super.onDestroy()
    }

    private fun layoutFile(): File = File(filesDir, LAYOUT_FILE_NAME)

    private fun loadPersistedLayout(): TouchLayout {
        if (CoreBridge.isLoaded()) {
            try {
                val resp = JSONObject(
                    CoreBridge.dispatchJson(JSONObject().put("command", "get_touch_layout").toString()),
                )
                val data = resp.optJSONObject("data")
                if (resp.optBoolean("ok", false) && data != null) {
                    return TouchLayout.fromJsonObject(data)
                }
            } catch (_: Exception) {
                // Fall through to app-private fallback file.
            }
        }
        val file = layoutFile()
        if (!file.isFile) return defaultTouchLayout(TouchLayoutPreset.TORCH_DPAD)
        return runCatching { TouchLayout.fromJsonString(file.readText()) }
            .getOrDefault(defaultTouchLayout(TouchLayoutPreset.TORCH_DPAD))
    }

    private fun loadPersistedMobileConfig(): MobileRuntimeConfig {
        if (CoreBridge.isLoaded()) {
            try {
                val resp = JSONObject(
                    CoreBridge.dispatchJson(
                        JSONObject().put("command", "get_android_mobile_config").toString(),
                    ),
                )
                val data = resp.optJSONObject("data")
                if (resp.optBoolean("ok", false) && data != null) {
                    return MobileRuntimeConfig.fromJsonObject(data)
                }
            } catch (_: Exception) {
                // Fall through to app-private fallback file.
            }
        }
        val fallback = File(filesDir, SHELL_STATE_FILE_NAME)
        if (!fallback.isFile) return MobileRuntimeConfig()
        return runCatching {
            val obj = JSONObject(fallback.readText())
            val mc = obj.optJSONObject("mobileConfig") ?: return MobileRuntimeConfig()
            MobileRuntimeConfig.fromJsonObject(mc)
        }.getOrDefault(MobileRuntimeConfig())
    }

    private fun persistLayout(layout: TouchLayout) {
        val safe = layout.clamped()
        if (CoreBridge.isLoaded()) {
            runCatching {
                val req = JSONObject()
                    .put("command", "save_touch_layout")
                    .put("layout", safe.toJsonObject())
                    .toString()
                CoreBridge.dispatchJson(req)
            }
        }
        runCatching {
            val target = layoutFile()
            val tmp = File(filesDir, "$LAYOUT_FILE_NAME.tmp")
            tmp.writeText(safe.toPrettyJsonString())
            if (!tmp.renameTo(target)) {
                tmp.copyTo(target, overwrite = true)
                tmp.delete()
            }
        }
    }

    companion object {
        const val EXTRA_EDIT_HUD_ONLY = "edit_hud_only"
        const val LAYOUT_FILE_NAME = "android-touch-layout.json"
        private const val SHELL_STATE_FILE_NAME = "android-shell-state.json"

        fun createHudEditorIntent(context: Context): Intent {
            return Intent(context, EngineHostActivity::class.java).apply {
                putExtra(EXTRA_EDIT_HUD_ONLY, true)
            }
        }
    }
}
