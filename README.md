# Desearch Rust SDK

Run web searches against the Desearch index. The client calls the
[Search API](https://www.desearch.ai/docs/guide/apis/search-api?utm_source=github&utm_medium=referral&utm_campaign=2026-12-desearch-rust) and returns ranked
pages, matching passages, an optional cited summary, and billing metadata.

## Install

Add these dependencies to the `Cargo.toml` of a Rust application using Rust
1.95 or later. Tokio runs the asynchronous example. Serde JSON formats its
output.

```toml
[dependencies]
desearch = "0.1.0"
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt"] }
```

## Run a search

Create an API key in [Desearch Console](https://console.desearch.ai/?utm_source=github&utm_medium=referral&utm_campaign=2026-12-desearch-rust) and set
`DESEARCH_API_KEY` in your shell or secret manager. See
[Desearch pricing](https://www.desearch.ai/pricing?utm_source=github&utm_medium=referral&utm_campaign=2026-12-desearch-rust) for current Search API rates.

Copy `examples/search.rs` to your application's `src/main.rs` and run:

```sh
cargo run --locked
```

For a new application, generate its lockfile with `cargo generate-lockfile`
before running the example. The example prints the structured search response
as JSON. Use `SearchRequest` to set the ranking mode, result count, publication
dates, highlights, full page text, summary, and domain filters. The Search API
supplies defaults for omitted options.

The client's default timeout is 30 seconds. Use `Client::with_timeout` to change
it. A transport error or timeout can mean the server received the request.
The client returns the error without replaying the request.

## Verify the source package

From a clean checkout, run:

```sh
rustup toolchain install 1.95.0 --profile minimal --component rustfmt --component clippy
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --all-targets
cargo package --locked --list
cargo publish --dry-run --locked
cargo package --locked
```

Build a separate application against the resulting package:

```sh
crate_archive="$PWD/target/package/desearch-0.1.0.crate"
app_dir="$(mktemp -d)"
tar -xzf "$crate_archive" -C "$app_dir"
cd "$app_dir"
rustup override set 1.95.0
cargo init --bin --name desearch-smoke --vcs none
cargo add desearch --path desearch-0.1.0
cargo add 'serde_json@1'
cargo add 'tokio@1' --features macros,rt
cp desearch-0.1.0/examples/search.rs src/main.rs
cargo generate-lockfile
cargo build --locked
```

Set `DESEARCH_API_KEY` for the resulting application, then run the search command
above.
