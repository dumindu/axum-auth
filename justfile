# List available commands
help:
    @just --list --unsorted --list-prefix '  ' --list-heading $'🚀AUTHN\n'
    @echo ''
    @just --list --unsorted --list-prefix '    ' --list-heading $'  🔐AUTHN SERVICE\n' --justfile crates/authn_service/justfile
    @echo ''
    @just --list --unsorted --list-prefix '    ' --list-heading $'  📧AUTHN WORKER-NOTIFY\n' --justfile crates/authn_worker_notify/justfile

# Run lints on the workspace members (cargo fmt and clippy)
lint:
    cargo +nightly fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

# Run cargo check on the workspace members
check:
    cargo check --workspace

# Run cargo build on the workspace members
build:
    cargo build --workspace --all-targets

# Run cargo clean on the workspace members
clean:
    cargo clean
    rm -rf ./crates/{authn_service,authn_worker_notify}/.docker

# Run cargo test on the workspace members
test:
    cargo test --workspace

# Forward to the AUTHN-SERVICE
mod authn "crates/authn_service"

# Forward to the AUTHN-NOTIFY
mod authn-notify "crates/authn_worker_notify"