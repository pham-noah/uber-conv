# AGENTS.md — Uberconv

File converter — Rust engine, GPUI desktop app and CLI, 36 formats. Public repo.

## Before you touch anything

- **Read the project record `F:/work/projects/uberconv.md` and the procedure `F:/work/projects/uberconv/procedure.md` first.** The record gate on this machine
  refuses any read or edit inside a repo until its record has been read this session.
- **Then read this file and [`README.md`](README.md).** The docs gate refuses calls into this repo
  until both are read with `read_file` this session.

## Code intelligence — App tree (`F:/App Projects/*`)

- **CodeGraph first, Gortex second.** Start with
  `mcp__codegraph__codegraph_explore(query=…, projectPath="Uberconv")`; it returns verbatim source,
  callers and covering tests and lifts the shell block for that repo for ~8 minutes — batch reads
  inside that window. Gortex handles impact and edit checks.
- The hook blocks grep/read/patch of source files in this repo until that explore has run; docs,
  config values and asset lists stay plain reads.

## Facts for this repo

- Public repo: nothing half-finished on `main`; work on a branch.
- GPUI windows ignore synthetic key input — prove key handling with the test-support harness.

Verify: `cd "F:/App Projects/Uberconv" && cargo test`.
