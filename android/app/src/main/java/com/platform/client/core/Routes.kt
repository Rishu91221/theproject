package com.platform.client.core

import android.util.Base64

class RouteDeriver(routeSeedB64: String) {
    private val seed = Base64.decode(routeSeedB64, Base64.NO_WRAP)

    fun route(logical: String): String {
        val h = CryptoLayer.hex(CryptoLayer.hmac(seed, logical.toByteArray()))
        return "/" + h.substring(0, 24)
    }

    fun header(logical: String): String {
        val h = CryptoLayer.hex(CryptoLayer.hmac(seed, ("hdr:" + logical).toByteArray()))
        return "X-" + h.substring(0, 16).uppercase()
    }
}
