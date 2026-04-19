# Tuner

A fast fuzzy-finder for [cmux](https://cmux.dev) workspaces and project directories, built in Rust.

Type to fuzzy search, select to switch — matched characters are highlighted so you can see exactly why each result ranked.

## Install

```sh
cargo install --path .
```

Or build and run directly:

```sh
cargo run
```

## Usage

Run `tuner` from inside a cmux terminal:

```sh
tuner
```

Tuner shows your active cmux workspaces alongside discovered project directories. Workspaces appear first, with the current workspace marked. Projects are shown below in gray.

- **Select a workspace** → switches your terminal to that session
- **Select a project** → creates a new cmux workspace, names it after the project, and `cd`s into it

Fuzzy search filters across both lists in real time with matched characters highlighted.

## Keybindings

| Key | Action |
|-----|--------|
| Type | Fuzzy search |
| ↑ / Ctrl+P | Move up |
| ↓ / Ctrl+N | Move down |
| Enter | Select entry |
| Backspace | Delete last character |
| Esc / Ctrl+C | Quit |

## Configuration

Create `~/.config/tuner/config.toml`:

```toml
scan_paths = ["~/projects"]
```

### `scan_paths` (required)

Directories to scan for projects. Tuner searches within each path up to `scan_depth` levels deep, looking for directories that contain a project marker.

### `scan_depth` (optional)

How many directory levels deep to search within each scan path. Default: `3`.

```toml
scan_depth = 4
```

For example, with `scan_paths = ["~/projects"]` and the default depth of 3, a directory like `~/projects/github.com/user/repo` would be discovered if it contains a `.git` folder.

### `project_markers` (optional)

File or directory names that identify a directory as a project root. Default: `[".git", ".jj"]`.

```toml
project_markers = [".git", ".jj", "Cargo.toml", "package.json"]
```

Once a directory matches a marker, Tuner stops descending into it — nested projects are not listed separately.

### Full example

```toml
scan_paths = ["~/projects", "~/work"]
scan_depth = 4
project_markers = [".git", ".jj"]
```

## Shell Integration

Tuner can register a ZLE widget so you can summon it with a single keystroke.

### zsh (recommended)

Add to your `~/.zshrc`:

```zsh
eval "$(tuner init zsh)"
```

This binds **Ctrl+F** to launch tuner as a clean ZLE widget — it takes over the terminal, and your prompt redraws cleanly after you exit.

### Other approaches

If you prefer a simpler binding or use a different shell:

**zsh** (`~/.zshrc`):

```zsh
# Ctrl+T to launch tuner
bindkey -s '^T' 'tuner\n'
```

**bash** (`~/.bashrc`):

```bash
# Ctrl+T to launch tuner
bind '"\C-t": "tuner\n"'
```

This sends the text `tuner` followed by Enter when you press Ctrl+T. It works anywhere you have a shell prompt, including inside cmux.

### Ghostty

Ghostty doesn't have a "run command" keybind action, but you can use `text:` to send keystrokes to the terminal:

```
# ~/.config/ghostty/config
keybind = ctrl+t=text:tuner\n
```

This types `tuner` and presses Enter in the focused terminal. Note: this only works when a shell prompt is active — if a TUI program is running, the keystrokes will be sent to that program instead.

### cmux

cmux does not yet support custom keybindings ([tracking issue](https://github.com/manaflow-ai/cmux/issues/135)). Use the shell keybinding approach above, which works inside cmux terminals.

## Development

```sh
make check    # fmt + clippy + tests (run before committing)
make build    # debug build
make release  # optimized build
make test     # run tests only
make lint     # clippy only
make fmt      # auto-format
```
