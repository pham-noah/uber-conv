# ADR 0021 — Native file dialogs via rfd on a thread

- Status: accepted
- Date: 2026-12-19 (recorded; the decision predates it)
- Moved from: `crates/uberconv-app/src/dialogs.rs`

Native file dialogs via `rfd`, because GPUI's own `prompt_for_paths` cannot be
given a starting folder. Dialogs block, so each runs on a thread and the caller
awaits a channel.
