# ADR 0016 — HEIC/HEIF decoding: bundled libheif or the Windows codec

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/heic.rs`

HEIC/HEIF decoding: libheif when `UBERCONV_LIBHEIF_DIR` was set at build time,
otherwise the Windows Imaging Component (system HEIF codec).
