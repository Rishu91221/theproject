package com.platform.client.anti

import java.io.File

object AntiFrida {
    fun isFridaRunning(): Boolean = try {
        val maps = File("/proc/self/maps").readText()
        maps.contains("frida") || maps.contains("gum-js-loop") || maps.contains("gmain")
    } catch (_: Exception) { false }
}
