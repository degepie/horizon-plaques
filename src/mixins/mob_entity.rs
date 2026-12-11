fn plaques_mob_entity(m: &horizon_client::mobs::Mob, value: EntityView) -> EntityView {
    // `minecraft:parrot/variant` among the entity's components (`Parrot.get`), as the game reports the other
    // species' variants (BACAP's "Birdkeeper" asks for each). Parrot.Variant ids by index.
    let mut value = value;
    if m.species() == horizon_client::mobs::Species::Parrot {
        let name = ["red_blue", "blue", "green", "yellow_blue", "gray"]
            .get(m.extra.variant as usize)
            .copied()
            .unwrap_or("red_blue");
        value.components.push(("minecraft:parrot/variant".to_owned(), format!("minecraft:{name}")));
    }
    value
}
