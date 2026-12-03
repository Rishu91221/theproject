package com.platform.client.modules

import android.content.Context
import android.content.pm.PackageManager
import kotlinx.serialization.json.*

class AppListModule : Module {
    override val name = "app_list"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val pm = ctx.packageManager
        val apps = pm.getInstalledPackages(0).map { pkg ->
            buildJsonObject {
                put("package", pkg.packageName)
                put("name", pkg.applicationInfo?.loadLabel(pm)?.toString() ?: "")
                put("version", pkg.versionName ?: "")
            }
        }
        return buildJsonObject {
            put("status", "ok")
            put("count", apps.size)
            put("apps", JsonArray(apps))
        }
    }
}
