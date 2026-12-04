+++
title = "Quick start"
description = "Install, rename, inspect, update, and remove an app."
weight = 30
+++

## Install an app

Pass a GitHub repository URL to `naml install`:

```sh
naml install https://github.com/obsidianmd/obsidian-releases
```

naml queries the latest release, selects the matching Linux asset (preferring
AppImages, then archives, then bare binaries for your CPU), downloads it, and
sets up its menu launcher and `~/.local/bin` symlink:

```text
:: Obsidian-1.8.9.AppImage from obsidianmd/obsidian-releases v1.8.9
✓ installed obsidian-releases 1.8.9 (run it with `obsidian-releases`)
```

## Rename

By default, a GitHub install uses the repository name as its ID. Assign a
shorter name:

```sh
naml rename obsidian-releases obsidian
obsidian
```

## Inspect

```sh
naml list
naml info obsidian
```

`info` shows the app's paths, executable, launcher, symlink, and update source.

## Update and roll back

```sh
naml update --check   # check for available updates
naml update           # apply updates
```

To revert an update and pin the previous version:

```sh
naml rollback obsidian
naml lock obsidian
```

## Remove

```sh
naml remove obsidian
```

Removes the app directory, previous version, launcher, icon, and `~/.local/bin`
symlink.
