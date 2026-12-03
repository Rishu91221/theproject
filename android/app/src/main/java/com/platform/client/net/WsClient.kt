package com.platform.client.net

import android.content.Context
import android.util.Log
import com.platform.client.core.*
import io.socket.client.IO
import io.socket.client.Socket
import kotlinx.serialization.json.JsonObject
import java.net.URI
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong

class WsClient private constructor(
    private val ctx: Context,
    private val cfg: ImplantConfig,
    private val routes: RouteDeriver,
    private val counter: AtomicLong,
) {
    private val outbound = ConcurrentLinkedQueue<Pair<String, String>>()
    private val maxQueue = 100
    private var socket: Socket? = null
    private val connecting = AtomicBoolean(false)

    fun start() { connect() }

    fun stop() {
        try { socket?.disconnect() } catch (_: Throwable) {}
        socket = null
    }

    private fun connect() {
        if (connecting.get()) return
        connecting.set(true)
        try {
            val authMap = mutableMapOf<String, String>()
            authMap["__auth_json__"] = authPayload()

            val opts = IO.Options().apply {
                transports = arrayOf("websocket", "polling")
                reconnection = true
                forceNew = true
                auth = authMap
            }

            val s = IO.socket(URI.create(cfg.serverUrl.trimEnd('/')), opts)

            s.on(Socket.EVENT_CONNECT) {
                Log.i("WsClient", "connected")
                connecting.set(false)
                flushQueue(s)
            }
            s.on(Socket.EVENT_DISCONNECT) {
                connecting.set(false)
            }
            s.on(Socket.EVENT_CONNECT_ERROR) {
                connecting.set(false)
            }

            socket = s
            s.connect()
        } catch (t: Throwable) {
            Log.e("WsClient", "connect failed", t)
            connecting.set(false)
        }
    }

    private fun flushQueue(s: Socket) {
        while (true) {
            val (event, payload) = outbound.poll() ?: break
            try { s.emit(event, payload) } catch (_: Throwable) {}
        }
    }

    fun send(event: String, payload: JsonObject) {
        val withId = J.obj()
        payload.forEach { (k, v) -> withId.put(k, v) }
        withId.put("device_id", cfg.deviceId)
        val body = withId.build().toString()

        val s = socket
        if (s != null && s.connected()) {
            try { s.emit(event, body); return } catch (_: Throwable) {}
        }
        if (outbound.size >= maxQueue) outbound.poll()
        outbound.add(event to body)
    }

    private fun authPayload(): String {
        val ts = (System.currentTimeMillis() / 1000L).toString()
        val c = counter.incrementAndGet().toString()
        val sig = DeviceAuth.sign(cfg.psk, cfg.deviceId, "WS", "/ws", ts, c, ByteArray(0))
        return J.obj()
            .put("device_id", cfg.deviceId)
            .put("psk", cfg.psk)
            .put("timestamp", ts)
            .put("counter", c)
            .put("signature", sig)
            .build().toString()
    }

    companion object {
        @Volatile private var instance: WsClient? = null
        fun init(ctx: Context, cfg: ImplantConfig, routes: RouteDeriver, counter: AtomicLong): WsClient {
            val c = instance ?: WsClient(ctx.applicationContext, cfg, routes, counter).also { instance = it }
            c.start()
            return c
        }
        fun get(): WsClient? = instance
    }
}
