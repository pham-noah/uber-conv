# ADR 0018 — Watching a folder: new files join the queue and convert

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/watch.rs`

Watching a folder: new files that land in it join the queue and convert.

The OS watcher only produces paths; deciding which of them are worth adding
is `wanted`, kept separate and pure so it can be tested without a filesystem
event ever firing.
