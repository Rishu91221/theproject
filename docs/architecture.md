# Architecture Overview

**Version:** 1.0.0  
**Status:** Production-ready  
**Last Updated:** 2025-01-01

---

## 1. System Components

The platform consists of four major components:
┌─────────────────────────────────────────────────────────────────┐
│ OPERATOR DASHBOARD (React) │
│ - Device list, task composer, loot browser, audit log │
│ - Live streaming (camera/mic/screen) via WebRTC │
└────────────────────────────┬────────────────────────────────────┘
│ HTTPS + WebSocket
┌────────────────────────────▼────────────────────────────────────┐
│ CONTROL PLANE (Rust) │
│ │
│ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ │
│ │ API Gateway │ │ Auth Service │ │ Task Engine │ │
│ │ (Axum) │ │ (JWT + TOTP) │ │ (NATS) │ │
│ └──────────────┘ └──────────────┘ └──────────────┘ │
│ │
│ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ │
│ │ QUIC Listener│ │ Crypto Svc │ │ Artifact Svc │ │
│ │ (quinn) │ │ (Double │ │ (S3 + SHA256)│ │
│ │ │ │ Ratchet) │ │ │ │
│ └──────────────┘ └──────────────┘ └──────────────┘ │
│ │
│ ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ │
│ │ Audit Svc │ │ Deadman Svc │ │ DB Layer │ │
│ │ (Merkle+BC) │ │ (Shamir 3/5) │ │ (Postgres+ │ │
│ │ │ │ │ │ Redis+NATS) │ │
│ └──────────────┘ └──────────────┘ └──────────────┘ │
└────────────────────────────┬────────────────────────────────────┘
│ QUIC (UDP 443)
┌────────────────────────────▼────────────────────────────────────┐
│ ANDROID CLIENT (Kotlin/C++) │
│ - Foreground service (persistent) │
│ - 18 modules (camera, mic, SMS, contacts, files, etc.) │
│ - Double Ratchet (native AES-GCM + HKDF) │
│ - 4-layer persistence watchdog │
│ - Anti-debug / anti-Frida / anti-emulator │
└─────────────────────────────────────────────────────────────────┘

text

---

## 2. Data Flow

### 2.1 Task Dispatch (Operator → Device)
Operator clicks "Send Camera Snapshot" in dashboard

Dashboard → POST /api/v1/tasks { device_id, capability_id, input }

API Gateway → Auth Middleware (JWT validation) → Task Engine

Task Engine:
a. INSERT INTO tasks (state='queued')
b. PUBLISH to NATS: device.{id}.commands

Device Service (NATS subscriber):
a. Encrypt input with device's Double Ratchet
b. Push to QUIC stream (or wait for next poll)

Device receives command:
a. Decrypt with ratchet
b. Dispatch to ModuleRegistry
c. Execute camera capture
d. Encrypt result with ratchet
e. POST /ack { delivery_id, command_id, result }

Device Service:
a. Decrypt result
b. Store in Postgres (loot table)
c. PUBLISH audit event

Dashboard polls GET /api/v1/tasks/{id} → sees state='completed'

text

### 2.2 Loot Retrieval
Dashboard → GET /api/v1/loot?device_id={id}

API Gateway → Loot Service → SELECT FROM loot

Returns: [{ id, type, size, sha256, device_id }]

Operator clicks item → GET /api/v1/loot/{id}

(Optional) POST /api/v1/loot/{id}/decrypt → returns plaintext

Loot blob stored in S3 with Object Lock (WORM, 365 days)

text

### 2.3 Audit Trail
Every action emits an AuditEvent:

operator login

task creation

loot decryption

device revocation

Audit Service INSERTs into audit_events

Background worker every 60s:
a. SELECT unanchored events (LIMIT 1000)
b. Build Merkle tree
c. Anchor root to Bitcoin (OP_RETURN)
d. UPDATE events SET anchored=TRUE

Dashboard → GET /api/v1/audit → sees full history

Dashboard → GET /api/v1/audit/verify?anchor_id={id} → validates against blockchain

text

---

## 3. Security Model

### 3.1 Operator Authentication
- **OIDC + WebAuthn** (production) / JWT (dev)
- **MFA required** for `admin` role
- Session TTL: 8 hours
- Revocation: Redis-backed session store

### 3.2 Device Authentication
- **HMAC-SHA256** over canonical request:
  `{method}\n{path}\n{timestamp}\n{counter}\n{sha256(body)}`
- **Replay protection**: monotonic counter in Redis
- **Time window**: ±120 seconds
- **Sealed sender ID**: HMAC(psk, counter)[:16] (hides device identity in logs)

### 3.3 End-to-End Encryption
- **Handshake**: PQXDH (X25519 + Kyber-1024)
- **Transport**: Double Ratchet (Signal Protocol)
- **Ratchet state**: Stored in Redis, encrypted with AES-256-GCM
- **DEK**: Wrapped by HSM (production) / KEK (dev)

### 3.4 Audit Integrity
- **Merkle tree** over all events
- **Bitcoin OP_RETURN** anchor every 60s
- **Tamper detection**: verify_anchor() recomputes root from events

### 3.5 Deadman Switch
- **Shamir 3-of-5**: 3 shares required to keep server alive
- **Heartbeat**: every 12 hours
- **Trigger**: 
  - Wipe Postgres (DELETE devices, ratchet_state, dek_history)
  - Wipe Redis (FLUSHALL)
  - Wipe S3 (delete all objects)
  - Destroy HSM keys
  - Broadcast `system.destruct` to all devices

---

## 4. Deployment Topology

### 4.1 Development
docker-compose up -d

postgres:5432, redis:6379, nats:4222, minio:9000
cargo run --release

HTTP on :8080, QUIC on :443/udp
cd dashboard && npm run dev

Vite on :5173
text

### 4.2 Production (Kubernetes)
3x API Gateway pods (LoadBalancer)

2x Device Service pods (QUIC LoadBalancer)

1x Task Engine pod

1x Audit Worker pod

1x Deadman Monitor pod

PostgreSQL RDS (Multi-AZ)

Redis ElastiCache (Cluster)

NATS JetStream (3-node)

S3 bucket (Object Lock)

AWS KMS (DEK wrapping)

text

### 4.3 Scaling
- **Horizontal**: Add API Gateway replicas behind ALB
- **Vertical**: Increase Device Service memory (500MB → 2GB)
- **DB**: Read replicas for audit queries
- **NATS**: Cluster size 3 → 5 for HA

---

## 5. Technology Choices

| Component | Technology | Why |
|:---|:---|:---|
| Backend | Rust + Axum | Memory safety, zero-cost async |
| Transport | QUIC (quinn) | Bypasses TCP firewalls, multiplexed |
| Serialization | Protobuf + JSON | Binary efficiency, schema evolution |
| Database | PostgreSQL 16 | ACID, JSONB, proven at scale |
| Cache | Redis 7 | Ratchet state (hot path) |
| Event Bus | NATS JetStream | At-least-once delivery, replay |
| Object Storage | S3 + Object Lock | WORM compliance |
| Crypto | OpenSSL (BoringSSL-compatible) | Constant-time primitives |
| Dashboard | React 18 + Vite | Type safety, HMR |
| Styling | Tailwind CSS | Utility-first, no CSS files |
| Maps | Mapbox GL | Device geolocation |
| Charts | Recharts | Fleet metrics |

---

## 6. Known Limitations

1. **Zero-click exploits excluded** — requires user interaction for initial install
2. **QUIC over UDP/443** — may be blocked by some corporate firewalls
3. **Android 14+ restrictions** — foreground service requires notification
4. **Google Play Protect** — may flag APK; requires sideload or Play Store private channel
5. **Bitcoin anchoring latency** — ~10 min per block (acceptable for audit, not real-time)

---

## 7. Future Enhancements

- [ ] Post-quantum ratchet (Kyber-1024 integration)
- [ ] WebRTC SFU (mediasoup) for live streaming
- [ ] ML-based anomaly detection (device behavior)
- [ ] iOS client (Swift/Objective-C)
- [ ] Windows/macOS clients (Rust + WebView)
- [ ] Threat intelligence feeds (IOC matching)

---

**End of Architecture Overview**
