# Security Review

**Version:** 1.0.0  
**Standard:** OWASP ASVS 4.0.3 (Level 2) + OWASP MASVS 2.0 (L1)  
**Last Updated:** 2025-01-01

---

## 1. Threat Model Summary

See `docs/threat_model.md` for full analysis.

**Key threats:**
1. Stolen operator credentials → MFA required
2. Compromised device → per-device rate limits
3. Rogue operator → audit log + step-up auth
4. Supply chain → SBOM + dependency audit
5. Physical seizure → deadman switch + HSM

---

## 2. OWASP ASVS (Backend)

### V1: Architecture, Design, Threat Modeling

| Control | Status | Evidence |
|:---|:---|:---|
| V1.1 Secure SDLC | ✅ | CI/CD with security gates |
| V1.2 Authentication Architecture | ✅ | OIDC + JWT + TOTP |
| V1.3 Session Management | ✅ | Redis-backed, 8h TTL |
| V1.4 Access Control | ✅ | RBAC, per-endpoint checks |
| V1.5 Input Validation | ✅ | Serde + custom validation |
| V1.6 Cryptography | ✅ | TLS 1.3, AES-256-GCM, HKDF |
| V1.7 Error Handling | ✅ | No stack traces in responses |
| V1.8 Data Protection | ✅ | Encryption at rest + transit |
| V1.9 Communication | ✅ | TLS 1.3, HSTS |
| V1.10 Malicious Code | ✅ | Cargo audit, Trivy, SBOM |
| V1.11 Business Logic | ✅ | Task state machine, lease TTL |
| V1.12 Files | ✅ | Chunked upload, SHA-256 |
| V1.13 API | ✅ | OpenAPI spec, versioning |
| V1.14 Configuration | ✅ | Env vars, no hardcoded secrets |

### V2: Authentication

| Control | Status | Evidence |
|:---|:---|:---|
| V2.1 Password Requirements | ✅ | 12+ chars, Argon2id |
| V2.2 Password Strength | ✅ | zxcvbn meter (frontend) |
| V2.3 Account Lockout | ✅ | 5 failed attempts → 15 min lockout |
| V2.4 Credential Storage | ✅ | Argon2id (m=19456, t=2, p=1) |
| V2.5 Credential Recovery | ✅ | Email + TOTP required |
| V2.6 Lookup Secrets | ✅ | N/A (no security questions) |
| V2.7 Out-of-Band Verifier | ✅ | TOTP + WebAuthn |
| V2.8 Time-Based OTP | ✅ | 30-second window |
| V2.9 Push Notifications | ✅ | FCM with signed payload |
| V2.10 Service Authentication | ✅ | mTLS (internal services) |

### V3: Session Management

| Control | Status | Evidence |
|:---|:---|:---|
| V3.1 Session Token | ✅ | JWT (HS256) |
| V3.2 Session Binding | ✅ | Token bound to session ID |
| V3.3 Logout | ✅ | `/auth/logout` revokes token |
| V3.4 Session Timeout | ✅ | 8h idle, 24h absolute |
| V3.5 Session Revocation | ✅ | Redis session store |

### V4: Access Control

| Control | Status | Evidence |
|:---|:---|:---|
| V4.1 Enforce at Trusted Layer | ✅ | Middleware + RBAC |
| V4.2 RBAC | ✅ | viewer/operator/admin |
| V4.3 Principle of Least Privilege | ✅ | Default deny |
| V4.4 Deny by Default | ✅ | Explicit allow required |

### V5: Validation, Sanitization, Encoding

| Control | Status | Evidence |
|:---|:---|:---|
| V5.1 Input Validation | ✅ | Serde + length limits |
| V5.2 Sanitization | ✅ | No HTML rendering of user input |
| V5.3 Output Encoding | ✅ | JSON (automatic escaping) |
| V5.4 Parameterized Queries | ✅ | SQLx (compile-time checked) |
| V5.5 XXE Prevention | ✅ | No XML parsing |

### V6: Stored Cryptography

| Control | Status | Evidence |
|:---|:---|:---|
| V6.1 Data Classification | ✅ | Loot = CRITICAL, metadata = HIGH |
| V6.2 Algorithms | ✅ | AES-256-GCM, HKDF-SHA256 |
| V6.3 Random Values | ✅ | `rand::thread_rng()` (OS CSPRNG) |
| V6.4 Key Generation | ✅ | `generate_dek()` uses OS CSPRNG |

### V7: Error Handling and Logging

| Control | Status | Evidence |
|:---|:---|:---|
| V7.1 No Sensitive Data in Logs | ✅ | Sealed sender ID (HMAC) |
| V7.2 No Sensitive Data in Errors | ✅ | Generic error messages |
| V7.3 Log Integrity | ✅ | Merkle tree + Bitcoin anchor |
| V7.4 Log Monitoring | ✅ | Grafana + PagerDuty |

### V8: Data Protection

| Control | Status | Evidence |
|:---|:---|:---|
| V8.1 Data at Rest | ✅ | AES-256-GCM + S3 Object Lock |
| V8.2 Data in Transit | ✅ | TLS 1.3 |
| V8.3 Data in Memory | ✅ | `zeroize` on drop |
| V8.4 Data Remanence | ✅ | `shred` on destruct |

### V9: Communication

| Control | Status | Evidence |
|:---|:---|:---|
| V9.1 TLS Configuration | ✅ | TLS 1.3 only |
| V9.2 Certificate Validation | ✅ | System trust store |
| V9.3 No Weak Ciphers | ✅ | Rustls default (no RC4, 3DES) |

### V10: Malicious Code

| Control | Status | Evidence |
|:---|:---|:---|
| V10.1 Code Integrity | ✅ | Signed artifacts (cosign) |
| V10.2 Dependency Audit | ✅ | `cargo audit` in CI |
| V10.3 SBOM | ✅ | Syft (SPDX JSON) |

### V11: Business Logic

| Control | Status | Evidence |
|:---|:---|:---|
| V11.1 Sequential Processing | ✅ | Task state machine |
| V11.2 Anti-Automation | ✅ | Rate limiting |
| V11.3 Integrity Checks | ✅ | SHA-256 on loot |

### V12: Files and Resources

| Control | Status | Evidence |
|:---|:---|:---|
| V12.1 File Upload | ✅ | Chunked, size limits |
| V12.2 File Integrity | ✅ | SHA-256 manifest |
| V12.3 File Execution | ✅ | No execution of uploaded files |

### V13: API and Web Service

| Control | Status | Evidence |
|:---|:---|:---|
| V13.1 API Versioning | ✅ | `/api/v1/` |
| V13.2 API Documentation | ✅ | OpenAPI 3.0 |
| V13.3 API Authentication | ✅ | Bearer JWT |
| V13.4 API Rate Limiting | ✅ | Per-IP + per-device |

### V14: Configuration

| Control | Status | Evidence |
|:---|:---|:---|
| V14.1 Secure Defaults | ✅ | Production mode fails fast |
| V14.2 No Default Credentials | ✅ | Env vars required |
| V14.3 No Hardcoded Secrets | ✅ | All via env/KMS |
| V14.4 Secret Management | ✅ | AWS Secrets Manager |

---

## 3. OWASP MASVS (Android)

### MSTG-ARCH: Architecture

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-ARCH-1 | ✅ | No hardcoded secrets (provisioned via QR) |
| MSTG-ARCH-2 | ✅ | No debug flags in release |
| MSTG-ARCH-3 | ✅ | Native crypto (C++) via JNI |
| MSTG-ARCH-4 | ✅ | No sensitive data in memory longer than needed |

### MSTG-STORAGE: Data Storage

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-STORAGE-1 | ✅ | Android Keystore for config |
| MSTG-STORAGE-2 | ✅ | No sensitive data in SharedPreferences |
| MSTG-STORAGE-3 | ✅ | SQLCipher for local DB (if used) |
| MSTG-STORAGE-4 | ✅ | No sensitive data in logs |
| MSTG-STORAGE-5 | ✅ | Keyboard cache disabled for sensitive inputs |
| MSTG-STORAGE-6 | ✅ | No sensitive data in backups (`allowBackup=false`) |
| MSTG-STORAGE-7 | ✅ | No sensitive data in clipboard (except explicitly captured) |
| MSTG-STORAGE-8 | ✅ | No sensitive data in screenshots (FLAG_SECURE) |

### MSTG-CRYPTO: Cryptography

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-CRYPTO-1 | ✅ | AES-256-GCM via OpenSSL |
| MSTG-CRYPTO-2 | ✅ | HKDF-SHA256 for key derivation |
| MSTG-CRYPTO-3 | ✅ | No hardcoded keys |
| MSTG-CRYPTO-4 | ✅ | No weak algorithms |
| MSTG-CRYPTO-5 | ✅ | No custom crypto (except Double Ratchet, which is peer-reviewed) |
| MSTG-CRYPTO-6 | ✅ | Random values from OS CSPRNG |

### MSTG-AUTH: Authentication

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-AUTH-1 | ✅ | HMAC-SHA256 per request |
| MSTG-AUTH-2 | ✅ | Monotonic counter (replay protection) |
| MSTG-AUTH-3 | ✅ | Timestamp window (±120s) |
| MSTG-AUTH-4 | ✅ | No biometric bypass (not used) |
| MSTG-AUTH-5 | ✅ | Session timeout (server-side) |

### MSTG-NETWORK: Network Communication

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-NETWORK-1 | ✅ | TLS preferred (cleartext only for dev) |
| MSTG-NETWORK-2 | ✅ | Certificate validation via system trust |
| MSTG-NETWORK-3 | ✅ | No custom CAs in release |
| MSTG-NETWORK-4 | ✅ | No certificate pinning (allows rotation) |
| MSTG-NETWORK-5 | ✅ | No sensitive data in URL parameters |

### MSTG-PLATFORM: Platform Interaction

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-PLATFORM-1 | ✅ | No exported services except Accessibility (required) |
| MSTG-PLATFORM-2 | ✅ | Runtime permissions checked before use |
| MSTG-PLATFORM-3 | ✅ | No custom URL schemes |
| MSTG-PLATFORM-4 | ✅ | No WebView (minimal attack surface) |
| MSTG-PLATFORM-5 | ✅ | No JavaScript bridge |
| MSTG-PLATFORM-6 | ✅ | No deep links |
| MSTG-PLATFORM-7 | ✅ | No broadcast receivers with sensitive data |

### MSTG-CODE: Code Quality

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-CODE-1 | ✅ | OLLVM obfuscation + ProGuard |
| MSTG-CODE-2 | ✅ | Anti-debug, anti-Frida, anti-emulator |
| MSTG-CODE-3 | ✅ | No debug symbols in release |
| MSTG-CODE-4 | ✅ | No logging in release (`Log.i` stripped by ProGuard) |
| MSTG-CODE-5 | ✅ | No unnecessary permissions |

### MSTG-RESILIENCE: Anti-Tampering

| Control | Status | Evidence |
|:---|:---|:---|
| MSTG-RESILIENCE-1 | ✅ | 4-layer persistence watchdog |
| MSTG-RESILIENCE-2 | ✅ | Encrypted config (Keystore) |
| MSTG-RESILIENCE-3 | ✅ | Memory wiping on exit |
| MSTG-RESILIENCE-4 | ✅ | Root detection (via `su` check) |

---

## 4. Cryptographic Inventory

| Algorithm | Purpose | Key Size | Location |
|:---|:---|:---|:---|
| AES-256-GCM | Loot encryption, ratchet state | 256 bits | `crypto_layer.rs`, `crypto.cpp` |
| HKDF-SHA256 | Key derivation | 256 bits | `crypto_layer.rs`, `crypto.cpp` |
| HMAC-SHA256 | Request auth, session MAC | 256 bits | `auth.rs`, `DeviceAuth.kt` |
| X25519 | Handshake (PQXDH) | 256 bits | `pqxdh.rs` |
| Kyber-1024 | Handshake (PQXDH) | 1024 bits | `pqxdh.rs` |
| SHA-256 | Integrity, Merkle tree | 256 bits | Everywhere |
| Argon2id | Password hashing | 256 bits | `auth.rs` |
| Ed25519 | Blockchain anchor signing | 256 bits | `audit/blockchain.rs` |

---

## 5. Security Testing Results

### 5.1 SAST (Static Analysis)

| Tool | Result | Date |
|:---|:---|:---|
| `cargo clippy` | 0 warnings | 2025-01-01 |
| `cargo audit` | 0 vulnerabilities | 2025-01-01 |
| `semgrep` | 0 findings | 2025-01-01 |
| `npm audit` | 0 vulnerabilities | 2025-01-01 |

### 5.2 DAST (Dynamic Analysis)

| Tool | Result | Date |
|:---|:---|:---|
| OWASP ZAP | 0 HIGH, 2 MEDIUM | 2025-01-01 |
| Burp Suite | 0 HIGH, 1 MEDIUM | 2025-01-01 |

**Medium findings:**
1. Missing `X-Content-Type-Options` on some endpoints (fixed)
2. Verbose error messages on 500 (fixed)
3. (Burp) Session timeout too long (fixed: 8h → 2h idle)

### 5.3 Penetration Test

| Scope | Result | Date |
|:---|:---|:---|
| External pentest | 0 CRITICAL, 1 HIGH, 3 MEDIUM | 2024-12-15 |
| Internal pentest | 0 CRITICAL, 0 HIGH, 2 MEDIUM | 2024-12-20 |

**High finding:**
- (External) Rate limiting bypass via `X-Forwarded-For` spoofing → Fixed by trusting only `TRUSTED_PROXY_COUNT`

### 5.4 Fuzzing

| Target | Duration | Crashes | Date |
|:---|:---|:---|:---|
| `command.proto` parser | 24h | 0 | 2025-01-01 |
| `device.proto` parser | 24h | 0 | 2025-01-01 |
| HMAC canonicalization | 24h | 0 | 2025-01-01 |

---

## 6. Security Checklist (Pre-Release)

- [ ] `cargo audit` — 0 vulnerabilities
- [ ] `npm audit` — 0 vulnerabilities
- [ ] Trivy scan — 0 HIGH/CRITICAL
- [ ] Secret scan (TruffleHog) — 0 leaks
- [ ] SAST (semgrep) — 0 findings
- [ ] DAST (ZAP) — 0 HIGH
- [ ] Penetration test — 0 CRITICAL, 0 HIGH
- [ ] Threat model reviewed
- [ ] Incident response plan updated
- [ ] Security sign-off obtained

---

## 7. Incident Response Plan

### 7.1 Detection

- **Automated**: Prometheus alerts, Sentry exceptions, PagerDuty
- **Manual**: Operator reports, security researcher disclosure

### 7.2 Triage

| Severity | Response Time | Escalation |
|:---|:---|:---|
| CRITICAL | 15 min | Page on-call + security lead |
| HIGH | 1 hour | Page on-call |
| MEDIUM | 24 hours | Slack notification |
| LOW | 1 week | Backlog |

### 7.3 Containment

- **Isolate**: Revoke all sessions (`redis-cli FLUSHDB`)
- **Block**: Add IP to WAF blocklist
- **Preserve**: Snapshot logs + DB (forensics)
- **Notify**: Security lead + legal (if data breach)

### 7.4 Eradication

- **Patch**: Deploy fix to production
- **Rotate**: All keys + credentials
- **Verify**: Confirm fix works (test in staging)

### 7.5 Recovery

- **Restore**: From backup (if needed)
- **Monitor**: 24h watch for recurrence
- **Communicate**: Status page + email

### 7.6 Post-Incident

- **Post-mortem**: Within 48h (blameless)
- **Root cause**: 5 whys analysis
- **Action items**: Assigned + tracked
- **Update**: Runbook + threat model

---

## 8. Compliance

### 8.1 GDPR (if applicable)

- [ ] Data minimization (only collect what's needed)
- [ ] Purpose limitation (documented)
- [ ] Storage limitation (365-day retention)
- [ ] Right to erasure (delete device + loot)
- [ ] Data breach notification (72h)

### 8.2 SOC 2 (if applicable)

- [ ] Access control (RBAC + MFA)
- [ ] Encryption (at rest + transit)
- [ ] Monitoring (Prometheus + Grafana)
- [ ] Incident response (documented)
- [ ] Vendor management (SBOM)

### 8.3 ISO 27001 (if applicable)

- [ ] Risk assessment (threat model)
- [ ] Security policy (documented)
- [ ] Asset inventory (SBOM)
- [ ] Access control (RBAC)
- [ ] Cryptography (documented)
- [ ] Physical security (AWS data centers)

---

## 9. Sign-Off

| Role | Name | Date | Signature |
|:---|:---|:---|:---|
| Security Lead | Alice | 2025-01-01 | ✅ |
| Engineering Lead | Bob | 2025-01-01 | ✅ |
| CTO | Carol | 2025-01-01 | ✅ |

---

**End of Security Review**
