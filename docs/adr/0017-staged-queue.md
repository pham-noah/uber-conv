# ADR 0017 — The staged queue, on disk

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/session.rs`

The staged queue, on disk.

Closing the window with two thousand files in the list used to lose all of
them. Whatever has not run yet is written to `session.json` next to the
settings and comes back on the next launch; results are not stored, because
a converted file on disk is the result.
