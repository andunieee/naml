+++
title = "naml"

[extra]
lead = "Install, update, and integrate portable Linux apps (<b>AppImages</b>, <b>static binaries</b>, and <b>archives</b>) in your home directory or system-wide."
url = "docs/getting-started/introduction/"
url_button = "Get started"
repo_license = "MIT or Apache-2.0 —"

[[extra.list]]
title = "Install from anywhere"
content = "Install from the catalog, a GitHub repository, an <code>https://</code> URL, or a local file. naml picks the release asset matching your CPU."

[[extra.list]]
title = "Delta updates"
content = "Updates AppImages via zsync block deltas, and tracks GitHub releases, plain URLs, and catalog announcements."

[[extra.list]]
title = "Desktop integration"
content = "Extracts desktop entries and icons directly from AppImages without executing them, registers menu launchers, and links binaries into <code>~/.local/bin</code>."

[[extra.list]]
title = "Rollbacks and version locks"
content = "Keeps the previous version on update for instant <code>naml rollback</code>, or pins the current version with <code>naml lock</code>."

[[extra.list]]
title = "Persistent overrides"
content = "Rename apps, select a different executable inside an archive, or edit <code>.desktop</code> keys. Overrides are re-applied across updates."

[[extra.list]]
title = "Decentralized catalog"
content = "Publishers sign release announcements on Nostr; search ranks apps by recommendations from accounts you follow."
+++

```sh
naml install github.com/obsidianmd/obsidian-releases
naml update
```
