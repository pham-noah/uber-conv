# uberconv — architecture decision records

Decisions moved out of the code's comments by the 2026-12-19 comment audit
(`docs/comment-audit-2026-12-19.md`). Each one is linked from a one-line pointer where the
comment used to sit:

    //! See `docs/adr/NNNN-slug.md`.

| # | Decision | Source |
|---|---|---|
| [0001](0001-core-graph.md) | The core: formats, the Converter trait and the conversion graph | `crates/uberconv-core/src/lib.rs` |
| [0002](0002-conversion-planner.md) | Cheapest chain of conversions (Dijkstra; lossy steps penalised) | `crates/uberconv-core/src/registry.rs` |
| [0003](0003-batch-converters.md) | Convert many files at once: light fans out, heavy runs alone | `crates/uberconv-core/src/registry.rs` |
| [0004](0004-cancel-token.md) | Cancellation tokens form a tree | `crates/uberconv-core/src/context.rs` |
| [0005](0005-built-in-converters.md) | Built-in converters | `crates/uberconv-formats/src/lib.rs` |
| [0006](0006-libheif-build.md) | Linking an optional bundled libheif | `crates/uberconv-formats/build.rs` |
| [0007](0007-archives.md) | ZIP <-> TAR <-> TAR.GZ <-> 7z, repacked as a stream | `crates/uberconv-formats/src/archive.rs` |
| [0008](0008-docx.md) | Word documents (.docx) <-> Markdown | `crates/uberconv-formats/src/docx.rs` |
| [0009](0009-ffmpeg-sidecar.md) | Audio/video through a bundled FFmpeg sidecar | `crates/uberconv-formats/src/ffmpeg.rs` |
| [0010](0010-ffmpeg-lookup.md) | Where we look for FFmpeg, in order | `crates/uberconv-formats/src/ffmpeg.rs` |
| [0011](0011-raster-images.md) | Raster images in-process, plus SVG input | `crates/uberconv-formats/src/image_conv.rs` |
| [0012](0012-colour-and-exif.md) | Carrying colour profiles and EXIF into converted images | `crates/uberconv-formats/src/meta.rs` |
| [0013](0013-pdf.md) | PDF <-> images | `crates/uberconv-formats/src/pdf.rs` |
| [0014](0014-raw-input.md) | Camera RAW input | `crates/uberconv-formats/src/raw.rs` |
| [0015](0015-wic-codecs.md) | Windows Imaging Component: the system codecs for HEIC and camera RAW | `crates/uberconv-formats/src/wic.rs` |
| [0016](0016-heic-decoding.md) | HEIC/HEIF decoding: bundled libheif or the Windows codec | `crates/uberconv-formats/src/heic.rs` |
| [0017](0017-staged-queue.md) | The staged queue, on disk | `crates/uberconv-app/src/session.rs` |
| [0018](0018-watch-folder.md) | Watching a folder: new files join the queue and convert | `crates/uberconv-app/src/watch.rs` |
| [0019](0019-watch-path-spelling.md) | One spelling for a path, so the same file always compares equal | `crates/uberconv-app/src/watch.rs` |
| [0020](0020-output-placement.md) | Where an output is written | `crates/uberconv-app/src/files.rs` |
| [0021](0021-native-dialogs.md) | Native file dialogs via rfd on a thread | `crates/uberconv-app/src/dialogs.rs` |
| [0022](0022-theme-tokens.md) | Design tokens, two palettes, WCAG AA | `crates/uberconv-app/src/theme.rs` |
| [0023](0023-no-console.md) | The GUI binary must not allocate a console window | `crates/uberconv-app/src/main.rs` |
| [0024](0024-virtual-queue-thumb.md) | Thumb geometry for the virtualised queue | `crates/uberconv-app/src/views.rs` |
