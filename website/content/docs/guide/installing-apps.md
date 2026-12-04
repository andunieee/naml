+++
title = "Installing apps"
description = "Install from the catalog, GitHub releases, URLs, or local files."
weight = 10
+++

`naml install` (alias `naml i`) accepts one or more targets: a catalog reference,
a GitHub repository, an `http(s)://` URL, or a local file.

## From the catalog

Install [catalog](@/docs/guide/catalog.md) apps by their ID (the publisher's `d`
tag):

```sh
naml install helix
```

If multiple publishers share that ID, specify `<author>/<id>` using an `npub`,
`nprofile`, hex public key, or NIP-05 address, or pass an `naddr`:

```sh
naml install npub1…/helix
naml install alice@example.com/helix
naml install naddr1…
```

Bare IDs resolve against the local catalog (automatically synced if older than
24 hours). Qualified `<author>/<id>` references are fetched directly from
relays. Catalog downloads are verified against their published SHA-256 and
architecture list.

## From a GitHub repository

```sh
naml install https://github.com/owner/repo
naml install github.com/owner/repo
naml install https://github.com/owner/repo/releases/tag/v2.1.0
```

naml fetches the latest stable release (falling back to the latest prerelease if
no stable release exists, or using the pinned tag) and selects an asset:

1. **Format preference:** AppImages first, then archives (`.tar.*`, `.zip`),
   then bare executables with `linux` in the filename.
2. **Architecture match:** assets matching your CPU (`x86_64`/`amd64`/`x64` or
   `aarch64`/`arm64`) are preferred over arch-neutral names; assets naming other
   CPUs or OSes are excluded.
3. **Source exclusion:** archives naming neither `linux` nor a CPU architecture
   are skipped.

If multiple assets tie and stdin is a terminal, naml prompts you to choose.
Subsequent updates match the chosen asset's filename pattern. Direct asset URLs
(`…/releases/download/<tag>/<file>`) are treated as plain URLs instead.

## From a URL

```sh
naml install https://telegram.org/dl/desktop/linux
```

naml follows redirects and detects the format from the file's magic bytes, not
the URL extension. Updates use embedded AppImageUpdate metadata when present, or
track the URL's `ETag` and `Last-Modified` headers.

## From a local file

```sh
naml install ./MyApp-x86_64.AppImage
naml install ~/Downloads/tool.tar.gz
naml install file:///opt/builds/tool
```

The file is copied into naml's app directory.

## Supported formats

| Format | Detection | Handling |
|---|---|---|
| AppImage | ELF with `AI` header | Stored as `<slug>.AppImage`; `.desktop` and icon extracted from squashfs |
| Static binary | Other ELF | Stored as `<slug>` |
| `tar.gz`, `tar.xz`, `tar.zst`, `tar.bz2`, `tar`, `zip` | Magic bytes | Extracted (stripping a single top-level directory); main executable selected |

For archives, naml scores candidate executables by name match, `bin/` path,
depth, and file size while penalizing `.sh` wrappers, updaters, uninstallers,
and crash reporters. Override the selection with
[`naml set <app> exec`](@/docs/guide/customizing.md#choosing-the-executable).
See [How installation works](@/docs/internals/installation-process.md) for the
scoring rules.

ELF binaries for a different CPU architecture are rejected.

## Options

| Option | Effect |
|---|---|
| `-n`, `--name <name>` | Set a [custom name](@/docs/guide/names-and-ids.md) and `~/.local/bin` command name (single target only) |
| `--id <id>` | Set the ID for a URL, local file, or GitHub install (single target only) |
| `-f`, `--force` | Reinstall an existing app while preserving [overrides](@/docs/guide/customizing.md) |
| `--no-desktop` | Skip creating a desktop entry |
| `--no-bin` | Skip linking a command in `~/.local/bin` |
| `--system` | Install [system-wide](@/docs/guide/system-wide.md) |
