# ADR 0023 — The GUI binary must not allocate a console window

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/main.rs`

The GUI binary must not allocate a console window: launched from Explorer, a
console-subsystem exe flashes (or leaves) a terminal next to the app. Debug
builds keep the console so `println!` and panics stay visible in `cargo run`.
