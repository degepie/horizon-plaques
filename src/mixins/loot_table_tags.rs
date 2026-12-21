fn plaques_loot_table_tags(game: &mut Game<'_>, stack: &functions::PackStack, root: &std::path::Path) {
    // The world's loot table tags, with the overlay `stage_world_tables` builds (its result can't be
    // patched: it returns through `?`), for `in_tag`'s loot_table registry (`loot_tags::TAGS`).
    let mut contributed = Vec::new();
    game.native_data_pack_files(&mut contributed);
    let tags = build_pack_overlay(&game.mods, stack, root, contributed)
        .map_err(|e| e.to_string())
        .and_then(|data| {
            horizon_client::items::load_tags(root, "loot_table", &data.as_overlay()).map_err(|e| e.to_string())
        });
    let tags = match tags {
        Ok(tags) => Some(tags),
        Err(e) => {
            log::warn!("hplaques: the world's loot_table tags are not applied: {e}");
            None
        }
    };
    *crate::game::advancements::loot_tags::TAGS.lock().unwrap_or_else(|e| e.into_inner()) = tags;
}
