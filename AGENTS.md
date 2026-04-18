# Tuner — Agent Guide

## Environment Dependencies

- Tuner must run inside a **cmux terminal**. It reads `CMUX_SOCKET_PATH` and `CMUX_WORKSPACE_ID` from the environment. Without these, workspace switching and current-workspace detection won't work.
- The cmux CLI binary lives at `/Applications/cmux.app/Contents/Resources/bin/cmux` — it's a macOS app bundle, not a Homebrew install. It must be on `$PATH`.
- Config lives at `~/.config/tuner/config.toml`, **not** the platform `dirs::config_dir()` (which is `~/Library/Application Support/` on macOS). This is intentional — we hardcode `~/.config/` for cross-platform consistency.

## Testing

- `cargo test` runs only scanner and config unit tests. There are no UI or cmux integration tests — the TUI requires an interactive terminal and cmux requires a running socket.
- To manually test the TUI, run `cargo run` from inside a cmux workspace with a valid config file.

## Architecture Decisions

- The scanner **stops descending** once it finds a project marker. Nested repos (e.g. a git repo inside another git repo) are intentionally not listed — only the outermost match is returned.
- `Workspace.ref_` and `Workspace.selected` are populated but not yet read. They exist because the cmux `list-workspaces` output provides them and they're needed for planned features (workspace management, dedup). Do not remove them.
- The `nucleo` crate is used at the `Pattern` level directly (not the higher-level `Nucleo` worker). Match indices come from `Pattern::indices()` for highlight rendering — this is separate from `Pattern::score()`. Both must agree on the same `CaseMatching`/`Normalization` settings.

## Build

- Uses Rust edition 2024. Requires rustc 1.85+.
