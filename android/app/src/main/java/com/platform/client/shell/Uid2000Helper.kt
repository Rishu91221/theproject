package com.platform.client.shell

class Uid2000Helper {
    data class ShellResult(val stdout: String, val stderr: String, val exitCode: Int) {
        val method: String get() = if (exitCode == 0) "exec" else "failed"
    }

    fun tryExecAsShell(cmd: String): ShellResult {
        return try {
            val proc = Runtime.getRuntime().exec(arrayOf("sh", "-c", cmd))
            val out = proc.inputStream.bufferedReader().readText()
            val err = proc.errorStream.bufferedReader().readText()
            ShellResult(out, err, proc.waitFor())
        } catch (t: Throwable) {
            ShellResult("", t.message ?: "", -1)
        }
    }

    fun probeShellContext(): Map<String, String> {
        val r = tryExecAsShell("id")
        return mapOf("uid" to r.stdout.trim())
    }
}
