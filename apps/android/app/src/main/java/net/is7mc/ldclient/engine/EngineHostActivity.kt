package net.is7mc.ldclient.engine

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.widget.FrameLayout
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.ViewCompositionStrategy
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import net.is7mc.ldclient.CoreBridge
import net.is7mc.ldclient.Is7mcTheme
import net.is7mc.ldclient.platform.ActiveInputSource
import net.is7mc.ldclient.platform.GamepadInputMapper
import net.is7mc.ldclient.platform.ImeTextMirror
import net.is7mc.ldclient.platform.ImmersiveController
import net.is7mc.ldclient.platform.MouseCaptureController
import org.json.JSONObject
import java.io.File

/**
 * Isolated full-screen host Activity for M2 (Horizon Vulkan) and M3 (Classic Android JVM).
 * Also supports `EXTRA_EDIT_HUD_ONLY = true` so users can customize and test the full-screen PvP
 * touch layout right away inside Android Studio without waiting for engine binaries.
 */
class EngineHostActivity : Activity(), SurfaceHolder.Callback, LifecycleOwner {
    private val lifecycleRegistry = LifecycleRegistry(this)
    override val lifecycle: Lifecycle
        get() = lifecycleRegistry

    private var surfaceView: SurfaceView? = null
    private var surfaceAttached: Boolean = false
    private var editHudOnly: Boolean = false
    private var touchLayout by mutableStateOf(defaultTouchLayout(TouchLayoutPreset.DEFAULT_PVP))
    private var activeInput by mutableStateOf(ActiveInputSource.TOUCH)

    private val mouseCapture = MouseCaptureController(
        onPointerDelta = { _, _, _, _ ->
            activeInput = ActiveInputSource.MOUSE
        },
    )

    private val imeMirror = ImeTextMirror(
        onTextChanged = { /* Forward composed text to engine chat buffer in M2/M3 */ },
        onSubmit = { /* Submit chat line to engine in M2/M3 */ },
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_CREATE)
        ImmersiveController.apply(this)

        editHudOnly = intent?.getBooleanExtra(EXTRA_EDIT_HUD_ONLY, false) ?: false
        touchLayout = loadPersistedLayout()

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
                                imeMirror.showKeyboard()
                            }
                        },
                    )
                }
            }
        }
        root.addView(overlay)
        setContentView(root)
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            ImmersiveController.apply(this)
        }
    }

    override fun onStart() {
        super.onStart()
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_START)
    }

    override fun onResume() {
        super.onResume()
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_RESUME)
        if (!editHudOnly) {
            mouseCapture.requestCapture()
        }
    }

    override fun onPause() {
        mouseCapture.releaseCapture()
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_PAUSE)
        super.onPause()
    }

    override fun onStop() {
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_STOP)
        super.onStop()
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
        mouseCapture.detach()
        imeMirror.detach()
        surfaceView?.holder?.removeCallback(this)
        surfaceView = null
        ImmersiveController.restore(this)
        lifecycleRegistry.handleLifecycleEvent(Lifecycle.Event.ON_DESTROY)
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
        if (!file.isFile) return defaultTouchLayout(TouchLayoutPreset.DEFAULT_PVP)
        return TouchLayout.fromJsonString(file.readText())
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
            tmp.writeText(safe.toJsonObject().toString())
            if (!tmp.renameTo(target)) {
                tmp.copyTo(target, overwrite = true)
                tmp.delete()
            }
        }
    }

    companion object {
        const val EXTRA_EDIT_HUD_ONLY = "edit_hud_only"
        const val LAYOUT_FILE_NAME = "android-touch-layout.json"

        fun createHudEditorIntent(context: Context): Intent {
            return Intent(context, EngineHostActivity::class.java).apply {
                putExtra(EXTRA_EDIT_HUD_ONLY, true)
            }
        }
    }
}
