package com.platform.client.cloud

import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.asRequestBody
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.MediaType.Companion.toMediaType
import org.json.JSONObject
import java.io.File

class GoogleDrive(private val token: String) {
    private val client = OkHttpClient()

    fun upload(file: File, folderId: String): String? {
        val url = "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart"
        val metadata = JSONObject().apply {
            put("name", file.name)
            put("parents", listOf(folderId))
        }
        val body = MultipartBody.Builder()
            .setType(MultipartBody.FORM)
            .addFormDataPart(
                "metadata", null,
                metadata.toString().toRequestBody("application/json".toMediaType())
            )
            .addFormDataPart("file", file.name, file.asRequestBody("application/octet-stream".toMediaType()))
            .build()
        return try {
            val resp = client.newCall(
                Request.Builder()
                    .url(url)
                    .header("Authorization", "Bearer $token")
                    .post(body)
                    .build()
            ).execute()
            JSONObject(resp.body!!.string()).getString("id")
        } catch (_: Exception) { null }
    }
}
