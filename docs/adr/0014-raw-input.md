# ADR 0014 — Camera RAW input

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/raw.rs`

Camera RAW input (CR2, CR3, NEF, ARW, DNG, ORF, RW2, RAF, PEF, …).

One `Format::Raw` covers the lot: the extensions are all "camera RAW", and
every one of them is read by the same Windows codec, so a chip per vendor
would be noise in the UI. Input only — writing RAW is a raw developer's job.

The decode itself is `crate::wic`: this machine's Raw Image Extension does
the demosaicing, which also means the pixel result is exactly what Windows'
own photo viewer shows.
