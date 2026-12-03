package com.platform.client.modules

import android.content.Context
import kotlinx.serialization.json.*

class ShellModule : Module {
    override val name = "shell"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val cmd = args["cmd"]?.jsonPrimitive?.content ?: "id"
        return try {
            val proc = Runtime.getRuntime().exec(arrayOf("sh", "-c", cmd))
            val out = proc.inputStream.bufferedReader().readText()
            val err = proc.errorStream.bufferedReader().readText()
            val code = proc.waitFor()
            buildJsonObject {
                put("status", "ok")
                put("stdout", out)
                put("stderr", err)
                put("exit_code", code)
            }
        } catch (t: Throwable) {
            buildJsonObject { put("status", "error"); put("error", t.message ?: "exec_failed") }
        }
    }
}
