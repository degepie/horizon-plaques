fn plaques_item_entity(
    game: &mut crate::game::Game<'_>,
    name: &str,
    stack: &ItemStack,
    target: &EntityView,
) -> ::core::ops::ControlFlow<()> {
    item_ctx::trigger_item_entity(game, name, stack, target);
    ::core::ops::ControlFlow::Break(())
}
