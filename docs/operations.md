# Operations Runbook

**Version:** 1.0.0  
**Audience:** SRE, DevOps, on-call engineers  
**Last Updated:** 2025-01-01

---

## 1. Service Overview

| Service | Port | Protocol | Health Check |
|:---|:---|:---|:---|
| API Gateway | 8080 | HTTP | `GET /health` |
| QUIC Listener | 443 | UDP | (QUIC handshake) |
| PostgreSQL | 5432 | TCP | `pg_isready` |
| Redis | 6379 | TCP | `redis-cli ping` |
| NATS | 4222 | TCP | `nats server check` |
| MinIO | 9000 | HTTP | `GET /minio/health/live` |

---

## 2. Deployment

### 2.1 Initial Deployment

```bash
# 1. Clone repo
git clone https://github.com/org/platform.git
cd platform

# 2. Configure environment
cp .env.example .env
# Edit .env with production values
# - DATABASE_URL
# - REDIS_URL
# - NATS_URL
# - MASTER_KEY (base64, 32 bytes)
# - HMAC_KEY (base64, 32 bytes)
# - JWT_SECRET

# 3. Run migrations
cargo sqlx migrate run

# 4. Build and deploy
docker build -t platform-control-plane:v1.0.0 .
docker push registry.example.com/platform-control-plane:v1.0.0

# 5. Apply Kubernetes manifests
kubectl apply -f infra/k8s/

# 6. Verify
kubectl get pods -n platform
curl https://api.platform.example/health
2.2 Rolling Update
bash
# 1. Build new image
docker build -t platform-control-plane:v1.1.0 .
docker push registry.example.com/platform-control-plane:v1.1.0

# 2. Update deployment (zero-downtime)
kubectl set image deployment/c2-backend \
  backend=registry.example.com/platform-control-plane:v1.1.0 \
  -n platform

# 3. Watch rollout
kubectl rollout status deployment/c2-backend -n platform

# 4. Verify
kubectl logs -f deployment/c2-backend -n platform
2.3 Rollback
bash
# Revert to previous version
kubectl rollout undo deployment/c2-backend -n platform

# Verify
kubectl rollout status deployment/c2-backend -n platform
3. Monitoring
3.1 Key Metrics
Metric	Threshold	Alert
API p95 latency	> 200ms	Warning
API p99 latency	> 500ms	Critical
Error rate (5xx)	> 1%	Critical
QUIC connections	> 10,000	Warning
Task queue depth	> 1,000	Warning
Chunk sessions open	> 100	Warning
DB connection pool	> 80%	Warning
Redis memory	> 80%	Warning
NATS pending messages	> 10,000	Critical
Deadman last heartbeat	> 10h	Critical
3.2 Dashboards
Overview: Grafana dashboard (import from infra/grafana/dashboards.json)

Logs: Loki ({job="c2-backend"})

Traces: Jaeger (sample rate 10%)

3.3 Alerts
yaml
# prometheus/alerts.yml
groups:
  - name: c2-alerts
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status=~"5.."}[5m]) > 0.01
        for: 5m
        annotations:
          summary: "API error rate > 1%"

      - alert: DeadmanTimeout
        expr: time() - deadman_last_heartbeat_seconds > 36000
        for: 5m
        annotations:
          summary: "Deadman heartbeat overdue"

      - alert: DatabaseDown
        expr: up{job="postgres"} == 0
        for: 1m
        annotations:
          summary: "PostgreSQL is down"
4. Common Operations
4.1 Add New Operator
bash
# 1. Generate password hash
cargo run --bin hash_password -- "new_password"

# 2. Insert into DB
psql $DATABASE_URL -c "
INSERT INTO operators (id, username, role, password_hash, active)
VALUES (gen_random_uuid(), 'alice', 'operator', '<hash>', true);
"

# 3. Audit
psql $DATABASE_URL -c "
INSERT INTO audit_events (id, actor, action, target)
VALUES (gen_random_uuid(), 'admin', 'create_operator', 'alice');
"
4.2 Rotate Device PSK
bash
# 1. Generate new PSK
NEW_PSK=$(openssl rand -base64 32)

# 2. Update device (atomically)
psql $DATABASE_URL -c "
UPDATE devices
SET psk_hash = crypt('$NEW_PSK', gen_salt('bf')),
    psk_epoch = psk_epoch + 1,
    last_seen = NOW()
WHERE id = '<device_id>';
"

# 3. Notify device (via NATS)
nats pub "device.<device_id>.rotate_psk" "$NEW_PSK"
4.3 Backup Database
bash
# Full backup
pg_dump $DATABASE_URL | gzip > backup_$(date +%Y%m%d).sql.gz

# Point-in-time recovery (PITR)
# AWS RDS: restore to specific timestamp
aws rds restore-db-instance-to-point-in-time \
  --source-db-instance-identifier c2-postgres \
  --target-db-instance-identifier c2-postgres-restored \
  --restore-time 2025-01-01T00:00:00Z

# Restore from dump
gunzip < backup_20250101.sql.gz | psql $DATABASE_URL
4.4 Rotate Master Key
bash
# 1. Generate new master key
NEW_KEY=$(openssl rand -base64 32)

# 2. Re-encrypt all DEKs (requires old + new keys)
cargo run --bin rotate_master_key -- \
  --old-key "$OLD_KEY" \
  --new-key "$NEW_KEY"

# 3. Update env var
kubectl set env deployment/c2-backend MASTER_KEY="$NEW_KEY" -n platform

# 4. Rolling restart
kubectl rollout restart deployment/c2-backend -n platform
4.5 Trigger Deadman (Emergency)
bash
# Only in case of compromise
curl -X POST https://api.platform.example/api/v1/deadman \
  -H "Authorization: Bearer $ADMIN_JWT" \
  -d '{"action": "trigger", "reason": "server_compromise"}'

# This will:
# - Wipe all devices (status='revoked')
# - Delete ratchet state
# - Delete DEK history
# - Broadcast `system.destruct` to all devices
# - (Production) Shred S3, destroy HSM keys
5. Troubleshooting
5.1 API Returns 500
bash
# Check logs
kubectl logs -f deployment/c2-backend -n platform | grep ERROR

# Check DB connection
kubectl exec -it deployment/c2-backend -n platform -- \
  psql $DATABASE_URL -c "SELECT 1"

# Check Redis
kubectl exec -it deployment/c2-backend -n platform -- \
  redis-cli -u $REDIS_URL ping

# Check NATS
kubectl exec -it deployment/c2-backend -n platform -- \
  nats server check
5.2 Device Not Receiving Commands
bash
# 1. Check device status
psql $DATABASE_URL -c "
SELECT id, status, last_seen FROM devices WHERE id = '<device_id>';
"

# 2. Check task queue
psql $DATABASE_URL -c "
SELECT id, state, attempt FROM tasks WHERE device_id = '<device_id>' ORDER BY created_at DESC LIMIT 10;
"

# 3. Check NATS subject
nats sub "device.<device_id>.commands" --max 1

# 4. Check QUIC connection
ss -ulpn | grep 443
5.3 Loot Upload Failing
bash
# 1. Check chunk session
psql $DATABASE_URL -c "
SELECT id, total_size, received_size, status FROM chunk_sessions WHERE device_id = '<device_id>';
"

# 2. Check S3 bucket
aws s3 ls s3://c2-loot/ --recursive | head

# 3. Check disk space (chunk buffer)
df -h /tmp/c2-chunks
5.4 High Memory Usage
bash
# 1. Check Redis memory
redis-cli -u $REDIS_URL info memory

# 2. Find large keys
redis-cli -u $REDIS_URL --bigkeys

# 3. Evict old sessions
redis-cli -u $REDIS_URL --scan --pattern "session:*" | \
  xargs -I {} redis-cli -u $REDIS_URL del {}
6. Disaster Recovery
6.1 RTO / RPO
Scenario	RTO	RPO
Single pod failure	0 (auto-restart)	0
Availability zone failure	5 min	0
Database corruption	30 min	5 min (PITR)
Region failure	4 hours	15 min
Ransomware / compromise	24 hours (rebuild)	0 (deadman wipes)
6.2 Recovery Steps
text
1. Assess damage (query audit log)
2. Isolate (revoke sessions, devices)
3. Restore (DB from backup, S3 from versioning)
4. Rotate (all keys, all credentials)
5. Re-deploy (from signed artifacts)
6. Verify (health checks, smoke tests)
7. Document (incident report)
8. Improve (update runbook)
7. On-Call Checklist
Daily
□ Check Grafana dashboard (error rate, latency)
□ Review audit log for anomalies
□ Verify deadman heartbeat (last < 10h)
□ Check disk space (DB, S3, chunk buffer)
Weekly
□ Run cargo audit (dependency vulnerabilities)
□ Review access logs (unusual IPs, user agents)
□ Test backup restore (1 random table)
□ Rotate operator sessions (force re-login)
Monthly
□ Load test (10k simulated devices)
□ Chaos test (kill random pod)
□ Security scan (Trivy, Semgrep)
□ Review cost (AWS bill)
Quarterly
□ Penetration test (external)
□ Threat model review
□ Incident response tabletop
□ Backup restore drill (full)
8. Contacts
Role	Name	PagerDuty	Slack
On-call SRE	Rotation	#c2-oncall	@sre-oncall
Security Lead	Alice	#c2-security	@alice
Platform Lead	Bob	#c2-platform	@bob
Executive Sponsor	Carol	(escalation)	@carol
End of Operations Runbook

text
