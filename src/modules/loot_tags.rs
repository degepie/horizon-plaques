// The world's loot table tags (`data/<ns>/tags/loot_table`), read where the game reads its other pack tags
// (`stage_world_tables`): the game binds entity type, biome, structure and damage type tags only, so a
// `loot_tables: "#ns:tag"` (BACAP's `#blazeandcave:open_loot_chest`) matched nothing.
pub(crate) static TAGS: std::sync::Mutex<Option<std::collections::HashMap<String, std::collections::HashSet<String>>>> =
    std::sync::Mutex::new(None);
