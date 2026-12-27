//! **The moves a part needs, shown before they are needed** (`sim::targets`
//! `Hint`, `Mark::needs`): under the course's panel, the move's name and its
//! inputs drawn with the same mouse and key caps the move tiles use
//! (`tiles::mouse_lit`), side by side, a held button marked held. They are up
//! as the part stands -- and again after a send-back to it -- and go as the
//! target each is for is broken. What a blow needs is read off its target's own
//! mark; what is not a blow (the spear jump's forward, the dash to the shadow)
//! is the part's own entry. No text beyond the name, no mode, no sound.

use bevy::prelude::*;
use sim::targets::Glyph;

use crate::{Sim, tiles, typeface};

pub struct CourseHintPlugin;

impl Plugin for CourseHintPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, update);
    }
}

#[derive(Component)]
struct Card;

/// Where it hangs, under the course's panel at 1280 x 760 (px).
const TOP: f32 = 232.0;
const RIGHT: f32 = 14.0;

fn setup(mut commands: Commands) {
    commands.spawn((
        Card,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(TOP),
            right: Val::Px(RIGHT),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(5.0),
            display: Display::None,
            ..default()
        },
    ));
}

/// One thing shown: the move's name and its inputs.
#[derive(Clone, PartialEq)]
struct Shown {
    name: String,
    inputs: &'static [Glyph],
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
        .filter(|h| stands(h.target as usize))
        .map(|h| Shown {
            name: h.name.to_string(),
            inputs: h.inputs,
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
            name: format!("{}{}", needs.name, needs.how),
            inputs: needs.inputs,
        };
        if !out.contains(&one) {
            out.push(one);
        }
    }
    out
}

fn update(
    sim: Res<Sim>,
    front: Res<crate::front::Front>,
    mut commands: Commands,
    mut card: Query<(Entity, &mut Node), With<Card>>,
    mut was: Local<Vec<Shown>>,
) {
    let Ok((root, mut node)) = card.single_mut() else {
        return;
    };
    let now = if front.up() { Vec::new() } else { shown(&sim) };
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
                    column_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.0)),
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                    ..default()
                },
                BorderColor(tiles::EDGE),
                BorderRadius::all(Val::Px(4.0)),
                BackgroundColor(tiles::GROUND),
            ))
            .with_children(|row| {
                word(row, &format!("{}:", one.name), typeface::GOLD, 15.0);
                let mut after_then = false;
                for (k, glyph) in one.inputs.iter().enumerate() {
                    match glyph {
                        Glyph::Then => {
                            word(row, ",", typeface::CREAM, 15.0);
                            after_then = true;
                            continue;
                        }
                        _ if k > 0 && !after_then => word(row, "+", typeface::CREAM, 15.0),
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
                padding: UiRect::axes(Val::Px(6.0), Val::Px(0.0)),
                min_height: Val::Px(24.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor(typeface::CREAM),
            BorderRadius::all(Val::Px(4.0)),
        ))
        .with_children(|cap| {
            cap.spawn((
                Text::new(name.to_string()),
                typeface::reading(13.0),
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
        Glyph::Click(c) => tiles::mouse_lit(row, button(c)),
        Glyph::Hold(c) => {
            tiles::mouse_lit(row, button(c));
            word(row, "hold", typeface::CREAM, 13.0);
        }
        Glyph::Key(name) => cap(row, name),
        Glyph::Tap(name) => {
            word(row, "tap", typeface::CREAM, 13.0);
            cap(row, name);
        }
        Glyph::Then => {}
    }
}
