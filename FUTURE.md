# Future Ideas

Potential improvements and directions for Tuner.

## Async / Tokio Upgrade

The current filesystem scanning is synchronous. This is fine for typical setups, but could become a bottleneck with many `scan_paths` entries or slow/network-mounted filesystems.

When that becomes a problem, the scanning logic should be ported to `tokio` with async directory traversal (e.g. `tokio::fs` or `tokio-walkdir`). This would allow scanning multiple paths concurrently without blocking the UI thread.

## Workspace–Project Matching and Deduplication

It would be useful to deduplicate entries when a workspace's working directory matches a discovered project — showing them as a single merged entry rather than two separate lines.

This is currently blocked: querying a workspace's current directory requires calling the cmux CLI (`cmux sidebar-state`), which takes ~400ms per call. At that latency, fetching CWD for every workspace on startup is not viable.

Defer until cmux exposes workspace state via a socket or IPC method that can be queried cheaply.

## Preview Pane

Show contextual info for the selected entry in a side or bottom panel:

- **Workspace entries**: current working directory, active pane title
- **Project entries**: git branch, dirty status, last commit message

## Workspace Management

Allow managing cmux workspaces from within Tuner:

- Delete a workspace (with confirmation)
- Rename a workspace
- Possibly: kill all panes, send a command to a workspace

## Recent Projects

Track recently-selected projects and surface them at the top of the list. Would require a small local state file (e.g. `~/.local/share/tuner/recents`).

## Configurable Scan Depth and Project Markers

Currently scans two levels deep and looks for `.git` or `.jj`. These should be configurable:

```toml
scan_depth = 3
project_markers = [".git", ".jj", "Cargo.toml", "package.json"]
```

## Background Scanning

For large project trees, scanning on startup adds latency. A background scanning approach would:

1. Show results from a cached index immediately
2. Refresh the index in the background
3. Update the UI when new results arrive

Could use a simple file-based cache with a TTL, invalidated when `scan_paths` directories change (via filesystem events or mtime checks).
