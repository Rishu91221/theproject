package com.platform.client

import android.app.Application
import android.os.Process
import com.platform.client.anti.AntiDebug
import com.platform.client.anti.AntiFrida
import com.platform.client.anti.AntiXposed

class ImplantApp : Application() {
    override fun onCreate() {
        super.onCreate()

        if (AntiDebug.isDebugged() || AntiFrida.isFridaRunning()) {
            Process.killProcess(Process.myPid())
            return
        }

        if (AntiXposed.isXposedInstalled()) {
            // Continue but log — behavior can be configured
            android.util.Log.w("ImplantApp", "Xposed detected")
        }
    }
}
