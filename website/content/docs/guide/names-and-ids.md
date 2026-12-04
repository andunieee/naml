+++
title = "Names, ids and authors"
description = "How apps are identified and referenced in commands."
weight = 20
+++

## Identifiers

| Field | Example | Source |
|---|---|---|
| **id** | `helix`, `telegram` | Publisher `d` tag (catalog); repository name (GitHub); archive root directory, filename, or `--id` (URL/local) |
| **author** | `npub1…`, `github.com/helix-editor`, `telegram.org`, `local` | Publisher public key (catalog); `github.com/<owner>` (GitHub); domain without `www.` (URL); `local` (file) |
| **name** | `hx` | Optional custom name set via `--name` or `naml rename` |
| **slug** | `telegram`, `telegram-2` | On-disk identifier: custom name if set, otherwise `id` (with a disambiguating suffix if taken) |

`naml info` displays `<author>/<id>` as the app's `id`:

```text
          name  telegram
            id  telegram.org/telegram
```

## Referencing apps

Commands that take `<app>` accept any of:

1. Custom **name** (`hx`)
2. **Slug**
3. **ID** (`helix`), if unique among installed apps
4. **`<author>/<id>`** (`github.com/helix-editor/helix`)

Shell [completions](@/docs/getting-started/installation.md#shell-completions)
complete names and IDs, falling back to `<author>/<id>` when an ID is ambiguous.

## Renaming

```sh
naml rename telegram tg   # alias: naml name
naml rename tg            # clear custom name and revert to ID
```

Renaming updates the `~/.local/bin` symlink, app directory, and `.desktop`
launcher filename.

## Changing the ID

For non-catalog apps, override the derived ID:

```sh
naml set app id telegram
```

Catalog apps keep their publisher-assigned ID so updates continue to resolve.
