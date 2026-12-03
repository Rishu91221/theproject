package com.platform.client.core

import java.security.MessageDigest

object DeviceAuth {
    fun authKey(psk: String, deviceId: String): ByteArray =
        CryptoLayer.hkdf(psk.toByteArray(), deviceId.toByteArray(), "c2-device-auth-v4".toByteArray())

    fun sign(psk: String, deviceId: String, method: String, path: String,
             timestamp: String, counter: String, body: ByteArray): String {
        val bodyHash = CryptoLayer.hex(MessageDigest.getInstance("SHA-256").digest(body))
        val canonical = "$method\n$path\n$timestamp\n$counter\n$bodyHash"
        return CryptoLayer.hex(CryptoLayer.hmac(authKey(psk, deviceId), canonical.toByteArray()))
    }
}
