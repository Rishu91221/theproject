# Release Checklist

**Version:** 1.0.0  
**Audience:** Release manager  
**Last Updated:** 2025-01-01

---

## Pre-Release (1 week before)

### Code Freeze
- [ ] Announce code freeze to team (Slack `#releases`)
- [ ] Create release branch (`release/v1.0.0`)
- [ ] No new features merged to `main`
- [ ] Only critical bug fixes (cherry-pick from `main`)

### Testing
- [ ] All unit tests passing (`cargo test`)
- [ ] All integration tests passing (`cargo test --test integration`)
- [ ] All e2e tests passing (`npm run e2e`)
- [ ] Manual smoke test (staging):
  - [ ] Login with admin credentials
  - [ ] Create task → verify device receives
  - [ ] Upload loot → verify decrypt
  - [ ] Audit log shows all actions
  - [ ] Deadman arm/disarm works

### Security
- [ ] `cargo audit` — no vulnerabilities
- [ ] `npm audit` — no vulnerabilities
- [ ] Trivy scan — no HIGH/CRITICAL
- [ ] Secret scan (TruffleHog) — no leaks
- [ ] Penetration test completed (if major version)
- [ ] Threat model reviewed

### Documentation
- [ ] `docs/architecture.md` updated
- [ ] `docs/threat_model.md` updated
- [ ] `docs/operations.md` updated
- [ ] `docs/api.md` updated (OpenAPI spec)
- [ ] `CHANGELOG.md` updated
- [ ] Migration guide (if breaking changes)

---

## Release Day

### 1. Build Artifacts

```bash
# 1. Set version
export VERSION=1.0.0

# 2. Build backend
docker build -t platform-control-plane:$VERSION .

# 3. Build dashboard
cd dashboard && npm run build
docker build -t platform-dashboard:$VERSION .

# 4. Build Android APK
cd android && ./gradlew assembleRelease

# 5. Generate SBOM
syft platform-control-plane:$VERSION -o spdx-json > sbom-backend.json
syft platform-dashboard:$VERSION -o spdx-json > sbom-dashboard.json

# 6. Sign artifacts
cosign sign --key cosign.key platform-control-plane:$VERSION
cosign sign --key cosign.key platform-dashboard:$VERSION
2. Push to Registry
bash
docker push registry.example.com/platform-control-plane:$VERSION
docker push registry.example.com/platform-dashboard:$VERSION
3. Deploy to Staging
bash
kubectl set image deployment/c2-backend \
  backend=registry.example.com/platform-control-plane:$VERSION \
  -n platform-staging

kubectl rollout status deployment/c2-backend -n platform-staging
4. Staging Verification
□ Health check returns 200
□ Login works
□ Create task → device executes → loot retrieved
□ Audit log shows all events
□ Metrics dashboard shows traffic
□ No errors in logs (last 10 min)
5. Deploy to Production
bash
# Canary (10% traffic)
kubectl set image deployment/c2-backend-canary \
  backend=registry.example.com/platform-control-plane:$VERSION \
  -n platform-prod

# Monitor for 30 min
# - Error rate < 1%
# - Latency p95 < 200ms
# - No alerts

# Full rollout
kubectl set image deployment/c2-backend \
  backend=registry.example.com/platform-control-plane:$VERSION \
  -n platform-prod

kubectl rollout status deployment/c2-backend -n platform-prod
6. Post-Deploy Verification
□ GET /health returns 200
□ Login works (production credentials)
□ Create test task (to a canary device)
□ Verify loot upload
□ Verify audit log
□ Grafana dashboards showing traffic
□ No errors in logs
7. Tag Release
bash
git tag -a v$VERSION -m "Release v$VERSION"
git push origin v$VERSION

# Create GitHub release
gh release create v$VERSION \
  --title "v$VERSION" \
  --notes-file CHANGELOG.md \
  ./platform-control-plane-$VERSION.tar.gz \
  ./platform-dashboard-$VERSION.tar.gz \
  ./android-release.apk \
  ./sbom-backend.json \
  ./sbom-dashboard.json
8. Announce
□ Slack #releases: "v$VERSION deployed to production"
□ Email stakeholders
□ Update status page (status.platform.example)
Post-Release (24 hours)
Monitoring
□ Check Grafana (error rate, latency)
□ Check Sentry (new exceptions)
□ Check PagerDuty (no alerts)
□ Check audit log (anomalies)
Rollback Criteria
Rollback immediately if:

Error rate > 5%

p95 latency > 1s

Database corruption

Security vulnerability exploited

Deadman triggered accidentally

Rollback Procedure
bash
# 1. Rollback deployment
kubectl rollout undo deployment/c2-backend -n platform-prod

# 2. Verify
kubectl rollout status deployment/c2-backend -n platform-prod

# 3. Notify team
# Slack #releases: "Rolled back v$VERSION due to <reason>"

# 4. Root cause analysis
# Schedule post-mortem within 48h
Rollback Playbook
Scenario 1: Backend Bug
bash
kubectl rollout undo deployment/c2-backend -n platform-prod
Scenario 2: Database Migration Bug
bash
# Revert migration
cargo sqlx migrate revert

# Restore from PITR (if needed)
aws rds restore-db-instance-to-point-in-time \
  --source-db-instance-identifier c2-postgres \
  --target-db-instance-identifier c2-postgres-restored \
  --restore-time <timestamp-before-migration>
Scenario 3: Android App Bug
bash
# 1. Halt staged rollout (Play Store)
# 2. Publish hotfix (version +1)
# 3. Force update via FCM (if critical)
Versioning
We use Semantic Versioning (MAJOR.MINOR.PATCH):

MAJOR: Breaking API changes, schema migrations

MINOR: New features (backward compatible)

PATCH: Bug fixes (backward compatible)

Examples:

1.0.0 → 2.0.0 (breaking change)

1.0.0 → 1.1.0 (new feature)

1.0.0 → 1.0.1 (bug fix)

Release Cadence
Type	Frequency	Example
Patch	As needed	Security fix
Minor	Monthly	New capability
Major	Quarterly	Architecture change
Communication Templates
Pre-Release Announcement
Subject: Platform Release v1.0.0 — Scheduled for [DATE]

Team,

We're releasing v1.0.0 on [DATE] at [TIME]. Expected downtime: 0 minutes (rolling update).

Changes:

[Feature 1]

[Feature 2]

[Bug fix 1]

Action items:

Review CHANGELOG.md

Test in staging by [DATE]

Report issues to #releases

Thanks,
Release Team

Post-Release Announcement
Subject: Platform Release v1.0.0 — Successfully Deployed

Team,

v1.0.0 is live in production. All health checks passing.

Metrics (last 30 min):

Error rate: 0.2%

p95 latency: 145ms

Uptime: 100%

Known issues:

[Issue 1] (working on fix, ETA [DATE])

Next release: v1.1.0 (scheduled [DATE])

Thanks,
Release Team

Rollback Announcement
Subject: Platform Release v1.0.0 — ROLLED BACK

Team,

We've rolled back v1.0.0 due to [reason]. Production is now running v0.9.0 (stable).

Impact: [Description]
Duration: [X minutes]
Root cause: [Description]
Next steps: Post-mortem scheduled for [DATE]

Thanks,
Release Team

Sign-Off
Before releasing to production, the following must sign off:

□ Engineering Lead: Code review complete, tests passing
□ Security Lead: Security review complete, no HIGH/CRITICAL findings
□ Product Lead: Features verified, acceptance criteria met
□ On-Call SRE: Runbook updated, monitoring in place
□ Executive Sponsor: Business impact approved
End of Release Checklist

text
