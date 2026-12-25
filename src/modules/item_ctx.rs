// `ItemPredicate` over the whole stack. The game's `advancements::item` checks id, count, damage, enchantments,
// stored enchantments and custom data (a JSON 1 as an int, where vanilla reads a byte); it treats the other partial predicates (a potion, a trim, bundle or container
// contents, fireworks) as met, so such criteria were granted for any stack.
// `advancements::item` lives in horizon-client-lib, which a mod can't patch; so the triggers that test items use the
// full predicate here instead: `inventory_changed`, `consume_item`, `using_item` and `player_interacted_with_entity`.
use super::*;
use horizon_core::nbt::{Compound, JavaString, Tag};
use std::collections::BTreeMap;
use adv::{World, id_matches, potions, range_i};

/// Every item's default components (`ItemData::component_defaults`).
type Defaults = Arc<std::collections::HashMap<String, Compound>>;

/// The data components of a stack: its patch over the item's defaults.
pub struct Comps {
    id: String,
    patch: Compound,
    defaults: Defaults,
}

impl Comps {
    fn of(s: &ItemStack, defaults: &Defaults) -> Comps {
        let patch = match horizon_items::item_data::components_tag(s.damage, s.data()) {
            Some(Tag::Compound(c)) => c,
            _ => Compound::new(),
        };
        Comps { id: s.item.to_string(), patch, defaults: defaults.clone() }
    }

    /// `DataComponentGetter.get`: the patch's value, else the item's default (none for a removed one).
    fn get(&self, key: &str) -> Option<Tag> {
        if let Some(t) = self.patch.get(&JavaString::from(key)) {
            return Some(t.clone());
        }
        if self.patch.contains_key(&JavaString::from(format!("!{key}").as_str())) {
            return None;
        }
        self.defaults.get(&self.id)?.get(&JavaString::from(key)).cloned()
    }
}

/// The full `ItemPredicate` for a stack.
fn stack(v: &Value, s: &ItemStack, defaults: &Defaults, w: &dyn World) -> bool {
    item(v, &item_view(s, defaults), &Comps::of(s, defaults), w)
}

/// `InventoryChangeTrigger.TriggerInstance.matches`: one predicate is tested on the stack of a changed slot, several
/// on the whole inventory, each met by some stack.
fn items_held(items: &Value, stacks: &[(usize, ItemView, Comps)], changed: &[usize], w: &dyn World) -> bool {
    items.as_array().is_none_or(|list| {
        let changed_only = list.len() == 1;
        list.iter().all(|p| {
            stacks.iter().any(|(slot, v, c)| (!changed_only || changed.contains(slot)) && item(p, v, c, w))
        })
    })
}

/// The item predicates on the player's equipment in a criterion's `player` (an entity predicate, or the
/// `entity_properties` conditions of a `ContextAwarePredicate` on `this`), outside any `inverted`/`any_of`: what
/// must hold for the criterion to pass.
fn equipment_wanted<'a>(player: &'a Value, out: &mut Vec<(&'a str, &'a Value)>) {
    let predicate = |p: &'a Value, out: &mut Vec<(&'a str, &'a Value)>| {
        if let Some(eq) = p["equipment"].as_object() {
            out.extend(eq.iter().map(|(k, v)| (k.as_str(), v)));
        }
    };
    // A loot condition (`condition`, or `type` naming a condition, as BACAP writes it), else an entity predicate
    // itself (whose own `type` is an entity type).
    const CONDITIONS: [&str; 20] = [
        "entity_properties", "all_of", "any_of", "alternative", "inverted", "random_chance", "value_check",
        "time_check", "weather_check", "location_check", "match_tool", "damage_source_properties", "entity_scores",
        "killed_by_player", "table_bonus", "survives_explosion", "block_state_property", "reference",
        "enchantment_active_check", "random_chance_with_enchanted_bonus",
    ];
    let condition = |c: &'a Value, out: &mut Vec<(&'a str, &'a Value)>| {
        let short = |s: &'a str| s.strip_prefix("minecraft:").unwrap_or(s);
        let kind = c["condition"].as_str().map(short).or_else(|| {
            c["type"].as_str().map(short).filter(|t| CONDITIONS.contains(t))
        });
        match kind {
            Some("entity_properties") if c["entity"].as_str().is_none_or(|e| e == "this") => {
                predicate(&c["predicate"], out)
            }
            Some("all_of") => equipment_wanted(&c["terms"], out),
            Some(_) => {}
            None => predicate(c, out),
        }
    };
    match player {
        Value::Array(list) => list.iter().for_each(|c| condition(c, out)),
        Value::Object(_) => condition(player, out),
        _ => {}
    }
}

// The triggers that test items, as at 0342a42 (`game/interface/advancements/mod.rs`), with the full predicate.
// Each replaces its function from a cancelling HEAD; reread them when the pinned build moves.

/// `check_inventory_trigger`, with `narrow_inventory` before the criteria are tested.
pub fn check_inventory(game: &mut Game<'_>) {
    use std::hash::{Hash, Hasher};
    let memo = &mut game.adv.component_hashes;
    let first = game.adv.last_inventory.is_none();
    let menu = match game.lan_acting {
        Some(conn) => game
            .lan
            .as_ref()
            .and_then(|host| host.hub.guest(conn)?.menu.as_ref())
            .map(|menu| InventoryMenu::Guest(menu.window)),
        None => game.container.map(InventoryMenu::Host),
    };
    let seen = game.adv.last_inventory.get_or_insert_default();
    // `ServerPlayer.initMenu`: a new menu's `lastSlots` are empty, so each
    // stack in the main inventory and hotbar is new to it.
    let opened = menu.is_some() && seen.menu != menu;
    seen.menu = menu;
    let last = &mut seen.slots;
    // The slots `triggerSlotListeners` calls `slotChanged` for.
    let mut changed: Vec<usize> = Vec::new();
    let mut heard = first;
    for (i, s) in game
        .inventory
        .iter()
        .chain(game.armor.iter())
        .chain(std::iter::once(&game.offhand))
        .enumerate()
    {
        // `AbstractContainerMenu.triggerSlotListeners` fires when a slot no
        // longer `ItemStack.matches` what it last saw: the item, the count or
        // any component (the damage, a name, enchantments...). Components are
        // hashed only when their allocation is new to `component_hashes`:
        // unchanged ones cost a pointer comparison, not a walk through a
        // shulker box's contents, every tick.
        let key = s.as_ref().map_or(0, |s| {
            let components = s.extra.as_ref().map(|data| {
                const WAYS: usize = 4;
                if memo.len() < (i + 1) * WAYS {
                    memo.resize_with((i + 1) * WAYS, Default::default);
                }
                let ways = &mut memo[i * WAYS..(i + 1) * WAYS];
                let at = ways
                    .iter()
                    .position(|(seen, _)| std::ptr::eq(seen.as_ptr(), Arc::as_ptr(data)))
                    .unwrap_or_else(|| {
                        let mut c = horizon_core::fast_hash::FxHasher::default();
                        data.hash(&mut c);
                        ways[WAYS - 1] = (Arc::downgrade(data), c.finish());
                        WAYS - 1
                    });
                ways[..=at].rotate_right(1);
                ways[0].1
            });
            let mut h = horizon_core::fast_hash::FxHasher::default();
            (&s.item, s.count, s.damage, components).hash(&mut h);
            h.finish().max(1)
        });
        if last.len() <= i {
            last.push(0);
        }
        let differs = last[i] != key;
        last[i] = key;
        heard |= differs;
        let slot_changed = if i < game.inventory.len() {
            if opened { key != 0 } else { differs }
        } else if seen.menu.is_none() {
            let previous = &mut seen.equipment[i - game.inventory.len()];
            std::mem::replace(previous, key) != key
        } else {
            false
        };
        if slot_changed {
            changed.push(i);
        }
    }
    // Native mods hear the change before any criterion is looked at, so
    // they do with no `inventory_changed` advancement in the tree too
    // (`native_player_inventory_changed`, API 579).
    if heard
        && game.remote.is_none()
        && !game.no_player_here()
        && mod_api::__private::listened(mod_api::HookId::PlayerInventoryChanged)
    {
        let stacks = inventory_slots(&game.inventory, &game.armor, &game.offhand);
        let player = game.native_acting_id();
        game.native_player_inventory_changed(player, &stacks);
    }
    // `ServerPlayer.containerListener` triggers for a changed slot only.
    if changed.is_empty() {
        return;
    }
    let all: Vec<&Option<ItemStack>> =
        game.inventory.iter().chain(game.armor.iter()).chain(std::iter::once(&game.offhand)).collect();
    let occupied = all.iter().filter(|s| s.is_some()).count() as f64;
    let empty = all.len() as f64 - occupied;
    let full = all
        .iter()
        .filter_map(|s| s.as_ref())
        .filter(|s| game.res.items().get(&s.item).is_some_and(|i| s.count >= i.max_stack))
        .count() as f64;
    let held: Vec<String> = all.iter().filter_map(|s| s.as_ref()).map(|s| s.item.to_string()).collect();
    if game.remote.is_some() || game.no_player_here() {
        return;
    }
    game.load_advancements();
    let tree = game.adv.tree.clone();
    let index = game.inventory_index();
    let mut list = index.candidates(held.iter().map(|s| s.as_str()));
    narrow_inventory(game, &tree, &changed, &mut list);
    if list.is_empty() {
        return;
    }
    let me = game.player_entity_for("minecraft:inventory_changed");
    game.trigger_criteria(&tree, &list, move |c, w| {
        let slots = &c["slots"];
        let range = |k: &str, v: f64| {
            let r = &slots[k];
            r.is_null()
                || r.as_f64().is_some_and(|n| (n - v).abs() < 0.5)
                || r.is_object()
                    && r["min"].as_f64().is_none_or(|m| v >= m)
                    && r["max"].as_f64().is_none_or(|m| v <= m)
        };
        if !(range("occupied", occupied) && range("full", full) && range("empty", empty)) {
            return false;
        }
        // `items` held already (`narrow_inventory`).
        adv::conditions(
            &c["player"],
            &adv::Entities { this: Some(&me), origin: me.position, tool: None, block_pos: None },
            w,
        )
    });
}

/// `trigger_item` (`consume_item` and the other player-and-item triggers).
pub fn trigger_item(game: &mut Game<'_>, name: &str, s: &ItemStack) {
    let me = game.player_entity_for(name);
    let st = s.clone();
    let defaults = game.items().component_defaults.clone();
    game.trigger(name, move |c, w| {
        let pctx = adv::Entities { this: Some(&me), origin: me.position, tool: None, block_pos: None };
        adv::conditions(&c["player"], &pctx, w) && stack(&c["item"], &st, &defaults, w)
    });
}

/// `trigger_using_item`.
pub fn trigger_using_item(game: &mut Game<'_>, s: &ItemStack) {
    if game.remote.is_some() || game.no_player_here() {
        return;
    }
    let me = game.player_entity_for("minecraft:using_item");
    let st = s.clone();
    let defaults = game.items().component_defaults.clone();
    game.trigger("minecraft:using_item", move |c, w| {
        let pctx = adv::Entities { this: Some(&me), origin: me.position, tool: None, block_pos: None };
        adv::conditions(&c["player"], &pctx, w) && stack(&c["item"], &st, &defaults, w)
    });
}

/// `trigger_item_entity` (`player_interacted_with_entity` and the like).
pub fn trigger_item_entity(game: &mut Game<'_>, name: &str, s: &ItemStack, target: &EntityView) {
    let me = game.player_entity_for(name);
    let defaults = game.items().component_defaults.clone();
    game.trigger(name, |c, w| {
        let pctx = adv::Entities { this: Some(&me), origin: me.position, tool: None, block_pos: None };
        let ectx = adv::Entities { this: Some(target), ..pctx };
        adv::conditions(&c["player"], &pctx, w) && adv::conditions(&c["entity"], &ectx, w) && stack(&c["item"], s, &defaults, w)
    });
}

/// Before the criteria of `inventory_changed` are tested: drops the candidates the full predicates refuse.
fn narrow_inventory(game: &Game<'_>, tree: &Tree, changed: &[usize], list: &mut Vec<(usize, usize)>) {
    if list.is_empty() {
        return;
    }
    let defaults = &game.items().component_defaults;
    let held: Vec<(usize, ItemView, Comps)> = game
        .inventory
        .iter()
        .chain(game.armor.iter())
        .chain(std::iter::once(&game.offhand))
        .enumerate()
        .filter_map(|(slot, s)| Some((slot, s.as_ref()?)))
        .map(|(slot, s)| (slot, item_view(s, defaults), Comps::of(s, defaults)))
        .collect();
    // EntityView.equipment's order: mainhand, offhand, head, chest, legs, feet.
    let slot = |name: &str| -> Option<&ItemStack> {
        match name.strip_prefix("minecraft:").unwrap_or(name) {
            "mainhand" => game.held(),
            "offhand" => game.offhand.as_ref(),
            "head" => game.armor.first().and_then(Option::as_ref),
            "chest" => game.armor.get(1).and_then(Option::as_ref),
            "legs" => game.armor.get(2).and_then(Option::as_ref),
            "feet" => game.armor.get(3).and_then(Option::as_ref),
            _ => None,
        }
    };
    let w = View(game);
    list.retain(|&(a, k)| {
        let Some(c) = tree.list.get(a).and_then(|a| a.criteria.get(k)) else { return true };
        let c = &c.conditions;
        if !items_held(&c["items"], &held, changed, &w) {
            return false;
        }
        let mut eq = Vec::new();
        equipment_wanted(&c["player"], &mut eq);
        eq.iter().all(|(name, p)| match slot(name) {
            Some(s) => stack(p, s, defaults, &w),
            // An empty slot: the game's own test decides.
            None => true,
        })
    });
}

fn norm(id: &str) -> String {
    let id = id.strip_prefix('#').unwrap_or(id);
    if id.contains(':') { id.to_owned() } else { format!("minecraft:{id}") }
}
fn int(t: &Tag) -> Option<i64> {
    match t {
        Tag::Byte(v) => Some(i64::from(*v)),
        Tag::Short(v) => Some(i64::from(*v)),
        Tag::Int(v) => Some(i64::from(*v)),
        Tag::Long(v) => Some(*v),
        _ => None,
    }
}
fn string(t: &Tag) -> Option<String> {
    match t {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}
fn field<'a>(t: &'a Tag, key: &str) -> Option<&'a Tag> {
    t.get(key)
}

/// `ItemPredicate.test`: `items` (a `HolderSet`), `count`, then `DataComponentMatchers.test`: the exact
/// `components` (`DataComponentExactPredicate`) and every partial predicate in `predicates`.
fn item(v: &Value, it: &ItemView, comps: &Comps, w: &dyn World) -> bool {
    if v.is_null() {
        return true;
    }
    if !id_matches(&v["items"], "item", &it.id, w) || !range_i(&v["count"], i64::from(it.count)) {
        return false;
    }
    if let Some(o) = v["components"].as_object()
        && !o.iter().all(|(k, want)| exact(&norm(k), want, it, comps, w))
    {
        return false;
    }
    if let Some(o) = v["predicates"].as_object()
        && !o.iter().all(|(k, p)| partial(&norm(k), p, it, comps, w))
    {
        return false;
    }
    true
}

/// `DataComponentExactPredicate.test`: `Objects.equals(expected, stack.get(type))` for each listed component.
fn exact(key: &str, want: &Value, it: &ItemView, c: &Comps, w: &dyn World) -> bool {
    let have = c.get(key);
    match key {
        // As the original checked it.
        "minecraft:damage" => want.as_u64() == Some(u64::from(it.damage)),
        // `PotionContents` (potion, custom_color, custom_effects, custom_name); the string form is the
        // potion alone.
        "minecraft:potion_contents" => {
            let Some(have) = have else { return false };
            let want = match want {
                Value::String(p) => serde_json::json!({ "potion": p }),
                other => other.clone(),
            };
            let have = horizon_client::item_render::tag_json(&have);
            let get = |v: &Value, k: &str| v.get(k).cloned().unwrap_or(Value::Null);
            want.as_object().is_some_and(|w| w.keys().all(|k| ["potion", "custom_color", "custom_effects", "custom_name"].contains(&k.as_str())))
                && get(&want, "potion").as_str().map(norm) == get(&have, "potion").as_str().map(norm)
                && get(&want, "custom_color") == get(&have, "custom_color")
                && get(&want, "custom_effects") == get(&have, "custom_effects")
                && text_canon(&get(&want, "custom_name")) == text_canon(&get(&have, "custom_name"))
        }
        // `Component` equality: contents, style and siblings (a bare string is a literal with no style).
        "minecraft:custom_name" => {
            have.is_some_and(|h| text_canon(want) == text_canon(&horizon_client::item_render::tag_json(&h)))
        }
        // `DyedItemColor` (a record of `rgb`; the codec takes the int or `{rgb}`).
        "minecraft:dyed_color" => {
            let rgb = want.as_i64().or_else(|| want["rgb"].as_i64());
            rgb.is_some() && have.as_ref().and_then(int) == rgb
        }
        // `DyeColor`.
        "minecraft:base_color" => want.as_str().is_some() && have.as_ref().and_then(string).as_deref() == want.as_str(),
        // `InstrumentComponent(Holder<Instrument>)`: the same registry entry (an inline instrument is not
        // compared).
        "minecraft:instrument" => {
            want.as_str().is_some_and(|w| have.as_ref().and_then(string).is_some_and(|h| norm(&h) == norm(w)))
        }
        // `SuspiciousStewEffects`: the list of (effect, duration), duration 160 when left out, in order.
        "minecraft:suspicious_stew_effects" => {
            let Some(Tag::List(have)) = have else { return false };
            let Some(want) = want.as_array() else { return false };
            want.len() == have.len()
                && want.iter().zip(&have).all(|(w, h)| {
                    w["id"].as_str().map(norm) == field(h, "id").and_then(string).map(|s| norm(&s))
                        && w["duration"].as_i64().unwrap_or(160)
                            == field(h, "duration").and_then(int).unwrap_or(160)
                })
        }
        // `ItemContainerContents.equals`: the same stack templates in the same slots.
        "minecraft:container" => {
            let Some(Tag::List(have)) = have else { return false };
            let Some(want) = want.as_array() else { return false };
            let mut a: Vec<(i64, Value)> = want.iter().map(|e| (e["slot"].as_i64().unwrap_or(-1), template_json(&e["item"]))).collect();
            let mut b: Vec<(i64, Value)> = have
                .iter()
                .map(|e| {
                    let item = field(e, "item").map(horizon_client::item_render::tag_json).unwrap_or(Value::Null);
                    (field(e, "slot").and_then(int).unwrap_or(-1), template_json(&item))
                })
                .collect();
            a.sort_by(|x, y| x.0.cmp(&y.0));
            b.sort_by(|x, y| x.0.cmp(&y.0));
            a == b
        }
        // `ItemEnchantments`: the same enchantments at the same levels.
        "minecraft:enchantments" | "minecraft:stored_enchantments" => {
            let Some(want) = want.as_object() else { return false };
            let want: BTreeMap<String, i64> = want.iter().filter_map(|(k, l)| Some((norm(k), l.as_i64()?))).collect();
            have.is_some_and(|h| levels(&h) == want)
        }
        // `ArmorTrim`: material and pattern.
        "minecraft:trim" => have.is_some_and(|h| {
            let s = |k: &str| field(&h, k).and_then(string).map(|s| norm(&s));
            want["material"].as_str().map(norm) == s("material") && want["pattern"].as_str().map(norm) == s("pattern")
        }),
        // The rest as the game compares them (`advancements::item`): both sides through its component codec.
        _ => adv::item(&serde_json::json!({ "components": { key: want } }), it, w),
    }
}

/// An item stack template (`{id, count, components}`) in one comparable form.
fn template_json(v: &Value) -> Value {
    match v {
        Value::String(id) => serde_json::json!({ "id": norm(id), "count": 1, "components": null }),
        _ => serde_json::json!({
            "id": v["id"].as_str().map(norm),
            "count": v["count"].as_i64().unwrap_or(1),
            "components": v.get("components").cloned().filter(|c| c.as_object().is_none_or(|o| !o.is_empty())),
        }),
    }
}

/// A text component in one comparable form: a string is `{"text": s}`, `type: "text"` and empty `extra`
/// dropped, NBT booleans (bytes) as booleans.
fn text_canon(v: &Value) -> Value {
    match v {
        Value::String(s) => serde_json::json!({ "text": s }),
        Value::Array(a) if !a.is_empty() => {
            // The first element styles the rest (`ComponentSerialization`): the same as it with `extra`.
            let mut first = text_canon(&a[0]);
            let mut extra: Vec<Value> = first.get("extra").and_then(Value::as_array).cloned().unwrap_or_default();
            extra.extend(a[1..].iter().map(text_canon));
            if let Some(o) = first.as_object_mut() {
                o.insert("extra".into(), Value::Array(extra));
            }
            text_canon(&first)
        }
        Value::Object(o) => {
            let mut out = serde_json::Map::new();
            for (k, x) in o {
                match k.as_str() {
                    "type" if x.as_str() == Some("text") => {}
                    "extra" => {
                        let list: Vec<Value> = x.as_array().map(|a| a.iter().map(text_canon).collect()).unwrap_or_default();
                        if !list.is_empty() {
                            out.insert(k.clone(), Value::Array(list));
                        }
                    }
                    "bold" | "italic" | "underlined" | "strikethrough" | "obfuscated" => {
                        let b = x.as_bool().or_else(|| x.as_i64().map(|n| n != 0));
                        out.insert(k.clone(), b.map_or(x.clone(), Value::Bool));
                    }
                    _ => {
                        out.insert(k.clone(), x.clone());
                    }
                }
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn levels(t: &Tag) -> BTreeMap<String, i64> {
    let map = match t.get("levels") {
        Some(Tag::Compound(m)) => m,
        _ => match t {
            Tag::Compound(m) => m,
            _ => return BTreeMap::new(),
        },
    };
    map.iter().filter_map(|(k, l)| Some((norm(&k.to_string_lossy()), int(l)?))).collect()
}

/// A `DataComponentPredicate` by its type: the registered ones (`DataComponentPredicates`), else
/// `AnyValueType`: the component is present.
fn partial(key: &str, p: &Value, it: &ItemView, c: &Comps, w: &dyn World) -> bool {
    match key {
        // As the original checked it (`durability` was never checked).
        "minecraft:damage" => range_i(&p["damage"], i64::from(it.damage)),
        // Accepted as the original did (vanilla's meadow jukebox advancement).
        "minecraft:jukebox_playable" => true,
        // `SingleComponentItemPredicate.matches`: a stack without the component never matches.
        "minecraft:enchantments" | "minecraft:stored_enchantments" => c.get(key).is_some_and(|t| enchantments(p, &levels(&t), w)),
        // `PotionsPredicate.matches`: the potion in `potions`, the effects (`getAllEffects`) by the
        // `CollectionPredicate` in `effects`; custom effects are not known to the effect check, so a stack
        // with any fails an `effects` condition.
        "minecraft:potion_contents" => c.get(key).is_some_and(|t| {
            let potion = match &t {
                Tag::String(s) => Some(s.to_string_lossy()),
                _ => field(&t, "potion").and_then(string),
            };
            let custom = field(&t, "custom_effects").is_some_and(|e| !matches!(e, Tag::List(l) if l.is_empty()));
            !(custom && !p["effects"].is_null()) && potions(p, potion.map(|s| norm(&s)).as_deref(), w)
        }),
        // `CustomDataPredicate` → `NbtPredicate.matches(DataComponentGetter)`: `CustomData.matchedBy`, i.e.
        // `NbtUtils.compareNbt(expected, custom_data or {}, true)`.
        "minecraft:custom_data" => {
            let expected = match p {
                Value::String(s) => horizon_core::nbt::parse_snbt(s).ok().map(|(t, _)| t),
                Value::Object(_) => Some(json_to_tag(p)),
                _ => None,
            };
            let actual = c.get(key).unwrap_or(Tag::Compound(Compound::new()));
            expected.is_some_and(|e| matches!(e, Tag::Compound(_)) && compare_nbt(&e, &actual, true))
        }
        // `TrimPredicate.matches`: material and pattern in their `HolderSet`s.
        "minecraft:trim" => c.get(key).is_some_and(|t| {
            let s = |k: &str| field(&t, k).and_then(string).map(|s| norm(&s)).unwrap_or_default();
            (p["material"].is_null() || id_matches(&p["material"], "trim_material", &s("material"), w))
                && (p["pattern"].is_null() || id_matches(&p["pattern"], "trim_pattern", &s("pattern"), w))
        }),
        // `BundlePredicate.matches`: `items` over the bundle's stacks.
        "minecraft:bundle_contents" => c.get(key).is_some_and(|t| {
            let Tag::List(list) = t else { return false };
            let views: Vec<(ItemView, Comps)> = list.iter().filter_map(|e| template_view(e, &c.defaults)).collect();
            p["items"].is_null() || collection(&p["items"], views.len(), &|q, i| item(q, &views[i].0, &views[i].1, w))
        }),
        // `ContainerPredicate.matches`: `items` over `nonEmptyItems`.
        "minecraft:container" => c.get(key).is_some_and(|t| {
            let Tag::List(list) = t else { return false };
            let views: Vec<(ItemView, Comps)> = list.iter().filter_map(|e| field(e, "item")).filter_map(|e| template_view(e, &c.defaults)).collect();
            p["items"].is_null() || collection(&p["items"], views.len(), &|q, i| item(q, &views[i].0, &views[i].1, w))
        }),
        // `FireworksPredicate.matches`: `explosions` (a `CollectionPredicate` of `FireworkPredicate`) and
        // `flight_duration`.
        "minecraft:fireworks" => c.get(key).is_some_and(|t| {
            let explosions: Vec<Tag> = match field(&t, "explosions") {
                Some(Tag::List(l)) => l.clone(),
                _ => Vec::new(),
            };
            let flight = field(&t, "flight_duration").and_then(int).unwrap_or(0);
            (p["explosions"].is_null() || collection(&p["explosions"], explosions.len(), &|q, i| firework(q, &explosions[i])))
                && range_i(&p["flight_duration"], flight)
        }),
        "minecraft:firework_explosion" => c.get(key).is_some_and(|t| firework(p, &t)),
        // Registered predicates this view can't check.
        "minecraft:attribute_modifiers" | "minecraft:writable_book_content" | "minecraft:written_book_content"
        | "minecraft:villager/variant" => false,
        // `AnyValueType`: present on the stack.
        // (`MapCodec.unitCodec`: whatever the object holds.)
        _ => p.is_object() && c.get(key).is_some(),
    }
}

/// `EnchantmentsPredicate.matches`: every `EnchantmentPredicate.containedIn` the stack's enchantments: one of
/// `enchantments` there at a level in `levels`; without `enchantments`, any enchantment at such a level (any
/// at all when `levels` is absent).
fn enchantments(p: &Value, have: &BTreeMap<String, i64>, w: &dyn World) -> bool {
    let Some(list) = p.as_array() else { return false };
    list.iter().all(|e| {
        if e["enchantments"].is_null() {
            if e["levels"].is_null() {
                return !have.is_empty();
            }
            return have.values().any(|l| range_i(&e["levels"], *l));
        }
        have.iter().any(|(id, l)| *l > 0 && id_matches(&e["enchantments"], "enchantment", id, w) && range_i(&e["levels"], *l))
    })
}

/// `FireworkExplosionPredicate.FireworkPredicate.test`: `shape`, `has_twinkle`, `has_trail` when given.
fn firework(p: &Value, e: &Tag) -> bool {
    let flag = |k: &str| field(e, k).and_then(int).is_some_and(|b| b != 0);
    p["shape"].as_str().is_none_or(|s| field(e, "shape").and_then(string).as_deref() == Some(s))
        && p["has_twinkle"].as_bool().is_none_or(|b| b == flag("has_twinkle"))
        && p["has_trail"].as_bool().is_none_or(|b| b == flag("has_trail"))
}

/// `CollectionPredicate.test`: `contains` (`CollectionContentsPredicate`: every listed test passed by some
/// element, empty passes), `count` (`CollectionCountsPredicate.Entry`: the elements passing `test`, counted
/// into `count`) and `size`.
fn collection(p: &Value, n: usize, test: &dyn Fn(&Value, usize) -> bool) -> bool {
    p["contains"].as_array().is_none_or(|l| l.iter().all(|q| (0..n).any(|i| test(q, i))))
        && p["count"].as_array().is_none_or(|l| {
            l.iter().all(|e| range_i(&e["count"], (0..n).filter(|i| test(&e["test"], *i)).count() as i64))
        })
        && range_i(&p["size"], n as i64)
}

/// A stack template (`{id, count, components}`) as a view, for the predicates on what a bundle or container
/// holds.
fn template_view(t: &Tag, defaults: &Defaults) -> Option<(ItemView, Comps)> {
    let id = match t {
        Tag::String(s) => s.to_string_lossy(),
        _ => field(t, "id").and_then(string)?,
    };
    let count = field(t, "count").and_then(int).unwrap_or(1).max(0) as u32;
    let comps = field(t, "components");
    let get = |k: &str| comps.and_then(|c| c.get(k));
    let enchants = |k: &str| get(k).map(levels).unwrap_or_default().into_iter().map(|(k, l)| (k, l as u32)).collect();
    let view = ItemView {
        id: norm(&id),
        count,
        damage: get("minecraft:damage").and_then(int).unwrap_or(0).max(0) as u32,
        enchantments: enchants("minecraft:enchantments"),
        stored_enchantments: enchants("minecraft:stored_enchantments"),
        potion: get("minecraft:potion_contents").and_then(|p| match p {
            Tag::String(s) => Some(s.to_string_lossy()),
            _ => field(p, "potion").and_then(string),
        }),
        custom_name: get("minecraft:custom_name").is_some(),
        custom_data: None,
        components: comps.cloned(),
        prototype: defaults.get(&norm(&id)).map(|c| Tag::Compound(c.clone())),
    };
    let patch = match comps {
        Some(Tag::Compound(c)) => c.clone(),
        _ => Compound::new(),
    };
    let id = view.id.clone();
    Some((view, Comps { id, patch, defaults: defaults.clone() }))
}

/// JSON as `NbtPredicate.CODEC` (`TagParser.LENIENT_CODEC`: an SNBT string, else `CompoundTag.CODEC`, i.e.
/// `Dynamic.convert(NbtOps)`) reads it, by `JsonOps.convertTo`: integers as the smallest of byte, short,
/// int and long; other numbers as float when exact, else double; booleans as bytes; lists of only bytes, ints or
/// longs as the typed arrays (`NbtOps.createList`'s collectors).
pub fn json_to_tag(v: &Value) -> Tag {
    match v {
        Value::Null => Tag::End,
        Value::Bool(b) => Tag::Byte(i8::from(*b)),
        Value::String(s) => Tag::String(s.as_str().into()),
        // `BigDecimal.longValueExact`: 1.0 is an integer too.
        Value::Number(n) => match n.as_i64().or_else(|| n.as_f64().filter(|d| d.fract() == 0.0 && d.abs() < 9.2e18).map(|d| d as i64)) {
            Some(l) if i8::try_from(l).is_ok() => Tag::Byte(l as i8),
            Some(l) if i16::try_from(l).is_ok() => Tag::Short(l as i16),
            Some(l) if i32::try_from(l).is_ok() => Tag::Int(l as i32),
            Some(l) => Tag::Long(l),
            None => {
                let d = n.as_f64().unwrap_or(0.0);
                if f64::from(d as f32) == d { Tag::Float((d as f32).to_bits()) } else { Tag::Double(d.to_bits()) }
            }
        },
        Value::Array(a) => {
            let items: Vec<Tag> = a.iter().map(json_to_tag).collect();
            match items.first() {
                Some(Tag::Byte(_)) if items.iter().all(|t| matches!(t, Tag::Byte(_))) => {
                    Tag::ByteArray(items.iter().map(|t| if let Tag::Byte(b) = t { *b as u8 } else { 0 }).collect())
                }
                Some(Tag::Int(_)) if items.iter().all(|t| matches!(t, Tag::Int(_))) => {
                    Tag::IntArray(items.iter().map(|t| if let Tag::Int(b) = t { *b } else { 0 }).collect())
                }
                Some(Tag::Long(_)) if items.iter().all(|t| matches!(t, Tag::Long(_))) => {
                    Tag::LongArray(items.iter().map(|t| if let Tag::Long(b) = t { *b } else { 0 }).collect())
                }
                _ => Tag::List(items),
            }
        }
        Value::Object(o) => Tag::Compound(o.iter().map(|(k, x)| (JavaString::from(k.as_str()), json_to_tag(x))).collect()),
    }
}

/// `NbtUtils.compareNbt(expected, actual, partialListMatches)`: the same tag type; compounds have every
/// expected key matching; with partial lists, an empty expected list matches only an empty one and every
/// expected element matches some actual element; anything else must be equal.
pub fn compare_nbt(expected: &Tag, actual: &Tag, partial: bool) -> bool {
    if std::mem::discriminant(expected) != std::mem::discriminant(actual) {
        return false;
    }
    match (expected, actual) {
        (Tag::Compound(e), Tag::Compound(a)) => {
            a.len() >= e.len() && e.iter().all(|(k, x)| a.get(k).is_some_and(|y| compare_nbt(x, y, partial)))
        }
        (Tag::List(e), Tag::List(a)) if partial => {
            if e.is_empty() {
                return a.is_empty();
            }
            a.len() >= e.len() && e.iter().all(|x| a.iter().any(|y| compare_nbt(x, y, partial)))
        }
        _ => expected == actual,
    }
}

