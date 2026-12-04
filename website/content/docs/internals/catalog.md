+++
title = "The catalog protocol"
description = "Nostr event schemas for app announcements, recommendations, and relay sets."
weight = 70
+++

## App announcements (`kind: 32284`)

Each app is an addressable event of kind `32284` (`32284:<pubkey>:<d>`).
Publishing a newer event with the same `d` tag replaces the previous release.

| Tag | Required | Description |
|---|---|---|
| `d` | Yes | App ID (unique per publisher) |
| `url` | Yes (repeatable) | Download URLs (subsequent entries act as mirrors) |
| `x` | Yes | Lowercase hex SHA-256 of the file |
| `name` | | Display name |
| `summary` | | One-line summary |
| `version` | | Version string |
| `icon` | | Icon URL |
| `web` | | Homepage URL |
| `license` | | SPDX license identifier |
| `t` | Repeatable | Categories or keywords |
| `arch` | Repeatable | Target architectures (`x86_64`, `aarch64`, …; omit for arch-independent) |
| `format` | | `appimage`, `binary`, `tar.gz`, `tar.xz`, `tar.zst`, `tar.bz2`, `tar`, or `zip` |
| `exec` | | Relative executable path inside an archive |
| `update` | | AppImageUpdate string for delta updates |
| `size` | | File size in bytes |

`content` holds an optional plain-text description:

```json
{
  "kind": 32284,
  "tags": [
    ["d", "my-app"],
    ["url", "https://github.com/me/app/releases/download/v1.2.0/App-x86_64.AppImage"],
    ["x", "4f1c…e9"],
    ["name", "My App"],
    ["summary", "does things"],
    ["version", "1.2.0"],
    ["arch", "x86_64"],
    ["format", "appimage"],
    ["update", "gh-releases-zsync|me|app|latest|App-*x86_64.AppImage.zsync"],
    ["t", "Utility"]
  ],
  "content": "A longer description."
}
```

## Recommendations (`kind: 10284`)

A replaceable NIP-51 list with one `a` tag per recommended app:

```json
{ "kind": 10284, "tags": [["a", "32284:<pubkey>:my-app"], ["a", "32284:<pubkey>:other"]] }
```

## Relay sets (`kind: 30002`, `d=naml`)

A NIP-51 relay set (`kind: 30002`) with `["d", "naml"]` and one `["relay", "<url>"]`
tag per relay.

## Sync flow

```mermaid
sequenceDiagram
  participant n as naml
  participant r as Nostr relays
  n->>r: kind 3 (follow list for logged-in user)
  r-->>n: followed pubkeys
  n->>r: kinds 10284 & 30002 from followed pubkeys
  r-->>n: recommendations and relay sets
  Note over n: add top 8 relays from follows
  n->>r: kind 32284 (up to 2000 general + specific recommended addresses)
  r-->>n: app announcements
  Note over n: deduplicate by newest event per address,<br/>tally recommendations, replace Listing table
```

Without a configured identity, `sync` only fetches `kind: 32284` events.
`naml update` and qualified `naml install <author>/<id>` queries bypass the
local cache and query relays directly by author and `d` tag.
