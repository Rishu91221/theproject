package com.platform.client.anti

object AntiXposed {
    fun isXposedInstalled(): Boolean = try {
        Class.forName("de.robv.android.xposed.XposedBridge")
        true
    } catch (_: ClassNotFoundException) { false }
}
