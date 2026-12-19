# ADR 0015 — Windows Imaging Component: the system codecs for HEIC and camera RAW

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/wic.rs`

Windows Imaging Component: the system codecs for HEIC and camera RAW.

Windows ships the containers but not the decoders — the HEIF and Raw Image
Extensions come from the Microsoft Store — so everything here is written to
answer "is it there?" honestly before it is used, and to name the fix when it
isn't. Reading through the system codec rather than a bundled decoder keeps
the dependency list and the licence clear; the cost is that the file only
converts on a PC that has the extension.
