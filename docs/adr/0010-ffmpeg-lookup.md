# ADR 0010 — Where we look for FFmpeg, in order

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/ffmpeg.rs`

Where we look for FFmpeg, in order:
1. `$UBERCONV_FFMPEG`
2. next to the executable (`./ffmpeg`, `./binaries/ffmpeg`)
3. macOS bundle `../Resources/` and Linux `../lib/uberconv/`
4. `$PATH`
