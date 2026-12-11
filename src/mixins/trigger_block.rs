fn plaques_placed_block_player(
    game: &mut crate::game::Game<'_>,
    tree: &Tree,
    hits: &[(usize, usize)],
) -> ::core::ops::ControlFlow<()> {
    // `ItemUsedOnLocationTrigger` (placed_block, item_used_on_block) with the criterion's `player` tested too
    // (`SimpleCriterionTrigger.trigger`): the game's `trigger_block` tests `location` only, so BACAP's
    // place_warped_button and riddle_fourth_line (and the riddle lines after them) passed without the
    // advancements they ask for. `trigger_block` (a `#[cfg(test)]` line), its callers (macros) and `trigger`
    // (`impl Fn`) can't be patched, so the hits are filtered where they are awarded: the kept ones go back through
    // `award_criteria_hits`, which this then lets through. One call's hits come from one trigger.
    let block_use = |&(ai, ci): &(usize, usize)| {
        let t = &tree.list[ai].criteria[ci].trigger;
        t == "minecraft:placed_block" || t == "minecraft:item_used_on_block"
    };
    let Some(&(ai, ci)) = hits.iter().find(|hit| block_use(hit)) else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let me = game.player_entity_for(&tree.list[ai].criteria[ci].trigger);
    let kept: Vec<(usize, usize)> = {
        let view = CachedView::new(game);
        let player = adv::Entities { this: Some(&me), origin: me.position, tool: None, block_pos: None };
        hits.iter()
            .copied()
            .filter(|hit| {
                let conditions: &Value = &tree.list[hit.0].criteria[hit.1].conditions;
                !block_use(hit) || adv::conditions(&conditions["player"], &player, &view)
            })
            .collect()
    };
    if kept.len() == hits.len() {
        return ::core::ops::ControlFlow::Continue(());
    }
    game.award_criteria_hits(tree, kept);
    ::core::ops::ControlFlow::Break(())
}
