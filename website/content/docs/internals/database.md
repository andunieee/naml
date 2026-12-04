+++
title = "The database"
description = "Database schema, migrations, and CLI inspection."
weight = 60
+++

naml stores its state in a single `redb` file managed by `orangedb`.

## Tables

```mermaid
erDiagram
  App {
    string slug PK
    string petname UK "custom name"
    string address UK "pubkey:d, github:o/r, url:u, file:p"
    string d "app id"
    string exec "selected executable"
    string exec_override "manual executable override"
    list desktop_overrides "launcher key edits"
  }
  Listing {
    string address PK "pubkey:d"
    string event "signed event JSON"
    list recommended_by "recommender pubkeys"
  }
  Recommendation {
    string address PK
    bool include
  }
  UserRelay {
    string url PK
  }
  Setting {
    string key PK
    string value
  }
```

- **`App`:** one row per installed app, including source metadata (`pubkey`,
  `name`, `summary`, `version`, `format`, `source_url`, `sha256`, `size`,
  `event`, `event_created_at`, `http_validator`, `update_info`), paths (`root`,
  `icon_url`, `icon_file`, `desktop_file`, `bin_link`), flags (`desktop_wanted`,
  `integrate`, `locked`), rollback state (`previous_sha256`, `previous_version`,
  `previous_exec`), and timestamps (`installed_at`, `updated_at`).
- **`Listing`:** local catalog cache holding the latest announcement JSON per
  `pubkey:d` and the followed accounts that recommend it. Replaced atomically on
  `naml sync`.
- **`Recommendation`, `UserRelay`, `Setting`:** local recommendation overrides,
  user-configured relays, identity keys (`pubkey`, `secret`, `bunker`), and the
  last sync timestamp.

## Migrations and inspection

`orangedb` embeds a compile-time schema fingerprint for each table and
automatically migrates changed tables in a single transaction when a newer
`naml` binary opens an older database.

Because the database embeds its own schema, you can inspect it directly when
`naml` is not running:

```sh
cargo install orangedb-cli
orangedb ~/.local/share/naml/naml.redb            # list tables and row counts
orangedb ~/.local/share/naml/naml.redb dump App   # dump installed apps
orangedb ~/.local/share/naml/naml.redb history    # view schema migration history
```
