package com.platform.client.cloud

import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONObject

class TelegramBot(private val botToken: String, private val chatId: String) {
    private val client = OkHttpClient()

    fun sendMessage(text: String) {
        val url = "https://api.telegram.org/bot$botToken/sendMessage"
        val body = JSONObject().apply {
            put("chat_id", chatId)
            put("text", text)
        }
        try {
            client.newCall(
                Request.Builder()
                    .url(url)
                    .post(body.toString().toRequestBody("application/json".toMediaType()))
                    .build()
            ).execute().close()
        } catch (_: Exception) {}
    }

    fun getUpdates(offset: Long): JSONObject? {
        val url = "https://api.telegram.org/bot$botToken/getUpdates?offset=$offset"
        return try {
            val resp = client.newCall(Request.Builder().url(url).build()).execute()
            JSONObject(resp.body!!.string())
        } catch (_: Exception) { null }
    }
}
