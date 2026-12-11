fn plaques_player_movement(game: &crate::game::Game<'_>, value: EntityView) -> EntityView {
    // `minecraft:movement` on the player (`Entity.getKnownMovement`): the game filled it for mobs only, so it
    // failed on the player (BACAP's hit_and_run, arrow_of_ultimate_obliteration). `ServerPlayer.getKnownMovement`
    // is the vehicle's when the player rides one it doesn't control (a minecart), else its own; the minecart is
    // also the player's `vehicle`, which the game's view leaves out.
    let mut value = value;
    let Some(p) = game.player.as_ref() else { return value };
    // The client's movement this tick (`lastKnownClientMovement`): where the player is from where the tick began.
    // `velocity` is no use here: the local player's walk doesn't go through it (0 while walking).
    let mut per_tick = [
        p.position.x - p.old_position.x,
        p.position.y - p.old_position.y,
        p.position.z - p.old_position.z,
    ];
    if let Some(cart) = game.riding.and_then(|id| game.carts.iter().find(|c| c.id == id)) {
        per_tick = [cart.velocity.x, cart.velocity.y, cart.velocity.z];
        if value.vehicle.is_none() {
            value.vehicle = Some(Box::new(EntityView {
                kind: cart.kind.id().to_owned(),
                position: [cart.position.x, cart.position.y, cart.position.z],
                ..Default::default()
            }));
        }
    }
    value.movement = Some(adv::MovementView { per_tick, fall_distance: p.fall_distance });
    value
}
