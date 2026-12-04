+++
title = "Introduction"
description = "What naml is and what it does."
weight = 10
+++

naml installs and manages portable Linux applications—AppImages, static
binaries, and tar/zip archives—under `~/.local/share/naml` (or system-wide
with `--system`).

- **Install** from the [catalog](@/docs/guide/catalog.md), a GitHub repository,
  an `https://` URL, or a local file. naml detects the format from the file
  header, selects the release asset for your architecture, and extracts
  archives.
- **Integrate** into the desktop: extracts the `.desktop` entry and icon from
  AppImages without executing them, registers the launcher in
  `~/.local/share/applications`, and symlinks the binary into `~/.local/bin`.
- **Update** via embedded AppImageUpdate metadata (using `zsync` block deltas),
  catalog announcements, GitHub releases, or HTTP `ETag`/`Last-Modified`
  headers.
- **Roll back and lock** versions with [`naml rollback`](@/docs/guide/updating.md)
  and [`naml lock`](@/docs/guide/managing-apps.md#locking).
- **Persist overrides**—custom app names, archive executable selection, and
  `.desktop` key edits—across updates and reinstalls.

## Example

```sh
# Install the matching release asset from a GitHub repository
naml install https://github.com/obsidianmd/obsidian-releases

# Install from a direct URL with a custom name
naml install https://telegram.org/dl/desktop/linux --name telegram

# Search and install from the catalog
naml search editor
naml install helix

# List and update installed apps
naml list
naml update
```
