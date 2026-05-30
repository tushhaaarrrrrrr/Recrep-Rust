# Production Readiness Notes

This repository is packaged for deployment after review of the approval flow, role hierarchy, audit logging, reputation replay, payment reporting, and integration tests.

## What was verified in review

- Approval button handling and modal flows are wired through persistent custom IDs.
- `co_mayor` remains derived from authority rank and is not manually assignable.
- Rate-limited actions are written to `audit_log` before the request fails.
- The reputation rebuild path replays approved forms instead of only recalculating totals.
- Integration tests cover form editing guards, reputation updates, role hierarchy, payment calculations, and validation helpers.
- Documentation includes local setup and security notes for PostgreSQL and S3-compatible storage.

## Deployment checklist

1. Provide all required environment variables from `.env.example`.
2. Run migrations against PostgreSQL 15+.
3. Configure Discord channels, guild IDs, and the player role.
4. Configure S3 or MinIO credentials and bucket name.
5. Run a full smoke test:
   - submit a form,
   - approve it,
   - verify reputation and audit log entries,
   - verify the approval embed and cleanup,
   - verify a rate-limited request records an audit entry.
6. Start the bot with production logging enabled (`LOG_FORMAT=json`).

## Operational notes

- Approval and alert tasks rely on the periodic background loops started from `main.rs`.
- Monthly payment reports are uploaded to S3-compatible storage and shared via presigned URL.
- The repository is self-contained; no JavaScript tooling or external template engine is required.
