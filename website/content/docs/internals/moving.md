+++
title = "Moving apps"
description = "How naml move transfers apps between user and system scopes."
weight = 80
+++

Each scope's database is opened only by its owner. `naml move` runs as the
calling user and invokes `naml --system` via `sudo` (or `doas`) to exchange the
app's record as JSON over stdio.

## User to system

```mermaid
sequenceDiagram
  participant u as naml (user)
  participant r as naml --system (root)
  u->>u: read app record from user DB
  u->>r: __receive (JSON record and paths on stdin)
  r->>r: verify source files are owned by calling user
  r->>r: copy app & previous version to /opt/naml (world-readable)
  r->>r: create system launcher, icon, and symlink; save to system DB
  r-->>u: exit 0
  u->>u: remove user copy
```

## System to user

```mermaid
sequenceDiagram
  participant u as naml (user)
  participant r as naml --system (root)
  u->>r: __send <app>
  r-->>u: JSON record and paths on stdout
  u->>u: copy files from /opt/naml
  u->>u: create user launcher, icon, and symlink; save to user DB
  u->>r: --system remove <app>
  r->>r: remove system copy
```

## Guarantees

- All metadata, overrides, lock state, and the rollback version in `previous/`
  are preserved.
- If the receiving side fails, the source installation is left untouched.
- `__receive` verifies that source directories are owned by `$SUDO_UID` before
  copying them into world-readable `/opt/naml`.
- `naml move` refuses to run directly under `sudo` so the user scope always
  resolves to the unprivileged caller's home directory.
