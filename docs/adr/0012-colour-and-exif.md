# ADR 0012 — Carrying colour profiles and EXIF into converted images

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/meta.rs`

Carrying colour profiles and EXIF into converted images.

Photos are written with an ICC profile (and often a rotation tag). The
encoder we use has no way to set either, so the profile is lifted out of the
source container and spliced into the freshly encoded one:

* read  — JPEG (APP1/APP2), PNG (iCCP/eXIf), WebP (EXIF/ICCP chunks), TIFF (tag 34675)
* write — JPEG (APP1/APP2 after SOI), PNG (iCCP/eXIf chunks after IHDR)

Everything here is best effort: a file that converts but loses its profile is
still better than a failed conversion, so callers ignore errors.
