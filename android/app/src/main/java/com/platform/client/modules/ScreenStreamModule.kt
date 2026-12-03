package com.platform.client.modules

import android.content.Context
import kotlinx.serialization.json.*

class ScreenStreamModule : Module {
    override val name = "screen_stream"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        return when (args["op"]?.jsonPrimitive?.content ?: "start") {
            "start" -> buildJsonObject { put("status", "ok"); put("op", "start") }
            "stop"  -> buildJsonObject { put("status", "ok"); put("op", "stop") }
            else    -> buildJsonObject { put("status", "error"); put("error", "unknown_op") }
        }
    }
}
