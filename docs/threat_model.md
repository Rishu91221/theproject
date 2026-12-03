# Threat Model

**Version:** 1.0.0  
**Methodology:** STRIDE + OWASP ASVS/MASVS  
**Last Updated:** 2025-01-01

---

## 1. Assets

| Asset | Sensitivity | Impact if Compromised |
|:---|:---|:---|
| Device loot (photos, SMS, files) | CRITICAL | Privacy breach, extortion |
| Ratchet state (crypto keys) | CRITICAL | Decryption of all past/future loot |
| Operator credentials | HIGH | Full platform takeover |
| Deadman shares | HIGH | Premature nuke or failure to nuke |
| Audit log | HIGH | Loss of forensic evidence |
| Device identity (PSK) | HIGH | Impersonation, replay attacks |

---

## 2. Threat Actors

### 2.1 External Attacker (Unauthenticated)
- **Capability**: Network access, public internet
- **Motivation**: Data theft, sabotage
- **Attack surface**: API Gateway, QUIC listener

### 2.2 Malicious Operator (Authenticated)
- **Capability**: Valid JWT, limited role
- **Motivation**: Espionage, insider threat
- **Attack surface**: All operator endpoints

### 2.3 Compromised Device
- **Capability**: Valid PSK, ratchet state
- **Motivation**: Exfiltration, C2 disruption
- **Attack surface**: Device endpoints (poll, ack, chunk_*)

### 2.4 Nation-State Adversary
- **Capability**: Supply chain, 0-days, physical access
- **Motivation**: Intelligence gathering
- **Attack surface**: Everything

---

## 3. STRIDE Analysis

### 3.1 Spoofing

| Threat | Mitigation |
|:---|:---|
| Attacker impersonates device | HMAC-SHA256 with PSK + monotonic counter |
| Attacker impersonates operator | JWT with HMAC signature + Redis session store |
| Attacker replays captured request | 120-second timestamp window + counter check |
| Attacker forges audit event | Merkle tree + Bitcoin anchor |

### 3.2 Tampering

| Threat | Mitigation |
|:---|:---|
| MITM modifies API response | TLS 1.3 + HMAC signature on request |
| Attacker modifies loot blob | SHA-256 hash in loot table + S3 Object Lock |
| Attacker modifies audit log | Merkle root anchored to Bitcoin |
| Attacker modifies ratchet state | Encrypted with AES-256-GCM (key in Redis, not disk) |

### 3.3 Repudiation

| Threat | Mitigation |
|:---|:---|
| Operator denies creating task | Audit event with operator ID + correlation ID |
| Device denies receiving command | Delivery_id + command_id + ACK signature |
| Admin denies revoking device | Audit event + immutable log |

### 3.4 Information Disclosure

| Threat | Mitigation |
|:---|:---|
| Loot intercepted in transit | Double Ratchet (per-message keys) |
| Loot stolen at rest | AES-256-GCM + S3 Object Lock |
| Ratchet state leaked | Encrypted at rest (AES-256-GCM) + Redis AUTH |
| Operator credentials stolen | Argon2id hashing + MFA required |
| Device identity leaked in logs | Sealed sender ID (HMAC(counter)[:16]) |

### 3.5 Denial of Service

| Threat | Mitigation |
|:---|:---|
| Attacker floods API | Rate limiting (300/min per IP) + tower-governor |
| Attacker floods QUIC | Connection limit per IP + QUIC token validation |
| Attacker exhausts task queue | MAX_QUEUE_DEPTH=64 per device |
| Attacker exhausts chunk storage | 512MB total chunk limit + 30-min TTL |

### 3.6 Elevation of Privilege

| Threat | Mitigation |
|:---|:---|
| Viewer escalates to operator | RBAC middleware checks role on every request |
| Operator escalates to admin | Admin actions require step-up auth (password + TOTP) |
| Device executes admin command | Command signature verified against capability allowlist |
| Attacker exploits RCE in Rust | Memory safety + `#![forbid(unsafe_code)]` where possible |

---

## 4. OWASP ASVS (Backend)

| Control | Status | Implementation |
|:---|:---|:---|
| V1: Architecture | ✅ | Threat model documented, security by design |
| V2: Authentication | ✅ | JWT + TOTP + WebAuthn, Argon2id |
| V3: Session Management | ✅ | Redis-backed, 8h TTL, revocation |
| V4: Access Control | ✅ | RBAC, per-endpoint checks |
| V5: Input Validation | ✅ | Serde + custom validation, size limits |
| V6: Cryptography | ✅ | TLS 1.3, AES-256-GCM, HKDF, HMAC |
| V7: Error Handling | ✅ | No stack traces in responses, structured errors |
| V8: Data Protection | ✅ | Encryption at rest + transit, WORM |
| V9: Communication | ✅ | TLS 1.3, HSTS, no cleartext |
| V10: Malicious Code | ✅ | Cargo audit, Trivy, SBOM |
| V11: Business Logic | ✅ | Task state machine, lease TTL |
| V12: Files | ✅ | Chunked upload, SHA-256, size limits |
| V13: API | ✅ | OpenAPI spec, versioning, rate limits |
| V14: Configuration | ✅ | Env vars, no hardcoded secrets |

---

## 5. OWASP MASVS (Android Client)

| Control | Status | Implementation |
|:---|:---|:---|
| MSTG-ARCH-1 | ✅ | No hardcoded secrets (bootstrap key is provisioned) |
| MSTG-ARCH-2 | ✅ | No debug flags in release |
| MSTG-ARCH-3 | ✅ | Native crypto (C++) via JNI |
| MSTG-STORAGE-1 | ✅ | Android Keystore for config |
| MSTG-STORAGE-2 | ✅ | No sensitive data in SharedPreferences |
| MSTG-STORAGE-3 | ✅ | SQLCipher for local DB (if used) |
| MSTG-CRYPTO-1 | ✅ | AES-256-GCM via OpenSSL |
| MSTG-CRYPTO-2 | ✅ | HKDF-SHA256 for key derivation |
| MSTG-CRYPTO-3 | ✅ | No hardcoded keys (provisioned) |
| MSTG-CRYPTO-4 | ✅ | No weak algorithms (no MD5, SHA1) |
| MSTG-AUTH-1 | ✅ | HMAC-SHA256 per request |
| MSTG-AUTH-2 | ✅ | Monotonic counter (replay protection) |
| MSTG-AUTH-3 | ✅ | Timestamp window (±120s) |
| MSTG-NETWORK-1 | ✅ | TLS preferred (cleartext allowed for dev) |
| MSTG-NETWORK-2 | ✅ | Certificate validation via system trust |
| MSTG-NETWORK-3 | ✅ | No custom CAs in release |
| MSTG-PLATFORM-1 | ✅ | No exported services except Accessibility (required) |
| MSTG-PLATFORM-2 | ✅ | Runtime permissions checked before use |
| MSTG-PLATFORM-3 | ✅ | No custom URL schemes |
| MSTG-CODE-1 | ✅ | OLLVM obfuscation + ProGuard |
| MSTG-CODE-2 | ✅ | Anti-debug, anti-Frida, anti-emulator |
| MSTG-RESILIENCE-1 | ✅ | 4-layer persistence watchdog |
| MSTG-RESILIENCE-2 | ✅ | Encrypted config (Keystore) |
| MSTG-RESILIENCE-3 | ✅ | Memory wiping on exit |

---

## 6. Attack Scenarios

### 6.1 Stolen Operator Laptop
**Scenario**: Operator's laptop is stolen with valid JWT in localStorage.

**Mitigation**:
- Session TTL = 8 hours
- JWT bound to IP (optional)
- Revoke session via `/api/v1/auth/logout`
- Audit log shows all actions taken

### 6.2 Compromised Device (C2 Disruption)
**Scenario**: Attacker gains root on an infected device and tries to flood C2.

**Mitigation**:
- Per-device rate limit (90/min poll, 180/min ack)
- Task queue depth limit (64)
- Chunk session limit (10 per device)
- Anomaly detection (ML model) alerts operator

### 6.3 Rogue Operator
**Scenario**: Insider threatens to leak loot.

**Mitigation**:
- All loot access logged (audit)
- Decryption requires step-up auth (password + TOTP)
- Loot blobs encrypted with per-device DEK (not accessible to operator)
- Deadman switch can be triggered to wipe everything

### 6.4 Supply Chain Attack
**Scenario**: Malicious dependency in Cargo.toml or package.json.

**Mitigation**:
- `cargo audit` in CI (weekly)
- Trivy filesystem scan (every PR)
- SBOM generated on release
- Pinned dependency versions
- Lock file committed

### 6.5 Physical Device Seizure
**Scenario**: Law enforcement seizes C2 server.

**Mitigation**:
- Deadman switch (12h timeout → wipe everything)
- HSM-backed keys (destroyed on trigger)
- S3 Object Lock (WORM, 365 days)
- Blockchain anchor (proves log integrity)

---

## 7. Incident Response Playbook

### 7.1 Suspected Compromise
1. **Isolate**: Revoke all operator sessions (`redis-cli FLUSHDB` on session keys)
2. **Assess**: Query audit log for suspicious actions (last 24h)
3. **Contain**: Revoke all devices (`UPDATE devices SET status='revoked'`)
4. **Eradicate**: Rotate MASTER_KEY, HMAC_KEY, JWT_SECRET
5. **Recover**: Restore from backup (if needed)
6. **Document**: Write incident report (use audit log as evidence)

### 7.2 Deadman Trigger (False Positive)
1. **Detect**: Alert fired (`deadman triggered`)
2. **Verify**: Check if 3/5 operators responded within 12h
3. **Recover**: 
   - Restore Postgres from PITR backup
   - Restore Redis from snapshot
   - Restore S3 (Object Lock prevents deletion but restore from versioning)
   - Re-provision HSM keys
4. **Prevent**: Add 2 more heartbeat sources (total 7-of-9 threshold)

### 7.3 Device Lost
1. **Detect**: Device hasn't polled in 48h
2. **Revoke**: `POST /api/v1/devices/{id}/revoke`
3. **Broadcast**: Send `wipe_data` command to device (if reachable)
4. **Audit**: Log revocation event

---

## 8. Security Testing Checklist

- [ ] Penetration test (external, annual)
- [ ] Threat model review (quarterly)
- [ ] Dependency audit (`cargo audit`, `npm audit`)
- [ ] SAST (`cargo clippy`, `semgrep`)
- [ ] DAST (`OWASP ZAP` against staging)
- [ ] Fuzzing (`cargo fuzz` for parsers)
- [ ] Load test (`wrk` / `k6` for 10k devices)
- [ ] Chaos test (kill pods, simulate network partition)
- [ ] Backup restore drill (quarterly)
- [ ] Incident response tabletop (bi-annual)

---

**End of Threat Model**
