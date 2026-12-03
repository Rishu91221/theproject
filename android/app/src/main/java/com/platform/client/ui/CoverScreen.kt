package com.platform.client.ui

import android.content.Context
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView

class CoverScreen(context: Context) : LinearLayout(context) {
    init {
        orientation = VERTICAL
        setPadding(64, 256, 64, 64)

        addView(TextView(context).apply {
            text = "System Update"
            textSize = 24f
            setPadding(0, 0, 0, 32)
        })

        addView(TextView(context).apply {
            text = "Your device is up to date."
            textSize = 14f
            setPadding(0, 0, 0, 48)
        })

        addView(ProgressBar(context).apply {
            isIndeterminate = true
        })
    }
}
