# ADR 0019 — One spelling for a path, so the same file always compares equal

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/watch.rs`

One spelling for a path, so the same file always compares equal.

Windows treats `C:\\Shots` and `c:/shots` as one folder, but the strings
differ: `Path::join` writes backslashes, while `notify` hands back the folder
exactly as it was watched (often with forward slashes). Lowercase and unify
the separators, or an output is never recognised as one of our own.
