+++
title = "The catalog"
description = "Search apps, manage Nostr identity and recommendations, and configure relays."
weight = 70
+++

The catalog is built on Nostr: publishers sign app announcements, and search
ranks results using recommendations from accounts you follow.

## Searching and syncing

```sh
naml search editor        # alias: naml s
naml search -r            # filter to apps recommended by accounts you follow
naml info helix           # inspect a catalog announcement
naml sync                 # refresh the local catalog cache
```

Search ranks matches across `id`, `name`, `tags`, `summary`, and `description`,
weighted by how many of your follows recommend the app (`★3`). Ambiguous IDs are
displayed as `<npub>/<id>`.

`naml sync` fetches app announcements and follow recommendations from relays. It
runs automatically before `search` or bare-ID `install` when the local cache is
older than 24 hours. See [The catalog protocol](@/docs/internals/catalog.md) for
event kinds.

## Identity

An identity is optional for installing apps, but required to weight search by
your follow list or publish events:

```sh
naml login npub1…                 # read-only: load follows for recommendations
naml login you@example.com        # read-only via NIP-05
naml login bunker://…             # NIP-46 remote signer (can publish)
naml login nsec1…                 # secret key, stored unencrypted in naml.redb (can publish)
naml whoami
naml logout
```

## Recommendations

Installed catalog apps are included in your local recommendation list
automatically. Modify and publish the list with:

```sh
naml recommend list
naml recommend add <app>       # include an app (installed or not)
naml recommend remove <app>    # exclude an app (even if installed)
naml recommend publish         # publish kind 10284 list to relays
```

`publish` merges existing remote entries so recommendations published from other
machines are preserved unless explicitly removed locally.

## Relays

naml queries `wss://relay.damus.io`, `wss://nos.lol`, `wss://relay.primal.net`,
and `wss://nostr.mom` by default, plus the top 8 relays advertised by accounts
you follow. Manage custom relays with:

```sh
naml servers list
naml servers add wss://relay.example.com
naml servers remove wss://relay.example.com
naml servers publish     # publish your relay set (kind 30002, d=naml)
```
