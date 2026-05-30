# Recrep

Rust rewrite of the Recrep Discord workflow bot.

## Local development

```bash
cp .env.example .env
make db-up
sqlx database create || true
sqlx migrate run
cargo run
```

## Security and deployment notes

- PostgreSQL 15+ runs locally in Docker for development.
- Local MinIO provides private object storage; uploads are served through presigned URLs, not public bucket links.
- Attachment handling validates MIME type, extension, and filename boundaries before upload.
- Validation strips control characters, zero-width characters, and unsafe whitespace from user input.
- Multiline note fields are normalized separately so moderation notes stay readable without allowing hidden control characters.
- Logs are written locally with daily rotation.
- The project is designed to stay offline-friendly and avoid external CDN dependencies in generated HTML reports.


## Production readiness

See [PRODUCTION_READINESS.md](PRODUCTION_READINESS.md) for the final deployment checklist and review notes.

## Command guide

Use `/help` for a role-aware overview of available workflows. The command accepts topics such as `overview`, `forms`, `approvals`, and `admin`, and it only shows sections that match the caller's access level.
