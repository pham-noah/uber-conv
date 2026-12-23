# ADR 0022 — Design tokens, two palettes, WCAG AA

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/theme.rs`

Design tokens. Two palettes (dark/light) behind `t()`, plus brand colours.

All text colours meet WCAG AA contrast (>= 4.5:1) against the surfaces they
are used on, including the "faint" section labels.
