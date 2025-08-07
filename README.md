# TSS Gateway

A secure, rate-limited HTTP gateway built with Rust and Actix Web, designed to forward requests to a configurable backend, with API key authentication and Redis-backed rate limiting.

## Features

- **Reverse Proxy**: Forwards all incoming HTTP requests to a target backend URL, preserving method, headers, and body.
- **API Key Authentication**: Protects endpoints using API keys stored in a Postgres database.
- **Rate Limiting**: Enforces per-key rate limits using Redis.
- **Postgres Integration**: Stores API keys and plan information.
- **Redis Integration**: Used for rate limiting and caching.
- **Configurable**: All major settings (database, Redis, backend URL, etc.) are configurable via environment variables.

## Getting Started

### Prerequisites

- Rust (latest stable)
- Docker (for running Postgres and Redis)

### Environment Variables

Create a `.env` file or set the following variables:

- `DATABASE_URL` - Postgres connection string
- `REDIS_URL` - Redis connection string
- `BASE_URL` - Target backend URL to forward requests to
- `BIND_ADDRESS` - Address to bind the gateway server (e.g., `0.0.0.0:8080`)

### Running with Docker Compose

```
docker-compose up -d
```

### Running Locally

1. Start Postgres and Redis (see `docker-compose.yaml` for example configs).
2. Run database migrations (if any).
3. Build and run the gateway:
   ```sh
   cargo run
   ```

## Project Structure

- `src/main.rs` - Main entry point, HTTP server setup, request forwarding logic
- `src/config.rs` - Configuration loading from environment
- `src/db/` - Database access (API key store, Redis helpers)
- `src/middlewares/` - Authentication and rate limiting middlewares
- `src/utils/` - Utility functions (crypto, HTTP client helpers)
- `migrations/` - SQL migration scripts

## API Usage

All requests must include a valid API key in the headers. Rate limits are enforced per key. Requests are transparently proxied to the backend specified by `BASE_URL`.

## License

MIT
