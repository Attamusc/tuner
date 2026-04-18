# Tuner

A fast fuzzy-finder for cmux workspaces and project directories.

## Usage

Run `tuner` from inside a cmux terminal:

```sh
tuner
```

Tuner will display your active cmux workspaces alongside discovered project directories. Select an entry to switch to that workspace or open a new one in that project.

## Configuration

Create `~/.config/tuner/config.toml` to customize behavior:

```toml
scan_paths = ["~/projects"]
```

### `scan_paths`

A list of directories to scan for projects. Tuner searches within each path up to `scan_depth` levels deep, looking for directories that contain a project marker.

### `scan_depth`

How many directory levels deep to search within each scan path. Default: `3`.

```toml
scan_depth = 4
```

For example, with `scan_paths = ["~/projects"]` and the default depth of 3, a directory like `~/projects/github.com/myuser/myrepo` would be discovered if it contains a `.git` folder.

### `project_markers`

File or directory names that identify a directory as a project root. Default: `[".git", ".jj"]`.

```toml
project_markers = [".git", ".jj", "Cargo.toml", "package.json"]
```

Once a directory matches a marker, Tuner stops descending into it — nested projects are not listed separately.

## Keybindings

| Key | Action |
|-----|--------|
| Type | Fuzzy search |
| ↑ / k | Move up |
| ↓ / j | Move down |
| Enter | Select entry |
| Esc / Ctrl+C | Quit |

## How It Works

Tuner presents two types of entries:

- **Workspaces** — active cmux sessions, listed first. Selecting a workspace switches your terminal to that session.
- **Projects** — directories discovered via `scan_paths`. Selecting a project opens a new cmux workspace rooted at that directory (or switches to an existing workspace for that path if one is already running).

Fuzzy search filters across both workspaces and projects in real time. The query matches against workspace names and project directory paths.
