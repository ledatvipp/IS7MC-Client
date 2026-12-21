package net.is7mc.ldclient.engine

import android.app.Activity
import android.os.Bundle
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.WindowManager

/**
 * Isolated full-screen host Activity for M2 (Horizon Native Vulkan) and M3 (Classic Android JVM).
 * Holds zero static references to [Activity] or [SurfaceHolder] and always unregisters its
 * callback in [onDestroy] to prevent surface/memory leaks across configuration changes.
 */
class EngineHostActivity : Activity(), SurfaceHolder.Callback {
    private var surfaceView: SurfaceView? = null
    private var surfaceAttached: Boolean = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val view = SurfaceView(this).apply {
            holder.addCallback(this@EngineHostActivity)
        }
        surfaceView = view
        setContentView(view)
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
        surfaceView?.holder?.removeCallback(this)
        surfaceView = null
        window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        super.onDestroy()
    }
}
