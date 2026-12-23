# ADR 0007 — ZIP <-> TAR <-> TAR.GZ <-> 7z, repacked as a stream

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-formats/src/archive.rs`

ZIP <-> TAR <-> TAR.GZ <-> 7z, repacked as a stream.

Entries are copied straight from one archive into the other without
extracting to disk. Files, directories and symlinks are kept, with their
permissions and modification times. Anything that could escape the
extraction directory later (absolute paths, `..`) is rejected up front.
