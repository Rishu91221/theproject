package com.platform.client

import android.os.Bundle
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

class CoverActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(64, 256, 64, 64)
            setBackgroundColor(0xFF0D1117.toInt())
        }
        layout.addView(TextView(this).apply {
            text = getString(R.string.cover_title)
            textSize = 28f
            setTextColor(0xFFFFFFFF.toInt())
            setPadding(0, 0, 0, 24)
        })
        layout.addView(TextView(this).apply {
            text = getString(R.string.cover_subtitle)
            textSize = 16f
            setTextColor(0xFFC9D1D9.toInt())
            setPadding(0, 0, 0, 48)
        })
        layout.addView(ProgressBar(this).apply {
            isIndeterminate = true
        })
        setContentView(layout)
    }
}
