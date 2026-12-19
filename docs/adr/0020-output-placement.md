# ADR 0020 — Where an output is written

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/files.rs`

Where should `input` converted to `to` be written?

* "next to the original" writes beside the source file;
* an output *folder* mirrors the source tree under it, so a dropped folder
comes back out looking like itself (`raw/2023/a.png` → `out/2023/a.png`).
Files dropped one at a time land straight in `out`.

Never hands out the same name twice within a batch (`claimed`).
