+++
title = "Launchers and icons"
description = "How naml extracts, rewrites, and overrides desktop entries and icons."
weight = 50
+++

```mermaid
flowchart TD
  app(["integrate app"]) --> fmt{"format"}
  fmt -->|"AppImage"| sq["read squashfs:<br/>root .desktop file & .DirIcon"]
  sq -.->|"on failure"| ext["run AppImage with<br/>#45;#45;appimage-extract *.desktop .DirIcon"]
  fmt -->|"archive"| arc["shallowest .desktop file<br/>& referenced icon"]
  fmt -->|"binary"| nothing["no embedded entry"]
  sq --> have{"entry found?"}
  ext --> have
  arc --> have
  nothing --> have
  have -->|"yes"| rewrite["rewrite Exec, TryExec, Icon;<br/>add X-Naml-Slug"]
  have -->|"no"| graphical{"AppImage, has icon,<br/>or desktop create?"}
  graphical -->|"yes"| minimal["generate minimal entry"]
  graphical -->|"no"| none(["skip launcher"])
  rewrite --> edits["apply user overrides"]
  minimal --> edits
  edits --> write["write to launchers/ &<br/>symlink from applications/"]
  write --> refresh["update-desktop-database"]
```

## Rewriting and generation

When an upstream `.desktop` file is present, naml rewrites `Exec=` in every
group (preserving arguments and field codes) to point to the installed
executable, sets `TryExec=` to the executable and `Icon=` to the extracted icon,
and adds `X-Naml-Slug=<slug>` to `[Desktop Entry]`. Missing app metadata
(`Name`, `Comment`, `X-AppImage-Version`) is populated from the entry.

When no `.desktop` file is shipped, naml generates a minimal entry if the app is
an AppImage, has an icon, or was explicitly enabled with `naml desktop create`:

```ini
[Desktop Entry]
Type=Application
Name=<name>
Exec=<executable>
Terminal=false
Categories=Utility;
Comment=<summary>
Icon=<icon>
X-Naml-Slug=<slug>
```

## Icons

Icons are extracted from `.DirIcon` (AppImages) or resolved from the `.desktop`
`Icon=` key in archives (preferring SVG, then the largest PNG, then XPM). If
neither exists and the catalog announcement specifies an `icon` URL, naml
downloads it (up to 4 MiB) and writes `icons/<slug>.{png,svg,xpm}`.

## Filenames and overrides

Launchers are written to `launchers/naml-<author>-<slug>.desktop` (with
non-`[A-Za-z0-9._-]` characters replaced by `-`) and symlinked from
`applications/`.

[User overrides](@/docs/guide/customizing.md#launchers) (`Key=value` or `-Key`
in `[Desktop Entry]`) are applied in order each time the file is generated.
