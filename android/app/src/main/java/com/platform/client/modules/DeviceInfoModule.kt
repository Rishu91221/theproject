package com.platform.client.modules

import android.content.Context
import android.os.Build
import android.provider.Settings
import kotlinx.serialization.json.*

class DeviceInfoModule : Module {
    override val name = "device_info"
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        return buildJsonObject {
            put("status", "ok")
            put("manufacturer", Build.MANUFACTURER)
            put("model", Build.MODEL)
            put("brand", Build.BRAND)
            put("device", Build.DEVICE)
            put("sdk", Build.VERSION.SDK_INT)
            put("release", Build.VERSION.RELEASE)
            put("fingerprint", Build.FINGERPRINT)
            put(
                "android_id",
                Settings.Secure.getString(ctx.contentResolver, Settings.Secure.ANDROID_ID) ?: ""
            )
        }
    }
}
