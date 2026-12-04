+++
title = "Customizing apps"
description = "Override the archive executable, app ID, or desktop entry keys."
weight = 50
+++

Overrides are stored in the database and re-applied across updates, rollbacks,
and `--force` reinstalls.

## Choosing the executable

If an archive contains multiple executables and naml selects the wrong one:

```sh
naml set telegram exec Telegram     # by filename (if unique in the archive)
naml set tool exec bin/tool-gui     # by relative path inside the app directory
naml set tool exec                  # clear override and re-run automatic selection
```

If the path doesn't match, naml lists all candidate executables found in the
archive. Updating the executable immediately updates the `~/.local/bin` symlink
and `.desktop` launcher. If a future update removes that path, naml warns and
falls back to automatic selection.

## Changing the ID

```sh
naml set app id telegram
```

See [Names, ids and authors](@/docs/guide/names-and-ids.md#changing-the-id).

## Launchers

naml generates a `.desktop` entry for apps that appear graphical (AppImages,
archives containing a `.desktop` file, or apps with an icon). Manage launchers
with `naml desktop` (alias `naml launcher`):

```sh
naml desktop show <app>                         # print the .desktop file
naml desktop create <app>                       # create a launcher for a CLI/binary app
naml desktop set <app> Name "Telegram Desktop"  # set a key in [Desktop Entry]
naml desktop set <app> Categories "Network;Chat;"
naml desktop set <app> Terminal true
naml desktop set <app> Name                     # clear override for a single key
naml desktop unset <app> Comment                # remove a key
naml desktop edit <app>                         # edit in $VISUAL or $EDITOR
naml desktop reset <app>                        # clear all key overrides
naml desktop remove <app>                       # remove the launcher from the menu
```

`set`, `unset`, and `edit` automatically create a launcher if the app doesn't
have one yet.

Only keys in the `[Desktop Entry]` group (including localized keys like
`Name[de]`) can be modified; `X-Naml-Slug` is reserved. See the
[Desktop Entry Specification](https://specifications.freedesktop.org/desktop-entry-spec/latest/recognized-keys.html)
for standard keys.

naml records key diffs (`Key=value` and `-Key`, shown under `launcher edits` in
`naml info`) rather than storing a static file, and applies them on top of the
upstream `.desktop` entry whenever the launcher is regenerated.
