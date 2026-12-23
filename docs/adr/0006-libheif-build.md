# ADR 0006 — Linking an optional bundled libheif

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/build.rs`

Links an optional bundled libheif when `UBERCONV_LIBHEIF_DIR` names an install
prefix (`include/libheif/heif.h` plus `heif.lib`, `libheif.a` or
`libheif.so`/`libheif.dylib`). Unset, Windows uses its system HEIF codec and
other platforms report HEIC as unavailable.
