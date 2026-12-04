+++
title = "Commands"
description = "CLI command and flag reference."
weight = 10
+++

Usage: `naml [global options] <command> [arguments]`.

`<app>` accepts an app's custom name, slug, ID, or `<author>/<id>`
([details](@/docs/guide/names-and-ids.md#referencing-apps)).

## Global options

| Option | Effect |
|---|---|
| `-y`, `--yes` | Auto-confirm prompts |
| `-q`, `--quiet` | Print errors only |
| `--system`, `--global` | Target [system-wide apps](@/docs/guide/system-wide.md) (elevates via `sudo` / `doas`) |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

## Apps

| Command | Aliases | Description |
|---|---|---|
| `install <target>…` | `i` | [Install](@/docs/guide/installing-apps.md) from the catalog, GitHub, URL, or file |
| `remove <app>…` | `rm`, `uninstall` | Uninstall apps |
| `list` | `ls` | List installed apps |
| `info <app>` | | Show details of an installed or catalog app |
| `run <app> [args…]` | `x` | Execute an installed app |
| `update [app…]` | `up`, `upgrade` | [Update](@/docs/guide/updating.md) all or specified apps |
| `rollback <app>` | `downgrade` | Swap with the previous version |
| `lock <app>` | | Pin an app to its current version |
| `unlock <app>` | | Unpin a locked app |
| `name <app> [name]` | `rename` | Set or clear a custom name |
| `move <app> <system\|user>` | `mv` | [Move an app](@/docs/guide/system-wide.md#moving-apps) between user and system scopes |
| `autoupdate <enable\|disable\|status>` | | Manage the [systemd update timer](@/docs/guide/updating.md#automatic-updates) |

### `install` options

| Option | Description |
|---|---|
| `-n`, `--name <name>` | Custom name and command name |
| `--id <id>` | Override derived ID for URL, file, or GitHub installs |
| `-f`, `--force` | Reinstall if already installed (preserves overrides) |
| `--no-desktop` | Skip creating a `.desktop` launcher |
| `--no-bin` | Skip creating a `~/.local/bin` symlink |

### `update` options

| Option | Description |
|---|---|
| `-c`, `--check` | Check for updates without installing |

## Customization

| Command | Description |
|---|---|
| `set <app> exec [path]` | Set or clear the [archive executable](@/docs/guide/customizing.md#choosing-the-executable) |
| `set <app> id <id>` | Change the ID of a non-catalog app |
| `desktop show <app>` | Print the `.desktop` launcher |
| `desktop create <app>` | Create a launcher for a non-graphical app |
| `desktop set <app> <key> [value]` | Set or clear a key override in `[Desktop Entry]` |
| `desktop unset <app> <key>` | Remove a key from `[Desktop Entry]` |
| `desktop edit <app>` | Edit the launcher in `$VISUAL` or `$EDITOR` |
| `desktop reset <app>` | Clear all launcher key overrides |
| `desktop remove <app>` | Remove the launcher from the menu |

`launcher` is an alias for `desktop`.

## Catalog

| Command | Aliases | Description |
|---|---|---|
| `search [query…]` | `s` | Search the catalog (`-r` / `--recommended` filters to follows) |
| `sync` | | Sync the local catalog from relays |
| `login <key>` | | Configure identity: `nsec1…` or `bunker://…` (signing), `npub1…` or NIP-05 (read-only) |
| `logout` | | Remove stored identity |
| `whoami` | | Print current identity |
| `recommend list` | | List recommended apps |
| `recommend add <app>` | | Add an app to your recommendations |
| `recommend remove <app>` | | Remove an app from your recommendations |
| `recommend publish` | | Publish your recommendation list (`kind: 10284`) |
| `servers list` | | List configured catalog relays |
| `servers add <url>` | | Add a relay |
| `servers remove <url>` | | Remove a user-configured relay |
| `servers publish` | | Publish your relay set (`kind: 30002`, `d=naml`) |
| `publish <url>…` | | [Publish an app announcement](@/docs/guide/publishing.md) (`kind: 32284`) |

### `publish` options

| Option | Description |
|---|---|
| `--file <path>` | Hash this local file instead of downloading the first URL |
| `--id <id>` | App `d` tag (defaults to filename-derived ID) |
| `--name <name>` | Display name |
| `--summary <text>` | One-line summary |
| `--description <text>` | Full description |
| `--app-version <version>` | App version string |
| `--icon <url>` | Icon URL |
| `--web <url>` | Homepage URL |
| `--license <license>` | SPDX license identifier |
| `--format <format>` | `appimage`, `binary`, `tar.gz`, `tar.xz`, `tar.zst`, `tar.bz2`, `tar`, or `zip` (auto-detected) |
| `--exec <path>` | Relative executable path inside an archive |
| `--update <info>` | AppImageUpdate string (auto-detected from AppImages) |
| `--arch <arch>` | Supported architecture, repeatable (auto-detected from ELF) |
| `-t`, `--tag <tag>` | Category or keyword, repeatable |
| `--dry-run` | Print the event JSON without publishing |

## Shell

| Command | Aliases | Description |
|---|---|---|
| `completions <shell>` | `complete` | Print [completions](@/docs/getting-started/installation.md#shell-completions) for `bash`, `zsh`, `fish`, `elvish`, or `powershell` |
