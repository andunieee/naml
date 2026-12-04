+++
title = "How installation works"
description = "Target resolution, format detection, archive extraction, executable scoring, and desktop integration."
weight = 20
+++

```mermaid
flowchart TD
  start(["naml install <target>"]) --> kind{"target type"}
  kind -->|"github.com/owner/repo"| gh["query GitHub release & select asset"]
  kind -->|"http(s):// or file path"| url["direct URL or local file"]
  kind -->|"id, author/id, naddr"| cat["resolve catalog event & verify arch"]
  gh --> already
  url --> already
  cat --> already{"already installed?"}
  already -->|"yes (no #45;#45;force)"| stop(["abort: use naml update"])
  already -->|"no, or #45;#45;force"| dl["download to tmp/ & verify SHA-256"]
  dl --> detect["detect format via magic bytes & check ELF arch"]
  detect --> unpack["stage files & strip single top-level archive dir"]
  unpack --> id["derive ID and slug"]
  id --> pick["select executable"]
  pick --> place["rename staged dir to apps/<slug>/"]
  place --> integ["write launcher, icon, and bin symlink"]
  integ --> save[("commit record to database")]
  integ -.->|"on error"| undo["roll back created files"]
```

## Target resolution

Targets are matched in order:

1. **GitHub repository** (`github.com/<owner>/<repo>`, optionally with
   `/releases/tag/<tag>`). Direct asset URLs (`…/releases/download/…`) fall
   through to URL handling.
2. **URL or local path** (`http(s)://`, `file://`, or an existing filesystem
   path).
3. **Catalog reference** (`naddr`, `<author>/<id>`, or bare `<id>`).

Each app is uniquely identified by its address (`<pubkey>:<id>`,
`github:<owner>/<repo>`, `url:<url>`, or `file:<path>`). With `--force`, the
existing installation is replaced while preserving user overrides.

## Downloading and format detection

Downloads stream into a temporary directory under naml's `tmp/` (on the same
filesystem as `apps/` for atomic renames) while computing the SHA-256 digest.
Catalog apps iterate through mirror URLs until one matches the published hash.
HTTP `ETag` and `Last-Modified` headers are saved for future update checks.

Format is determined from magic bytes:

| Magic bytes | Format |
|---|---|
| `\x7fELF` with `AI` at offset 8 | AppImage |
| Other `\x7fELF` | Static binary |
| `1f 8b` | `tar.gz` |
| `fd 37 7a 58 5a 00` | `tar.xz` |
| `28 b5 2f fd` | `tar.zst` |
| `BZh` | `tar.bz2` |
| `PK\x03\x04` | `zip` |
| `ustar` at offset 257 | `tar` |

ELF files targeting a different CPU architecture are rejected. Archives are
extracted into the staging directory while rejecting path traversal outside the
root; if the archive contains a single top-level directory, its contents are
hoisted one level and the directory name is recorded.

## Deriving the ID and slug

- **Catalog apps:** publisher's `d` tag.
- **GitHub apps:** repository name (unless `--id` is set).
- **URLs and local files** (unless `--id` is set): derived from the archive's
  top-level directory (ignoring generic names like `bin`, `dist`, `release`),
  then the post-redirect or `Content-Disposition` filename, then the URL path
  basename.

Derived names are lowercased and truncated before the first version or
architecture token (`Obsidian-1.5.3-x86_64.AppImage` → `obsidian`,
`helix-25.01-x86_64-linux` → `helix`), defaulting to `app` if empty.

The **slug** (used for on-disk paths) defaults to `--name` if given, otherwise
the ID. Collisions append a short prefix of the publisher's `npub` (for catalog
apps) or `-2`, `-3`, etc.

## Selecting the executable

AppImages and static binaries are stored as `<slug>.AppImage` and `<slug>`. For
archives, naml selects an executable in order:

1. User override from [`naml set <app> exec`](@/docs/guide/customizing.md#choosing-the-executable)
2. Publisher `exec` tag (for catalog apps)
3. Highest-scoring executable file (ELF or `#!` script, excluding `.so`
   libraries):

```mermaid
flowchart LR
  f["candidate executable"] --> a["-1 per directory depth"]
  a --> b["+100 exact name match<br/>+30 substring match"]
  b --> c["+10 inside bin/"]
  c --> d["-20 for .sh, updaters,<br/>uninstallers, crash reporters, sandboxes"]
  d --> e["highest score wins<br/>(ties broken by file size)"]
```

Candidate filenames are matched against the slug, ID, display name, and stripped
archive root directory name.

## Integration and commit

After moving the staged directory to `apps/<slug>/`, naml writes the
[launcher and icon](@/docs/internals/desktop-integration.md), symlinks
`~/.local/bin/<name>` (warning without overwriting if a non-naml file already
exists there), and commits the record to the [database](@/docs/internals/database.md).
Any error during integration removes all files created during the run.
