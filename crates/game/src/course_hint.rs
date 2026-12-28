//! **The moves a part needs, shown before they are needed** (`sim::targets`
//! `Hint`, `Mark::needs`): under the course's panel, the move's name and its
//! inputs drawn with the same mouse and key caps the move tiles use
//! (`tiles::mouse_lit`), side by side, a held button marked held. They are up
//! as the part stands -- and again after a send-back to it -- and go as the
//! target each is for is broken. What a blow needs is read off its target's own
//! mark; what is not a blow (the spear jump's forward, the dash to the shadow)
//! is the part's own entry. No text beyond the name, no mode, no sound.

use bevy::prelude::*;
use sim::targets::{Glyph, Until};

use crate::{Sim, tiles, typeface};

pub struct CourseHintPlugin;

impl Plugin for CourseHintPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bar>()
            .add_systems(Startup, setup)
            .add_systems(Update, (update, light_the_window));
    }
}

#[derive(Component)]
struct Card;

/// **Is the bar showing a move now?** The panel (`course_hud`) prints a part's
/// line once: while the bar says the move, it keeps to what the bar does not,
/// the part's consequence ("If you fall ...").
#[derive(Resource, Default)]
pub struct Bar(pub bool);

/// A key cap that lights only in the last `frames` of a ride
/// (`Glyph::Window`): on the cap's border, and on its word.
#[derive(Component)]
struct Windowed(u8);

/// The gap between the hint and the row of tiles under it (px).
const GAP: f32 = 8.0;

fn setup(mut commands: Commands) {
    commands.spawn((
        Card,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(120.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(5.0),
            display: Display::None,
            ..default()
        },
    ));
}

/// How much larger than the tiles' it is drawn: it is read from across the
/// screen, not from the row of tiles at the hand.
const GROW: f32 = 1.5;

/// What `update` keeps between frames: what is drawn now, and the moves made
/// once in this stand of the part.
#[derive(Default)]
struct Kept {
    was: Vec<Shown>,
    done: (u32, Vec<Until>),
}

/// One thing shown: the move's name and its inputs, and when it is done.
#[derive(Clone, PartialEq)]
struct Shown {
    name: String,
    inputs: &'static [Glyph],
    until: Until,
    /// Where it stands in the part's order.
    key: u8,
}

/// What the part standing shows now: its own entries whose targets stand, then
/// the blows its targets ask for that no tile says, once each.
fn shown(sim: &Sim) -> Vec<Shown> {
    let Some(now) = sim.cur.standing_course() else {
        return Vec::new();
    };
    if now.time.is_some() {
        return Vec::new();
    }
    let course = now.course;
    let class = course.class;
    let stands = |i: usize| sim.cur.critters.get(i).is_some_and(|c| c.alive());
    let part = if course.sections.is_empty() {
        0
    } else {
        now.section
    };
    let mut out: Vec<Shown> = course
        .hints(part)
        .iter()
        .filter(|h| match h.until {
            Until::Broken(i) => stands(i as usize),
            Until::Reached { .. } => true,
        })
        .map(|h| Shown {
            name: h.name.to_string(),
            inputs: h.inputs,
            until: h.until,
            key: h.before,
        })
        .collect();
    for (i, target) in course.targets.iter().enumerate() {
        if target.wave != part || target.wrong() || !stands(i) {
            continue;
        }
        let asked = target.asks(sim.cur.critters[i].health);
        let Some(needs) = asked.needs(class) else {
            continue;
        };
        let one = Shown {
            name: needs.name.to_string(),
            inputs: needs.inputs,
            until: Until::Broken(i as u8),
            key: i as u8,
        };
        if !out.contains(&one) {
            out.push(one);
        }
    }
    // One at a time, the next thing to do first: a blow's at its target's
    // place in the table, a movement's before the target it is for.
    out.sort_by_key(|one| one.key);
    // Only the next target's: the bar never skips ahead to a later one's.
    let next = course.next_target(part, stands);
    out.retain(|one| Some(one.key as usize) == next);
    out
}

fn update(
    sim: Res<Sim>,
    front: Res<crate::front::Front>,
    mut commands: Commands,
    screen: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut card: Query<(Entity, &mut Node), With<Card>>,
    mut kept: Local<Kept>,
    mut bar: ResMut<Bar>,
) {
    let Kept { was, done } = &mut *kept;
    let Ok((root, mut node)) = card.single_mut() else {
        return;
    };
    let mut now = if front.up() { Vec::new() } else { shown(&sim) };
    // A move made once is done for this stand of the part: forgotten with a
    // send-back or the next part, so it shows again where it is needed.
    if let Some(s) = sim.cur.standing_course() {
        let key = s.number as u32 * 1000 + s.section as u32 * 100 + s.failures as u32;
        if done.0 != key {
            *done = (key, Vec::new());
        }
        let feet = sim.cur.players[s.runner].pos;
        for one in &now {
            if let Until::Reached { at, within } = one.until {
                let (dx, dz) = (
                    feet.x.to_f32_for_render() * 100.0 - at.0 as f32,
                    feet.z.to_f32_for_render() * 100.0 - at.1 as f32,
                );
                if dx * dx + dz * dz <= (within * within) as f32 && !done.1.contains(&one.until) {
                    done.1.push(one.until);
                }
            }
        }
        now.retain(|one| !done.1.contains(&one.until));
    }
    now.truncate(1);
    if bar.0 != !now.is_empty() {
        bar.0 = !now.is_empty();
    }
    // Centred, just above the row of move tiles.
    if let Ok(window) = screen.single() {
        let up = Val::Px((tiles::clear(window.width(), window.height()) + GAP).round());
        if node.bottom != up {
            node.bottom = up;
        }
    }
    node.display = if now.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if *was == now {
        return;
    }
    commands.entity(root).despawn_related::<Children>();
    commands.entity(root).with_children(|card| {
        for one in &now {
            card.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(9.0),
                    border: UiRect::all(Val::Px(1.0)),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                    ..default()
                },
                BorderColor(tiles::EDGE),
                BorderRadius::all(Val::Px(4.0)),
                BackgroundColor(tiles::GROUND),
            ))
            .with_children(|row| {
                word(row, &format!("{}:", one.name), typeface::GOLD, 15.0 * GROW);
                let mut after_then = false;
                for (k, glyph) in one.inputs.iter().enumerate() {
                    match glyph {
                        Glyph::Then => {
                            word(row, "then", typeface::CREAM, 15.0 * GROW);
                            after_then = true;
                            continue;
                        }
                        _ if k > 0 && !after_then => word(row, "+", typeface::CREAM, 15.0 * GROW),
                        _ => {}
                    }
                    after_then = false;
                    draw(row, *glyph);
                }
            });
        }
    });
    *was = now;
}

/// **A windowed key is a filled key in three stages**, read at a glance in a
/// quarter-second ride: a dim grey cap while its window is shut; a pale cream
/// cap with dark lettering in the lead before it opens; and a solid gold cap
/// with dark lettering and a thick pale border while a press counts.
struct Cap {
    fill: Color,
    edge: Color,
    ink: Color,
    border: f32,
}

const DARK: Cap = Cap {
    fill: Color::srgba(0.20, 0.20, 0.21, 0.85),
    edge: Color::srgb(0.38, 0.38, 0.40),
    ink: Color::srgb(0.55, 0.55, 0.57),
    border: 1.0,
};
const READY: Cap = Cap {
    fill: Color::srgb(0.95, 0.92, 0.80),
    edge: Color::srgb(0.98, 0.96, 0.88),
    ink: Color::srgb(0.17, 0.13, 0.07),
    border: 1.0,
};
const BRIGHT: Cap = Cap {
    fill: Color::srgb(1.0, 0.76, 0.08),
    edge: Color::srgb(1.0, 0.96, 0.62),
    ink: Color::srgb(0.10, 0.07, 0.02),
    border: 4.0,
};

/// **Light the keys that count only now**: dark, pale in the lead, bright while
/// a press counts, read each frame from the runner's own state.
fn light_the_window(
    sim: Res<Sim>,
    mut caps: Query<(&Windowed, &mut BorderColor, &mut BackgroundColor, &mut Node)>,
    mut words: Query<(&Windowed, &mut TextColor)>,
) {
    let runner = sim
        .cur
        .standing_course()
        .map(|s| &sim.cur.players[s.runner]);
    let (haul, open) = runner.map_or((0, false), |p| (p.haul, sim::dual::jump_window_open(p)));
    let cap = |ready: u8| match sim::targets::window_light(ready, haul, open) {
        sim::targets::Light::Dark => &DARK,
        sim::targets::Light::Ready => &READY,
        sim::targets::Light::Bright => &BRIGHT,
    };
    for (window, mut border, mut fill, mut node) in caps.iter_mut() {
        let now = cap(window.0);
        if border.0 != now.edge {
            border.0 = now.edge;
        }
        if fill.0 != now.fill {
            fill.0 = now.fill;
        }
        // The same footprint: a thicker border takes it from the padding.
        let (edge, pad) = (now.border, 10.0 - now.border);
        if node.border != UiRect::all(Val::Px(edge)) {
            node.border = UiRect::all(Val::Px(edge));
            node.padding = UiRect::axes(Val::Px(pad), Val::Px(0.0));
        }
    }
    for (window, mut text) in words.iter_mut() {
        let now = cap(window.0).ink;
        if text.0 != now {
            text.0 = now;
        }
    }
}

fn word(row: &mut ChildSpawnerCommands, words: &str, ink: Color, size: f32) {
    row.spawn((
        Text::new(typeface::set(words)),
        typeface::reading(size),
        TextColor(ink),
        TextLayout::new_with_no_wrap(),
    ));
}

/// One input: a mouse with its button filled, or a key cap with its name; a
/// held button says so, and a tapped key says that.
fn draw(row: &mut ChildSpawnerCommands, glyph: Glyph) {
    let cap = |row: &mut ChildSpawnerCommands, name: &str| {
        row.spawn((
            Node {
                border: UiRect::all(Val::Px(1.0)),
                padding: UiRect::axes(Val::Px(9.0), Val::Px(0.0)),
                min_height: Val::Px(24.0 * GROW),
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor(typeface::CREAM),
            BorderRadius::all(Val::Px(4.0)),
        ))
        .with_children(|cap| {
            cap.spawn((
                Text::new(name.to_string()),
                typeface::reading(13.0 * GROW),
                TextColor(typeface::GOLD),
                TextLayout::new_with_no_wrap(),
            ));
        });
    };
    let button = |click: sim::targets::Click| match click {
        sim::targets::Click::Left => "L",
        sim::targets::Click::Middle => "M",
        sim::targets::Click::Right => "R",
    };
    match glyph {
        Glyph::Click(c) => tiles::mouse_lit(row, button(c), GROW),
        Glyph::Hold(c) => {
            tiles::mouse_lit(row, button(c), GROW);
            word(row, "hold", typeface::CREAM, 13.0 * GROW);
        }
        Glyph::Key(name) => cap(row, name),
        Glyph::Tap(name) => {
            word(row, "tap", typeface::CREAM, 13.0 * GROW);
            cap(row, name);
        }
        Glyph::Window(name, ready) => {
            row.spawn((
                Windowed(ready),
                Node {
                    border: UiRect::all(Val::Px(1.0)),
                    padding: UiRect::axes(Val::Px(9.0), Val::Px(0.0)),
                    min_height: Val::Px(24.0 * GROW),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor(DARK.edge),
                BackgroundColor(DARK.fill),
                BorderRadius::all(Val::Px(4.0)),
            ))
            .with_children(|cap| {
                cap.spawn((
                    Windowed(ready),
                    Text::new(name.to_string()),
                    typeface::reading(13.0 * GROW),
                    TextColor(DARK.ink),
                    TextLayout::new_with_no_wrap(),
                ));
            });
        }
        Glyph::Then => {}
    }
}
