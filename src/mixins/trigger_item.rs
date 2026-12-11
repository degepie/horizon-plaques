fn plaques_trigger_item(game: &mut crate::game::Game<'_>, name: &str, stack: &ItemStack) -> ::core::ops::ControlFlow<()> {
    item_ctx::trigger_item(game, name, stack);
    ::core::ops::ControlFlow::Break(())
}
