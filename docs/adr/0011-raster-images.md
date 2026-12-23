# ADR 0011 — Raster images in-process, plus SVG input

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/image_conv.rs`

Raster images (PNG, JPEG, GIF, BMP, TIFF, WebP, ICO) in-process, plus SVG input.

* EXIF orientation is applied on decode, so phone photos don't come out sideways.
* 16-bit sources are squashed to 8-bit where the target can't hold them.
* WebP uses libwebp: lossy at the configured quality, lossless at 100.
* SVG is rasterised with resvg at a resolution you control.
