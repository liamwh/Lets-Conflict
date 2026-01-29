set dotenv-load := true

lint-rust:
    @cargo clippy --quiet --workspace -- --no-deps
