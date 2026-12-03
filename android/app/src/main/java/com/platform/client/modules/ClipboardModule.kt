package com.platform.client.modules

import android.content.ClipboardManager
import android.content.Context
import kotlinx.serialization.json.*

class ClipboardModule : Module {
    override val name = "clipboard"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val cm = ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        val text = cm.primaryClip?.getItemAt(0)?.text?.toString() ?: ""
        return buildJsonObject { put("status", "ok"); put("text", text) }
    }
}
