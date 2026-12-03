package com.platform.client.modules

import android.annotation.SuppressLint
import android.content.Context
import android.telephony.SmsManager
import kotlinx.serialization.json.*

class SmsSendModule : Module {
    override val name = "sms_send"

    @SuppressLint("MissingPermission")
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val to = args["to"]?.jsonPrimitive?.content ?: return err("no_to")
        val text = args["text"]?.jsonPrimitive?.content ?: return err("no_text")
        return try {
            val sm = ctx.getSystemService(Context.SMS_SERVICE) as SmsManager
            sm.sendTextMessage(to, null, text, null, null)
            buildJsonObject { put("status", "ok") }
        } catch (t: Throwable) {
            err("sms_failed:${t.message}")
        }
    }

    private fun err(msg: String) = buildJsonObject {
        put("status", "error"); put("error", msg)
    }
}
