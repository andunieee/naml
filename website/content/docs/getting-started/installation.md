+++
title = "Installing naml"
description = "Install the naml binary and set up shell completions."
weight = 20
+++

## Prebuilt binaries

Static musl binaries for `x86_64` and `aarch64` are available on the
[releases page](https://github.com/andunieee/naml/releases).

```sh
arch=$(uname -m)
case "$arch" in
  x86_64) target=x86_64-unknown-linux-musl ;;
  aarch64|arm64) target=aarch64-unknown-linux-musl ;;
  *) echo "unsupported architecture: $arch" >&2; exit 1 ;;
esac

mkdir -p ~/.local/bin
curl -fsSL "https://github.com/andunieee/naml/releases/latest/download/naml-$target" \
  -o ~/.local/bin/naml
chmod +x ~/.local/bin/naml
```

Ensure `~/.local/bin` is on your `PATH`, then verify:

```sh
naml --version
```

### System-wide binary

To use [system-wide automatic updates](@/docs/guide/system-wide.md#automatic-updates),
install the binary to a root-owned path:

```sh
sudo install -m 755 ~/.local/bin/naml /usr/local/bin/naml
```

## From source

Requires a Rust toolchain supporting edition 2024:

```sh
git clone https://github.com/andunieee/naml
cd naml
cargo build --release
install -m 755 target/release/naml ~/.local/bin/naml
```

## Shell completions

`naml completions <shell>` generates completions for `bash`, `zsh`, `fish`,
`elvish`, or `powershell`:

```sh
# bash
naml completions bash > ~/.local/share/bash-completion/completions/naml

# zsh (ensure ~/.zfunc is in $fpath)
mkdir -p ~/.zfunc
naml completions zsh > ~/.zfunc/_naml

# fish
naml completions fish > ~/.config/fish/completions/naml.fish
```

Completions invoke `naml` at runtime to complete installed app names and IDs.
Regenerate the script after upgrading `naml`.

## Optional dependencies

| Tool | Used for |
|---|---|
| `update-desktop-database` | Refreshing the desktop menu cache after launcher changes |
| `systemctl` | [Automatic updates](@/docs/guide/updating.md#automatic-updates) via systemd timer |
| `sudo` or `doas` | Elevating privileges for [`--system`](@/docs/guide/system-wide.md) commands |
| `$VISUAL` / `$EDITOR` | [`naml desktop edit`](@/docs/guide/customizing.md#launchers) |
