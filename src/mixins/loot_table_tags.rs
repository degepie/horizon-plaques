fn plaques_loot_table_tags(game: &mut Game<'_>, stack: &functions::PackStack, root: &std::path::Path) {
    // The world's loot table tags, with the overlay `stage_world_tables` builds at 7ec3f5b (its result can't be
    // patched: it returns through `?`), for `in_tag`'s loot_table registry (`loot_tags::TAGS`).
    let mut contributed = Vec::new();
    game.native_data_pack_files(&mut contributed);
    let files = functions::overlay_files(stack, contributed);
    let filters = functions::pack_filters(stack);
    let tags = horizon_mod_package::enabled::EnabledMods::read(root)
        .map_err(|e| e.to_string())
        .and_then(|inventory| game.registered_load_conditions(&inventory, stack).map_err(|e| e.to_string()))
        .and_then(|conditions| {
            let overlay = horizon_world::loot::PackOverlay { conditions: &conditions, files: &files, hidden: &filters };
            horizon_client::items::load_tags(root, "loot_table", &overlay).map_err(|e| e.to_string())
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
