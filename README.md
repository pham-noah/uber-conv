<p align="center"><img src="assets/logo/uberconv-icon-256.png" width="112" alt="uberconv: a U-turn arrow that starts at a dot"></p>

<img alt="the uberconv window with nine queued files across all six families — a PNG, an MP4, a WAV, a HEIC, a PDF, a DOCX, a JSON, Markdown and a 7z — with filter chips counting them per family" src="assets/screenshots/mixed.png" width="100%">

<p align="center">
  <b>Convert anything to anything. 36 formats, and the routes between them work themselves out.</b><br>
  Images, audio, video, data files, documents and archives — one queue, one press, several outputs per file.<br>
  A Rust engine with a GPUI desktop app and a CLI; FFmpeg rides along as a sidecar.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/uber-conv/releases/latest"><img alt="release: v0.5.0" src="assets/readme/badge-release.svg"></a>
  <img alt="runs on: Windows · Linux · macOS" src="assets/readme/badge-platform.svg">
  <a href="LICENSE"><img alt="licence: Apache-2.0" src="assets/readme/badge-licence.svg"></a>
  <a href="https://discord.gg/tz42eZyNtD"><img alt="Discord: join the server" src="assets/readme/badge-discord.svg"></a>
</p>

<p align="center">
  <a href="https://github.com/pham-noah/uber-conv/releases/latest/download/uberconv-0.5.0-win64.zip"><img alt="Download for Windows: uberconv-0.5.0-win64.zip, 16.1 MB" src="assets/readme/button-download.svg"></a>
  <br>
  <sub>Windows x64, 16.1 MB. Linux and macOS <a href="#build-from-source">build from source</a>.</sub>
</p>

| **Routes, not pairs** | **One file, many outputs** | **A queue you can read** |
|---|---|---|
| Converters declare `from -> to` edges; the registry finds the path. `YAML -> CSV` is written nowhere, and runs anyway | Click a second format chip and the file gets a second output — one 12 MP PNG becomes a JPEG, a WebP and a PDF in one run | Search, shift-pick a range, sort, drag to reorder, undo a delete. What the filter shows is what runs |

## What it does

- **Drop files or folders anywhere.** The whole window takes the drop, folders are walked, a folder's structure is mirrored in the output, and hidden or unsupported files are skipped and reported rather than quietly lost. Past 5,000 files it says so instead of stopping.
- **36 formats across six families** — image, audio, video, data, documents, archive — including SVG, camera RAW, Word, PDF and 7z.
- **Several outputs per file in one pass**, each with its own progress and its own options: quality, largest size, audio bitrate, video quality, PDF page.
- **The queue survives a restart** (`session.json`), and a folder can be watched: anything that lands in it is queued and converted as it arrives, and outputs the app writes itself are never picked up again.
- **Honest states**: `Queued`, `Converting 83%`, `~1 s left`, `Done` with `63.0 KB -> 81.8 KB, +30%`, `Failed` with expandable details and a Retry that reruns only the failures. Replacing files takes a second press.
- **A CLI that takes the same jobs**, with `--dry-run --json` for scripts, and exit code 1 when anything failed.
- Apache-2.0. One binary for the app, one for the CLI.

<details>
<summary><b>Every screen</b></summary>

| Empty state | Nine files, six families | Per-file options |
|---|---|---|
| ![the empty window: a drop zone reading "Drop files or folders to convert", and a What it can convert card for each of the six families](assets/screenshots/empty.png) | ![a queue holding all six families at once, with chips counting Archive 1, Audio 1, Data 1, Documents 3, Image 2, Video 1](assets/screenshots/mixed.png) | ![the options panel on one row: Quality Good/High/Maximum and Largest size Original/3840/1920/1280, with a ~91.4 KB JPEG estimate](assets/screenshots/options.png) |

| Converting (ETA) | Finished | Settings |
|---|---|---|
| ![two rows already saved (63.0 KB -> 81.8 KB, +30%) while the footer reads 2 of 3 done · 83% · ~1 s left](assets/screenshots/converting.png) | ![finished rows with "Saved as photo-1.jpg", and the footer summary "3 files converted in 37.5 s · 101.1 KB larger"](assets/screenshots/finished.png) | ![the settings panel: theme, notification, output folder, keep-both/overwrite and the Recycle Bin choice, the watch folder, and the image presets](assets/screenshots/settings.png) |

![three PNGs all set to JPEG, with the Set all to bar above them](assets/screenshots/queue.png)

All of them are captures of the running app; the six older ones were taken on a virtual display, which is why they have no title bar.

</details>

## Routes you never wrote

A converter doesn't declare "PNG to JPEG". It declares **edges** — `from -> to`, a cost, a lossy flag — and the registry runs Dijkstra over the graph when a file is queued. So `YAML -> CSV` exists the moment JSON and CSV are both connected, and the app tells you the route before it runs:

```
$ uberconv demo.yaml --to csv
demo.yaml -> demo.csv   [YAML -> JSON -> CSV, lossy]

$ uberconv targets yaml
JSON         YAML -> JSON
TOML         YAML -> JSON -> TOML  (lossy)
CSV          YAML -> JSON -> CSV  (lossy)
```

- Lossy steps carry a penalty, so a lossless route wins whenever one exists.
- A step that changes media family is only allowed as one direct step — that stops routes like `MP4 -> GIF -> PNG`.
- Multi-step routes go through a temp file that is cleaned up afterwards, and the steps' progress is stitched into one bar.
- Anything is cancellable, and a cancelled or failed run leaves no partial output behind.

<details>
<summary><b>The graph, and every format it reaches</b></summary>

| Family | Formats | Backend |
|---|---|---|
| Image | PNG, JPEG, GIF, BMP, TIFF, WebP, ICO, **AVIF**, **SVG**, and **HEIC** / **camera RAW** (input only) | `image` + libwebp (WebP is lossy, or lossless at quality 100); `resvg` for SVG; libheif or Windows' HEIF codec for HEIC; the Raw Image Extension for RAW; FFmpeg for AVIF |
| Audio | MP3, WAV, FLAC, Ogg Vorbis, Opus, M4A, AAC | FFmpeg |
| Video | MP4, MKV, WebM, MOV, AVI, plus video -> GIF and GIF -> MP4/WebM | FFmpeg |
| Data | JSON, YAML, TOML, CSV | serde + csv (JSON is the hub; JSON <-> YAML streams) |
| Documents | Markdown, HTML, plain text, Word (.docx), PDF | pulldown-cmark; own DOCX reader/writer; `hayro` to render PDF; a small PDF writer |
| Archive | ZIP, TAR, TAR.GZ, 7z | `zip`, `tar`, `flate2`, `sevenz-rust2` — streamed repack, nothing extracted |

**Photos.** EXIF orientation is applied, so phone pictures aren't sideways. With *keep metadata* on (the default) the ICC profile and EXIF are copied across; turn it off for the smallest file.

**SVG** is rasterised, 1024 px on the long side unless you set a size.

**PDF.** In: one page per conversion (page 1, or the page you pick, at 150 dpi on white) or every page at once with `--all-pages` (`page.png`, `page-002.png`, …). Out: one page per image, sized to it; several images become one multi-page PDF with `--combine`. JPEGs are embedded untouched, PNG transparency becomes a soft mask. Encrypted PDFs aren't supported, and a renderer crash on a broken file is reported as that file's error rather than taking the app down.

**Word** keeps structure — headings, bold/italic/strike, code, links, nested lists, tables, quotes — not layout. Images, comments and headers/footers are dropped. Word <-> text goes through Markdown automatically.

**Archives** keep permissions, timestamps and symlinks. Entries with absolute paths or `..` are rejected. A 7z keeps the POSIX mode and a symlink the way Unix 7-Zip writes them, so Windows 7-Zip shows a symlink as a small file where Linux and macOS restore the link. Password-protected archives are refused with a message, not a prompt; RAR isn't supported at all.

**AVIF** needs an FFmpeg with libaom and dav1d, which the builds from `scripts/fetch-ffmpeg.sh` include. Alpha isn't kept.

**HEIC** is input only. Two decoders, tried in order: a bundled libheif when `UBERCONV_LIBHEIF_DIR` points at an install prefix at build time, otherwise Windows' Imaging Component codec — what Microsoft's free *HEIF Image Extensions* provide, so a Windows build reads HEIC with nothing to bundle. Both paths are tested; the static libheif route costs ~22 MB of libraries and an `MSVCP140.dll` dependency the system-codec build doesn't have.

**Camera RAW** (CR2, CR3, NEF, ARW, DNG, ORF, RW2, RAF, PEF, SRW, 3FR, MEF, MOS, MRW, X3F, RWL, RAW) is input only and goes through the same Windows codec path, so the pixels match what Windows' own viewer shows. Without *Raw Image Extension* the conversion stops with a sentence saying so: the Rust RAW decoders available (rawler, rawloader — LGPL-2.1; zenraw — AGPL-3.0) can't be carried under this licence.

</details>

## Install

> **Only download uberconv from this repository's Releases.** There is no other official download page.

**Windows.** [Download `uberconv-0.5.0-win64.zip`](https://github.com/pham-noah/uber-conv/releases/latest/download/uberconv-0.5.0-win64.zip) (16.1 MB), unzip it, and run `scripts/install-windows.ps1` for a per-user install — no admin rights, no elevation. The binaries are unsigned, so SmartScreen may warn: **More info** → **Run anyway**.

<details>
<summary><b>What the installer does, and how to undo it</b></summary>

It copies `uberconv-app.exe` + `uberconv.exe` (and `ffmpeg.exe` when it sits beside them) into `%LOCALAPPDATA%\Programs\uberconv`, adds a Start-menu shortcut carrying the AppUserModelID `NoahPham.uberconv` so toasts are credited to the app, registers **Convert with uberconv…** on files and folders, adds an **Apps & features** entry, and puts the folder on `PATH` so `uberconv` works in any terminal.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install-windows.ps1
.\scripts\install-windows.ps1 -Source 'F:\App Projects\Uberconv\target\release' -NoPath
.\scripts\uninstall-windows.ps1
```

Both scripts are idempotent — re-running the installer is an upgrade. The uninstaller is copied into the install folder, so Add/Remove Programs keeps working after the checkout is gone.

The context-menu verb takes `%1`, because Explorer doesn't expand `%*` in shell verbs — no single command line can carry a whole selection. `MultiSelectModel` is `Player`, so converting three selected files opens one window per file instead of silently dropping two.

</details>

<details>
<summary><b>Build from source</b></summary>

<a id="build-from-source"></a>
Stable Rust **1.92 or newer** (declared by `hayro` 0.9). GPUI also needs platform libraries: Vulkan/Wayland/X11 dev packages on Linux, Xcode + Metal on macOS. Audio and video need an `ffmpeg` binary — see [Bundling FFmpeg](#under-the-hood).

```sh
cargo test                       # core + formats + CLI, 65 tests
cargo run -p uberconv-cli -- --help
cargo run -p uberconv-app        # the GPUI app
cargo run -p uberconv-app -- a.png b.mp4   # ...with files pre-queued
```

On Linux, `vendor/xattr` is that crate with a one-line fix for current `libc`, wired in by `[patch.crates-io]`.

</details>

## Under the hood

<details>
<summary><b>Keyboard</b></summary>

| Keys | What they do |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>O</kbd> | Open files |
| <kbd>Enter</kbd> | Convert the picked row |
| <kbd>Ctrl</kbd>+<kbd>Enter</kbd> | Convert everything shown |
| <kbd>↑</kbd> <kbd>↓</kbd> | Walk the queue |
| <kbd>Shift</kbd>+<kbd>↑</kbd> <kbd>↓</kbd> | Grow the picked span |
| <kbd>←</kbd> <kbd>→</kbd> | Move along a row's format chips |
| <kbd>Space</kbd> | Open the picked row's options, or take the chip under the cursor |
| <kbd>Del</kbd> | Remove the picked rows |
| <kbd>/</kbd> or <kbd>Ctrl</kbd>+<kbd>F</kbd> | Search the queue |
| <kbd>F1</kbd> or <kbd>Ctrl</kbd>+<kbd>/</kbd> | The whole key sheet |
| <kbd>Ctrl</kbd>+<kbd>.</kbd> | Cancel everything |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Clear finished |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> | Undo a removal |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Settings |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>C</kbd> | Copy every error in the queue |
| <kbd>Tab</kbd> | Move focus; every control has a ring |
| <kbd>Esc</kbd> | Close the open panel |

Bound in `crates/uberconv-app/src/main.rs`; <kbd>Ctrl</kbd> is <kbd>Cmd</kbd> on macOS.

</details>

<details>
<summary><b>How fast, and how much memory</b></summary>

Release builds, timed in a **single-core** sandbox, so batch parallelism isn't in these numbers:

| Job | Time |
|---|---|
| 12 MP PNG -> JPEG / WebP / BMP / TIFF / ICO | 0.3 – 0.8 s |
| 12 MP PNG -> GIF | ~4 s (14 s before lowering the quantiser effort) |
| 27 MB JSON (200k records) -> YAML / CSV | 1.1 s / 0.7 s |
| 5 min WAV -> MP3 | 2.7 s (raw `ffmpeg`: 2.5 s) |
| 1 s WAV -> MP3, per-file overhead | 55 ms (raw `ffmpeg`: 52 ms) |
| 200 small PNGs -> WebP, one command | 1.8 s |
| 27 MB JSON -> YAML, peak memory | 118 MB, streamed (was ~350 MB through a tree) |

Reproduce any row with the CLI, e.g. `time uberconv big.png --to jpg` or `time uberconv *.png --to webp --out converted/`.

Why it's quick: `convert_batch` (used by both the CLI and the app) runs in-process conversions on all cores and FFmpeg jobs one at a time, since FFmpeg is already multi-threaded; FFmpeg's duration is read from its own log, so there's no probe process per file. The queue is virtualised: 3,006 queued files built at most 6 rows per frame while scrolling (`UBERCONV_DEBUG_ROWS=1` prints it). The ETA only appears once three seconds of real measurements are behind it.

Known limits: TOML, CSV and YAML input are still parsed into memory (~13× the file size); JSON -> YAML streams but still peaks near 4× the file size; video encoding uses x264 `medium` (tune `ffmpeg.rs::output_args`).

</details>

<details>
<summary><b>Bundling FFmpeg, and its licence</b></summary>

FFmpeg is a sidecar executable. Startup looks in `$UBERCONV_FFMPEG`, then `./ffmpeg` and `./binaries/ffmpeg` next to the exe, then `../Resources/` (macOS bundle) and `../lib/uberconv/` (Linux packages), then `PATH`. `scripts/fetch-ffmpeg.sh` downloads a static build into `./binaries/`; ship that file beside your installer. Without it, audio and video simply aren't registered and the UI shows a notice.

The static builds that script fetches are **GPL** (they include libx264), so redistributing them means complying with the GPL. For a permissive distribution, use an LGPL FFmpeg and swap the H.264 encoder in `ffmpeg.rs::output_args`.

</details>

<details>
<summary><b>Project layout</b></summary>

| Path | What lives there |
|---|---|
| `crates/uberconv-core/` | The `Format` table, the `Converter` trait, the edge graph and its planner |
| `crates/uberconv-formats/` | The built-in converters: image, data, text, archive, ffmpeg |
| `crates/uberconv-cli/` | The `uberconv` command |
| `crates/uberconv-app/` | The GPUI app — views, theme, queue, session, settings, watch folder |
| `assets/logo/`, `assets/screenshots/` | The mark (SVG, PNGs, `.ico`) and the screens above |
| `scripts/` | `fetch-ffmpeg.sh`, `build-libheif.sh`, install and uninstall |
| `vendor/xattr/` | That crate with the `libc` fix, via `[patch.crates-io]` |

</details>

<details>
<summary><b>Adding a converter</b></summary>

```rust
struct MyConverter;
impl Converter for MyConverter {
    fn name(&self) -> &'static str { "my-converter" }
    fn edges(&self) -> Vec<Edge> {
        vec![Edge::new(Format::Foo, Format::Png, Cost::lossy(30))]
    }
    fn convert(&self, job: &Job<'_>, ctx: &Context) -> Result<()> {
        ctx.report(0.5);
        ctx.cancel.check()?;
        /* read job.input, write job.output */
        Ok(())
    }
}
// registry.register(Box::new(MyConverter));
```

A new format is one line in the `formats!` table in `uberconv-core/src/format.rs`, and everything already reachable connects to it.

</details>

<details>
<summary><b>The CLI</b></summary>

```sh
uberconv photo.png photo.webp
uberconv *.png --to jpg -q 85 --max-size 1600
uberconv *.png --to webp --out converted/      # everything into one folder
uberconv ~/Photos --to jpg -r --out ~/Small    # a whole tree, mirrored
uberconv talk.mp4 --to mp3 --bitrate 256
uberconv config.yaml config.toml
uberconv report.pdf page.png --page 3          # render page 3
uberconv report.pdf --to png --all-pages       # every page
uberconv cover.png back.png --combine book.pdf
uberconv notes.md notes.docx
uberconv backup.zip backup.tar.gz
uberconv ~/Music --to mp3 --dry-run --json     # what would it do, machine-readably?
uberconv targets yaml                          # what YAML can become, and by which route
```

`--json` prints one object per run (`{"converted":3,"failed":0,"results":[...]}`), `--quiet` prints only failures, `--dry-run` converts nothing, and the exit code is 1 when anything failed — so `for f in *; do uberconv "$f" --to ... || break; done` does the right thing.

</details>

## Status

v0.5.0. **65 tests pass** (engine, every converter, the CLI, and the app's queue, session, search, file, watch and settings logic). Fixtures for EXIF, PDF, Word and archives were made by independent tools (PIL, python-docx, Python's `zipfile`/`tarfile`), and outputs were also checked with poppler, pypdf, python-docx and `ffprobe`. The HEIC test decodes libheif's own sample and checks the pixel size and that the result isn't blank.

Exercised on real hardware (Windows 11): file dialogs opening at the remembered folder, a run from the GUI landing on disk, live light/dark switching, the settings overlay, per-file options, `Ctrl+O` / `Ctrl+Enter` / `Ctrl+,` / `Esc`, and the CLI end to end (`uberconv photo.heic out.png` → 1280×854). A virtual-display pass covered the rest of the queue behaviour: folders, 3,000-file queues, undo, drag-reorder, sorting, cancel, retry, ETA, both themes.

**Still untested**: anything on macOS, and Linux beyond the `vendor/xattr` build fix — only Windows has a binary that has actually been run. Also drag-and-drop from a real file manager, **Show in folder**, the desktop toast, `Ctrl+Z` / `Ctrl+K`, and a 3,000-file queue on real hardware. GPUI 0.2.2 publishes no accessibility tree, so screen readers see nothing from it — that needs an upstream change, not app code. The file pickers use `rfd` rather than GPUI's own, because only `rfd` takes a start folder, which is what makes "remember the last folder" work.

Next: PDF text extraction, xz/bz2 on their own, a plugin system (WASM/dylib), per-format presets, and linked libav* in place of the FFmpeg sidecar if a single binary is wanted.

## Thanks

The mark is a U-turn arrow that starts at a dot — a "u" for uberconv, and *from here to there*. Palette: violet `#8b5cf6` to cyan `#22d3ee` on near-black `#0a0a12`, with a colour per media family (image pink, audio amber, video violet, data green, text sky), shared by the logo and `crates/uberconv-app/src/theme.rs`. Inter is bundled under the SIL OFL so weights and spacing look the same everywhere, and all text meets WCAG AA.

## License

Apache-2.0 — see [LICENSE](LICENSE). Bundled FFmpeg builds keep their own licence (GPL builds are GPL; see `scripts/fetch-ffmpeg.sh`), and the logo in `assets/logo/` is covered by the same Apache-2.0 terms.


## Working with agents

Read this README and [`AGENTS.md`](AGENTS.md) before changing anything: a pre-tool-call hook in the
maintainer's agent workspace refuses every call into this repo until both files have been read that
session. Code lookup on this tree is **CodeGraph first** (`mcp__codegraph__codegraph_explore`), with
Gortex second for impact and edit checks.
