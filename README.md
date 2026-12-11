# Horizon Plaques

A native mod for [Horizon](https://github.com/horizon-rust/horizon), the Rust Minecraft client: advancement
toasts (task, goal, challenge) are shown as plaques at the top of the screen, with a glow and a sound, in the
style of the Fabric mod *Advancement Plaques*. It also fills in some advancement conditions Horizon doesn't
check yet, so data packs such as BlazeandCave's Advancements Pack grant what they should, and only that.

This is an unofficial mod. It isn't affiliated with Horizon, with the Fabric mod's author or with BACAP.

## What it does

**Plaques.** Task, goal and challenge advancements get a plaque with the advancement's icon and title,
fading in and out at the top of the screen. Recipe and other toasts stay as they are.

- Settings are read from `config/advancementplaques.toml`, the same file and keys as the Fabric mod.
- Resource packs made for the Fabric mod work: textures `advancementplaques:gui/plaques` and
  `advancementplaques:gui/plaqueeffect`, and sound events `advancementplaques:ui.toast.*`, win over this mod's own.

**Advancement conditions.** Horizon accepts these conditions but treats them as met (so advancements are
granted too easily) or as never met (so they can't be granted). The mod checks them:

- Item predicates over the whole stack: components such as stored enchantments, custom name, dye, armor trim,
  bundle and container contents, fireworks, instruments, suspicious stew effects, `custom_data`, and so on,
  for `inventory_changed`, `consume_item`, `using_item`, `player_interacted_with_entity` and the player's
  equipment.
- The player's `movement` (speed while walking, flying or riding), and a ridden minecart as the player's `vehicle`.
- Loot table tags (`"loot_tables": "#namespace:tag"`) from the world's data packs.
- The `player` condition of `placed_block` and `item_used_on_block`.
- A parrot's `variant`.

With BlazeandCave's Advancements Pack this repairs about 50 advancements that were granted for any item, and
the loot, minecart-spear and elytra-spear advancements that couldn't be granted.

## Compatibility

Native mods change Horizon's own code, so a build of this mod works only with the exact Horizon build it pins
(`[native] horizon` in `horizon-mod.toml`). Version 0.3.0 is made for the Nightly of 6 December 2026
(`11cd443`). Minecraft 26.3, client side.

## Install

Download `hplaques.hmod` from [Releases](../../releases), add it on the launcher's Mods page (or put it in
Horizon's native mods folder, `horizon-native-mods`), and build. The launcher compiles the mod against your
Horizon build on your computer.

## Build

The mod is a flat native mod project (`horizon-mod.toml`, `Cargo.toml`, `src/`, `assets/`). With Horizon's mod
tools: `cargo horizon-mod build` writes `target/horizon-mod/hplaques.hmod` when a signed SDK exists for the
pinned build; `horizon-launcher native-build <folder> --instance <instance>` compiles it into an instance.

## License

[LGPL-3.0-or-later](LICENSE) (with the [GPL-3.0](COPYING) it builds on), the same as Horizon: parts of `src/`
follow Horizon's own code. The plaque textures are original work.
The sound is "Ability Learn" by Joth, CC0 (see [CREDITS.txt](CREDITS.txt)).
