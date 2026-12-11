fn plaques_in_tag_loot(registry: &str, tag: &str, id: &str) -> ::core::ops::ControlFlow<bool> {
    // `#tag`s of the loot_table registry from the world's packs (`loot_tags::TAGS`); the game answered false.
    if registry != "loot_table" {
        return ::core::ops::ControlFlow::Continue(());
    }
    let tags = loot_tags::TAGS.lock().unwrap_or_else(|e| e.into_inner());
    ::core::ops::ControlFlow::Break(
        tags.as_ref().and_then(|t| t.get(tag)).is_some_and(|t| t.contains(id)),
    )
}
