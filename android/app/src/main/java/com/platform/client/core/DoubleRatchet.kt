package com.platform.client.core

class DoubleRatchet private constructor(
    private var sendChain: ByteArray,
    private var recvChain: ByteArray,
) {
    var sendSeq = 0
    var recvSeq = 0

    companion object {
        fun init(rootKey: ByteArray, sendChain: ByteArray, recvChain: ByteArray): DoubleRatchet =
            DoubleRatchet(sendChain, recvChain)

        fun deserialize(json: String): DoubleRatchet? {
            return try {
                val obj = kotlinx.serialization.json.Json.parseToJsonElement(json).jsonObject
                val send = CryptoLayer.b64d(obj["send"]!!.jsonPrimitive.content)
                val recv = CryptoLayer.b64d(obj["recv"]!!.jsonPrimitive.content)
                val dr = DoubleRatchet(send, recv)
                dr.sendSeq = obj["sendSeq"]?.jsonPrimitive?.int ?: 0
                dr.recvSeq = obj["recvSeq"]?.jsonPrimitive?.int ?: 0
                dr
            } catch (_: Exception) { null }
        }
    }

    fun encrypt(plaintext: ByteArray, aad: ByteArray): String {
        val mk = CryptoLayer.hmac(sendChain, byteArrayOf(1))
        sendChain = CryptoLayer.hmac(sendChain, byteArrayOf(2))
        sendSeq++
        val ciphertext = CryptoLayer.aesGcmEncrypt(mk, plaintext, aad)
        return CryptoLayer.b64(ciphertext)
    }

    fun decrypt(token: String, aad: ByteArray): ByteArray? {
        return try {
            val ciphertext = CryptoLayer.b64d(token)
            val mk = CryptoLayer.hmac(recvChain, byteArrayOf(1))
            recvChain = CryptoLayer.hmac(recvChain, byteArrayOf(2))
            recvSeq++
            CryptoLayer.aesGcmDecrypt(mk, ciphertext, aad)
        } catch (_: Throwable) { null }
    }

    fun serialize(): String {
        return kotlinx.serialization.json.buildJsonObject {
            put("send", kotlinx.serialization.json.JsonPrimitive(CryptoLayer.b64(sendChain)))
            put("recv", kotlinx.serialization.json.JsonPrimitive(CryptoLayer.b64(recvChain)))
            put("sendSeq", kotlinx.serialization.json.JsonPrimitive(sendSeq))
            put("recvSeq", kotlinx.serialization.json.JsonPrimitive(recvSeq))
        }.toString()
    }
}
