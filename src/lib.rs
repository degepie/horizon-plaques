// The plaques and the advancement fixes live in [[native.*]] rows (horizon-mod.toml); the mod uses no hook.
use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
