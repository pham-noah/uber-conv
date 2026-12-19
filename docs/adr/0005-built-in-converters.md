# ADR 0005 — Built-in converters

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/lib.rs`

Built-in converters for uberconv.

* `image`   - PNG, JPEG, GIF, BMP, TIFF, WebP, ICO + SVG, HEIC and RAW input (in-process)
* `data`    - JSON, YAML, TOML, CSV
* `text`    - Markdown, HTML, plain text
* `docx`    - Word <-> Markdown
* `pdf`     - PDF <-> images
* `archive` - ZIP, TAR, TAR.GZ, 7z
* `ffmpeg`  - audio + video (+ video -> GIF, AVIF), via a bundled FFmpeg sidecar binary
