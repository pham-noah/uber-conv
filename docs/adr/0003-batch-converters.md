# ADR 0003 — Convert many files at once: light fans out, heavy runs alone

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-core/src/registry.rs`

Convert many files at once.

In-process ("light") conversions fan out across all CPU cores; anything
that goes through a heavy converter (FFmpeg) runs one at a time on its
own worker, since FFmpeg is multi-threaded already. `on_event` is called
on the calling thread, so it doesn't need to be `Sync`.
