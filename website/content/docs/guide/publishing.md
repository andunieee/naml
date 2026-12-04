+++
title = "Publishing apps"
description = "Publish app announcements to the catalog via CLI or GitHub Actions."
weight = 80
+++

## CLI

Log in with a signing key (`nsec1…` or `bunker://…`), or set `NAML_SECRET_KEY`
in the environment, and run `naml publish`:

```sh
naml publish https://github.com/me/app/releases/download/v1.2.0/App-x86_64.AppImage \
  --id my-app --summary "does things" --web https://example.com --license MIT
```

naml hashes the file (downloading the first URL, or reading `--file <path>`
locally) and automatically detects:

- **Format** from the file magic bytes
- **Architecture** from the ELF header (AppImages and static binaries)
- **Name, summary, version, categories, and update info** from the embedded
  `.desktop` entry and ELF sections of an AppImage

Explicit flags override detected values. Pass `--dry-run` to print the signed
event JSON without publishing. Publishing again with the same `--id` replaces
the previous announcement on relays.

See [`naml publish` options](@/docs/reference/commands.md#publish-options) for the full
flag list, and [The catalog protocol](@/docs/internals/catalog.md) for the event
schema.

## GitHub Actions

Use `andunieee/naml@v1` in release workflows:

```yaml
- uses: andunieee/naml@v1
  with:
    secret-key: ${{ secrets.NAML_SECRET_KEY }}
    urls: https://github.com/${{ github.repository }}/releases/download/${{ github.ref_name }}/MyApp-x86_64.AppImage
    id: my-app
```

Additional step-by-step guides in the repository:

- [Publishing from GitHub Actions](https://github.com/andunieee/naml/blob/master/docs/publish-from-github-actions.md)
- [Building AppImages for naml](https://github.com/andunieee/naml/blob/master/docs/build-appimages.md)
