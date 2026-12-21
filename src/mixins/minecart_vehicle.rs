fn plaques_minecart_vehicle(game: &crate::game::Game<'_>, value: EntityView) -> EntityView {
    // The minecart the player rides as its `vehicle` (BACAP's hit_and_run): the game's view looks for mobs and boats.
    let mut value = value;
    if value.vehicle.is_none()
        && let Some(cart) = game.riding.and_then(|id| game.carts.iter().find(|c| c.id == id))
    {
        value.vehicle = Some(Box::new(EntityView {
            kind: cart.kind.id().to_owned(),
            position: [cart.position.x, cart.position.y, cart.position.z],
            ..Default::default()
        }));
    }
    value
}
