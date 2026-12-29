# Pack Guardian Backend

Rust/Axum API with PostgreSQL persistence and startup migrations.

## Current API

- `GET /health` — liveness check.
- `POST /v1/organizations` — create an organization.
- `POST /v1/organizations/{org}/devices` — create a pending device enrollment and return its one-time enrollment secret.
- `GET /v1/organizations/{org}/policies` — list organization policies.
- `PUT /v1/organizations/{org}/policies` — create or update a policy (increments its version).

Administrative routes require the `x-pack-guardian-key` header. Configure a random secret of at least 32 characters using `PACK_GUARDIAN_ADMIN_KEY`. Store it in a deployment secret manager; never commit it.

## Run locally

Set `DATABASE_URL` to a PostgreSQL database and `PACK_GUARDIAN_ADMIN_KEY` to a long random secret, then run:

```sh
cargo run -p pack-guardian-backend
```

Migrations run automatically on startup.

## Security and implementation status

This is the first backend foundation, not a production-ready multi-user service. It uses one bootstrap administrator key, not user accounts, sessions, or per-role JWT authentication. Device enrollment secrets are created and stored as SHA-256 digests, but device-side redemption/activation and authenticated device sync are the next implementation phase. Deploy behind HTTPS, restrict database/network access, rotate the bootstrap key, and do not expose it in client applications. Policies are stored and versioned; enforcement remains the responsibility of authorized client agents.
