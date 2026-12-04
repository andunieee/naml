+++
title = "Troubleshooting"
description = "Solutions for common issues."
weight = 30
+++

## Wrong executable selected from an archive

If naml selects a helper binary (such as an updater) instead of the main
program:

```sh
naml info <app>                  # check "executable"
naml set <app> exec <path>
```

Passing an invalid name lists all candidate executables in the archive.

## App missing from the applications menu

naml only creates launchers for apps that appear graphical. Force one with:

```sh
naml desktop create <app>
naml desktop set <app> Name "App Name"
```

If the `.desktop` file exists in `~/.local/share/applications` but does not
appear in your menu, log out and back in so your desktop environment rescans the
directory.

## "already exists and isn't ours, not linking the command"

A file not managed by naml already exists at `~/.local/bin/<name>`. Rename the
app (`naml rename <app> <new-name>`) or remove the conflicting file and re-run
`naml rename <app> <name>`.

## Generic or unexpected app ID (`app`)

When the URL or filename does not contain a recognizable name, override the ID
and command name:

```sh
naml set app id <real-id>
naml rename app <real-id>
```

On install, pass `--id <id>` to set it directly.

## "is ambiguous, it could be any of"

Multiple installed apps share the same ID. Disambiguate with `<author>/<id>` or
assign a unique name with `naml rename`.

## Search returns no results

Sync the local catalog and check configured relays:

```sh
naml sync
naml servers list
```

## "can't open … (is another naml running?)"

Another `naml` process (such as the background systemd timer) holds the database
lock. Wait for it to finish.
