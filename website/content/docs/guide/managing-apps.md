+++
title = "Managing apps"
description = "List, inspect, run, lock, and remove installed apps."
weight = 30
+++

## Listing

```sh
naml list    # alias: naml ls
```

Prints each installed app's name, display name, version, format, source, and
status flags (`locked`, `rollback available`).

## Inspecting

```sh
naml info <app>
```

For an installed app, `info` prints its name, `<author>/<id>`, version, format,
size, SHA-256, source URL, executable path, launcher path and overrides,
`~/.local/bin` symlink, AppImageUpdate string, timestamps, lock status, and
rollback version.

If `<app>` is not installed, `info` queries the catalog and prints the
announcement metadata (publisher, version, URLs, SHA-256, homepage, license,
architectures, tags, recommendation count, and description).

## Running

Installed apps are linked into `~/.local/bin`, or can be invoked through naml:

```sh
naml run <app> [args…]    # alias: naml x
naml run helix --health
```

`naml run` `exec`s the target binary directly.

## Removing

```sh
naml remove <app>…    # aliases: naml rm, naml uninstall
```

Prompts for confirmation (pass `-y` to skip) and deletes the app directory,
previous version, launcher, icon, and `~/.local/bin` symlink. Files in
`~/.local/bin` that do not symlink into naml's directories are left untouched.

## Locking

```sh
naml lock <app>
naml unlock <app>
```

Locked apps are skipped by `naml update`, including background timer runs.

## Non-interactive flags

Pass `-y` / `--yes` to auto-confirm prompts, and `-q` / `--quiet` to suppress
non-error output.
