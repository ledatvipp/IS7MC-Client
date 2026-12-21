package net.is7mc.ldclient.platform

import android.content.Context
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.FrameLayout

/**
 * Hidden EditText bridge allowing Android IMEs (including Vietnamese Telex/VNI) to compose text
 * smoothly while the game SurfaceView stays active.
 */
class ImeTextMirror(
    private val onTextChanged: (String) -> Unit,
    private val onSubmit: (String) -> Unit,
) {
    private var field: EditText? = null
    private var watcher: TextWatcher? = null
    private var suppressing: Boolean = false

    fun attachTo(container: ViewGroup) {
        detach()
        val edit = EditText(container.context).apply {
            alpha = 0f
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            imeOptions = EditorInfo.IME_ACTION_SEND or EditorInfo.IME_FLAG_NO_FULLSCREEN
            isSingleLine = true
            visibility = View.INVISIBLE
            layoutParams = FrameLayout.LayoutParams(1, 1, Gravity.TOP or Gravity.START)
        }
        val tw = object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) {
                if (!suppressing) {
                    onTextChanged(s?.toString().orEmpty())
                }
            }
        }
        edit.addTextChangedListener(tw)
        edit.setOnEditorActionListener { v, actionId, _ ->
            if (actionId == EditorInfo.IME_ACTION_SEND || actionId == EditorInfo.IME_ACTION_DONE) {
                val value = v.text?.toString().orEmpty()
                onSubmit(value)
                clearText()
                hideKeyboard()
                true
            } else {
                false
            }
        }
        container.addView(edit)
        field = edit
        watcher = tw
    }

    fun showKeyboard(initialText: String = "") {
        val edit = field ?: return
        suppressing = true
        edit.setText(initialText)
        edit.setSelection(initialText.length)
        suppressing = false
        edit.visibility = View.VISIBLE
        edit.requestFocus()
        val imm = edit.context.getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
        imm?.showSoftInput(edit, InputMethodManager.SHOW_IMPLICIT)
    }

    fun hideKeyboard() {
        val edit = field ?: return
        val imm = edit.context.getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
        imm?.hideSoftInputFromWindow(edit.windowToken, 0)
        edit.clearFocus()
        edit.visibility = View.INVISIBLE
    }

    fun clearText() {
        val edit = field ?: return
        suppressing = true
        edit.setText("")
        suppressing = false
    }

    fun setText(value: String) {
        val edit = field ?: return
        suppressing = true
        edit.setText(value)
        edit.setSelection(value.length)
        suppressing = false
        onTextChanged(value)
    }

    fun detach() {
        val edit = field ?: return
        watcher?.let { edit.removeTextChangedListener(it) }
        edit.setOnEditorActionListener(null)
        (edit.parent as? ViewGroup)?.removeView(edit)
        watcher = null
        field = null
    }
}
