# How to start

> [!note]
> Update `crates/authn_service/.env` to add Google OAuth2 Client ID & secret.

1. First Console
   ```just
   just authn docker compose build
   just authn docker compose up -d
   just authn nats-context
   just authn nats-setup
   ```
2. Second Console
   ```just
   just authn-notify nats-setup
   just authn-notify docker compose build
   just authn-notify docker compose up -d
   ```

# Services
| service   | access  |
|---------------------|---------------|
| authn-service-app | 0.0.0.0:3000  |
| authn-service-db| 0.0.0.0:5432  |
| authn-service-nats | 0.0.0.0:4222  |
| authn-service-cache | 0.0.0.0:6379  |
| mailpit | 0.0.0.0:8025  |

# Just commands

```just
🚀AUTHN
  help             # List available commands
  lint             # Run lints on the workspace members (cargo fmt and clippy)
  check            # Run cargo check on the workspace members
  build            # Run cargo build on the workspace members
  clean            # Run cargo clean on the workspace members
  test             # Run cargo test on the workspace members
  authn ...        # Forward to the AUTHN-SERVICE
  authn-notify ... # Forward to the AUTHN-NOTIFY

  🔐AUTHN SERVICE
    help           # List available commands
    lint           # Run lints (cargo fmt and clippy)
    check          # Run cargo check
    build          # Run cargo build
    clean          # Run cargo clean on the authn_service package
    test           # Run cargo test
    app            # Run server app
    migration *cmd # Run DB migration CLI
    apidoc         # Generate openapi.yaml
    nats-context   # Set NATS context
    nats-setup     # Setup NATS
    docker *cmd    # Run docker commands
    build-for-prod # Build production distroless image

  📧AUTHN WORKER-NOTIFY
    help           # List available commands
    lint           # Run lints (cargo fmt and clippy)
    check          # Run cargo check
    build          # Run cargo build
    clean          # Run cargo clean on the authn_worker_notify package
    test           # Run cargo test
    worker         # Run worker
    nats-context   # Set NATS context
    nats-setup     # Setup NATS
    docker *cmd    # Run docker commands
    build-for-prod # Build production distroless image
```

# Architecture

## Normal Registration, Verification & Login Flow

![Normal Registration, Verification & Login](1.normal-registration-verification-login.svg)

## Login with Google Flow (OAuth2/ PKCE)

![Login with Google](2.oauth2-login-with-google.svg)

## Logout Flow

![Logout](3.logout.svg)

# Verification Email

![Verification Email](4.verification-email.jpg)
