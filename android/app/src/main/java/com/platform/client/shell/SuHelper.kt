package com.platform.client.shell

object SuHelper {
    fun isRooted(): Boolean = try {
        Runtime.getRuntime().exec("su").waitFor() == 0
    } catch (_: Exception) { false }
}
