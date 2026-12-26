//! **On the screen while you run a course** (`sim::targets`): the clock, high
//! and large, in the top right corner where no target stands behind it (the
//! middle of the top is where the high ones are); your best, the hunter's time and how many are left; the one
//! line of teaching; the keys. On the last target the clock stops and says
//! how you did.

use bevy::prelude::*;
use sim::targets::{Click, Mark, Use, Why};

use crate::records::Records;
use crate::{Sim, typeface};

/// Frames the line that says why you were sent back stays up.
const SAYS: u32 = 75;

/// The clock's size.
const CLOCK: f32 = 56.0;

const INK: Color = Color::srgb(0.95, 0.97, 1.0);
const SOFT: Color = Color::srgb(0.80, 0.85, 0.93);
/// The line that answers a wrong blow.
const WRONG: Color = Color::srgb(1.0, 0.55, 0.45);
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
    Why,
    Keys,
}

fn setup(mut commands: Commands) {
    commands
        .spawn((
            Panel,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                right: Val::Px(14.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    max_width: Val::Px(330.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(BACK),
                BorderRadius::all(Val::Px(10.0)),
            ))
            .with_children(|card| {
                for (line, size, colour) in [
                    (Line::Name, 15.0, SOFT),
                    (Line::Clock, CLOCK, INK),
                    (Line::Verdict, 24.0, WON),
                    (Line::Times, 17.0, INK),
                    (Line::Teaching, 18.0, WON),
                    (Line::Why, 16.0, INK),
                    (Line::Keys, 13.0, SOFT),
                ] {
                    card.spawn((
                        line,
                        Text::new(""),
                        typeface::reading(size),
                        typeface::SHADOW,
                        TextColor(colour),
                        TextLayout::new_with_justify(JustifyText::Right),
                    ));
                }
            });
        });
}

/// What to do about what sent you back.
pub fn sent_back(why: Why) -> &'static str {
    match why {
        Why::Slow => "Too slow: keep the blows coming.",
        Why::Shut => "It shut: be quicker.",
        Why::Fell => "You fell: stay up.",
        Why::Wrong => "Not that one: leave the crossed one standing.",
        Why::Order => "Out of order: take the marks as they are shown.",
    }
}

/// What a mark asks for, in words. Nothing for straw, which refuses nobody.
pub fn wants(mark: Mark, class: sim::Class) -> Option<String> {
    let (button, k) = match mark.click? {
        Click::Left => ("left click", 0),
        Click::Middle => ("middle click", 1),
        Click::Right => ("right click", 2),
    };
    // The click's own name, as the tiles under the screen give it.
    let name = sim::moves::clicks(class)[k].name.to_lowercase();
    let how = match mark.using {
        Use::Any => "",
        Use::Tap => ", tapped",
        Use::Held => ", held",
        Use::Air => ", in the air",
        Use::Takeoff => ", with Space, off the floor",
        Use::Beat => ", on the beat: as the bar reaches the gold",
        Use::Never => "",
        Use::Lit => ", burning",
    };
    Some(format!("That one wants {button}, the {name}{how}."))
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
    mut lines: Query<(&Line, &mut Text, &mut Node, &mut TextColor, &mut TextFont), Without<Panel>>,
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
    // **The beat of the finish**: the clock jumps up as it stops and settles.
    let beat = s.time.map_or(0.0, |time| {
        let ended = sim.cur.course[s.runner].started.saturating_sub(1) + time;
        let since = sim.cur.frame.saturating_sub(ended);
        (1.0 - since as f32 / 24.0).max(0.0)
    });
    // **A wrong blow is answered in words too**: what that one wants, for as
    // long as it shakes.
    let wanted = sim
        .cur
        .critters
        .iter()
        .find(|c| c.has(sim::critter::flag::TARGET) && sim::targets::shaking(c) > 0)
        .and_then(|c| {
            let target = s.course.targets.get(c.role as usize)?;
            wants(target.asks(c.health), s.course.class)
        });
    // **What sent you back**, for a second: it says what to do.
    let back = s
        .failed
        .filter(|(_, since)| *since < SAYS && s.time.is_none())
        .map(|(why, _)| sent_back(why).to_string());
    let wanted = back.or(wanted);
    // **The thought behind a section**, while she stands on its checkpoint
    // with nothing of it struck: the first step takes it away, and the clock
    // does not wait for it.
    let why = s
        .course
        .sections
        .get(s.section as usize)
        .filter(|_| {
            let p = &sim.cur.players[s.runner];
            let (at, _) = s.course.checkpoint(s.section);
            let d = p.pos.sub(at);
            let untouched = sim.cur.section_time().is_none_or(|(left, all)| left == all);
            !watching
                && s.time.is_none()
                && untouched
                && sim::V3::new(d.x, sim::Fx::ZERO, d.z)
                    .flat_len()
                    .to_f32_for_render()
                    < 1.5
                && p.vel.flat_len().to_f32_for_render() < 0.5
        })
        .map_or("", |section| section.why);
    for (line, mut text, mut node, mut colour, mut font) in &mut lines {
        if *line == Line::Clock {
            font.font_size = CLOCK + CLOCK * 0.45 * beat;
        }
        let (words, ink) = match line {
            Line::Name => (
                format!(
                    "The training yard\n{}   {} of {}",
                    s.course.name,
                    s.number + 1,
                    sim::targetcourses::COURSES.len()
                ),
                SOFT,
            ),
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
                // At the finish of a new best, the one it beat, if there was
                // one; else the best there is.
                let mine = match finish {
                    Some(f) if f.is_best() => f.before.map_or_else(
                        || format!("best {}", clock(f.time)),
                        |was| format!("was {}", clock(was)),
                    ),
                    _ => format!("best {}", best.map_or("--".to_string(), clock)),
                };
                let left = if s.time.is_some() {
                    String::new()
                } else {
                    format!("    left {}", s.left)
                };
                let left = match s.failures {
                    0 => left,
                    n => format!("{left}    sent back {n}"),
                };
                (
                    format!("{mine}    hunter {}{left}", clock(s.course.hunter())),
                    INK,
                )
            }
            Line::Teaching if wanted.is_some() && s.time.is_none() => {
                (wanted.clone().unwrap_or_default(), WRONG)
            }
            Line::Teaching => (
                if s.time.is_some() {
                    String::new()
                } else if watching {
                    "You are watching. Z takes the next turn.".to_string()
                } else {
                    s.course.says(s.section).to_string()
                },
                WON,
            ),
            Line::Why => (why.to_string(), INK),
            Line::Keys => (
                if s.time.is_some() {
                    "X  next course      Z  again".to_string()
                } else {
                    "Z  again    X  next    Shift+X  previous".to_string()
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
