+++
title = "System-wide apps"
description = "Manage system-wide installations with --system and move apps between user and system scopes."
weight = 60
+++

Pass `--system` (alias `--global`) to any command to manage system-wide apps
instead of per-user apps:

```sh
naml --system install https://telegram.org/dl/desktop/linux
naml --system list
naml --system update
naml --system desktop set telegram Categories "Network;Chat;"
```

System-wide apps are stored in `/opt/naml` with state in `/var/lib/naml/naml.redb`,
binaries linked in `/usr/local/bin`, and launchers in
`/usr/local/share/applications`. See [Files and directories](@/docs/internals/files.md)
for the full layout.

## Privileges and precedence

When invoked without root privileges, `naml --system` re-executes itself via
`sudo` (or `doas`). Installed files are written world-readable regardless of
root's `umask`. `naml --system run <app>` is the exception: it executes the
command in `/usr/local/bin` as your current user.

If the same app is installed in both scopes, the user installation takes
precedence when `~/.local/bin` precedes `/usr/local/bin` on `PATH` and via
standard XDG `.desktop` lookup order.

## Moving apps

Move an installed app between user and system scopes while preserving its name,
rollback version, lock state, and overrides:

```sh
naml move telegram system   # alias: naml mv
naml move telegram user
```

Run `naml move` as your normal user, not under `sudo`—it elevates privileges
only for the system side so no root-owned files are written to your home
directory. See [Moving apps](@/docs/internals/moving.md) for details.

## Automatic updates

To enable a system timer in `/etc/systemd/system/`, the `naml` binary and all of
its parent directories must be owned by root:

```sh
sudo install -m 755 ~/.local/bin/naml /usr/local/bin/naml
/usr/local/bin/naml --system autoupdate enable
```

## Limitations

- Shell completions only complete user-installed apps because
  `/var/lib/naml/naml.redb` is locked by root.
- `naml list` only lists the active scope (`user` by default, or `system` with
  `--system`).
