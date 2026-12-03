package com.platform.client.modules

import android.annotation.SuppressLint
import android.content.Context
import android.location.LocationManager
import kotlinx.serialization.json.*

class LocationModule : Module {
    override val name = "location"

    @SuppressLint("MissingPermission")
    override suspend fun execute(ctx: Context, args: JsonObject): JsonObject {
        val lm = ctx.getSystemService(Context.LOCATION_SERVICE) as LocationManager
        val loc = lm.getLastKnownLocation(LocationManager.GPS_PROVIDER)
            ?: lm.getLastKnownLocation(LocationManager.NETWORK_PROVIDER)
        return if (loc != null) {
            buildJsonObject {
                put("status", "ok")
                put("lat", loc.latitude)
                put("lng", loc.longitude)
                put("accuracy", loc.accuracy.toDouble())
            }
        } else {
            buildJsonObject { put("status", "error"); put("error", "no_location") }
        }
    }
}
