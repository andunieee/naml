+++
title = "How updates work"
description = "Update resolution order, zsync block delta transfers, atomic version swaps, and rollbacks."
weight = 30
+++

## Checking for updates

For each unlocked app, naml checks for updates based on its install source:

```mermaid
flowchart TD
  app(["installed app"]) --> locked{"locked?"}
  locked -->|"yes"| skip(["skip"])
  locked -->|"no"| nostr{"catalog app?"}
  nostr -->|"yes"| ev{"newer event with<br/>different SHA-256?"}
  ev -->|"yes"| pn(["update from catalog"])
  ev -->|"no"| none(["up to date"])
  ev -->|"event missing"| zs
  nostr -->|"no"| zs{"AppImage with<br/>update info?"}
  zs -->|"yes"| zc{".zsync SHA-1<br/>differs?"}
  zc -->|"yes"| pz(["zsync delta update"])
  zc -->|"no"| none
  zs -->|"no"| gh{"GitHub release?"}
  gh -->|"yes"| rel{"newer release has<br/>matching asset?"}
  rel -->|"yes"| pg(["update from GitHub"])
  rel -->|"no"| none
  gh -->|"no"| url{"direct URL?"}
  url -->|"yes"| val{"ETag / Last-Modified<br/>changed?"}
  val -->|"yes"| pu(["re-download URL"])
  val -->|"no"| none
  url -->|"no (local file)"| none
```

- **Catalog apps** are batched into one relay query per publisher; only events
  with a timestamp at least as recent as the installed event are considered.
- **AppImageUpdate** (`zsync|<url>` or
  `gh-releases-zsync|<owner>|<repo>|<tag>|<pattern>`) resolves a `.zsync`
  control file (`latest`, `latest-pre`, `latest-all`, or a fixed tag) and
  compares its target SHA-1 against the installed binary.
- **GitHub releases** match the installed asset's filename after normalizing
  numeric segments (`App-1.2.0-x86_64.AppImage` matches
  `App-1.3.1-x86_64.AppImage`).
- **Direct URLs** issue an HTTP `HEAD` request; if the server provides neither
  `ETag` nor `Last-Modified`, the file is downloaded and skipped if its SHA-256
  is unchanged.

## zsync delta updates

A `.zsync` file lists block-level rolling and strong checksums for the target
AppImage. naml scans the installed file to reuse matching blocks locally and
fetches only the changed byte ranges over HTTP:

```mermaid
sequenceDiagram
  participant n as naml
  participant s as HTTP server
  n->>s: GET App.AppImage.zsync
  s-->>n: block size, length, SHA-1, block checksums
  n->>n: match existing blocks in installed AppImage
  n->>s: GET App.AppImage (Range: missing blocks)
  s-->>n: missing byte ranges
  n->>n: assemble file & verify SHA-1
```

If a delta transfer fails or (for catalog apps) does not match the published
SHA-256, naml falls back to a full download.

## Applying and rolling back

```mermaid
flowchart LR
  dl["download or<br/>delta-assemble"] --> stage["extract into<br/>tmp/"]
  stage --> exe["select executable"]
  exe --> swap["apps/<slug> → previous/<slug><br/>staged → apps/<slug>"]
  swap --> meta["update metadata"]
  meta --> integ["regenerate launcher,<br/>icon, and symlink"]
  integ --> save[("save to DB")]
```

The new version is staged in `tmp/`, then swapped with `apps/<slug>/` while the
replaced version moves to `previous/<slug>/`. `naml rollback` swaps `apps/<slug>/`
and `previous/<slug>/` (along with their recorded versions, hashes, and
executables) and regenerates the desktop integration.
