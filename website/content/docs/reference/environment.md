+++
title = "Environment variables"
description = "Environment variables recognized by naml."
weight = 20
+++

| Variable | Effect |
|---|---|
| `NAML_SECRET_KEY` | `nsec` signing key; overrides stored `naml login` credentials without writing to disk |
| `VISUAL`, `EDITOR` | Editor for `naml desktop edit` (falls back to `vi`); may include arguments |
| `XDG_DATA_HOME` | Base directory for `naml/` and `applications/` (default `~/.local/share`) |
| `XDG_CONFIG_HOME` | Base directory for `systemd/user/` units (default `~/.config`) |
| `XDG_BIN_HOME` | Directory for command symlinks (default `~/.local/bin`) |
| `COMPLETE` | Used internally by shell completion scripts |
| `SUDO_UID`, `SUDO_USER` | Used by [`naml move`](@/docs/internals/moving.md) to verify file ownership and reject running `move` under `sudo` |

`XDG_*` variables only apply to user-scope installations; `--system` always uses
the [system paths](@/docs/internals/files.md#paths).
