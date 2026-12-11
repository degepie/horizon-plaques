fn plaques_frame(game: &mut crate::game::Game<'_>, batch: &mut HudBatch, hidden: bool) {
    plaques::frame(game, batch, hidden);
}
