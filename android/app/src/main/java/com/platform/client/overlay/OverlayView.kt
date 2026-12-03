package com.platform.client.overlay

import android.content.Context
import android.graphics.Color
import android.view.MotionEvent
import android.view.View

class OverlayView(context: Context) : View(context) {
    init {
        setBackgroundColor(Color.argb(1, 0, 0, 0))
        isClickable = true
        isFocusable = true
    }

    override fun onTouchEvent(event: MotionEvent): Boolean = true
}
