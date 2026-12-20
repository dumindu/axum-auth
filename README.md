[![buymeacoffee](https://img.shields.io/badge/Buy%20me%20a%20coffee-dumindu-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=ffffff&labelColor=333333)](https://www.buymeacoffee.com/dumindu)

[![learning-rust.github.io](https://img.shields.io/github/stars/learning-rust/learning-rust.github.io?style=for-the-badge&logo=rust&label=learning-rust.github.io&labelColor=333333&color=F46623)](https://learning-rust.github.io)
[![learning-cloud-native-go/myapp](https://img.shields.io/github/stars/learning-cloud-native-go/myapp?style=for-the-badge&logo=go&logoColor=ffffff&label=learning-cloud-native-go%2Fmyapp&labelColor=333333&color=00ADD8)](https://github.com/learning-cloud-native-go/myapp)
[![E25DX](https://img.shields.io/github/stars/dumindu/E25DX?style=for-the-badge&logo=hugo&logoColor=ffffff&label=E25DX&labelColor=333333&color=FF4088)](https://themes.gohugo.io/themes/e25dx/)

## Project Structure

```shell
workspace
├── crates
│   ├── authn_service
│   │   ├── src
│   │   │   ├── bin
│   │   │   │   ├── app.rs
│   │   │   │   ├── migration.rs
│   │   │   │   └── apidoc.rs
│   │   │   │
│   │   │   ├── app
│   │   │   │   ├── login
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   ├── handler.rs
│   │   │   │   │   └── payload.rs
│   │   │   │   ├── login_callback_google
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   ├── handler.rs
│   │   │   │   │   └── payload.rs
│   │   │   │   ├── login_with_google
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   └── handler.rs
│   │   │   │   ├── logout
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   └── handler.rs
│   │   │   │   ├── register
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   ├── handler.rs
│   │   │   │   │   └── payload.rs
│   │   │   │   ├── verify
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   ├── handler.rs
│   │   │   │   │   └── payload.rs
│   │   │   │   ├── mod.rs
│   │   │   │   ├── oauth2_tokens.rs
│   │   │   │   ├── session.rs
│   │   │   │   ├── cookies.rs
│   │   │   │   ├── caches.rs
│   │   │   │   ├── sha_hashes.rs
│   │   │   │   ├── jwt_token.rs
│   │   │   │   ├── password.rs
│   │   │   │   ├── verification.rs
│   │   │   │   └── validation.rs
│   │   │   │
│   │   │   ├── models
│   │   │   │   ├── mod.rs
│   │   │   │   ├── oauth_challenge.rs
│   │   │   │   ├── registration.rs
│   │   │   │   ├── user.rs
│   │   │   │   ├── user_password.rs
│   │   │   │   ├── user_identity.rs
│   │   │   │   ├── user_device.rs
│   │   │   │   └── refresh_token.rs
│   │   │   │
│   │   │   ├── lib.rs
│   │   │   ├── config.rs
│   │   │   ├── errors.rs
│   │   │   ├── state.rs
│   │   │   ├── extension.rs
│   │   │   ├── oauth2_google.rs
│   │   │   ├── routes.rs
│   │   │   ├── router_middleware_jwt_authn.rs
│   │   │   └── openapi.rs
│   │   │
│   │   ├── Toasty.toml
│   │   ├── toasty
│   │   │   ├── history.toml
│   │   │   ├── migrations
│   │   │   │   └── 0000_migration.sql
│   │   │   └── snapshots
│   │   │       └── 0000_snapshot.toml
│   │   │
│   │   ├── Cargo.toml
│   │   ├── openapi.yaml
│   │   ├── compose.yml
│   │   ├── prod.Dockerfile
│   │   ├── Dockerfile
│   │   ├── justfile
│   │   └── nats-server.conf
│   │
│   ├── authn_worker_notify
│   │   ├── src
│   │   │   ├── bin
│   │   │   │   └── worker.rs
│   │   │   ├── workers
│   │   │   │   ├── mod.rs
│   │   │   │   └── verification_email.rs
│   │   │   ├── lib.rs
│   │   │   └── config.rs
│   │   │
│   │   ├── templates
│   │   │   └── verification_email.html
│   │   │
│   │   ├── Cargo.toml
│   │   ├── compose.yml
│   │   ├── prod.Dockerfile
│   │   ├── Dockerfile
│   │   └── justfile
│   │
│   └── nats_messages
│       ├── src
│       │   ├── lib.rs
│       │   └── authn.rs
│       └── Cargo.toml
│
├── Cargo.lock
├── Cargo.toml
├── rustfmt.toml
├── LICENSE
├── README.md
└── justfile
```
