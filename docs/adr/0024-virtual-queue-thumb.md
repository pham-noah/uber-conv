# ADR 0024 — Thumb geometry for the virtualised queue

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/views.rs`

(top, height) of the thumb for the virtualised queue.

GPUI's list only knows the heights of rows it has measured, so pixel
totals are wrong for long queues. Position the thumb by item index and
estimate row height from the rows already scrolled past instead.
