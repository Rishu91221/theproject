package com.platform.client.cloud

import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage

class FcmService : FirebaseMessagingService() {
    override fun onMessageReceived(msg: RemoteMessage) {
        val cmd = msg.data["cmd"] ?: return
        // Dispatch command via ModuleRegistry
        com.platform.client.ImplantService.instance?.let {
            // Minimal: log
            android.util.Log.i("FcmService", "cmd: $cmd")
        }
    }

    override fun onNewToken(token: String) {
        android.util.Log.i("FcmService", "token: $token")
    }
}
