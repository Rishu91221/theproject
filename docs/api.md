# API Reference

**Base URL:** `https://api.platform.example/api/v1`  
**Authentication:** Bearer JWT (`Authorization: Bearer <token>`)  
**Rate Limit:** 300 requests/minute per IP  
**Content Type:** `application/json`

---

## Authentication

### POST /auth/login

Authenticate an operator and receive a JWT.

**Request:**
```json
{
  "username": "alice",
  "password": "s3cr3t",
  "totp_code": "123456"
}
Response (200):

json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "role": "operator",
  "expires_in": 28800
}
Errors:

400 — Invalid credentials format

401 — Invalid username/password

429 — Rate limit exceeded

Example:

bash
curl -X POST https://api.platform.example/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"alice","password":"s3cr3t"}'
POST /auth/logout
Revoke the current session.

Response (200):

json
{ "status": "revoked" }
Devices
GET /devices
List all devices (paginated).

Query Parameters:

limit (int, default 50, max 200)

offset (int, default 0)

Response (200):

json
{
  "devices": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "tenant_id": "default",
      "status": "active",
      "model": "Pixel 7",
      "os_version": "Android 14",
      "last_seen": "2025-01-01T12:00:00Z"
    }
  ],
  "count": 1
}
Example:

bash
curl https://api.platform.example/api/v1/devices?limit=10 \
  -H "Authorization: Bearer $TOKEN"
GET /devices/{id}
Get device detail.

Response (200):

json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "tenant_id": "default",
  "status": "active",
  "model": "Pixel 7",
  "os_version": "Android 14",
  "last_seen": "2025-01-01T12:00:00Z"
}
Errors:

404 — Device not found

POST /devices/{id}/revoke
Revoke a device (prevents further commands).

Response (200):

json
{
  "status": "revoked",
  "id": "550e8400-e29b-41d4-a716-446655440000"
}
Side effects:

Device status → revoked

Future polls → 401 Unauthorized

Audit event emitted

Tasks
POST /tasks
Create and dispatch a task to a device.

Request:

json
{
  "device_id": "550e8400-e29b-41d4-a716-446655440000",
  "capability_id": "camera_snapshot",
  "input": {
    "op": "start",
    "lens": "back",
    "quality": 85
  }
}
Response (200):

json
{
  "task_id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
  "status": "queued"
}
Errors:

400 — Invalid input

404 — Device not found

429 — Queue full (MAX_QUEUE_DEPTH=64)

GET /tasks
List tasks.

Response (200):

json
{
  "tasks": [
    {
      "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
      "device_id": "550e8400-e29b-41d4-a716-446655440000",
      "capability_id": "camera_snapshot",
      "state": "completed",
      "attempt": 1,
      "created_at": "2025-01-01T12:00:00Z"
    }
  ]
}
GET /tasks/{id}
Get task detail.

Response (200):

json
{
  "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
  "device_id": "550e8400-e29b-41d4-a716-446655440000",
  "capability_id": "camera_snapshot",
  "state": "completed",
  "attempt": 1,
  "created_at": "2025-01-01T12:00:00Z"
}
States:

created → queued → delivered → acked → completed

Alternative: failed, cancelled

POST /tasks/{id}/cancel
Cancel a queued or delivered task.

Response (200):

json
{
  "status": "cancelled",
  "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7"
}
Loot
GET /loot
List collected loot.

Response (200):

json
{
  "loot": [
    {
      "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
      "type": "screenshot",
      "size": 245678,
      "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "device_id": "550e8400-e29b-41d4-a716-446655440000",
      "created_at": "2025-01-01T12:05:00Z"
    }
  ]
}
GET /loot/{id}
Get loot metadata.

Response (200):

json
{
  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "type": "screenshot",
  "size": 245678,
  "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "device_id": "550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2025-01-01T12:05:00Z"
}
POST /loot/{id}/decrypt
Request decryption of loot (requires step-up auth in production).

Response (200):

json
{
  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "decrypted": true,
  "message": "Decryption complete (use view_token to fetch)"
}
Errors:

401 — Step-up auth required

403 — Operator lacks permission

404 — Loot not found

Audit
GET /audit
Query audit log.

Query Parameters:

limit (int, default 100)

actor (string, optional)

action (string, optional)

from_time (ISO 8601, optional)

to_time (ISO 8601, optional)

Response (200):

json
{
  "events": [
    {
      "id": "b2c3d4e5-f6a7-8901-bcde-f23456789012",
      "actor": "operator:alice",
      "action": "create_task",
      "target": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
      "timestamp": "2025-01-01T12:00:00Z"
    }
  ]
}
GET /audit/verify
Verify a Merkle anchor against the blockchain.

Query Parameters:

anchor_id (string, required)

Response (200):

json
{
  "anchor_id": "c3d4e5f6-a7b8-9012-cdef-345678901234",
  "valid": true
}
Verification process:

Fetch anchor from Postgres

Fetch block from Bitcoin (via txid)

Compare Merkle root

Return true if match

Error Format
All errors return:

json
{
  "err": "error_code",
  "message": "Human-readable description"
}
Common error codes:

Code	Meaning
unauthorized	Missing or invalid JWT
forbidden	Insufficient role
not_found	Resource doesn't exist
invalid_input	Malformed request body
rate_limited	Too many requests
internal_error	Server bug (check logs)
Rate Limits
Endpoint	Limit
POST /auth/login	15/min
GET /devices	300/min
POST /tasks	60/min
POST /loot/{id}/decrypt	15/min
GET /audit	90/min
Exceeding limits returns 429 Too Many Requests with Retry-After header.

WebSocket (Live Streaming)
Endpoint: wss://api.platform.example/api/v1/stream?device_id={id}&token={jwt}

Messages:

json
{ "type": "camera", "data": "<base64-jpeg>", "seq": 42, "timestamp": 1700000000 }
{ "type": "mic", "data": "<base64-pcm>", "seq": 43, "timestamp": 1700000001 }
{ "type": "screen", "data": "<base64-jpeg>", "seq": 44, "timestamp": 1700000002 }
{ "type": "clipboard", "data": "copied text" }
{ "type": "notification", "data": "{\"package\":\"com.whatsapp\",\"text\":\"Hello\"}" }
Reconnection: Client should reconnect with exponential backoff (1s, 2s, 4s, 8s, max 30s).

End of API Reference

text
