+++
title = "Overview"
description = "High-level architecture of naml."
weight = 10
+++

```mermaid
flowchart LR
  user(["user"]) --> cli["naml CLI"]
  cli --> resolve["resolve target"]
  resolve --> install["install / update"]
  install --> download["download: HTTPS, SHA-256, zsync"]
  install --> unpack["unpack: AppImage, binary, tar, zip"]
  install --> integrate["integrate: launcher, icon, symlink"]
  cli <--> db[("redb database")]
  download <--> web["HTTP servers"]
  download <--> gh["GitHub API"]
  resolve <--> relays["Nostr relays"]
  unpack --> apps[/"apps/ & previous/"/]
  integrate --> desktop[/"applications/, icons/, bin/"/]
```

## Design notes

- **No background daemon:** naml runs on demand or via an optional
  [systemd timer](@/docs/guide/updating.md#automatic-updates). User-scope
  operations never require root.
- **Static AppImage inspection:** naml reads the ELF header to locate the
  embedded squashfs offset and `.upd_info` section, extracting the `.desktop`
  file and `.DirIcon` directly from squashfs without executing the binary
  (falling back to `--appimage-extract` only if squashfs parsing fails).
- **Atomic staging and rollback:** downloads and archive extraction happen in a
  staging directory on the same filesystem (`tmp/`), then swap into `apps/<slug>/`
  and `previous/<slug>/` via atomic `rename` calls.
- **Declarative overrides:** custom names, executable paths, and `.desktop` key
  changes are stored in the [database](@/docs/internals/database.md) and
  re-applied whenever integration files are regenerated.
