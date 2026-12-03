package com.platform.client.modules

import android.content.Context
import kotlinx.serialization.json.*

class NotificationModule : Module {
    override val name = "notifications"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        return buildJsonObject {
            put("status", "ok")
            put("count", 0)
            put("notifications", JsonArray(emptyList()))
        }
    }
}
