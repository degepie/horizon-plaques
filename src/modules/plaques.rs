// Advancement plaques: a task, goal or challenge toast shown instead as a plaque at the top
// (or bottom) centre of the screen, flashing in under a white glow (a burst of rays for a challenge), with its
// own sound.
//
// Written for Horizon from the behaviour of the Fabric mod "Advancement Plaques" as observed
// in the running game (timings, layout, config keys); none of that mod's code or assets.
//
// - Config: `<game>/config/advancementplaques.toml`, the same file and keys as the Fabric mod
//   (written with the defaults when missing, re-read when it changes).
// - Textures: `advancementplaques:gui/plaques` and `advancementplaques:gui/plaqueeffect` when a
//   resource pack provides them (packs made for the Fabric mod), else this mod's own
//   `hplaques:gui/...`. Sounds: a pack's `advancementplaques:ui.toast.*` events, else this mod's own (CC0) for
//   tasks and goals and vanilla's challenge fanfare.
//
// It takes over toasts in `draw_toasts` before the vanilla queue gives them a slot, so a
// plaque never shows as a toast too; anything it doesn't take stays a vanilla toast.
use super::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// The plaque's dissolve after its duration, and the pause before the next one starts
/// (measured: a queued plaque starts 9.47 s after the previous one at a 7 s duration).
const DISSOLVE: f32 = 1.0;
const NEXT_AFTER: f32 = 2.47;
/// The plaque cell (`plaques.png` rows) and the glow cell around it (`plaqueeffect.png` rows).
const W: f32 = 256.0;
const H: f32 = 32.0;
const GLOW_W: f32 = 288.0;
const GLOW_H: f32 = 64.0;
/// Where the bar's text is centred, from the plaque's left edge (the bar spans 30..255).
const TEXT_CX: f32 = 142.5;
const TITLE_Y: f32 = 6.0;
const NAME_Y: f32 = 14.5;
const NAME_SCALE: f32 = 1.5;
/// The icon: the item drawn at 1.5x with its top left here (24 px in the 30 px square).
const ICON: [f32; 2] = [2.5, 3.5];
const ICON_SCALE: f32 = 1.5;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Config {
    pub on_top: bool,
    pub distance: f32,
    pub horizontal_offset: f32,
    pub hide_waila: bool,
    /// tasks, goals, challenges.
    pub show: [bool; 3],
    /// ARGB.
    pub title_color: u32,
    pub name_color: u32,
    pub fadein: [f32; 3],
    pub fadeout: [f32; 3],
    pub duration: [f32; 3],
    pub blacklist: Vec<String>,
    pub whitelist: Vec<String>,
    pub volume: [f32; 3],
}

impl Default for Config {
    fn default() -> Self {
        Config {
            on_top: true,
            distance: 16.0,
            horizontal_offset: 0.0,
            hide_waila: false,
            show: [true; 3],
            title_color: 0xFF33_2200,
            name_color: 0xFFFF_FFFF,
            fadein: [0.5, 0.5, 1.25],
            fadeout: [1.5; 3],
            duration: [7.0; 3],
            blacklist: Vec::new(),
            whitelist: Vec::new(),
            volume: [1.0; 3],
        }
    }
}

/// The file the Fabric mod writes on first start, with its comments, so a player can edit it
/// the same way.
const DEFAULT_FILE: &str = r##"#Client Configuration
[client]

	[client.visual_options]
		# If plaques should show on the top of the screen.
		on_top = true
		# The distance from the top or bottom of the screen, in pixels.
		#Range: 8 ~ 256
		distance = 16
		# The horizontal offset from the center, in pixels.
		#Range: -256 ~ 256
		horizontal_offset = 0
		# Hide waila/hwyla/jade popups while plaques are showing.
		hide_waila = false
		# If plaques should show for task advancements (normal advancements).
		tasks = true
		# If plaques should show for goal advancements (medium-difficulty advancements).
		goals = true
		# If plaques should show for challenge advancements (high-difficulty advancements).
		challenges = true
		# Text color to use for plaque titles (like "Advancement made!"). Can be entered as an 8-digit hex color code #AARRGGBB for convenience.
		title_color = "#FF332200"
		# Text color to use for advancement names on plaques. Can be entered as an 8-digit hex color code #AARRGGBB for convenience.
		name_color = "#FFFFFFFF"

	[client.duration_options]
		# Duration of the shiny effect fade in for tasks.
		#Range: 0.1 ~ 3.0
		task_effect_fadein = 0.5
		# Duration of the shiny effect fade out for tasks.
		#Range: 0.1 ~ 3.0
		task_effect_fadeout = 1.5
		# Duration of the plaques for tasks (minus the effect fade in/out durations).
		#Range: 2.0 ~ 10.0
		task_duration = 7.0
		# Duration of the shiny effect fade in for goals.
		#Range: 0.1 ~ 3.0
		goal_effect_fadein = 0.5
		# Duration of the shiny effect fade out for goals.
		#Range: 0.1 ~ 3.0
		goal_effect_fadeout = 1.5
		# Duration of the plaques for goals (minus the effect fade in/out durations).
		#Range: 2.0 ~ 10.0
		goal_duration = 7.0
		# Duration of the shiny effect fade in for challenges.
		#Range: 0.1 ~ 3.0
		challenge_effect_fadein = 1.25
		# Duration of the shiny effect fade out for challenges.
		#Range: 0.1 ~ 3.0
		challenge_effect_fadeout = 1.5
		# Duration of the plaques for challenges (minus the effect fade in/out durations).
		#Range: 2.0 ~ 10.0
		challenge_duration = 7.0

	[client.functionality_options]
		# Blacklist of advancements to never show plaques for.  Takes precedence over whitelist if they conflict.
		# Options:
		#  Advancement ID (eg. "minecraft:adventure/adventuring_time")
		#  Mod ID (Omit the colon, eg. "minecraft")
		#  Advancement Category (End with a /, eg. "minecraft:story/")
		blacklist = []
		# Whitelist of advancements to show plaques for.  Leave empty to display for all.
		# Same options available as blacklist.
		whitelist = []
		# Volume of task sounds.  Set to 0 to mute.
		#Range: 0.0 ~ 1.0
		task_volume = 1.0
		# Volume of goal sounds.  Set to 0 to mute.
		#Range: 0.0 ~ 1.0
		goal_volume = 1.0
		# Volume of challenge sounds.  Set to 0 to mute.
		#Range: 0.0 ~ 1.0
		challenge_volume = 1.0

"##;

/// A TOML value of the kinds the file uses.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<String>),
}

/// The `key = value` pairs of a TOML file of this shape: tables are only grouping, so the
/// keys are read flat. Arrays of strings may span lines.
fn parse_toml(text: &str) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    let mut pending: Option<(String, String)> = None;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some((key, mut acc)) = pending.take() {
            acc.push_str(line);
            if line.contains(']') {
                out.push((key, Value::List(strings(&acc))));
            } else {
                pending = Some((key, acc));
            }
            continue;
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim().to_owned(), value.trim());
        if let Some(rest) = value.strip_prefix('[') {
            if rest.contains(']') {
                out.push((key, Value::List(strings(rest))));
            } else {
                pending = Some((key, rest.to_owned()));
            }
        } else if value == "true" || value == "false" {
            out.push((key, Value::Bool(value == "true")));
        } else if let Some(s) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            out.push((key, Value::Str(s.to_owned())));
        } else if let Ok(n) = value.parse::<f64>() {
            out.push((key, Value::Num(n)));
        }
    }
    out
}

/// The line without a `#` comment outside a string.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

/// The quoted strings in an array body.
fn strings(s: &str) -> Vec<String> {
    s.split('"').skip(1).step_by(2).map(str::to_owned).collect()
}

/// `#AARRGGBB` (or `#RRGGBB`, opaque) as ARGB.
fn parse_color(s: &str) -> Option<u32> {
    let hex = s.trim().strip_prefix('#')?;
    let v = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        8 => Some(v),
        6 => Some(0xFF00_0000 | v),
        _ => None,
    }
}

impl Config {
    pub(crate) fn from_toml(text: &str) -> Config {
        let mut c = Config::default();
        let num = |v: &Value, lo: f64, hi: f64| match v {
            Value::Num(n) => Some(n.clamp(lo, hi) as f32),
            _ => None,
        };
        for (key, v) in parse_toml(text) {
            let kind = ["task", "goal", "challenge"]
                .iter()
                .position(|k| key.starts_with(&format!("{k}_")));
            match (key.as_str(), &v) {
                ("on_top", Value::Bool(b)) => c.on_top = *b,
                ("hide_waila", Value::Bool(b)) => c.hide_waila = *b,
                ("tasks", Value::Bool(b)) => c.show[0] = *b,
                ("goals", Value::Bool(b)) => c.show[1] = *b,
                ("challenges", Value::Bool(b)) => c.show[2] = *b,
                ("distance", _) => c.distance = num(&v, 8.0, 256.0).unwrap_or(c.distance),
                ("horizontal_offset", _) => {
                    c.horizontal_offset = num(&v, -256.0, 256.0).unwrap_or(c.horizontal_offset)
                }
                ("title_color", Value::Str(s)) => c.title_color = parse_color(s).unwrap_or(c.title_color),
                ("name_color", Value::Str(s)) => c.name_color = parse_color(s).unwrap_or(c.name_color),
                ("blacklist", Value::List(l)) => c.blacklist = l.clone(),
                ("whitelist", Value::List(l)) => c.whitelist = l.clone(),
                _ => {
                    let Some(k) = kind else { continue };
                    if key.ends_with("_effect_fadein") {
                        c.fadein[k] = num(&v, 0.1, 3.0).unwrap_or(c.fadein[k]);
                    } else if key.ends_with("_effect_fadeout") {
                        c.fadeout[k] = num(&v, 0.1, 3.0).unwrap_or(c.fadeout[k]);
                    } else if key.ends_with("_duration") {
                        c.duration[k] = num(&v, 2.0, 10.0).unwrap_or(c.duration[k]);
                    } else if key.ends_with("_volume") {
                        c.volume[k] = num(&v, 0.0, 1.0).unwrap_or(c.volume[k]);
                    }
                }
            }
        }
        c
    }

    /// Whether `id` (`namespace:path`, or empty when unknown) of kind `k` gets a plaque:
    /// never when blacklisted; when whitelisted even if its kind is off; else as its kind.
    pub(crate) fn wants(&self, id: &str, k: usize) -> bool {
        if listed(&self.blacklist, id) {
            return false;
        }
        listed(&self.whitelist, id) || self.show[k]
    }
}

/// An entry is an advancement id (`minecraft:story/mine_stone`), a namespace (`minecraft`)
/// or a category (`minecraft:story/`).
fn listed(list: &[String], id: &str) -> bool {
    !id.is_empty()
        && list.iter().any(|e| {
            if !e.contains(':') {
                id.split(':').next() == Some(e.as_str())
            } else if e.ends_with('/') {
                id.starts_with(e.as_str())
            } else {
                id == e
            }
        })
}

fn kind(frame: Frame) -> usize {
    match frame {
        Frame::Task => 0,
        Frame::Goal => 1,
        Frame::Challenge => 2,
    }
}

/// The plaque's own alpha and the glow's at `t` seconds since it appeared. The glow alone rises over the
/// background; the plaque is there whole from the glow's peak (it hides the swap) and shows as the glow fades
/// (observed: nothing of the plaque under the rising glow, all of it under the falling one).
pub(crate) fn alphas(c: &Config, k: usize, t: f32) -> (f32, f32) {
    let (fin, fout, dur) = (c.fadein[k], c.fadeout[k], c.duration[k]);
    let plaque = if t < fin {
        0.0
    } else if t < dur {
        1.0
    } else {
        1.0 - (t - dur) / DISSOLVE
    };
    let glow = if t < fin {
        t / fin
    } else if t < fin + fout {
        1.0 - (t - fin) / fout
    } else {
        0.0
    };
    (plaque.clamp(0.0, 1.0), glow.clamp(0.0, 1.0))
}

/// The plaque's top left in GUI pixels on a `width` x `height` GUI.
pub(crate) fn origin(c: &Config, width: f32, height: f32) -> [f32; 2] {
    let x = ((width - W) / 2.0).floor() + c.horizontal_offset;
    let y = if c.on_top { c.distance - 1.0 } else { height - c.distance - H - 1.0 };
    [x, y]
}

struct Plaque {
    icon: ItemStack,
    frame: Frame,
    /// The advancement's title (the toast's description; its title is the frame's label).
    title: Text,
}

struct Shown {
    plaque: Plaque,
    start: Instant,
    sounded: bool,
}

struct State {
    config: Config,
    path: Option<PathBuf>,
    stamp: Option<SystemTime>,
    checked: Instant,
    queue: VecDeque<Plaque>,
    shown: Option<Shown>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

impl State {
    fn new() -> State {
        let path = Game::native_config_dir().ok().map(|d| d.join("advancementplaques.toml"));
        let mut s = State {
            config: Config::default(),
            path,
            stamp: None,
            checked: Instant::now(),
            queue: VecDeque::new(),
            shown: None,
        };
        if let Some(p) = &s.path
            && !p.exists()
        {
            let _ = std::fs::write(p, DEFAULT_FILE);
        }
        s.reload();
        s
    }

    /// Re-reads the config when the file changed (checked once a second).
    fn reload(&mut self) {
        self.checked = Instant::now();
        let Some(p) = &self.path else { return };
        let stamp = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        if stamp == self.stamp {
            return;
        }
        self.stamp = stamp;
        if let Ok(text) = std::fs::read_to_string(p) {
            self.config = Config::from_toml(&text);
        }
    }
}

/// From `draw_toasts`' head, every frame: take the new advancement toasts that become
/// plaques, run the shown plaque's timing and sound, and draw it unless `hidden` (F1).
pub(crate) fn frame(game: &mut Game<'_>, batch: &mut HudBatch, hidden: bool) {
    STATE.with(|cell| {
        let mut cell = cell.borrow_mut();
        let state = cell.get_or_insert_with(State::new);
        if state.checked.elapsed() >= Duration::from_secs(1) {
            state.reload();
        }
        claim(game, state);
        run(game, state, batch, hidden);
    });
}

/// Moves the queued (not yet slotted) advancement toasts that should be plaques out of the
/// vanilla queue.
fn claim(game: &mut Game<'_>, state: &mut State) {
    let mut i = 0;
    while i < game.adv.toasts.len() {
        let t = &game.adv.toasts[i];
        if t.slot.is_some() || t.is_recipe() {
            i += 1;
            continue;
        }
        let id = advancement_id(game, t);
        if !state.config.wants(&id, kind(t.frame)) {
            i += 1;
            continue;
        }
        if std::env::var_os("PLAQUES_DEBUG").is_some() {
            eprintln!("plaques: claim {id:?}");
        }
        let Some(t) = game.adv.toasts.remove(i) else { break };
        state.queue.push_back(Plaque { icon: t.icon, frame: t.frame, title: t.description.unwrap_or_else(|| t.title) });
    }
}

/// The toast's advancement: the one with its icon, frame and title, a done one first.
fn advancement_id(game: &Game<'_>, t: &Toast) -> String {
    let mut found = None;
    for a in &game.adv.tree.list {
        let Some(d) = &a.display else { continue };
        if d.frame != t.frame || d.icon != t.icon || t.description.as_ref() != Some(&text_of(&d.title)) {
            continue;
        }
        if game.adv.progress.done(a) {
            return a.id.clone();
        }
        found.get_or_insert_with(|| a.id.clone());
    }
    found.unwrap_or_default()
}

fn run(game: &mut Game<'_>, state: &mut State, batch: &mut HudBatch, hidden: bool) {
    let now = Instant::now();
    if let Some(shown) = &state.shown {
        let k = kind(shown.plaque.frame);
        if now.duration_since(shown.start).as_secs_f32() >= state.config.duration[k] + NEXT_AFTER {
            state.shown = None;
        }
    }
    if state.shown.is_none()
        && let Some(plaque) = state.queue.pop_front()
    {
        state.shown = Some(Shown { plaque, start: now, sounded: false });
    }
    let Some(shown) = state.shown.as_mut() else { return };
    let c = &state.config;
    let k = kind(shown.plaque.frame);
    let t = now.duration_since(shown.start).as_secs_f32();
    if !shown.sounded && t >= c.fadein[k] {
        shown.sounded = true;
        let names = play_sound(game, k, c.volume[k]);
        if std::env::var_os("PLAQUES_DEBUG").is_some() {
            for n in &names {
                eprintln!("plaques: sound {n:?} known={} at {t:.3}s", game.audio.engine.registry.contains(n));
            }
        }
    }
    if hidden || t >= c.duration[k] + DISSOLVE {
        return;
    }
    let (plaque_alpha, glow_alpha) = alphas(c, k, t);
    let [x, y] = origin(c, batch.width, batch.height);
    draw(game, batch, &shown.plaque, c, x, y, plaque_alpha, glow_alpha);
}

/// Plays kind `k`'s sound: a resource pack's `advancementplaques:` event first (packs made for the Fabric mod),
/// else this mod's task and goal sounds (CC0, CREDITS.txt), and vanilla's `ui.toast.challenge_complete` for a
/// challenge. The events played, empty when muted.
fn play_sound(game: &mut Game<'_>, k: usize, volume: f32) -> Vec<String> {
    if volume <= 0.0 {
        return Vec::new();
    }
    let sounds: Vec<(String, f32, f32)> = match k {
        0 | 1 => {
            let event = if k == 0 { "ui.toast.task_complete" } else { "ui.toast.goal_complete" };
            let pack = format!("advancementplaques:{event}");
            if game.audio.engine.registry.contains(&pack) {
                vec![(pack, 1.0, 1.0)]
            } else {
                // This mod's own sounds (see CREDITS.txt): a task one made with GPT-6 (vanilla's experience
                // pickup sounded like any orb picked up), a goal "Ability Learn" by Joth (CC0).
                vec![(format!("hplaques:{event}"), 1.0, 1.0)]
            }
        }
        _ => vec![("minecraft:ui.toast.challenge_complete".to_owned(), 1.0, 1.0)],
    };
    for (name, v, pitch) in &sounds {
        game.audio.play(name, None, volume * v, *pitch);
    }
    sounds.into_iter().map(|(name, _, _)| name).collect()
}

/// A sprite's sub-rectangle `[x, y, w, h]` (in its own pixels) as a UV rect.
fn sub(atlas: &horizon_client::hud::HudAtlas, names: [&str; 2], src: [f32; 4]) -> Option<horizon_client::hud::Rect> {
    let mut r = names.iter().find_map(|n| atlas.sprites.get(*n).copied())?;
    let (du, dv) = ((r.u1 - r.u0) / r.w as f32, (r.v1 - r.v0) / r.h as f32);
    r.u0 += src[0] * du;
    r.v0 += src[1] * dv;
    r.u1 = r.u0 + src[2] * du;
    r.v1 = r.v0 + src[3] * dv;
    Some(r)
}

/// ARGB with its alpha scaled by `a`, packed for the batch.
fn tint(argb: u32, a: f32) -> u32 {
    let [aa, r, g, b] = argb.to_be_bytes();
    rgba(r, g, b, (f32::from(aa) * a).round() as u8)
}

/// Scales the alpha of what was drawn since `start` (the item icon has no colour argument).
fn fade_since(batch: &mut HudBatch, start: usize, a: f32) {
    for v in &mut batch.vertices[start..] {
        let alpha = ((v.color >> 24) as f32 * a).round() as u32;
        v.color = (v.color & 0x00FF_FFFF) | (alpha.min(255) << 24);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(game: &mut Game<'_>, batch: &mut HudBatch, p: &Plaque, c: &Config, x: f32, y: f32, alpha: f32, glow: f32) {
    let k = kind(p.frame);
    if alpha > 0.0 {
        let atlas = &game.gui.atlas;
        if let Some(r) = sub(atlas, ["advancementplaques:gui/plaques", "hplaques:gui/plaques"], [0.0, H * k as f32, W, H]) {
            batch.rect_uv(x, y, W, H, r, rgba(255, 255, 255, (alpha * 255.0).round() as u8));
        }
        let start = batch.vertices.len();
        let (ix, iy) = (x + ICON[0], y + ICON[1]);
        game.draw_item(batch, &p.icon, ix, iy);
        batch.scale_since(start, ix, iy, ICON_SCALE, ICON_SCALE);
        fade_since(batch, start, alpha);
        let atlas = &game.gui.atlas;
        let key = ["advancements.toast.task", "advancements.toast.goal", "advancements.toast.challenge"][k];
        let label = Text::translate(key, &[]);
        let lw = atlas.font.width_text(&label);
        batch.text_styled(atlas, &label, (x + TEXT_CX - lw / 2.0).round(), y + TITLE_Y, tint(c.title_color, alpha), false);
        let nw = atlas.font.width_text(&p.title) * NAME_SCALE;
        let (nx, ny) = (x + TEXT_CX - nw / 2.0, y + NAME_Y);
        let start = batch.vertices.len();
        batch.text_styled(atlas, &p.title, nx, ny, tint(c.name_color, alpha), false);
        batch.scale_since(start, nx, ny, NAME_SCALE, NAME_SCALE);
    }
    if glow > 0.0 {
        let row = if k == 2 { 1.0 } else { 0.0 };
        let atlas = &game.gui.atlas;
        let names = ["advancementplaques:gui/plaqueeffect", "hplaques:gui/plaqueeffect"];
        if let Some(r) = sub(atlas, names, [0.0, GLOW_H * row, GLOW_W, GLOW_H]) {
            let (gx, gy) = (x - (GLOW_W - W) / 2.0, y - (GLOW_H - H) / 2.0);
            batch.rect_uv(gx, gy, GLOW_W, GLOW_H, r, rgba(255, 255, 255, (glow * 255.0).round() as u8));
        }
    }
}

#[cfg(test)]
mod plaque_tests {
    use super::*;

    #[test]
    fn default_file_parses_to_the_defaults() {
        assert_eq!(Config::from_toml(DEFAULT_FILE), Config::default());
    }

    #[test]
    fn lists_match_ids_namespaces_and_categories() {
        let c = Config::from_toml(
            "whitelist = [\"minecraft\"]\nblacklist = [\"minecraft:story/smelt_iron\", \"mymod:adventure/\"]\ntasks = false\ngoals = false\nchallenges = false",
        );
        assert!(c.wants("minecraft:story/mine_stone", 0));
        assert!(!c.wants("minecraft:story/smelt_iron", 0), "blacklist wins over whitelist");
        assert!(!c.wants("mymod:adventure/x", 2));
        assert!(!c.wants("other:a/b", 1), "kind off, not whitelisted");
        assert!(!c.wants("", 0), "an unknown id follows its kind");
    }

    #[test]
    fn whitelist_does_not_restrict_other_advancements() {
        // Observed in the Fabric mod: a whitelist only adds plaques, the kinds still apply.
        let c = Config::from_toml("whitelist = [\"minecraft:story/mine_stone\"]");
        assert!(c.wants("minecraft:story/smelt_iron", 0));
    }

    #[test]
    fn multi_line_arrays_colours_and_ranges() {
        let c = Config::from_toml(
            "blacklist = [\n  \"a:b\",\n  \"c\"\n]\ntitle_color = \"#FFFF0000\"\nname_color = \"#00FF00\"\ndistance = 2\ntask_duration = 3.0",
        );
        assert_eq!(c.blacklist, ["a:b", "c"]);
        assert_eq!(c.title_color, 0xFFFF_0000);
        assert_eq!(c.name_color, 0xFF00_FF00);
        assert_eq!(c.distance, 8.0, "clamped to the range");
        assert_eq!(c.duration[0], 3.0);
    }

    #[test]
    fn timing_follows_the_measured_curve() {
        let c = Config::default();
        assert_eq!(alphas(&c, 0, 0.0), (0.0, 0.0));
        assert_eq!(alphas(&c, 0, 0.25), (0.0, 0.5), "only the glow rises");
        assert_eq!(alphas(&c, 0, 0.5), (1.0, 1.0), "the plaque is whole at the glow's peak");
        assert_eq!(alphas(&c, 2, 1.0), (0.0, 0.8), "a challenge's glow rises over 1.25 s");
        assert_eq!(alphas(&c, 0, 1.25), (1.0, 0.5));
        assert_eq!(alphas(&c, 0, 3.0), (1.0, 0.0));
        assert_eq!(alphas(&c, 0, 7.5), (0.5, 0.0));
        assert_eq!(alphas(&c, 0, 8.0), (0.0, 0.0));
    }

    #[test]
    fn plaque_box_sits_one_pixel_above_the_distance() {
        let mut c = Config::default();
        assert_eq!(origin(&c, 640.0, 400.0), [192.0, 15.0]);
        c.on_top = false;
        c.horizontal_offset = 60.0;
        c.distance = 16.0;
        assert_eq!(origin(&c, 640.0, 400.0), [252.0, 351.0]);
    }
}
