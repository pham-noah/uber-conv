# ADR 0004 — Cancellation tokens form a tree

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-core/src/context.rs`

Cooperative cancellation, cheap to clone and share across threads.

Tokens form a tree: a `child`(CancelToken::child) is cancelled when its
parent is, but cancelling a child leaves the parent (and its siblings)
alone. That's how "cancel this file" and "cancel everything" coexist.
