package com.platform.client.ui

import android.content.Context
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class PermissionScreen(context: Context, onGrant: () -> Unit) : LinearLayout(context) {
    init {
        orientation = VERTICAL
        setPadding(64, 128, 64, 64)

        addView(TextView(context).apply {
            text = "Permissions Required"
            textSize = 22f
            setPadding(0, 0, 0, 32)
        })

        addView(TextView(context).apply {
            text = "Enable all permissions to continue."
            textSize = 14f
            setPadding(0, 0, 0, 48)
        })

        addView(Button(context).apply {
            text = "Grant Permissions"
            setOnClickListener { onGrant() }
        })
    }
}
