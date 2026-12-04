+++
title = "Updating"
description = "Update apps, roll back to previous versions, and configure systemd timers."
weight = 40
+++

## Updating apps

```sh
naml update                # all unlocked apps (aliases: up, upgrade)
naml update helix obsidian # specific apps
naml update --check        # check without installing
```

Each app updates independently; a failure on one does not abort the others.
Custom names, [executable overrides](@/docs/guide/customizing.md#choosing-the-executable)
(if the path still exists in the new archive), and
[launcher edits](@/docs/guide/customizing.md#launchers) are preserved.

## Update mechanisms

| Source | Update check | Download |
|---|---|---|
| Catalog | Newer event with a different SHA-256 | Full download verified against SHA-256, or zsync delta if embedded update info yields the same SHA-256 |
| AppImageUpdate | `.zsync` SHA-1 differs from installed file | Changed blocks via HTTP Range requests (`zsync\|<url>` or `gh-releases-zsync\|<owner>\|<repo>\|<tag>\|<pattern>`) |
| GitHub repository | Newer release has an asset matching the installed filename pattern | Matching release asset |
| Direct URL | `ETag` or `Last-Modified` header changed | Full download (no-op if SHA-256 is unchanged) |

See [How updates work](@/docs/internals/updates.md) for the full resolution
order.

## Rolling back

Updating moves the previous installation to `previous/<slug>/`. Swap it back
with:

```sh
naml rollback <app>    # alias: naml downgrade
naml lock <app>        # optional: prevent re-updating
```

`rollback` swaps the current and previous versions, so running it a second time
restores the newer version.

## Automatic updates

Configure a systemd user timer to run `naml update --yes --quiet` in the
background:

```sh
naml autoupdate enable
naml autoupdate status
naml autoupdate disable
```

`enable` writes `naml-update.service` and `naml-update.timer` to
`~/.config/systemd/user/` (10 minutes after boot and every 12 hours, with
`Persistent=true` and up to 30 minutes of randomized delay). Pass
[`--system`](@/docs/guide/system-wide.md#automatic-updates) to install the timer
in `/etc/systemd/system/`.
