# ADR 0001 — The core: formats, the Converter trait and the conversion graph

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-core/src/lib.rs`

Core of uberconv: formats, the `Converter` trait and the conversion graph.

Every converter only declares *edges* (`from -> to`, with a cost). The
`Registry` finds the cheapest chain of edges between any two formats, so
adding one converter automatically connects its formats to everything that
is already reachable (e.g. YAML -> CSV works through JSON without anyone
writing a YAML -> CSV converter).
