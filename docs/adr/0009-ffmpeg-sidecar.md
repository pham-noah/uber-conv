# ADR 0009 — Audio/video through a bundled FFmpeg sidecar

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/ffmpeg.rs`

Audio / video conversion through a bundled FFmpeg sidecar binary.

We shell out instead of linking libav*: it keeps the build trivial, lets
you ship whichever FFmpeg build (and licence) you want, and a crashing
codec can't take the UI down with it.
