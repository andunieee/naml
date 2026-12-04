+++
title = "Files and directories"
description = "Filesystem layout for user and system-wide installations."
weight = 40
+++

```mermaid
flowchart TB
  subgraph data["~/.local/share/naml/"]
    db[("naml.redb")]
    apps["apps/&lt;slug&gt;/"]
    prev["previous/&lt;slug&gt;/"]
    icons["icons/&lt;slug&gt;.png|svg|xpm"]
    launchers["launchers/naml-&lt;author&gt;-&lt;slug&gt;.desktop"]
    tmp["tmp/"]
  end
  bin["~/.local/bin/&lt;name&gt;"] -->|"symlink"| apps
  menu["~/.local/share/applications/<br/>naml-&lt;author&gt;-&lt;slug&gt;.desktop"] -->|"symlink"| launchers
  launchers -.->|"Exec="| apps
  launchers -.->|"Icon="| icons
```

## Paths

| Purpose | User scope | System scope (`--system`) |
|---|---|---|
| [Database](@/docs/internals/database.md) | `~/.local/share/naml/naml.redb` | `/var/lib/naml/naml.redb` |
| Installed apps | `~/.local/share/naml/apps/<slug>/` | `/opt/naml/apps/<slug>/` |
| Previous versions | `~/.local/share/naml/previous/<slug>/` | `/opt/naml/previous/<slug>/` |
| Extracted icons | `~/.local/share/naml/icons/<slug>.<ext>` | `/opt/naml/icons/<slug>.<ext>` |
| Desktop entries | `~/.local/share/naml/launchers/naml-<author>-<slug>.desktop` | `/opt/naml/launchers/naml-<author>-<slug>.desktop` |
| Menu symlinks | `~/.local/share/applications/naml-<author>-<slug>.desktop` | `/usr/local/share/applications/naml-<author>-<slug>.desktop` |
| Command symlinks | `~/.local/bin/<name>` | `/usr/local/bin/<name>` |
| Staging directory | `~/.local/share/naml/tmp/` | `/opt/naml/tmp/` |
| Systemd timer units | `~/.config/systemd/user/naml-update.{service,timer}` | `/etc/systemd/system/naml-update.{service,timer}` |

In user scope, `~/.local/share`, `~/.config`, and `~/.local/bin` respect
`$XDG_DATA_HOME`, `$XDG_CONFIG_HOME`, and `$XDG_BIN_HOME`.

After modifying a launcher, naml runs `update-desktop-database` on the
`applications/` directory (if installed) to refresh `mimeinfo.cache`. When
removing an app, naml only unlinks symlinks in `bin/` and `applications/` that
point into naml's own directories.
