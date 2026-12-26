//! **On the screen while you run a course** (`sim::targets`): the clock, high
//! and large; your best, the hunter's time and how many are left; the one
//! line of teaching; the keys. On the last target the clock stops and says
//! how you did.

use bevy::prelude::*;

use crate::records::Records;
use crate::{Sim, typeface};

const INK: Color = Color::srgb(0.95, 0.97, 1.0);
const SOFT: Color = Color::srgb(0.80, 0.85, 0.93);
const WON: Color = Color::srgb(1.0, 0.82, 0.25);
/// What stands behind the words, so they read on a bright sky.
const BACK: Color = Color::srgba(0.03, 0.05, 0.09, 0.55);

pub struct CourseHudPlugin;

impl Plugin for CourseHudPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Records::load())
            .add_systems(Startup, setup)
            .add_systems(Update, update);
    }
}

#[derive(Component)]
struct Panel;

#[derive(Component, Clone, Copy, PartialEq)]
enum Line {
    Name,
    Clock,
    Times,
    Verdict,
    Teaching,
    Keys,
}

fn setup(mut commands: Commands) {
    commands
        .spawn((
            Panel,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(4.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(BACK),
                BorderRadius::all(Val::Px(10.0)),
            ))
            .with_children(|card| {
                for (line, size, colour) in [
                    (Line::Name, 15.0, SOFT),
                    (Line::Clock, 46.0, INK),
                    (Line::Verdict, 24.0, WON),
                    (Line::Times, 17.0, INK),
                    (Line::Teaching, 18.0, WON),
                    (Line::Keys, 13.0, SOFT),
                ] {
                    card.spawn((
                        line,
                        Text::new(""),
                        typeface::reading(size),
                        typeface::SHADOW,
                        TextColor(colour),
                    ));
                }
            });
        });
}

/// Seconds and hundredths.
pub fn clock(frames: u32) -> String {
    let cs = frames as u64 * 100 / sim::TICK_HZ as u64;
    format!("{}.{:02}", cs / 100, cs % 100)
}

fn update(
    sim: Res<Sim>,
    mut records: ResMut<Records>,
    front: Res<crate::front::Front>,
    mut panel: Query<&mut Node, With<Panel>>,
    mut lines: Query<(&Line, &mut Text, &mut Node, &mut TextColor), Without<Panel>>,
) {
    let Some(s) = sim.cur.standing_course() else {
        for mut node in &mut panel {
            node.display = Display::None;
        }
        return;
    };
    let me = sim.local_player();
    records.watch(&sim.cur, me, sim.driver.online());
    // Not over a menu: the courses' page says the times itself.
    for mut node in &mut panel {
        node.display = if front.up() {
            Display::None
        } else {
            Display::Flex
        };
    }
    let finish = records.finish;
    let best = records.best(s.course);
    let watching = s.runner != me;
    for (line, mut text, mut node, mut colour) in &mut lines {
        let (words, ink) = match line {
            Line::Name => {
                // Which of its class's courses this is.
                let own = |c: &&sim::targets::Course| c.class == s.course.class;
                let all = sim::targetcourses::COURSES.iter().filter(own).count();
                let at = sim::targetcourses::COURSES[..s.number]
                    .iter()
                    .filter(own)
                    .count();
                (format!("{}   {} of {all}", s.course.name, at + 1), SOFT)
            }
            Line::Clock => (clock(s.clock), if s.time.is_some() { WON } else { INK }),
            Line::Verdict => (
                match (finish, s.time) {
                    (Some(f), Some(t)) => {
                        let hunter = if t <= s.course.hunter() {
                            "you beat the hunter"
                        } else {
                            "the hunter was faster"
                        };
                        if f.is_best() {
                            format!("NEW BEST -- {hunter}")
                        } else {
                            hunter.to_string()
                        }
                    }
                    _ => String::new(),
                },
                WON,
            ),
            Line::Times => {
                // At the finish, the best it was run against.
                let shown = match finish {
                    Some(f) => f.before,
                    None => best,
                };
                let mine = shown.map_or("--".to_string(), clock);
                let left = if s.time.is_some() {
                    String::new()
                } else {
                    format!("     left {}", s.left)
                };
                (
                    format!("best {mine}     hunter {}{left}", clock(s.course.hunter())),
                    INK,
                )
            }
            Line::Teaching => (
                if s.time.is_some() {
                    String::new()
                } else if watching {
                    "You are watching. Z takes the next turn.".to_string()
                } else {
                    s.course.line.to_string()
                },
                WON,
            ),
            Line::Keys => (
                if s.time.is_some() {
                    "X  next course      Z  again".to_string()
                } else {
                    "Z  again      X  next      Shift+X  previous".to_string()
                },
                SOFT,
            ),
        };
        node.display = if words.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if text.0 != words {
            text.0 = words;
        }
        colour.0 = ink;
    }
}
