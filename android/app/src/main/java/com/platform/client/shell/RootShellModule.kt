package com.platform.client.shell

import android.content.Context
import com.platform.client.modules.Module
import kotlinx.serialization.json.*

class RootShellModule : Module {
    override val name = "root_shell"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val cmd = args["cmd"]?.jsonPrimitive?.content ?: return err("no_cmd")
        return try {
            val proc = Runtime.getRuntime().exec(arrayOf("su", "-c", cmd))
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
            err("su_failed:${t.message}")
        }
    }

    private fun err(msg: String) = buildJsonObject {
        put("status", "error"); put("error", msg)
    }
}
