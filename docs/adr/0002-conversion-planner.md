# ADR 0002 — Cheapest chain of conversions (Dijkstra; lossy steps penalised)

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-core/src/registry.rs`

Cheapest chain of conversions (Dijkstra; lossy steps are penalised).

Changing media family (e.g. video -> GIF) is only allowed as one direct
step. That keeps routes sensible: MP4 -> GIF and GIF -> MP4 are fine, but
MP4 -> GIF -> PNG or PNG -> GIF -> MP4 aren't offered just because GIF
happens to sit in the middle.
