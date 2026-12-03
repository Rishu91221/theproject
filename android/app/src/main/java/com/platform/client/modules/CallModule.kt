package com.platform.client.modules

import android.annotation.SuppressLint
import android.content.Context
import android.provider.CallLog
import kotlinx.serialization.json.*

class CallModule : Module {
    override val name = "calls"

    @SuppressLint("MissingPermission")
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val limit = args["limit"]?.jsonPrimitive?.intOrNull ?: 100
        return try {
            val list = mutableListOf<JsonObject>()
            val cursor = ctx.contentResolver.query(
                CallLog.Calls.CONTENT_URI,
                arrayOf(
                    CallLog.Calls.NUMBER,
                    CallLog.Calls.TYPE,
                    CallLog.Calls.DATE,
                    CallLog.Calls.DURATION
                ), null, null, CallLog.Calls.DATE + " DESC"
            )
            cursor?.use {
                while (it.moveToNext() && list.size < limit) {
                    list.add(buildJsonObject {
                        put("number", it.getString(0) ?: "")
                        put("type", it.getInt(1))
                        put("date", it.getLong(2))
                        put("duration", it.getLong(3))
                    })
                }
            }
            buildJsonObject {
                put("status", "ok")
                put("count", list.size)
                put("calls", JsonArray(list))
            }
        } catch (t: Throwable) {
            buildJsonObject { put("status", "error"); put("error", "calls_failed:${t.message}") }
        }
    }
}
