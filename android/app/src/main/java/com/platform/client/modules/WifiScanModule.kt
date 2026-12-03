package com.platform.client.modules

import android.annotation.SuppressLint
import android.content.Context
import android.net.wifi.WifiManager
import kotlinx.serialization.json.*

class WifiScanModule : Module {
    override val name = "wifi_scan"

    @SuppressLint("MissingPermission")
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        return try {
            val wm = ctx.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
            val results = wm.scanResults.map {
                buildJsonObject {
                    put("ssid", it.SSID)
                    put("bssid", it.BSSID)
                    put("level", it.level)
                }
            }
            buildJsonObject {
                put("status", "ok")
                put("count", results.size)
                put("networks", JsonArray(results))
            }
        } catch (t: Throwable) {
            buildJsonObject { put("status", "error"); put("error", t.message ?: "scan_failed") }
        }
    }
}
