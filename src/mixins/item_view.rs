fn plaques_item_view(s: &ItemStack, value: ItemView) -> ItemView {
    // The stack's custom data, so `minecraft:custom_data` item predicates are checked (`CustomDataPredicate`):
    // the game leaves it unprojected here, which lets every stack pass. An empty compound is no data.
    let mut value = value;
    value.custom_data = Some(horizon_core::nbt::Tag::Compound(s.custom_data().cloned().unwrap_or_default()));
    value
}
