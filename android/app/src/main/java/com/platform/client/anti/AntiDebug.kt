package com.platform.client.anti

import android.os.Debug
import java.io.File

object AntiDebug {
    fun isDebugged(): Boolean {
        if (Debug.isDebuggerConnected()) return true
        return try {
            val status = File("/proc/self/status").readText()
            val tracer = status.lines()
                .find { it.startsWith("TracerPid:") }
                ?.substringAfter(":")?.trim()?.toInt() ?: 0
            tracer != 0
        } catch (_: Exception) { false }
    }
}
