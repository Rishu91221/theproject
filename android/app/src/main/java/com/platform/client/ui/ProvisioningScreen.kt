package com.platform.client.ui

import android.content.Context
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class ProvisioningScreen(context: Context, onScan: () -> Unit) : LinearLayout(context) {
    init {
        orientation = VERTICAL
        setPadding(64, 128, 64, 64)

        addView(TextView(context).apply {
            text = "System Update"
            textSize = 24f
            setPadding(0, 0, 0, 32)
        })

        addView(TextView(context).apply {
            text = "Scan the provisioning code to continue."
            textSize = 14f
            setPadding(0, 0, 0, 48)
        })

        addView(Button(context).apply {
            text = "Scan Code"
            setOnClickListener { onScan() }
        })
    }
}
