# Horizon Plaques

[![Horizon compatibility](https://github.com/degepie/horizon-plaques/actions/workflows/compat.yml/badge.svg)](https://github.com/degepie/horizon-plaques/actions/workflows/compat.yml)
![pinned Horizon](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdegepie%2Fhorizon-plaques%2Fbadges%2Fpinned.json)
![Horizon release](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdegepie%2Fhorizon-plaques%2Fbadges%2Frelease.json)
![Horizon nightly](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdegepie%2Fhorizon-plaques%2Fbadges%2Fnightly.json)

English · [Русский](README.ru.md)

A native mod for [Horizon](https://github.com/horizon-rust/horizon), the Rust Minecraft client: advancement
toasts (task, goal, challenge) are shown as plaques at the top of the screen, with a glow and a sound, in the
style of the Fabric mod *Advancement Plaques*. It also fills in some advancement conditions Horizon doesn't
check yet, so data packs such as BlazeandCave's Advancements Pack grant what they should, and only that.

This is an unofficial mod. It isn't affiliated with Horizon, with the Fabric mod's author or with BACAP.

## What it does

**Plaques.** Task, goal and challenge advancements get a plaque with the advancement's icon and title,
flashing in under a white glow (a burst of rays for a challenge) at the top of the screen and fading out, each
kind with its own sound. Recipe and other toasts stay as they are.

- Settings are read from `config/advancementplaques.toml`, the same file and keys as the Fabric mod.
- Resource packs made for the Fabric mod work: textures `advancementplaques:gui/plaques` and
  `advancementplaques:gui/plaqueeffect`, and sound events `advancementplaques:ui.toast.*`, win over this mod's own.

**Advancement conditions.** Horizon accepts these conditions but treats them as met (so advancements are
granted too easily) or as never met (so they can't be granted). The mod checks them:

- Item predicates on a potion, an armor trim, bundle and container contents, fireworks and `custom_data`
  (with its number types), and components an item has by default (a plain goat horn's instrument), for
  `inventory_changed`, `consume_item`, `using_item`, `player_interacted_with_entity` and the player's equipment.
- A ridden minecart as the player's `vehicle`.
- Loot table tags (`"loot_tables": "#namespace:tag"`) from the world's data packs.
- The `player` condition of `placed_block` and `item_used_on_block`.

Horizon now checks by itself what earlier versions of the mod added: stored enchantments, custom names, dyes,
the player's `movement` and a parrot's `variant`.

With BlazeandCave's Advancements Pack this repairs advancements that are granted for the wrong item, and the loot
and minecart-spear advancements that couldn't be granted.

## Compatibility

Native mods change Horizon's own code, so a build of this mod works only with the exact Horizon build it pins
(`[native] horizon` in `horizon-mod.toml`). Version 0.4.1 is made for the Nightly of 20 December 2026
(`c666da0`). Minecraft 26.3, client side.

The badges above come from [a check](.github/workflows/compat.yml) that runs on every push and once a day. It builds
the mod the way the launcher does for a player (its mixins applied to Horizon's code, the mod compiled against the
prebuilt game) for three Horizon builds: the one it pins, the newest release and the newest Nightly. For a newer
build it re-pins a copy of the mod first, so "compatible" means this version only needs its pin moved, and
"incompatible" names what broke. Each run's summary lists the builds, with the first errors. It checks that the
mod builds; it doesn't play the game. To prepare a build for this the check downloads Minecraft's client jar
and libraries from Mojang's public servers; nothing of them is kept or published.

## Install

Download `hplaques.hmod` from [Releases](../../releases), add it on the launcher's Mods page (or put it in
Horizon's native mods folder, `horizon-native-mods`), and build. The launcher compiles the mod against your
Horizon build on your computer.

## Play it with BACAP (strongly recommended)

The mod is at its best with [BlazeandCave's Advancements Pack](https://modrinth.com/datapack/blazeandcaves-advancements-pack)
(BACAP): about 1,300 more advancements, so a plaque comes up all the time, and much of what the mod checks is
there so BACAP's advancements are granted right. BACAP is a data pack, so it goes into each world, not into the
instance: a world without it has only Minecraft's own advancements.

1. Install Horizon Plaques (above).
2. Add BACAP to a world, in a terminal:

   ```
   horizon-launcher mods install blazeandcaves-advancements-pack --world "My world"
   ```

   `--world` takes the world's name or folder; add `--instance <name>` for an instance other than the selected
   one. Or download the zip from [Modrinth](https://modrinth.com/datapack/blazeandcaves-advancements-pack) and put
   it, still zipped, in the world's `datapacks` folder (`saves/<world>/datapacks/`; Horizon's own instance keeps
   its worlds in `~/.local/share/horizon/saves` on Linux). A new world needs it too: add it once the world exists.
3. For BACAP's titles in your language (Russian included), add its
   [language pack](https://modrinth.com/resourcepack/bacap-language-pack):

   ```
   horizon-launcher mods install bacap-language-pack --everything
   ```

   `--everything` is needed because its newest version is made for Minecraft 26.2; it works with 26.3. If it is
   off, turn it on in Options → Resource Packs.
4. Open the world: the game turns the data pack on as it loads.

BACAP 1.21.1 is made for Minecraft 26.3. A couple of dozen of its advancements still rely on things Horizon
doesn't run yet, so they can't be granted. BACAP isn't part of this repository: it comes from its authors, on
their terms.

## Build

The mod is a flat native mod project (`horizon-mod.toml`, `Cargo.toml`, `src/`, `assets/`). With Horizon's mod
tools: `cargo horizon-mod build` writes `target/horizon-mod/hplaques.hmod` when a signed SDK exists for the
pinned build; `horizon-launcher native-build <folder> --instance <instance>` compiles it into an instance.

## License

[LGPL-3.0-or-later](LICENSE) (with the [GPL-3.0](COPYING) it builds on), the same as Horizon: parts of `src/`
follow Horizon's own code. The plaque textures are original work.
The task sound was made for this mod with GPT-6; the goal sound is "Ability Learn" by Joth, CC0 (see
[CREDITS.txt](CREDITS.txt)).
