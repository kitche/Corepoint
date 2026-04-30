# Corepoint

A Rust backend for a site panel that works with Caddy.

## What this backend provides

- Health endpoint: `GET /health`
- Site management API:
  - `GET /api/sites`
  - `POST /api/sites`
  - `GET /api/sites/:id`
  - `POST /api/sites/:id/enable`
  - `POST /api/sites/:id/disable`

The service is in-memory by default (no database yet), making it simple to run and iterate.

## Run locally

```bash
cargo run
```

By default it listens on `127.0.0.1:3000`.

You can change bind address with:

```bash
BIND_ADDR=0.0.0.0:3000 cargo run
```

## Example request

```bash
curl -X POST http://127.0.0.1:3000/api/sites \
  -H "content-type: application/json" \
  -d '{"domain":"example.com","upstream":"127.0.0.1:8080","tls_email":"ops@example.com"}'
```

## Caddy integration example

Use Caddy as the public edge and proxy to this backend:

```caddyfile
panel.example.com {
    reverse_proxy 127.0.0.1:3000
}
```
