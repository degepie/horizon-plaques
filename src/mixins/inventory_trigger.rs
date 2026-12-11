fn plaques_inventory_trigger(game: &mut crate::game::Game<'_>) -> ::core::ops::ControlFlow<()> {
    item_ctx::check_inventory(game);
    ::core::ops::ControlFlow::Break(())
}
