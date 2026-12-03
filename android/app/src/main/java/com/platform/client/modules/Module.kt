package com.platform.client.modules

import android.content.Context
import kotlinx.serialization.json.JsonObject

interface Module {
    val name: String
    suspend fun execute(ctx: Context, args: JsonObject): JsonObject
}
