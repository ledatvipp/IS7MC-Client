package net.is7mc.ldclient.platform

import android.view.MotionEvent
import android.view.View

/**
 * Captures relative hardware mouse movement, buttons, and wheel events on API 26+.
 * Always releases capture cleanly when menus open or the host Activity is destroyed.
 */
class MouseCaptureController(
    private val onPointerDelta: (dx: Float, dy: Float, scrollY: Float, buttons: Int) -> Unit,
    private val onCaptureChanged: (captured: Boolean) -> Unit = {},
) {
    private var attachedView: View? = null

    fun attach(view: View) {
        detach()
        attachedView = view
        view.isFocusable = true
        view.isFocusableInTouchMode = true
        view.setOnCapturedPointerListener { _, event ->
            handleCapturedMotion(event)
        }
    }

    fun requestCapture() {
        val view = attachedView ?: return
        view.requestFocus()
        view.requestPointerCapture()
        onCaptureChanged(true)
    }

    fun releaseCapture() {
        val view = attachedView ?: return
        if (view.hasPointerCapture()) {
            view.releasePointerCapture()
        }
        onCaptureChanged(false)
    }

    fun detach() {
        val view = attachedView ?: return
        if (view.hasPointerCapture()) {
            view.releasePointerCapture()
        }
        view.setOnCapturedPointerListener(null)
        attachedView = null
    }

    private fun handleCapturedMotion(event: MotionEvent): Boolean {
        val scrollY = when (event.actionMasked) {
            MotionEvent.ACTION_SCROLL -> event.getAxisValue(MotionEvent.AXIS_VSCROLL)
            else -> 0f
        }
        onPointerDelta(event.x, event.y, scrollY, event.buttonState)
        return true
    }
}
