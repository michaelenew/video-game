//! **On the screen while you run a course** (`sim::targets`): the clock, high
//! and large, in the top right corner where no target stands behind it (the
//! middle of the top is where the high ones are); your best, the hunter's time and how many are left; the one
//! line of teaching; the keys. On the last target the clock stops and says
//! how you did.

use bevy::prelude::*;
use sim::targets::{Click, Mark, Medal, Use};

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
/// **A medal's metal**, rim, face and shine, as the disc is drawn here and in
/// the courses' list. Nothing in the palette crate is a metal: three are
/// picked, a yellow, a cool grey and an orange brown, so that they tell apart
/// at the list's small size.
pub fn metal(medal: Medal) -> [[u8; 3]; 3] {
    match medal {
        Medal::Gold => [[176, 124, 16], [244, 196, 48], [255, 236, 150]],
        Medal::Silver => [[110, 118, 130], [198, 206, 216], [244, 247, 252]],
        Medal::Bronze => [[110, 60, 26], [192, 118, 58], [232, 170, 112]],
    }
}

/// The disc beside the finish time: how tall the digits are.
const DISC: f32 = 46.0;

/// What stands behind the words, so they read on a bright sky.
const BACK: Color = Color::srgba(0.03, 0.05, 0.09, 0.55);

pub struct CourseHudPlugin;

impl Plugin for CourseHudPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Records::load())
            .add_systems(Startup, setup)
            .add_systems(Update, (update, disc, camp_prompt.after(crate::tick_sim)));
    }
}

#[derive(Component)]
struct Panel;

#[derive(Component)]
struct CampPrompt;

/// The medal disc by the clock, and its parts: rim (the disc itself), face
/// and shine.
#[derive(Component, Clone, Copy, PartialEq)]
enum Disc {
    Rim,
    Face,
    Shine,
}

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
                    max_width: Val::Px(390.0),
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
                    (Line::Keys, 13.0, SOFT),
                ] {
                    let text = (
                        line,
                        Text::new(""),
                        typeface::reading(size),
                        typeface::SHADOW,
                        TextColor(colour),
                        TextLayout::new_with_justify(JustifyText::Right),
                    );
                    if line != Line::Clock {
                        card.spawn(text);
                        continue;
                    }
                    // The clock, with the medal's disc to its left.
                    card.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Disc::Rim,
                            Node {
                                width: Val::Px(DISC),
                                height: Val::Px(DISC),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderRadius::MAX,
                        ))
                        .with_children(|rim| {
                            let part = |kind, inset: f32, size: f32| {
                                (
                                    kind,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(inset),
                                        top: Val::Px(inset),
                                        width: Val::Px(size),
                                        height: Val::Px(size),
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                    BorderRadius::MAX,
                                )
                            };
                            // The face inside the rim, and a highlight on
                            // its upper left.
                            rim.spawn(part(Disc::Face, DISC * 0.12, DISC * 0.76));
                            rim.spawn(part(Disc::Shine, DISC * 0.22, DISC * 0.30));
                        });
                        row.spawn(text);
                    });
                }
            });
        });
    commands.spawn((
        CampPrompt,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(15.0),
            left: Val::Percent(30.0),
            right: Val::Percent(30.0),
            display: Display::None,
            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(BACK),
        BorderRadius::all(Val::Px(8.0)),
        Text::new(""),
        typeface::reading(18.0),
        typeface::SHADOW,
        TextColor(WON),
        TextLayout::new_with_justify(JustifyText::Center),
    ));
}

/// Whether a fighter is at the Harrowgate training teacher.
pub fn near_teacher(world: &sim::state::World, who: usize) -> bool {
    sim::targets::near_teacher(world, who)
}

fn camp_prompt(sim: Res<Sim>, mut prompt: Query<(&mut Node, &mut Text), With<CampPrompt>>) {
    let line = crate::camp::guidance::prompt(&sim.cur, sim.local_player());
    for (mut node, mut text) in &mut prompt {
        node.display = if line.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if let Some(line) = line
            && text.0 != line
        {
            *text = Text::new(typeface::set(line));
        }
    }
}

/// What a mark asks for, in words. Nothing for straw, which refuses nobody.
pub fn wants(class: sim::Class, mark: Mark) -> Option<String> {
    let champion = class == sim::Class::Champion;
    let (button, with) = match (mark.click?, champion) {
        (Click::Left, true) => ("left", " with the sword"),
        (Click::Middle, true) => ("middle", " with the hammer"),
        (Click::Right, true) => ("right", " with the spear"),
        (Click::Left, false) => ("left", ""),
        (Click::Middle, false) => ("middle", ""),
        (Click::Right, false) => ("right", ""),
    };
    Some(match mark.using {
        Use::Any | Use::Never => format!("Use the {button} button to hit that target{with}."),
        Use::Tap => format!("Tap the {button} button to hit that target{with}."),
        Use::Held => format!("Hold the {button} button to hit that target{with}."),
        Use::Third => {
            format!("Tap the {button} button twice, then hold it, to hit that target{with}.")
        }
        Use::Air => format!("Press the {button} button in the air to hit that target{with}."),
        Use::Takeoff => format!("Press Space with the {button} button to hit that target{with}."),
        Use::Beat => format!(
            "Press the {button} button again as the bar reaches the gold to hit that target{with}."
        ),
        Use::Lit => {
            format!("Blow wind through a flame with the {button} button to hit that target.")
        }
    })
}

/// What a part's line says that the bar's move does not: the sentence that
/// begins "If you" (the send-back), or nothing.
fn consequence(line: &str) -> &str {
    line.find("If you").map_or("", |at| &line[at..])
}

/// Seconds and hundredths.
/// The three medal times, as the record is shown.
pub fn medal_line(course: &sim::targets::Course) -> String {
    let [gold, silver, bronze] = course.medal_times();
    format!(
        "gold {}  silver {}  bronze {}",
        clock(gold),
        clock(silver),
        clock(bronze)
    )
}

pub fn clock(frames: u32) -> String {
    let cs = frames as u64 * 100 / sim::TICK_HZ as u64;
    format!("{}.{:02}", cs / 100, cs % 100)
}

/// Colour the disc by the medal the finish earned; none when it earned none.
fn disc(
    sim: Res<Sim>,
    records: Res<Records>,
    mut discs: Query<(&Disc, &mut Node, &mut BackgroundColor)>,
) {
    let earned = sim.cur.standing_course().and_then(|s| {
        let t = s.time?;
        records.finish?;
        s.course.medal(t)
    });
    for (part, mut node, mut fill) in &mut discs {
        if *part == Disc::Rim {
            node.display = if earned.is_some() {
                Display::Flex
            } else {
                Display::None
            };
        }
        let Some(medal) = earned else { continue };
        let [rim, face, shine] = metal(medal);
        let [r, g, b] = match part {
            Disc::Rim => rim,
            Disc::Face => face,
            Disc::Shine => shine,
        };
        let alpha = if *part == Disc::Shine { 150 } else { 255 };
        fill.0 = Color::srgba_u8(r, g, b, alpha);
    }
}

fn update(
    sim: Res<Sim>,
    mut records: ResMut<Records>,
    front: Res<crate::front::Front>,
    bar: Res<crate::course_hint::Bar>,
    mut spent: Local<(bool, u32)>,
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
            wants(s.course.class, target.asks(c.health))
        });
    // **What sent you back**, for a second: it says what to do.
    let back = s
        .failed
        .filter(|(_, since)| *since < SAYS && s.time.is_none())
        .map(|(why, _)| sim::targets::says_after(s.course.slug, s.section, why).to_string());
    // **A failed structure jump has no send-back**: she rose on her stones and
    // is back on the floor. For a second after she lands, say what to do (the
    // message only; nothing in the simulation changes).
    let runner = &sim.cur.players[s.runner];
    let stones = matches!(
        runner.mechanic,
        sim::class::Mechanic::Structures(slots) if slots.iter().any(Option::is_some)
    );
    let height = runner.pos.y.to_f32_for_render();
    if stones && height > 2.0 {
        *spent = (true, 0);
    } else if spent.0 && height < 0.5 {
        spent.1 += 1;
    }
    let missed = (s.course.slug == "structure" && spent.0 && height < 0.5 && spent.1 < SAYS)
        .then(|| sim::targets::says_after("structure", 0, sim::targets::Why::Slow).to_string());
    if s.course.slug != "structure" || s.time.is_some() || height > 20.0 {
        *spent = (false, 0);
    }
    let wanted = back.or(missed).or(wanted);
    // The full scorecard obscures the high targets at playtest resolution.
    // Save medal thresholds and records for the end of a story lesson.
    let learning = sim.cur.harrow_hunt_laid() && s.time.is_none();
    for (line, mut text, mut node, mut colour, mut font) in &mut lines {
        if *line == Line::Clock {
            font.font_size = if learning {
                32.0
            } else {
                CLOCK + CLOCK * 0.45 * beat
            };
        }
        let (words, ink) = match line {
            Line::Name if learning => (format!("{}   left {}", s.course.name, s.left), SOFT),
            Line::Times if learning => (String::new(), INK),
            Line::Name => {
                // Which of its class's courses this is.
                let own = |c: &&sim::targets::Course| c.class == s.course.class;
                let all = sim::targetcourses::COURSES.iter().filter(own).count();
                let at = sim::targetcourses::COURSES[..s.number]
                    .iter()
                    .filter(own)
                    .count();
                let name = s.course.name;
                (
                    format!("The training yard\n{name}   {} of {all}", at + 1),
                    SOFT,
                )
            }
            Line::Clock => (clock(s.clock), if s.time.is_some() { WON } else { INK }),
            Line::Verdict => (
                match (finish, s.time) {
                    (Some(f), Some(t)) => {
                        let medal = s.course.medal(t).map_or_else(
                            || "no medal".to_string(),
                            |m| format!("{} medal", m.name()),
                        );
                        if f.is_best() {
                            format!("New best time, {medal}.")
                        } else {
                            format!("{}{}.", medal[..1].to_uppercase(), &medal[1..])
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
                (format!("{mine}    {}{left}", medal_line(s.course)), INK)
            }
            Line::Teaching if wanted.is_some() && s.time.is_none() => {
                (wanted.clone().unwrap_or_default(), WRONG)
            }
            Line::Teaching => (
                if s.time.is_some() {
                    String::new()
                } else if watching {
                    "You are watching. Press Z to take the next turn.".to_string()
                } else {
                    // **Printed once**: while the bar says the move, the panel
                    // keeps to its consequence.
                    let line = s.course.says(s.section);
                    if bar.0 {
                        consequence(line).to_string()
                    } else {
                        line.to_string()
                    }
                },
                WON,
            ),
            Line::Keys => (
                if s.time.is_some() {
                    if sim.cur.harrow_hunt_laid()
                        && sim::targetcourses::COURSES
                            .iter()
                            .position(|course| course.class == s.course.class)
                            == Some(s.number)
                    {
                        "X  next course    Z  again    Shift+X  return to camp".to_string()
                    } else {
                        "X  next course      Z  again".to_string()
                    }
                } else if sim.cur.harrow_hunt_laid()
                    && sim::targetcourses::COURSES
                        .iter()
                        .position(|course| course.class == s.course.class)
                        == Some(s.number)
                {
                    "Z  again    X  next    Shift+X  return to camp".to_string()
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
        // As the rest of the HUD sets its words: `--` is the printer's dash.
        let words = typeface::set(&words);
        if text.0 != words {
            text.0 = words;
        }
        colour.0 = ink;
    }
}
