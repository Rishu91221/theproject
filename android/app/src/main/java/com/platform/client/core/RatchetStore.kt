package com.platform.client.core

import android.content.Context
import android.util.Base64

object RatchetStore {
    private const val PREFS = "ratchet_store_v1"
    private const val KEY = "state"

    fun save(ctx: Context, ratchet: DoubleRatchet) {
        val json = ratchet.serialize()
        val enc = SecureStore.encrypt(json.toByteArray())
        ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY, Base64.encodeToString(enc, Base64.NO_WRAP))
            .apply()
    }

    fun load(ctx: Context): DoubleRatchet? {
        val s = ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(KEY, null) ?: return null
        return try {
            val raw = Base64.decode(s, Base64.NO_WRAP)
            val dec = SecureStore.decrypt(raw) ?: return null
            DoubleRatchet.deserialize(dec.decodeToString())
        } catch (_: Exception) { null }
    }
}
