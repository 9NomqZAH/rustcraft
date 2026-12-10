# RustCraft

A Minecraft launcher fork, built on [Horizon](https://gitlab.com/horizon-rust/horizon)
(LGPL-3.0). RustCraft launches Horizon game builds: it signs in with a Microsoft account,
prepares versions, manages instances, mods, servers and worlds, and starts the game.

> **Attribution:** RustCraft is a fork of Horizon. The base code is copyright its
> contributors and licensed under the GNU Lesser General Public License v3.0 — see
> [LICENSE](LICENSE) and [NOTICE](NOTICE). RustCraft's own changes are licensed the same
> way. RustCraft is not affiliated with Mojang, Microsoft, or the Horizon project.

## Design references

Mockups the launcher UI is being aligned to:

![Settings](design/settings.png)

![Mods](design/mods.png)

![Main menu](design/menu.png)

## Status

Early fork. The launcher UI has been rebranded (name, icons, colours, fonts) and flattened
to a minimal dark theme. Still wired to Horizon's signed distribution for game builds;
RustCraft has no release channel, telemetry, cosmetics service, shop or official server of
its own yet — self-update is disabled so a build never replaces itself.

## Building the launcher

The launcher is its own Cargo workspace in `launcher/`:

```sh
cd launcher
cargo build --bin rustcraft
```

On Windows without MSVC build tools, the GNU toolchain works:

```sh
RUSTFLAGS="-Zthreads=8 -Zunstable-options -C linker-flavor=ld.lld -C linker=rust-lld -C link-self-contained=yes" \
  cargo +stable-x86_64-pc-windows-gnu build --bin rustcraft
```

## Layout

- `launcher/` — the launcher (GPUI UI, its own Cargo workspace)
- `crates/` — shared Horizon crates the launcher links (`horizon-theme`, `horizon-addresses`, …)
- `docs/` — upstream Horizon documentation (describes the game, kept for reference)

## Legal

- Code: LGPL-3.0-or-later ([LICENSE](LICENSE), [LICENSES/](LICENSES))
- Fonts bundled under SIL OFL 1.1 (`crates/horizon-theme/fonts/`, licenses alongside)
- Never commit Mojang files (game jars, assets, `.local/`)
