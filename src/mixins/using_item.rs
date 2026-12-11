fn plaques_using_item(game: &mut crate::game::Game<'_>, stack: &ItemStack) -> ::core::ops::ControlFlow<()> {
    item_ctx::trigger_using_item(game, stack);
    ::core::ops::ControlFlow::Break(())
}
