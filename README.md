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
│   │   │   ├── app
│   │   │   │   ├── login
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   ├── handler.rs
│   │   │   │   │   └── payload.rs
│   │   │   │   ├── login_callback_google
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   ├── handler.rs
│   │   │   │   │   └── query.rs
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
│   │   │   │   ├── jwt_token.rs
│   │   │   │   ├── caches.rs
│   │   │   │   ├── cookies.rs
│   │   │   │   ├── oauth2_tokens.rs
│   │   │   │   ├── pagination.rs
│   │   │   │   ├── password.rs
│   │   │   │   ├── session.rs
│   │   │   │   ├── sha_hashes.rs
│   │   │   │   ├── verification.rs
│   │   │   │   └── validation.rs
│   │   │   ├── models
│   │   │   │   ├── mod.rs
│   │   │   │   ├── oauth_challenge.rs
│   │   │   │   ├── refresh_token.rs
│   │   │   │   ├── registration.rs
│   │   │   │   ├── security_audit_log.rs
│   │   │   │   ├── user.rs
│   │   │   │   ├── user_device.rs
│   │   │   │   ├── user_identity.rs
│   │   │   │   ├── user_passkey.rs
│   │   │   │   ├── user_password.rs
│   │   │   │   └── webauthn_challenge.rs
│   │   │   ├── config.rs
│   │   │   ├── errors.rs
│   │   │   ├── state.rs
│   │   │   ├── routes.rs
│   │   │   ├── openapi.rs
│   │   │   └── lib.rs
│   │   ├── Toasty.toml
│   │   ├── toasty
│   │   │   ├── history.toml
│   │   │   ├── migrations
│   │   │   │   └── 0000_migration.sql
│   │   │   └── snapshots
│   │   │       └── 0000_snapshot.toml
│   │   ├── Cargo.toml
│   │   ├── openapi.yaml
│   │   ├── compose.yml
│   │   ├── prod.Dockerfile
│   │   ├── Dockerfile
│   │   └── justfile
│   └── README.md
├── Cargo.lock
├── Cargo.toml
├── rustfmt.toml
├── LICENSE
├── README.md
└── justfile
```