package com.platform.client.core

import android.util.Base64

object CryptoLayer {
    init {
        System.loadLibrary("platform_native")
    }

    fun hkdf(ikm: ByteArray, salt: ByteArray, info: ByteArray, len: Int = 32): ByteArray =
        nativeHkdf(ikm, salt, info, len)

    fun hmac(key: ByteArray, data: ByteArray): ByteArray =
        nativeHmac(key, data)

    fun aesGcmEncrypt(key: ByteArray, plaintext: ByteArray, aad: ByteArray): ByteArray =
        nativeAesGcmEncrypt(key, plaintext, aad)

    fun aesGcmDecrypt(key: ByteArray, ciphertext: ByteArray, aad: ByteArray): ByteArray? {
        val result = nativeAesGcmDecrypt(key, ciphertext, aad)
        return if (result.isEmpty()) null else result
    }

    fun b64(bytes: ByteArray): String = Base64.encodeToString(bytes, Base64.NO_WRAP)
    fun b64d(s: String): ByteArray = Base64.decode(s, Base64.NO_WRAP)
    fun hex(bytes: ByteArray): String = bytes.joinToString("") { "%02x".format(it) }

    private external fun nativeHkdf(ikm: ByteArray, salt: ByteArray, info: ByteArray, len: Int): ByteArray
    private external fun nativeHmac(key: ByteArray, data: ByteArray): ByteArray
    private external fun nativeAesGcmEncrypt(key: ByteArray, plaintext: ByteArray, aad: ByteArray): ByteArray
    private external fun nativeAesGcmDecrypt(key: ByteArray, ciphertext: ByteArray, aad: ByteArray): ByteArray
}
