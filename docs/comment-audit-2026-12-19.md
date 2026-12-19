# uberconv — comment audit, 2026-12-19

The workspace comment-audit rule applied to this repo (its own code throughout — no upstream):
what the comments are, the tautologies cut, 24 decision blocks moved to `docs/adr/`, and a
comment-line ratchet over `crates/`.

## The numbers

`comment_audit.py crates --repo .`:

| | files | lines | comment units | comment lines | share of lines |
|---|---|---|---|---|---|
| before | 35 | 13,387 | 562 (line threads) | 832 | 6.2 % |
| after | 35 | 13,254 | 551 (line threads) | 699 | 5.3 % |

The tool's guesses before: decision 388, tautology 162, stale 12, excuse 0 (after: 393 /
151 / 7 / 0).

## What the comments are

- **Decision Record** — most of what the tool listed as tautology candidates were not:
  key bindings (`Del — remove the row the keyboard is on.` over `RemovePicked`), field docs
  with a unit or a source (`Unix seconds`, `Target bitrate for lossy audio, kbit/s.`), and the
  `──── section ────` banners. Those stay. The 388 the tool called decisions were not re-read
  one by one; the 162 it flagged were.
- **Tautology — 11 cut** (each restated the name on the next line):

  - `crates/uberconv-app/src/app.rs` — "Stop watching and forget the folder." over `stop_watch`
  - `crates/uberconv-app/src/app.rs` — "A file appeared in the watched folder." over `on_watched`
  - `crates/uberconv-app/src/app.rs` — "Forget a per-file \"save as\" path." over `clear_out_override`
  - `crates/uberconv-app/src/app.rs` — "Open or close a row's full format list." over `toggle_chips`
  - `crates/uberconv-app/src/app.rs` — "Start the given items as one batch." over `start_subset`
  - `crates/uberconv-app/src/app.rs` — "Is this row part of the picked span?" over `in_span`
  - `crates/uberconv-app/src/app.rs` — "Delete the row the keyboard is on." over `remove_picked`
  - `crates/uberconv-app/src/app.rs` — "Open the folder the last batch wrote into." over `open_output_folder`
  - `crates/uberconv-app/src/dialogs.rs` — "Ask where to write one combined PDF." over `save_pdf`
  - `crates/uberconv-app/src/settings.rs` — "Does the current settings match this preset's numbers?" over `matches`
  - `crates/uberconv-app/src/ui.rs` — "Small all-caps section label." over `section_label`
- **Stale — 0 real** (7 candidates remain, all examples or other-document names):
  `views.rs` (the sibling module, named in prose), `2023/a.png` / `2024/a.png`,
  `dir/photo.jpg` / `dir/photo.png`, `uberconv-app a.png folder/`, `<w:b/>` / `<w:b w:val="0"/>`,
  `/DeviceRGB`, `/Filter ...` (PDF dictionary keys). None points at a missing file of this repo.

## The ADR move — 24 ADRs in `docs/adr/`

Module headers and the function blocks whose comment was the only record of a design choice.
Each moved to `docs/adr/NNNN-<slug>.md` (index: `docs/adr/README.md`) and replaced in the
code by one pointer line, `//! See \`docs/adr/NNNN-slug.md\`.` (the prefix matches the comment
it replaces; the indent is kept).

| ADR | Decision | Source |
|---|---|---|
| [0001](adr/0001-core-graph.md) | The core: formats, the Converter trait and the conversion graph | `crates/uberconv-core/src/lib.rs` |
| [0002](adr/0002-conversion-planner.md) | Cheapest chain of conversions (Dijkstra; lossy steps penalised) | `crates/uberconv-core/src/registry.rs` |
| [0003](adr/0003-batch-converters.md) | Convert many files at once: light fans out, heavy runs alone | `crates/uberconv-core/src/registry.rs` |
| [0004](adr/0004-cancel-token.md) | Cancellation tokens form a tree | `crates/uberconv-core/src/context.rs` |
| [0005](adr/0005-built-in-converters.md) | Built-in converters | `crates/uberconv-formats/src/lib.rs` |
| [0006](adr/0006-libheif-build.md) | Linking an optional bundled libheif | `crates/uberconv-formats/build.rs` |
| [0007](adr/0007-archives.md) | ZIP <-> TAR <-> TAR.GZ <-> 7z, repacked as a stream | `crates/uberconv-formats/src/archive.rs` |
| [0008](adr/0008-docx.md) | Word documents (.docx) <-> Markdown | `crates/uberconv-formats/src/docx.rs` |
| [0009](adr/0009-ffmpeg-sidecar.md) | Audio/video through a bundled FFmpeg sidecar | `crates/uberconv-formats/src/ffmpeg.rs` |
| [0010](adr/0010-ffmpeg-lookup.md) | Where we look for FFmpeg, in order | `crates/uberconv-formats/src/ffmpeg.rs` |
| [0011](adr/0011-raster-images.md) | Raster images in-process, plus SVG input | `crates/uberconv-formats/src/image_conv.rs` |
| [0012](adr/0012-colour-and-exif.md) | Carrying colour profiles and EXIF into converted images | `crates/uberconv-formats/src/meta.rs` |
| [0013](adr/0013-pdf.md) | PDF <-> images | `crates/uberconv-formats/src/pdf.rs` |
| [0014](adr/0014-raw-input.md) | Camera RAW input | `crates/uberconv-formats/src/raw.rs` |
| [0015](adr/0015-wic-codecs.md) | Windows Imaging Component: the system codecs for HEIC and camera RAW | `crates/uberconv-formats/src/wic.rs` |
| [0016](adr/0016-heic-decoding.md) | HEIC/HEIF decoding: bundled libheif or the Windows codec | `crates/uberconv-formats/src/heic.rs` |
| [0017](adr/0017-staged-queue.md) | The staged queue, on disk | `crates/uberconv-app/src/session.rs` |
| [0018](adr/0018-watch-folder.md) | Watching a folder: new files join the queue and convert | `crates/uberconv-app/src/watch.rs` |
| [0019](adr/0019-watch-path-spelling.md) | One spelling for a path, so the same file always compares equal | `crates/uberconv-app/src/watch.rs` |
| [0020](adr/0020-output-placement.md) | Where an output is written | `crates/uberconv-app/src/files.rs` |
| [0021](adr/0021-native-dialogs.md) | Native file dialogs via rfd on a thread | `crates/uberconv-app/src/dialogs.rs` |
| [0022](adr/0022-theme-tokens.md) | Design tokens, two palettes, WCAG AA | `crates/uberconv-app/src/theme.rs` |
| [0023](adr/0023-no-console.md) | The GUI binary must not allocate a console window | `crates/uberconv-app/src/main.rs` |
| [0024](adr/0024-virtual-queue-thumb.md) | Thumb geometry for the virtualised queue | `crates/uberconv-app/src/views.rs` |

24 blocks out (146 comment lines), 24 pointer lines in, 11 tautology lines cut: 13,387 →
13,254 lines.

## The ratchet

`scripts/comment_ratchet.py` counts comment lines per file (the same scan as the audit tool,
inline) and fails when a file goes above `scripts/comment-baseline.json`:

- `scripts/comment-baseline.json` — 34 files with comments, 699 comment lines (this commit is
  the first baseline; the before number was 832).
- Wired into `.github/workflows/ci.yml` as its own `comments` job (`ubuntu-latest`,
  `python3 scripts/comment_ratchet.py`) beside the Windows job — seconds, and it never waits
  behind a compile.
- `--write` lowers the baseline to the tree; a new file that carries comments fails until
  `--write` adds it.

## Verified

- `python3 scripts/comment_ratchet.py` → `comment ratchet: pass - 34 files, 699 comment
  lines, none above its baseline`; a probe `//` line added to `crates/uberconv-app/src/theme.rs`
  fails it (`11 comment lines, baseline 10`), pass again once reverted.
- `comment_audit.py` after: 35 files, 13,254 lines, 551 units, 699 comment lines (5.3 %).
- `cargo test --workspace`: `61 passed; 0 failed` across the suites (13 + 9 + 10 + 9 + 20;
  430 s cold build, after `mkdir target` — the first run died creating `target/` with "Access
  is denied").
