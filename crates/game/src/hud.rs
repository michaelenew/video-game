//! On-screen state.
//!
//! Health, round wins, and the current action with frames remaining. The frame
//! readout is the part that matters: you cannot judge whether fourteen frames
//! of startup feels right without seeing that it was fourteen.

use bevy::prelude::*;
use sim::class::Mechanic;
use sim::state::{Action, Phase};

const P1: Color = Color::srgb(0.29, 0.66, 1.0);
const P2: Color = Color::srgb(1.0, 0.54, 0.30);
/// The third and fourth seats (2026-10-14): a green and a violet, far from
/// the first two and from the creature's red.
const P3: Color = Color::srgb(0.40, 0.86, 0.46);
const P4: Color = Color::srgb(0.78, 0.50, 1.0);

/// Four more, for seats five to eight: a yellow, a cyan, a pink and a pale
/// grey, each far from the others and from the creature's red. Past eight the
/// palette goes round again: a seat is told apart by its place in the HUD as
/// much as by its hue.
const P5: Color = Color::srgb(0.96, 0.86, 0.30);
const P6: Color = Color::srgb(0.30, 0.90, 0.92);
const P7: Color = Color::srgb(1.0, 0.56, 0.80);
const P8: Color = Color::srgb(0.86, 0.86, 0.90);
const PALETTE: [Color; 8] = [P1, P2, P3, P4, P5, P6, P7, P8];

/// **Each seat's colour**, player one first: its fighter's body, and its line
/// in the HUD. As many as there are seats, from [`PALETTE`].
pub const SEAT_COLOURS: [Color; sim::state::MAX_PLAYERS] = {
    let mut all = [P1; sim::state::MAX_PLAYERS];
    let mut i = 0;
    while i < all.len() {
        all[i] = PALETTE[i % PALETTE.len()];
        i += 1;
    }
    all
};

/// **The colour seat `seat` is shown in** in this fight: its own, or on a
/// King of the Hill map its side's -- the colour of the seat leading that
/// side (`sim::versus::side`), so seats one and three are blue and two and
/// four orange, bodies and bars alike.
pub fn seat_colour(w: &sim::World, seat: usize) -> Color {
    let shown = if w.teams() {
        sim::versus::side(seat) as usize
    } else {
        seat
    };
    SEAT_COLOURS[shown % SEAT_COLOURS.len()]
}

/// The row of the third and fourth fighters' health, under the first two;
/// hidden while those seats are empty.
#[derive(Component)]
pub struct SeatRow;
const INK: Color = Color::srgb(0.86, 0.90, 0.96);
/// The frame readout. Dimmer than the fighters' own lines, because it is a
/// developer's instrument rather than part of the fight.
const STEP: Color = Color::srgb(0.62, 0.70, 0.80);
/// The creature. Its health bar reads in the same colour as the ridge, which is
/// the part of it you are trying to reduce.
const QUARRY: Color = Color::srgb(0.86, 0.32, 0.22);
/// Its poise -- how close it is to going over. A different colour because it is
/// a different resource and it refills.
const POISE: Color = Color::srgb(0.98, 0.78, 0.35);
const DIM: Color = Color::srgb(0.52, 0.58, 0.67);
/// The Dual mage's two forces. Read against each other rather than in
/// isolation: the bar is one thing with two ends, so the two colours have to be
/// unmistakable at a glance and at speed.
const DARK: Color = Color::srgb(0.58, 0.36, 0.95);
const LIGHT: Color = Color::srgb(1.0, 0.89, 0.52);
/// The tier marks on the Dual mage's track: where the blink and the second jump
/// begin.
const DEEP: Color = Color::srgb(0.95, 0.35, 0.35);
/// Driven off the end. Nothing else in the HUD is this colour.
const ASCENDED: Color = Color::srgb(1.0, 1.0, 1.0);
/// The Champion's momentum, tier by tier: an ember, *Heated*, *Blazing*, and
/// white when it is full -- the same climb the glow on his weapon makes.
const EMBER: Color = Color::srgb(0.62, 0.24, 0.12);
const HEATED: Color = Color::srgb(0.95, 0.45, 0.15);
const BLAZING: Color = Color::srgb(1.0, 0.78, 0.3);

/// **The Champion's momentum** (exploration 0015): one bar under his health,
/// with the two tier marks on it. Hidden for every other class.
#[derive(Component)]
pub struct MomentumRow(pub usize);

/// Its fill, from the left.
#[derive(Component)]
pub struct MomentumFill(pub usize);

/// **The Champion's tempo bar** (2026-10-20, from play): under his momentum
/// and the same size, the time he has left to throw the next hit of his
/// string, read off `sim::state::tempo`, with two ticks round the Beat -- the
/// sweet spot. Under it, *Hit:* and three pips, one a hit of the string. A
/// training aid for the beat the class is built on; hidden for every other
/// class.
///
/// **One colour, by the hit that is coming.** The bar is the colour of the
/// hit the next press throws -- [`hit_colour`], dull for the first, warmer for
/// the second, vivid for the third -- and pip N is that same colour, filled
/// when hit N lands: landing the hit moves the colour off the bar into its
/// pip. It says nothing about early or late; that is the swing's and the
/// sound's to reward, later.
#[derive(Component)]
pub struct TempoRow(pub usize);

/// The *Hit:* line under it: the label and the three pips.
#[derive(Component)]
pub struct TempoPips(pub usize);

/// One of the three pips: which fighter's, and which hit.
#[derive(Component)]
pub struct TempoPip(pub usize, pub u8);

/// The time left: from now to the end of the window, so it empties from the
/// left and its edge sweeps through the Beat's ticks.
#[derive(Component)]
pub struct TempoFill(pub usize);

/// One of the two ticks round the Beat: its start (`false`) or its end.
#[derive(Component)]
pub struct TempoTick(pub usize, pub bool);

/// The colour of the `n`th hit of his string (0, 1, 2): one hue, more vivid
/// the further into the string it is. The bar wears the one coming next;
/// the pips wear their own.
pub fn hit_colour(n: u8) -> Color {
    match n {
        0 => Color::srgb(0.66, 0.60, 0.50),
        1 => Color::srgb(0.90, 0.66, 0.34),
        _ => Color::srgb(1.0, 0.62, 0.04),
    }
}

#[derive(Component)]
pub struct HealthBar {
    pub who: usize,
    /// The grey segment beside the red: health the Blood mage has lost and can
    /// still get back. Zero width on everybody else, so the bar reads the same
    /// on every class until it does not.
    pub grey: bool,
}

#[derive(Component)]
pub struct StateText(pub usize);

/// How meeting the other player is going, or which side you are once you
/// have. Under the round counter, small: it matters before the fight and at a
/// glance during it.
#[derive(Component)]
pub struct OnlineText;

/// King of the Hill's line: the clocks and the point (`sim::versus`).
#[derive(Component)]
pub struct HillText;

/// The creature's health, and how close it is to losing its footing.
///
/// One row rather than two, because they are read together: the question the
/// player is asking is "can I get it down before it gets me", and poise is the
/// answer to "is it worth climbing right now".
#[derive(Component)]
pub struct QuarryRow;

#[derive(Component)]
pub struct QuarryBar;

#[derive(Component)]
pub struct PoiseBar;

/// The Dual mage's bar: where she sits between the two forces.
///
/// A real bar rather than the number the mechanic line prints, because the
/// number is unreadable in a fight -- it is the thing the player is steering
/// with every click, and steering something you have to read a digit to find is
/// not steering. One per player, hidden for the five classes that have no
/// meter.
#[derive(Component)]
pub struct MeterRow(pub usize);

/// The track, whose border says which force she is **carrying** -- which is a
/// different question from which side of the bar she is on, and the one that
/// decides what her casts are made of.
#[derive(Component)]
pub struct MeterTrack(pub usize);

/// The fill, which runs from the centre out to wherever she is.
#[derive(Component)]
pub struct MeterFill {
    pub who: usize,
    pub force: sim::class::Force,
}

#[derive(Component)]
pub struct RoundText;

#[derive(Component)]
pub struct Banner;

/// The frame readout, under the crosshair while the simulation is paused.
#[derive(Component)]
pub struct StepText;

/// A click-to-cycle class picker, one per player.
///
/// Sits beside that player's health bar because that is where you are already
/// looking to know who is who. The button *is* the class name, so it labels
/// itself and there is nothing to read off elsewhere.
#[derive(Component)]
pub struct ClassButton(pub usize);

/// Whether the pickers are drawn. **F8**, and on by default everywhere.
///
/// They used to be `--dev` only, which meant the one way to change class
/// outside it was Tab -- a key nobody finds without being told, on a game whose
/// six classes are the whole product. Being able to try another one is not a
/// development tool.
#[derive(Resource)]
pub struct ShowClassButtons(pub bool);

impl Default for ShowClassButtons {
    fn default() -> Self {
        ShowClassButtons(true)
    }
}

pub fn setup(mut commands: Commands) {
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Val::Px(18.0)),
            ..default()
        })
        .with_children(|root| {
            // Top: your health, and the round counter beside it. There was a
            // second player's set mirrored on the right once, for two people
            // at one keyboard, which nobody does (2026-10-20): the other
            // fighter -- the dummy, the bot, a person online -- has one bar in
            // the middle, under the round counter, the way a creature does.
            // One column, so the root's spacing does not push the two
            // apart and the bar down onto the valley's line.
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|head| {
                head.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(18.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|top| {
                    spawn_class_button(top, 0, P1);
                    spawn_health(top, 0, P1);
                    top.spawn((
                        Text::new("0 - 0"),
                        TextFont {
                            font_size: 26.0,
                            ..default()
                        },
                        TextColor(INK),
                        RoundText,
                    ));
                });

                // The other fighter's health, centred, the creature's shape.
                head.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    },
                    Visibility::Hidden,
                    RivalRow,
                ))
                .with_children(|row| {
                    spawn_meter(row, 10.0, P2, RivalBar);
                });

                // King of the Hill: both sides' clocks and the point's
                // state, under the bars, empty on every arena without a
                // hill.
                head.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new(""),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(INK),
                        HillText,
                    ));
                });
            });

            // The third and fourth fighters, when there are any: the same
            // bars, a row down.
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(18.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
                Visibility::Hidden,
                SeatRow,
            ))
            .with_children(|row| {
                // Every seat past the first two: its health, its class
                // button, and the class meters the first two have in the
                // rows below -- which a third or fourth player online could
                // not see for themselves when this row was health alone.
                for (seat, &colour) in SEAT_COLOURS.iter().enumerate().skip(2) {
                    row.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(2.0),
                            ..default()
                        },
                        SeatColumn(seat),
                    ))
                    .with_children(|column| {
                        column
                            .spawn(Node {
                                column_gap: Val::Px(12.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|line| {
                                spawn_class_button(line, seat, colour);
                                spawn_health(line, seat, colour);
                            });
                        spawn_bar(column, seat);
                        spawn_momentum(column, seat, 34.0);
                        spawn_tempo(column, seat, 34.0);
                        spawn_heart(column, seat);
                    });
                }
            });

            // The Dual mage's meter, under whichever fighter has one. Same
            // row shape as the health bars above it so the two read as one
            // stack, and hidden outright for a class with no meter.
            root.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(18.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            })
            .with_children(|row| {
                spawn_bar(row, 0);
            });

            // The Champion's momentum, under whichever fighter has it, the
            // same row shape again.
            root.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(18.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            })
            .with_children(|row| {
                // His tempo just under it, in one column with it: the root
                // spreads its rows out, and the two are read together.
                row.spawn(Node {
                    width: Val::Percent(34.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|column| {
                    spawn_momentum(column, 0, 100.0);
                    spawn_tempo(column, 0, 100.0);
                });
            });

            // The Blood mage's heart meter, under whichever fighter has one:
            // a bar, because a number is not read in a fight.
            root.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(18.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(Val::Px(3.0)),
                ..default()
            })
            .with_children(|row| {
                spawn_heart(row, 0);
            });

            // The creature's bars, under the fighters' own. Hidden entirely in
            // a versus match rather than drawn empty: a bar for something that
            // is not there is a thing to wonder about.
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(3.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    ..default()
                },
                Visibility::Hidden,
                QuarryRow,
            ))
            .with_children(|row| {
                spawn_meter(row, 12.0, QUARRY, QuarryBar);
                spawn_meter(row, 5.0, POISE, PoiseBar);
            });

            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                margin: UiRect::top(Val::Px(6.0)),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(STEP),
                    OnlineText,
                ));
            });

            // Middle: the round banner, empty while fighting.
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|mid| {
                mid.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 44.0,
                        ..default()
                    },
                    TextColor(INK),
                    Banner,
                ));
            });

            // Bottom: per-player frame data, and the controls.
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|bottom| {
                bottom.spawn((
                    Text::new("free"),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(P1),
                    StateText(0),
                ));
                // The middle was empty, and it is where the frame readout
                // goes. There was a control legend here once, assembled from
                // every section of the manual at once -- so a Bulwark player
                // read the Champion's three weapons, the Dual mage's two autos
                // and the Reaver's shadow, none of which were theirs. Eleven
                // lines under the crosshair, and most of them wrong for whoever
                // was reading them.
                //
                // This is the opposite case and it is why the space is worth
                // using: it is empty whenever the game is running, it is about
                // the fighter you are actually driving, and it is only there
                // when you asked for it by pausing.
                bottom.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(STEP),
                    StepText,
                ));
            });
        });
}

/// The picker's list: every creature, its trophies and the tempers on offer
/// (world W1 and W2). A text block on the right, small and dim: a developer's
/// harness until there is a world to walk through, not part of the fight.
#[derive(Component)]
pub struct PickerText;

/// Spawned beside the HUD rather than inside its column, so it can sit at the
/// right edge under the health bars without moving anything else.
pub fn setup_picker(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 13.0,
            ..default()
        },
        TextColor(DIM),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(150.0),
            right: Val::Px(18.0),
            ..default()
        },
        PickerText,
    ));
}

/// What the picker's list last said: the hunt, its temper, the trophies, and
/// a jump course's run packed into one number.
type Shown = (Option<sim::species::SpeciesId>, u8, u32, u64);

/// The list, rewritten only when what it says has changed: the hunt, its
/// temper, or the record.
pub fn update_picker(
    sim: Res<crate::Sim>,
    trophies: Res<crate::trophies::Trophies>,
    mut text: Query<&mut Text, With<PickerText>>,
    mut shown: Local<Option<Shown>>,
) {
    // In a jump course the panel is the run: it changes with the arena, the
    // checkpoint, the falls and the clock's tenths.
    let run = sim.cur.course[0];
    let course = sim::course::of(sim.cur.arena).map_or(0, |_| {
        let tenths = (run.clock(sim.cur.frame) * 10 / sim::TICK_HZ) as u64;
        1 + (sim.cur.arena.0 as u64)
            + (run.reached as u64) * 0x100
            + (run.falls as u64) * 0x1_0000
            + tenths * 0x1_0000_0000
    });
    let now = (
        sim.cur.hunted().into_iter().flatten().next(),
        sim.cur.temper(),
        trophies.count(),
        course,
    );
    // A tutorial hall has its own panel where the list would be: the hall
    // this machine's fighter is in, wherever the others are.
    if sim.cur.hall_of(sim.local_player()).is_some() {
        if let Ok(mut t) = text.single_mut() {
            *t = Text::new("");
        }
        *shown = None;
        return;
    }
    if shown.as_ref() == Some(&now) {
        return;
    }
    if let Ok(mut t) = text.single_mut() {
        *t = Text::new(crate::picker::listing(
            &sim.cur,
            &trophies,
            crate::any_temper(),
        ));
    }
    *shown = Some(now);
}

#[derive(Component)]
pub struct RegionText;

/// Spawned only in dev mode, where there is a watchdog to report.
pub fn setup_regions(mut commands: Commands) {
    if !crate::dev_mode() {
        return;
    }
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 12.0,
            ..default()
        },
        TextColor(DIM),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(14.0),
            left: Val::Percent(30.0),
            ..default()
        },
        RegionText,
    ));
}

/// Rewritten every quarter of a second of frames, not every frame: it is a
/// readout, and a string a frame is an allocation a frame.
pub fn update_regions(
    sim: Res<crate::Sim>,
    mut text: Query<&mut Text, With<RegionText>>,
    mut shown: Local<Option<(u32, u32)>>,
) {
    let Ok(mut t) = text.single_mut() else {
        return;
    };
    let ledger = &sim.ledger;
    let seq = ledger.watch().map_or(0, |w| w.seq());
    let now = (ledger.confirmed().unwrap_or(0) / 15, seq);
    if shown.as_ref() == Some(&now) {
        return;
    }
    *shown = Some(now);
    *t = Text::new(region_readout(ledger));
}

fn region_readout(ledger: &regions::Ledger) -> String {
    use std::fmt::Write;
    let g = ledger.grid();
    let m = |v: sim::Fx| v.raw() as f32 / 65536.0;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "regions  hexagon {:.0} m | horizon {:.0} m | overlap {:.0} m{}",
        m(g.size),
        m(g.horizon()),
        m(g.overlap),
        if g.sound() { "" } else { " | UNSOUND" }
    );
    let _ = write!(out, "books");
    for l in ledger.books() {
        let _ = write!(
            out,
            "  {}({},{}) {:04x}",
            if l.mine { "*" } else { "" },
            l.region.q,
            l.region.r,
            l.checksum & 0xffff
        );
    }
    let _ = writeln!(out, " | {} live", ledger.live().len());
    let confirmed = ledger.confirmed().unwrap_or(0);
    let heard = ledger.heard();
    let simulated = heard.iter().filter(|h| h.simulated).count();
    let behind = heard
        .iter()
        .map(|h| confirmed.saturating_sub(h.through))
        .max()
        .unwrap_or(0);
    let _ = writeln!(
        out,
        "heard  {} followed | {simulated} simulated | slowest {behind} frames behind",
        heard.len()
    );
    if let Some(w) = ledger.watch() {
        let _ = write!(out, "watch  {} re-runs", w.reruns);
        for (name, n) in regions::Finding::KINDS.iter().zip(w.counts) {
            let _ = write!(out, " | {name} {n}");
        }
        let _ = writeln!(out);
        for issue in w.issues().take(4) {
            let _ = writeln!(out, "  {issue}");
        }
    }
    out
}

fn spawn_class_button(parent: &mut ChildSpawnerCommands, who: usize, colour: Color) {
    parent.spawn((
        Button,
        Node {
            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BorderColor(colour),
        BorderRadius::all(Val::Px(3.0)),
        BackgroundColor(Color::srgba(0.09, 0.11, 0.14, 0.85)),
        ClassButton(who),
        children![(
            Text::new("—"),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(colour),
            ClassLabel(who),
        )],
    ));
}

/// A bar that fills from the left, with its own tag component.
fn spawn_meter<T: Component>(
    parent: &mut ChildSpawnerCommands,
    height: f32,
    colour: Color,
    tag: T,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(62.0),
                height: Val::Px(height),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(colour),
                tag,
            ));
        });
}

/// The Dual mage's two bars in one track: Dark filling **leftwards** from the
/// middle, Light filling rightwards, with the two tiers ticked on each side.
///
/// Side by side rather than stacked because the thing the player is reading is
/// the *gap*: two bars that grow away from each other from a shared middle are
/// lopsided exactly when she is, which is the same picture the wings on her
/// back make. Everything inside is absolutely positioned because of that.
fn spawn_bar(parent: &mut ChildSpawnerCommands, who: usize) {
    let max = sim::tuning::meter_max().max(1) as f32;
    let blink = 50.0 * sim::tuning::tier_blink() as f32 / max;
    let jump = 50.0 * sim::tuning::tier_jump() as f32 / max;
    parent
        .spawn((
            Node {
                width: Val::Percent(34.0),
                height: Val::Px(11.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
            BorderColor(DIM),
            Visibility::Hidden,
            MeterRow(who),
            MeterTrack(who),
        ))
        .with_children(|track| {
            // The fills first, so the ticks draw over them.
            for (force, colour) in [
                (sim::class::Force::Dark, DARK),
                (sim::class::Force::Light, LIGHT),
            ] {
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(50.0),
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(colour),
                    MeterFill { who, force },
                ));
            }
            for (at, colour) in [
                (50.0 - blink, DEEP),
                (50.0 + blink, DEEP),
                (50.0 - jump, DEEP),
                (50.0 + jump, DEEP),
                (50.0, Color::srgb(0.82, 0.86, 0.93)),
            ] {
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(at),
                        width: Val::Px(2.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(colour),
                ));
            }
        });
}

/// The momentum bar: a track, its fill, and a tick at each third. `width`
/// is the share of its parent it spans.
fn spawn_momentum(parent: &mut ChildSpawnerCommands, who: usize, width: f32) {
    parent
        .spawn((
            Node {
                width: Val::Percent(width),
                height: Val::Px(9.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
            BorderColor(DIM),
            Visibility::Hidden,
            MomentumRow(who),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(0.0),
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(EMBER),
                MomentumFill(who),
            ));
            for at in [100.0 / 3.0, 200.0 / 3.0] {
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(at),
                        width: Val::Px(2.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(DIM),
                ));
            }
        });
}

/// The Champion's momentum and its tier, if this fighter has any: the share
/// of a full meter, and 0 to 3. `None` for every other class.
fn momentum_of(p: &sim::state::Player) -> Option<(f32, u8)> {
    match p.mechanic {
        sim::class::Mechanic::Forms { fury, .. } => {
            let max = sim::tuning::momentum_max().max(1) as f32;
            Some(((fury.momentum as f32 / max).clamp(0.0, 1.0), fury.tier()))
        }
        _ => None,
    }
}

/// The colour a tier of momentum is drawn in.
pub fn momentum_colour(tier: u8) -> Color {
    match tier {
        0 => EMBER,
        1 => HEATED,
        2 => BLAZING,
        _ => ASCENDED,
    }
}

/// The momentum bars: shown for a Champion, filled to the meter, coloured by
/// its tier, and the track lit white when it is full.
pub fn update_momentum(
    sim: Res<crate::Sim>,
    mut rows: Query<(&MomentumRow, &mut Visibility, &mut BorderColor)>,
    mut fills: Query<(&MomentumFill, &mut Node, &mut BackgroundColor)>,
) {
    for (row, mut visible, mut border) in rows.iter_mut() {
        let has = momentum_of(&sim.cur.players[seat(&sim, row.0)]);
        *visible = if has.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        border.0 = match has {
            Some((_, 3)) => ASCENDED,
            _ => DIM,
        };
    }
    for (fill, mut node, mut colour) in fills.iter_mut() {
        let Some((share, tier)) = momentum_of(&sim.cur.players[seat(&sim, fill.0)]) else {
            continue;
        };
        node.width = Val::Percent(100.0 * share);
        colour.0 = momentum_colour(tier);
    }
}

/// The tempo bar, under the momentum bar and the same size: a track, the
/// time left, and the two ticks of the Beat.
fn spawn_tempo(parent: &mut ChildSpawnerCommands, who: usize, width: f32) {
    parent
        .spawn((
            Node {
                width: Val::Percent(width),
                height: Val::Px(9.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
            BorderColor(DIM),
            Visibility::Hidden,
            TempoRow(who),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(0.0),
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                TempoFill(who),
            ));
            for end in [false, true] {
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(0.0),
                        width: Val::Px(2.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    TempoTick(who, end),
                ));
            }
        });
    // *Hit:* and the three pips, under the bar. No fill until full: the game
    // shows through an empty one.
    parent
        .spawn((
            Node {
                column_gap: Val::Px(4.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            TempoPips(who),
        ))
        .with_children(|line| {
            line.spawn((
                Text::new("Hit:"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(INK),
            ));
            for hit in 0..3u8 {
                line.spawn((
                    Node {
                        width: Val::Px(18.0),
                        height: Val::Px(10.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor(hit_colour(hit)),
                    TempoPip(who, hit),
                ));
            }
        });
}

/// The Beat's two edges on the tempo bar, as shares of the track.
pub type Beat = (f32, f32);

/// What the tempo bar draws: where now is, as a share of the window -- the
/// time left fills from there to the end -- the Beat's two edges as shares
/// of the track, and the colour: the hit the next press throws. `None`
/// when there is no window to time: no string running, or a finisher
/// swinging.
pub fn tempo_bar(t: &sim::state::Tempo) -> Option<(f32, Option<Beat>, Color)> {
    if t.finishing || t.end == 0 {
        return None;
    }
    let at = |f: u16| 100.0 * f.min(t.end) as f32 / t.end as f32;
    let beat = (t.beat_to > t.beat_from).then(|| (at(t.beat_from), at(t.beat_to)));
    Some((at(t.now), beat, hit_colour(t.next)))
}

/// The tempo bars: shown for a Champion, the time left in the colour of the
/// hit coming, and the pips filled for the hits that landed.
#[allow(clippy::type_complexity)]
pub fn update_tempo(
    sim: Res<crate::Sim>,
    mut rows: Query<(&TempoRow, &mut Visibility), Without<TempoPips>>,
    mut lines: Query<(&TempoPips, &mut Visibility), Without<TempoRow>>,
    mut pips: Query<(&TempoPip, &mut BackgroundColor), (Without<TempoFill>, Without<TempoTick>)>,
    mut fills: Query<
        (&TempoFill, &mut Node, &mut BackgroundColor),
        (Without<TempoPip>, Without<TempoTick>),
    >,
    mut ticks: Query<
        (&TempoTick, &mut Node, &mut BackgroundColor),
        (Without<TempoPip>, Without<TempoFill>),
    >,
) {
    let shown = |who: usize| {
        if sim::state::tempo(&sim.cur.players[seat(&sim, who)]).is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (row, mut visible) in rows.iter_mut() {
        *visible = shown(row.0);
    }
    for (line, mut visible) in lines.iter_mut() {
        *visible = shown(line.0);
    }
    for (pip, mut fill) in pips.iter_mut() {
        let Some(t) = sim::state::tempo(&sim.cur.players[seat(&sim, pip.0)]) else {
            continue;
        };
        fill.0 = if t.landed & 1 << pip.1 != 0 {
            hit_colour(pip.1)
        } else {
            Color::NONE
        };
    }
    for (fill, mut node, mut colour) in fills.iter_mut() {
        match sim::state::tempo(&sim.cur.players[seat(&sim, fill.0)])
            .as_ref()
            .and_then(tempo_bar)
        {
            Some((now, _, c)) => {
                node.left = Val::Percent(now);
                node.width = Val::Percent(100.0 - now);
                colour.0 = c;
            }
            None => {
                node.width = Val::Percent(0.0);
                colour.0 = Color::NONE;
            }
        }
    }
    for (tick, mut node, mut colour) in ticks.iter_mut() {
        let beat = sim::state::tempo(&sim.cur.players[seat(&sim, tick.0)])
            .as_ref()
            .and_then(tempo_bar)
            .and_then(|(_, beat, _)| beat);
        match beat {
            Some((from, to)) => {
                node.left = Val::Percent(if tick.1 { to } else { from });
                colour.0 = ASCENDED;
            }
            None => colour.0 = Color::NONE,
        }
    }
}

/// **The Blood mage's heart meter** (2026-10-18): what she has dealt toward
/// a heart, against `sim::tuning::heart_meter_full`. Full, it burns bright --
/// `E` plants a heart. Hidden for every other class.
#[derive(Component)]
pub struct HeartRow(pub usize);

/// The heart meter's fill.
#[derive(Component)]
pub struct HeartFill(pub usize);

/// Filling: her essence's crimson-violet. Full: a heart's own burning red.
const HEART_FILLING: Color = Color::srgb(0.42, 0.05, 0.32);
const HEART_FULL: Color = Color::srgb(1.0, 0.18, 0.36);

fn spawn_heart(parent: &mut ChildSpawnerCommands, who: usize) {
    parent
        .spawn((
            Node {
                width: Val::Percent(34.0),
                height: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
            BorderColor(DIM),
            Visibility::Hidden,
            HeartRow(who),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(HEART_FILLING),
                HeartFill(who),
            ));
        });
}

/// The heart meter: shown for the Blood mage, filled to what she has dealt,
/// and bright when a heart is hers to plant.
pub fn update_heart(
    sim: Res<crate::Sim>,
    mut rows: Query<(&HeartRow, &mut Visibility, &mut BorderColor)>,
    mut fills: Query<(&HeartFill, &mut Node, &mut BackgroundColor)>,
) {
    for (row, mut visible, mut border) in rows.iter_mut() {
        let p = &sim.cur.players[seat(&sim, row.0)];
        *visible = if p.class == sim::Class::BloodMage {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        border.0 = if p.heart_ready() { HEART_FULL } else { DIM };
    }
    let full = sim::tuning::heart_meter_full().max(1) as f32;
    for (fill, mut node, mut colour) in fills.iter_mut() {
        let p = &sim.cur.players[seat(&sim, fill.0)];
        node.width = Val::Percent(100.0 * (p.heart_meter as f32 / full).clamp(0.0, 1.0));
        colour.0 = if p.heart_ready() {
            HEART_FULL
        } else {
            HEART_FILLING
        };
    }
}

fn spawn_health(parent: &mut ChildSpawnerCommands, who: usize, colour: Color) {
    parent
        .spawn((
            Node {
                width: Val::Percent(34.0),
                height: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(colour),
                HealthBar { who, grey: false },
            ));
            // Grey health, drawn after the red so the two read as one bar with
            // a faded tail: what she has lost and can still reclaim.
            bar.spawn((
                Node {
                    width: Val::Percent(0.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.42, 0.40, 0.42)),
                HealthBar { who, grey: true },
            ));
        });
}

/// Bevy needs these disjointness bounds spelled out, and inline they are
/// unreadable. Naming them keeps the signature legible.
// Each of these touches `&mut Text`, so every one has to be provably disjoint
// from the others or Bevy refuses the system at run time. The marker components
// are what makes them disjoint; the `Without` bounds are what proves it.
// Every one of these touches `&mut Text`, so each must be provably disjoint
// from the rest or Bevy refuses the system at run time. The marker components
// make them disjoint; the `Without` bounds prove it. Adding a fifth means
// adding it to the other four -- which is the cost of the pattern, and the
// reason the compiler cannot catch a miss here.
type MeterFillQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static MeterFill,
        &'static mut Node,
        &'static mut BackgroundColor,
    ),
    (Without<QuarryBar>, Without<PoiseBar>, Without<HealthBar>),
>;

type QuarryQuery<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<QuarryBar>, Without<PoiseBar>, Without<HealthBar>)>;
type PoiseQuery<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<PoiseBar>, Without<QuarryBar>, Without<HealthBar>)>;

type StateQuery<'w, 's> = Query<
    'w,
    's,
    (&'static StateText, &'static mut Text),
    (
        Without<RoundText>,
        Without<Banner>,
        Without<ClassLabel>,
        Without<StepText>,
    ),
>;
type RoundQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<RoundText>,
        Without<Banner>,
        Without<ClassLabel>,
        Without<StepText>,
    ),
>;
type StepQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<StepText>,
        Without<Banner>,
        Without<StateText>,
        Without<RoundText>,
    ),
>;

/// What a stepped frame is doing, in the terms the thing being stepped through
/// is made of.
///
/// **Empty unless paused.** It is an instrument, and an instrument left on
/// screen during play is clutter.
///
/// What it shows is chosen for one job: watching the Elementalist's structure
/// jump, which chains because a rising stone's top catches her feet on exactly
/// one frame and hands the still-held jump button another takeoff. You cannot
/// see that happen at speed and you cannot see it stepping either, unless
/// something tells you the stone's age and *the frame she was caught on* --
/// grounded, with the ground moving up faster than she is. So that frame says
/// so in words.
fn step_readout(sim: &crate::Sim) -> String {
    if !sim.stepping() {
        return String::new();
    }
    step_lines(&sim.cur)
}

/// The readout itself, off a world rather than off the app, so it can be tested
/// against a real structure jump instead of eyeballed.
pub fn step_lines(w: &sim::World) -> String {
    let p = &w.players[0];
    let vy = p.vel.y.to_f32_for_render();
    let mut out = format!(
        "frame {}   feet {:.2} m   rise {:+.1} m/s   {}",
        w.frame,
        p.pos.y.to_f32_for_render(),
        vy,
        if p.grounded {
            "on a surface"
        } else {
            "airborne"
        },
    );
    // **The catch, named.** Grounded while climbing is not a state an ordinary
    // fighter is ever in: the floor does not move. It means a stone has just
    // overtaken her feet, and the next frame the jump button can fire again.
    if p.grounded && vy > 1.0 {
        out.push_str("  <- CAUGHT, another takeoff is available");
    }
    if let Mechanic::Structures(slots) = p.mechanic {
        for (i, stone) in slots.iter().flatten().enumerate() {
            out.push_str(&format!(
                "\nstone {i}: age {:>2}   {:.0}% out   top {:.2} m   climbing {:>5.1} m/s   {:?}",
                stone.age,
                stone.risen().to_f32_for_render() * 100.0,
                stone.top().to_f32_for_render(),
                stone.surface_speed().to_f32_for_render(),
                stone.phase(),
            ));
        }
    }
    out
}

type BannerQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<Banner>,
        Without<RoundText>,
        Without<ClassLabel>,
        Without<StepText>,
    ),
>;
// A Bevy system's parameter list *is* its dependency declaration: every entry
// is something the scheduler has to know this system touches. Splitting one to
// get under a count would split the system, which is the opposite of the point.
#[allow(clippy::too_many_arguments)]
pub fn update(
    sim: Res<crate::Sim>,
    mut bars: Query<(&HealthBar, &mut Node)>,
    mut quarry: QuarryQuery,
    mut poise: PoiseQuery,
    mut quarry_row: Query<&mut Visibility, (With<QuarryRow>, Without<MeterRow>)>,
    mut meter_rows: Query<(&MeterRow, &mut Visibility), Without<QuarryRow>>,
    mut meter_tracks: Query<(&MeterTrack, &mut BorderColor)>,
    mut meter_fills: MeterFillQuery,
    mut states: StateQuery,
    mut rounds: RoundQuery,
    mut banner: BannerQuery,
    mut step: StepQuery,
    mut seen_full: Local<(u32, [i32; sim::monster::MAX_MONSTERS])>,
) {
    for mut text in step.iter_mut() {
        set_text(&mut text, step_readout(&sim));
    }
    for (bar, mut node) in bars.iter_mut() {
        // Against this fighter's own full bar, which is per class now -- see
        // `sim::tuning::health_of`.
        let p = &sim.cur.players[seat(&sim, bar.who)];
        let share = if bar.grey { p.grey } else { p.health };
        node.width = Val::Percent(100.0 * share.max(0) as f32 / p.full_health().max(1) as f32);
    }

    // The Dual mage's two bars. Three things at once, and each of them is a
    // question the player is asking constantly: how high are the two, how far
    // apart are they, and which force am I carrying.
    for (tag, mut visible) in meter_rows.iter_mut() {
        let carrying = meter_of(&sim.cur.players[seat(&sim, tag.0)]);
        *visible = if carrying.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (tag, mut border) in meter_tracks.iter_mut() {
        let Some((_, _, colour, ascending)) = meter_of(&sim.cur.players[seat(&sim, tag.0)]) else {
            continue;
        };
        // The border is which force she is *carrying*, which is not the same as
        // which bar is higher: she can be deep in the dark and
        // still light, having just landed one light auto, and every cast she
        // throws until she lands a dark one is light.
        border.0 = if ascending > 0 {
            ASCENDED
        } else {
            match colour {
                sim::class::Force::Dark => DARK,
                sim::class::Force::Light => LIGHT,
            }
        };
    }
    for (tag, mut node, mut fill) in meter_fills.iter_mut() {
        let Some((dark, light, _, ascending)) = meter_of(&sim.cur.players[seat(&sim, tag.who)])
        else {
            continue;
        };
        let bar = match tag.force {
            sim::class::Force::Dark => dark,
            sim::class::Force::Light => light,
        };
        let (left, width) = fill_of(tag.force, bar, sim::tuning::meter_max() as f32);
        node.left = Val::Percent(left);
        node.width = Val::Percent(width);
        fill.0 = if ascending > 0 {
            ASCENDED
        } else {
            match tag.force {
                sim::class::Force::Dark => DARK,
                sim::class::Force::Light => LIGHT,
            }
        };
    }

    // The creature, if there is one. **Not a resident herd**: the Underfall's
    // waders are not a hunt, and a bar for "what is left of the pack" drawn
    // across the middle of its first frame is a fight that has not begun.
    if let Ok(mut visible) = quarry_row.single_mut() {
        *visible = if sim.cur.creatures_here() && !sim.cur.resident() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Some(beast) = sim.cur.monster() {
        if let Ok(mut node) = quarry.single_mut() {
            // Every body in the fight on the one bar: two cats are one hunt.
            // Each body's full is the most it has been seen with since the
            // hunt began, which covers a pool its fight sets for itself (the
            // Pair's, with two hunters).
            if sim.cur.frame < seen_full.0 {
                seen_full.1 = [0; sim::monster::MAX_MONSTERS];
            }
            seen_full.0 = sim.cur.frame;
            let (mut now, mut full) = (0, 0);
            for (slot, m) in sim.cur.monsters.iter().enumerate() {
                let Some(m) = m else { continue };
                seen_full.1[slot] = seen_full.1[slot].max(m.health).max(m.sp().health());
                now += m.health.max(0);
                full += seen_full.1[slot];
            }
            let share = now as f32 / full.max(1) as f32;
            node.width = Val::Percent(100.0 * share);
        }
        if let Ok(mut node) = poise.single_mut() {
            let share = beast.poise.max(0) as f32 / beast.sp().poise_max().max(1) as f32;
            node.width = Val::Percent(100.0 * share.min(1.0));
        }
    } else if sim.cur.pack.is_some() {
        // A pack and nothing else: the bar is what is left of all of it,
        // every body that has stood in the fight counted at its full health.
        let sp = sim.cur.critters.sp();
        let (now, full) =
            sim.cur
                .critters
                .iter()
                .filter(|c| c.present())
                .fold((0, 0), |(now, full), c| {
                    let max = sim::critter::stat(sp, c.kind, sim::critter::CritterField::Health);
                    let left = if c.alive() { c.health as i32 } else { 0 };
                    (now + left, full + max)
                });
        if let Ok(mut node) = quarry.single_mut() {
            node.width = Val::Percent(100.0 * now as f32 / full.max(1) as f32);
        }
        if let Ok(mut node) = poise.single_mut() {
            node.width = Val::Percent(0.0);
        }
    }

    for (tag, mut text) in states.iter_mut() {
        let p = &sim.cur.players[seat(&sim, tag.0)];
        // Between fighters, how far the next blow throws this one, where Smash
        // shows its percent: the number that decides whether a hit is a shove
        // or a round ender. See `docs/design/stun.md`.
        // A Novice session (`--novice`) is a Champion body underneath
        // (`sim.camp` is the Novice's own play); it is named for what it is.
        let novice = sim.camp.is_some() && seat(&sim, tag.0) == 0;
        let class_name = if novice { "Novice" } else { p.class.name() };
        let name = if sim.cur.pvp() || matches!(sim.cur.phase, Phase::Picking { .. }) {
            format!(
                "{}   launch x{:.1}",
                class_name,
                sim::state::launch_scale(p).to_f32_for_render()
            )
        } else {
            class_name.to_string()
        };
        set_text(
            &mut text,
            format!("{}\n{}\n{}", name, describe(p), mechanic(p, novice)),
        );
    }

    if let Ok(mut t) = rounds.single_mut() {
        // The simulation frame rides along with the score so a screenshot says
        // which moment it caught. Two captures of "the same" pose are only
        // comparable if you can see they are the same frame. **While the
        // simulation is stopped**, which is when a capture is taken
        // (`SHOT_FRAME`, or `]` and `[`): a readout that changes sixty times
        // a second re-shapes its text and lays the whole HUD out again sixty
        // times a second, for a number nobody can read at that speed.
        let wins: Vec<String> = sim.cur.players[..sim.cur.present()]
            .iter()
            .map(|p| p.rounds_won.to_string())
            .collect();
        let score = wins.join(" - ");
        let line = if sim.stepping() {
            format!("{score}   f{}", sim.cur.frame)
        } else {
            score
        };
        set_text(&mut t, line);
    }

    if let Ok(mut t) = banner.single_mut() {
        let line = match sim.cur.phase {
            Phase::Fighting => String::new(),
            // The pick before a versus round: the seconds left, and who is
            // done. Rounded up, so it reads 1 until the round starts.
            Phase::Picking { left, ready } => {
                let secs = (left as u32).div_ceil(60);
                let me = sim.local_player();
                let present = sim.cur.present();
                let waiting = (0..present).filter(|&i| ready & (1 << i) == 0).count();
                let you = if ready & (1 << me) != 0 {
                    format!("ready -- waiting on {waiting}")
                } else {
                    "Tab to change class, Enter when ready".to_string()
                };
                format!("choose your class  {secs}\n{you}")
            }
            Phase::RoundOver { winner, .. } if winner == sim::state::QUARRY => {
                match sim.cur.hunted().into_iter().flatten().next() {
                    Some(s) => format!("the {} stands", s.get().name),
                    None => "the quarry stands".into(),
                }
            }
            Phase::RoundOver { winner, .. } if winner == u8::MAX && sim.cur.front.on => {
                "time: the line is level".into()
            }
            Phase::RoundOver { winner, .. } if winner == u8::MAX => "double KO".into(),
            Phase::RoundOver { winner, .. } if sim.cur.front.on => {
                format!("{} side takes the line", SIDE_NAMES[winner as usize % 2])
            }
            Phase::RoundOver { .. } if sim.cur.hunting() => "the hunt is over".into(),
            Phase::RoundOver { winner, .. } if sim.cur.hill.on => {
                format!("{} side holds the hill", SIDE_NAMES[winner as usize % 2])
            }
            Phase::RoundOver { winner, .. } => format!("player {} wins the round", winner + 1),
        };
        set_text(&mut t, line);
    }
}

/// **Which seat a line of the HUD shows.** The HUD is laid out for the
/// player at this machine in the first place, so slot 0 is your seat --
/// seat 0 offline, whichever seat the wire gave you online -- and the seat it
/// displaced takes your slot.
fn seat(sim: &crate::Sim, slot: usize) -> usize {
    let you = sim.local_player();
    if slot == 0 {
        you
    } else if slot == you {
        0
    } else {
        slot
    }
}

/// The other fighter's health, in the middle under the round counter: the
/// dummy, the sparring bot, a person online. One bar, like a creature's,
/// because it is somebody to hit rather than somebody you are playing.
#[derive(Component)]
pub struct RivalRow;

#[derive(Component)]
pub struct RivalBar;

/// The other fighter's bar: shown while that seat is played, in its colour.
pub fn update_rival(
    sim: Res<crate::Sim>,
    mut rows: Query<&mut Visibility, With<RivalRow>>,
    mut bars: Query<(&mut Node, &mut BackgroundColor), With<RivalBar>>,
) {
    let who = seat(&sim, 1);
    let want = if sim.cur.is_present(who) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut seen in rows.iter_mut() {
        if *seen != want {
            *seen = want;
        }
    }
    let p = &sim.cur.players[who];
    for (mut node, mut colour) in bars.iter_mut() {
        node.width = Val::Percent(100.0 * p.health.max(0) as f32 / p.full_health().max(1) as f32);
        colour.0 = seat_colour(&sim.cur, who);
    }
}

type SeatRowQuery<'w, 's> =
    Query<'w, 's, &'static mut Visibility, (With<SeatRow>, Without<QuarryRow>, Without<MeterRow>)>;

/// One seat past the first two, in the [`SeatRow`]: shown while it is played.
#[derive(Component)]
pub struct SeatColumn(pub usize);

type SeatColumnQuery<'w, 's> = Query<
    'w,
    's,
    (&'static SeatColumn, &'static mut Visibility),
    (Without<SeatRow>, Without<QuarryRow>, Without<MeterRow>),
>;

/// Show the row of seats past the first two only while one of them is seated.
pub fn update_seats(sim: Res<crate::Sim>, mut rows: SeatRowQuery, mut columns: SeatColumnQuery) {
    for (column, mut seen) in columns.iter_mut() {
        let want = if sim.cur.is_present(column.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
    }
    let want = if sim.cur.present() > 2 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut seen in rows.iter_mut() {
        if *seen != want {
            *seen = want;
        }
    }
}

/// Write a readout only when it has changed.
///
/// A `Text` written every frame is a text re-shaped and re-measured every
/// frame, and the whole HUD laid out again behind it, whether or not a letter
/// of it is different -- about two thirds of a millisecond a frame for four
/// readouts, measured 2026-10-06. Nearly all of them say the same thing for
/// seconds at a time.
fn set_text(text: &mut Text, line: String) {
    if text.0 != line {
        text.0 = line;
    }
}

/// Where one bar's fill sits in the shared track, as `(left, width)` in
/// percent.
///
/// Dark fills **leftwards** from the middle and Light rightwards, which is the
/// one thing this track has to say that two health bars would not: the two
/// grow away from each other, so the gap between them is the lopsidedness of
/// the whole thing, read at a glance.
fn fill_of(force: sim::class::Force, bar: f32, max: f32) -> (f32, f32) {
    let half = 50.0 * (bar / max.max(1.0)).clamp(0.0, 1.0);
    match force {
        sim::class::Force::Dark => (50.0 - half, half),
        sim::class::Force::Light => (50.0, half),
    }
}

/// The Dual mage's two bars, if this fighter has them: dark, light, the force
/// she is carrying, and the frames of ascension left.
///
/// `None` for the other five, which is what hides the track rather than
/// drawing an empty one -- a bar for a resource a class does not have is a
/// thing to wonder about.
fn meter_of(p: &sim::state::Player) -> Option<(f32, f32, sim::class::Force, u16)> {
    match p.mechanic {
        sim::class::Mechanic::Meter {
            dark,
            light,
            colour,
            ascending,
            ..
        } => Some((
            dark.to_f32_for_render(),
            light.to_f32_for_render(),
            colour,
            ascending,
        )),
        _ => None,
    }
}

/// The class mechanic in one line -- where the shield is, which form is out,
/// where the two bars stand. Without it the mechanics are invisible.
///
/// A Novice (seat 0 in a `--novice` session) is a Champion body, but the
/// Champion's line names a form and a Rush charge the Novice does not have:
/// its form is whatever it last swung, so a fresh Novice read "sword" holding
/// nothing, and Rush is on E, which the Novice's buttons do not include. Its
/// line names the weapon it holds instead.
fn mechanic(p: &sim::state::Player, novice: bool) -> String {
    use sim::class::alloc_free::Summary;
    if novice {
        if let Some(line) = novice_mechanic(p) {
            return line;
        }
    }
    match p.mechanic.summary() {
        Summary::Text(t) => t.to_string(),
        Summary::Value(label, v) => format!("{label}: {v}"),
        Summary::Bars {
            dark,
            light,
            tier: "",
        } => format!("dark {dark} / light {light}"),
        Summary::Bars { dark, light, tier } => format!("dark {dark} / light {light}  {tier}"),
    }
}

/// The Novice's mechanic line: what it holds, and the chain if one is open.
/// `None` if the body is not a Champion's, which a Novice always is.
///
/// The weapon is the kit's (`Carry::weapon`), not the form, so bare hands
/// read "bare hands" and the spear and maul read as what they are. The chain
/// count is the Champion's own and still applies to bare hands, which are
/// the Champion's sword. Rush is left out: the Novice has no Rush button.
fn novice_mechanic(p: &sim::state::Player) -> Option<String> {
    use sim::class::Mechanic;
    let Mechanic::Forms {
        rush,
        chain,
        chain_left,
        ..
    } = &p.mechanic
    else {
        return None;
    };
    let held = match p.kit.weapon() {
        Some(sim::salvage::Weapon::Spear) => "spear",
        Some(sim::salvage::Weapon::Maul) => "maul",
        None => "bare hands",
    };
    Some(if *rush > 0 {
        "RUSHING".into()
    } else if *chain_left > 0 && *chain > 0 {
        let hit = if *chain == 1 { "2nd" } else { "3rd" };
        format!("{held} / {hit} hit")
    } else {
        held.into()
    })
}

/// The action, and how many frames of it remain. `4/3/10` alongside it is the
/// move's startup, active and recovery, so a number can be judged in context.
fn describe(p: &sim::state::Player) -> String {
    let mut line = describe_action(p);
    // The Blood mage's blaster (2026-10-12): what her vessel is carrying, beside whatever she is doing. Text on the
    // state line until each has a picture of its own.
    if p.vessel != sim::state::NO_VESSEL {
        let m = sim::moves::get(p.class, p.vessel);
        line.push_str(&format!("   | stored: {} {}", m.name, roman(p.vessel_tier)));
    }

    line
}

/// One to three, the way a tier is written.
fn roman(tier: u8) -> &'static str {
    match tier {
        3 => "III",
        2 => "II",
        _ => "I",
    }
}

fn describe_action(p: &sim::state::Player) -> String {
    let phase_of = |kind: u8, name: &str, left: u16| {
        let m = sim::moves::get(p.class, kind);
        format!(
            "{} {name} {left}f   [{}/{}/{}]  {:+} blk",
            m.name,
            m.startup,
            m.active,
            m.recovery,
            m.on_block()
        )
    };
    match p.action {
        // Free, but not necessarily free to do *everything*. A press that is
        // refused by the repeat lockout does nothing and says nothing, which
        // reads as the game eating an input rather than as a rule -- so while
        // anything is locked, the readout says which and for how long. It is
        // the frame data line, not an icon row: the point of the lockout is
        // that you are watching the fight and not a set of timers, and this is
        // the same debug surface that already prints startup and recovery.
        Action::Free => match locked(p) {
            Some(note) => note,
            None => "free".into(),
        },
        Action::Startup { kind, left } => phase_of(kind, "startup", left),
        Action::Active { kind, left } => phase_of(kind, "ACTIVE", left),
        Action::Recovery { kind, left } => phase_of(kind, "recovery", left),
        Action::Guard { held } if held < sim::state::parry_window() => {
            format!("PARRY {held}f")
        }
        Action::Guard { held } => format!("guard {held}f"),
        Action::Dodge { left } => {
            let tag = if p.action.invulnerable() {
                "DODGE i-frames"
            } else {
                "dodge recovery"
            };
            format!("{tag} {left}f")
        }
        Action::BlockStun { left } => format!("blockstun {left}f"),
        Action::HitStun { left } => format!("hitstun {left}f"),
        Action::Stagger { left } => format!("STAGGER {left}f"),
        Action::Held { left } => format!("HELD {left}f"),
        // The one counter that goes up: a channel is spending frames buying
        // reach, so how long it has been held is the number worth seeing, and
        // the reach it has bought is the number beside it.
        Action::Channel { kind, held } => {
            let m = sim::moves::get(p.class, kind);
            match sim::moves::charge(p.class, kind) {
                // The Strike buys a share of the burn, not a distance.
                Some(sim::moves::Charge::Strike) => {
                    format!("{} gathering {held}/{}f", m.name, m.channel)
                }
                // The Blood mage's charges buy a tier.
                Some(sim::moves::Charge::Tier) => {
                    format!("{} charging {}  {held}f", m.name, roman(p.tier))
                }
                _ => format!(
                    "{} channel {held}/{}f   {} m",
                    m.name,
                    m.channel,
                    // The solved line, cut back to the hold -- which is the
                    // marker, and is what the arms will actually converge on.
                    p.aim_path.length().to_f32_for_render()
                ),
            }
        }
    }
}

/// What this fighter may not throw yet, and for how long.
///
/// The soonest one only. Every lockout in the game is the same length today, so
/// a list would be the same number repeated, and the question a player has
/// while standing there is *when can I go again* rather than *what is the state
/// of all ten slots*.
fn locked(p: &sim::state::Player) -> Option<String> {
    (0..sim::moves::table(p.class).len())
        .filter_map(|slot| {
            // Past the end for the Champion's full charges, which keep none
            // (`sim::moves::LOCKED_SLOTS`).
            let left = p.repeat_lock.get(slot).copied().unwrap_or(0);
            (left > 0).then_some((left, slot))
        })
        .min()
        .map(|(left, slot)| {
            let name = sim::moves::get(p.class, slot as u8).name;
            // An ability still out in the world has its lockout parked, so the
            // countdown beside it is not a countdown -- it is the number it
            // will start from once the ability is spent. Printing it as frames
            // remaining would have it sit unchanged on the same value while the
            // shadow stands in a corner, which reads as a stuck clock.
            if sim::moves::lingers(p.class, slot as u8) {
                format!("free  --  {name} still out, {left}f once it is back")
            } else {
                format!("free  --  {name} locked {left}f")
            }
        })
}

/// Advance one player's class, leaving the other alone.
///
/// Separated from the click handling so the rule can be tested without a
/// window, a cursor, or a rendered frame.
pub fn cycle_class<const N: usize>(mut classes: [sim::Class; N], who: usize) -> [sim::Class; N] {
    classes[who] = classes[who].next_in_rotation();
    classes
}

type ButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Interaction,
        &'static ClassButton,
        &'static Children,
    ),
    Changed<Interaction>,
>;

/// The line under the bars on a King of the Hill map (`sim::versus`): its own
/// system for the reason the online line is.
pub fn update_hill(sim: Res<crate::Sim>, mut text: Query<&mut Text, With<HillText>>) {
    let line = if sim.cur.front.on {
        front_line(&sim.cur.front)
    } else {
        hill_line(&sim.cur.hill)
    };
    for mut t in text.iter_mut() {
        if t.0 != line {
            *t = Text::new(line.clone());
        }
    }
}

/// **The two sides' names**, after the colours of seats one and two, whose
/// sides they lead (`sim::versus::side`).
pub const SIDE_NAMES: [&str; 2] = ["blue", "orange"];

/// A clock in frames as minutes and seconds, rounded up: 0:01 until it is
/// out.
fn clock(frames: u16) -> String {
    let s = (frames as u32).div_ceil(60);
    format!("{}:{:02}", s / 60, s % 60)
}

/// **What the hill line says**: each side's clock, who holds the point, and
/// what is happening on it. Empty without a hill.
pub fn hill_line(k: &sim::versus::Koth) -> String {
    use sim::versus::NOBODY;
    if !k.on {
        return String::new();
    }
    let clocks = format!(
        "{} {}   {} {}",
        SIDE_NAMES[0],
        clock(k.clock[0]),
        SIDE_NAMES[1],
        clock(k.clock[1])
    );
    let state = if k.locked > 0 {
        format!("the point opens in {}", clock(k.locked))
    } else if k.overtime() {
        "overtime".to_string()
    } else if k.contested() {
        "contested".to_string()
    } else if k.capper != NOBODY && k.progress > 0 {
        format!(
            "{} taking it {}%",
            SIDE_NAMES[k.capper as usize % 2],
            k.percent()
        )
    } else if k.owner != NOBODY {
        format!("{} holds the point", SIDE_NAMES[k.owner as usize % 2])
    } else {
        "the point is open".to_string()
    };
    format!("{clocks}   |   {state}")
}

/// **A five-point map's line** (`sim::versus::Front`): the five points
/// west to east as each side's letter -- lower case while it is the next
/// one open to the other side -- a dot for nobody's, the round's clock, and
/// what is happening on any point being taken.
pub fn front_line(f: &sim::versus::Front) -> String {
    use sim::versus::{NOBODY, POINTS};
    if !f.on {
        return String::new();
    }
    let letter = |s: u8| SIDE_NAMES[s as usize % 2].chars().next().unwrap_or('?');
    let points: Vec<String> = (0..POINTS)
        .map(|k| match f.owner[k] {
            NOBODY => "·".to_string(),
            s => {
                let c = letter(s);
                if f.open(k, 1 - s % 2) {
                    c.to_lowercase().to_string()
                } else {
                    c.to_string()
                }
            }
        })
        .collect();
    let mut events: Vec<String> = Vec::new();
    for k in 0..POINTS {
        if f.standing[k].iter().all(|&n| n > 0) {
            events.push(format!("point {} contested", k + 1));
        } else if f.capper[k] != NOBODY && f.progress[k] > 0 {
            events.push(format!(
                "{} taking point {} {}%",
                SIDE_NAMES[f.capper[k] as usize % 2],
                k + 1,
                f.percent(k)
            ));
        }
    }
    let state = if f.locked > 0 {
        format!("the middle opens in {}", clock(f.locked))
    } else if events.is_empty() {
        format!(
            "{} {} - {} {}",
            SIDE_NAMES[0],
            f.held(0),
            f.held(1),
            SIDE_NAMES[1]
        )
    } else {
        events.join(", ")
    };
    let left = clock(f.clock.min(u16::MAX as u32) as u16);
    format!("[ {} ]   {left}   |   {state}", points.join(" "))
}

/// The online line. Its own system because `update`'s queries are already
/// carefully disjoint, and this text only changes when the line does.
pub fn update_online(sim: Res<crate::Sim>, mut text: Query<&mut Text, With<OnlineText>>) {
    let line = sim.driver.status().unwrap_or("");
    for mut t in text.iter_mut() {
        if t.0 != line {
            *t = Text::new(line);
        }
    }
}

/// Click a picker to cycle that player's class.
///
/// Recasts that fighter where they stand, exactly as Tab does, and like Tab it
/// is not heard in a versus round once its pick is over.
pub fn class_buttons(
    mut sim: ResMut<crate::Sim>,
    show: Res<ShowClassButtons>,
    buttons: ButtonQuery,
) {
    if !show.0 {
        return;
    }
    for (interaction, button, _) in buttons.iter() {
        // Against a person, only your own: their class is theirs to pick.
        if *interaction != Interaction::Pressed
            || sim.driver.online() && seat(&sim, button.0) != sim.local_player()
        {
            continue;
        }
        // Asked for on the wire, as Tab is, so a peer recasts on the same
        // frame.
        let who = seat(&sim, button.0);
        let classes = cycle_class(sim.cur.players.map(|p| p.class), who);
        sim.travel = sim::input::Travel::class(who, classes[who]);
    }
}

/// Marker for the text inside a picker, so its label can be kept current.
#[derive(Component)]
pub struct ClassLabel(pub usize);

type LabelQuery<'w, 's> = Query<
    'w,
    's,
    (&'static ClassLabel, &'static mut Text),
    (Without<RoundText>, Without<Banner>, Without<StateText>),
>;

/// Show or hide the pickers, and keep their labels showing the current class.
pub fn update_class_buttons(
    sim: Res<crate::Sim>,
    show: Res<ShowClassButtons>,
    mut buttons: Query<(&mut Node, &mut BackgroundColor, &Interaction), With<ClassButton>>,
    mut labels: LabelQuery,
) {
    for (mut node, mut bg, interaction) in buttons.iter_mut() {
        node.display = if show.0 { Display::Flex } else { Display::None };
        // A hovered picker lightens, so it reads as something you can press
        // rather than as another readout.
        bg.0 = match interaction {
            Interaction::Hovered | Interaction::Pressed => Color::srgba(0.20, 0.24, 0.30, 0.95),
            Interaction::None => Color::srgba(0.09, 0.11, 0.14, 0.85),
        };
    }
    for (label, mut text) in labels.iter_mut() {
        let at = seat(&sim, label.0);
        let name = if sim.camp.is_some() && at == 0 {
            "Novice"
        } else {
            sim.cur.players[at].class.name()
        };
        if text.0 != name {
            *text = Text::new(name);
        }
    }
}

/// Whether the pointer is over a class picker.
///
/// Folded into the same `UiFocus` the Oven uses. Without it, clicking a picker
/// would also throw a poke and re-capture the mouse for the camera — the game
/// and its interface share one pointer, and something has to say which of them
/// a click belongs to.
pub fn sample_button_focus(
    show: Res<ShowClassButtons>,
    buttons: Query<&Interaction, With<ClassButton>>,
    mut focus: ResMut<crate::palette::UiFocus>,
) {
    if !show.0 {
        return;
    }
    if buttons
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed))
    {
        focus.pointer = true;
    }
}

pub fn toggle_class_buttons(keys: Res<ButtonInput<KeyCode>>, mut show: ResMut<ShowClassButtons>) {
    if keys.just_pressed(KeyCode::F8) {
        show.0 = !show.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::class::{ALL_CLASSES, Class, ROTATION};

    #[test]
    fn the_hud_systems_touch_nothing_twice() {
        // Every text query in `update` writes `Text`, and Bevy refuses a system
        // whose queries it cannot prove disjoint -- at run time, on the first
        // frame, which is the first anybody hears of it. It shipped that way
        // once: the step readout's query forgot the round counter, and the
        // game panicked on launch with every test green. Initialising the
        // system is where Bevy checks, so this does exactly that.
        let mut world = bevy::ecs::world::World::new();
        let mut system = IntoSystem::into_system(update);
        system.initialize(&mut world);
        let mut buttons = IntoSystem::into_system(update_class_buttons);
        buttons.initialize(&mut world);
        let mut heart = IntoSystem::into_system(update_heart);
        heart.initialize(&mut world);
        let mut rival = IntoSystem::into_system(update_rival);
        rival.initialize(&mut world);
    }

    #[test]
    fn a_picker_moves_only_its_own_player() {
        // Two pickers sharing one array is the obvious place to get an index
        // wrong, and the symptom would be changing the wrong fighter's class
        // mid-session -- confusing rather than obviously broken.
        let start = [Class::Champion, Class::Elementalist];
        let after = cycle_class(start, 0);
        assert_ne!(after[0], start[0], "the picker did not advance its player");
        assert_eq!(after[1], start[1], "it changed the other player too");

        let after = cycle_class(start, 1);
        assert_eq!(after[0], start[0]);
        assert_ne!(after[1], start[1]);
    }

    #[test]
    fn cycling_reaches_every_class_on_offer_and_comes_home() {
        let start = [Class::Champion, Class::Champion];
        let mut seen = vec![start[0]];
        let mut classes = start;
        for _ in 1..ROTATION.len() {
            classes = cycle_class(classes, 0);
            seen.push(classes[0]);
        }
        for class in ROTATION {
            assert!(
                seen.contains(&class),
                "{class:?} is unreachable by clicking"
            );
        }
        classes = cycle_class(classes, 0);
        assert_eq!(classes[0], start[0], "the cycle does not wrap");
    }

    #[test]
    fn the_champion_comes_first_and_the_bulwark_never() {
        // The owner's order (2026-10-20) and the Bulwark taken off it
        // (2026-10-21): `sim::class::ROTATION`.
        let mut classes = [Class::DualMage, Class::DualMage];
        classes = cycle_class(classes, 0);
        assert_eq!(
            classes[0],
            Class::Champion,
            "the cycle does not start on the Champion"
        );
        for _ in 0..2 * ALL_CLASSES.len() {
            classes = cycle_class(classes, 0);
            assert_ne!(classes[0], Class::Bulwark, "clicking reached the Bulwark");
        }
        // A seat that is a Bulwark anyway (a fight built by name) steps onto
        // the roster, not off the end of it.
        assert_eq!(cycle_class([Class::Bulwark], 0)[0], Class::Champion);
    }

    #[test]
    fn the_two_bars_grow_away_from_the_middle() {
        // The track is read at a glance while she is being steered, so the
        // thing that has to be true is positional: the middle is the middle,
        // Dark grows to the left of it and Light to the right, and a full bar
        // reaches its own end of the track. Nobody can check that by looking at
        // a screenshot of one frame.
        use sim::class::Force;
        let max = 100.0;
        assert_eq!(fill_of(Force::Dark, 0.0, max), (50.0, 0.0));
        assert_eq!(fill_of(Force::Light, 0.0, max), (50.0, 0.0));
        assert_eq!(fill_of(Force::Dark, max, max), (0.0, 50.0));
        assert_eq!(fill_of(Force::Light, max, max), (50.0, 50.0));
        let (left, width) = fill_of(Force::Dark, max / 2.0, max);
        assert!((left - 25.0).abs() < 0.01 && (width - 25.0).abs() < 0.01);
        let (left, width) = fill_of(Force::Light, max / 2.0, max);
        assert!((left - 50.0).abs() < 0.01 && (width - 25.0).abs() < 0.01);
    }

    #[test]
    fn a_bar_past_its_own_top_still_fits_the_track() {
        // A bar can never exceed its top in the simulation, but a track that
        // trusted that and drew past its own edge would spill across the
        // screen the first time somebody retuned the top downward.
        use sim::class::Force;
        for force in [Force::Dark, Force::Light] {
            let (left, width) = fill_of(force, 500.0, 100.0);
            assert!(left >= 0.0 && left + width <= 100.0);
        }
    }

    #[test]
    fn the_lockout_readout_reads_every_slot_a_class_has() {
        // The Champion's six full charges are past the end of the lockout
        // tables (`sim::moves::LOCKED_SLOTS`): asking about them must not
        // index off the end. It did, the first time the HUD drew a Champion.
        for class in sim::class::ALL_CLASSES {
            let p = sim::state::Player::new(class);
            assert_eq!(locked(&p), None, "{} starts locked", class.name());
        }
    }

    #[test]
    fn a_novice_names_what_it_holds_and_never_offers_a_rush() {
        // The Novice is a Champion body: its line was "sword / rush ready"
        // whatever it held. Now it names the kit's weapon, and Rush is gone
        // from it, because the Novice has no Rush button (E is not in its
        // `salvage::has`). The Champion's own line is unchanged.
        use sim::salvage::{Carry, Piece, Weapon};
        let mut p = sim::state::Player::new(Class::Champion);
        p.kit = Carry::novice();
        assert_eq!(mechanic(&p, true), "bare hands");
        p.kit
            .take(Piece::Weapon(Weapon::Spear))
            .expect("a spear is taken");
        assert_eq!(mechanic(&p, true), "spear");
        p.kit
            .take(Piece::Weapon(Weapon::Maul))
            .expect("a maul is taken");
        assert_eq!(mechanic(&p, true), "maul");
        if let sim::class::Mechanic::Forms {
            chain, chain_left, ..
        } = &mut p.mechanic
        {
            *chain = 1;
            *chain_left = 30;
        }
        assert_eq!(mechanic(&p, true), "maul / 2nd hit");
        assert_eq!(mechanic(&p, false), "sword / 2nd hit");
        let fresh = sim::state::Player::new(Class::Champion);
        assert_eq!(mechanic(&fresh, false), "sword / rush ready");
    }

    #[test]
    fn the_tempo_bar_wears_the_colour_of_the_hit_coming() {
        // A sword string, tapped: the bar is only ever the colour of the hit
        // the next press throws, and now and the Beat's ticks sit inside
        // the track.
        let mut w = sim::World::with_classes([Class::Champion, Class::Bulwark]);
        for _ in 0..90 {
            w.advance([sim::Input::new(sim::Input::W), sim::Input::default()]);
        }
        let mut seen = [false; 3];
        for f in 0..120 {
            let tap = if f % 5 == 0 { sim::Input::LEFT } else { 0 };
            w.advance([sim::Input::new(tap), sim::Input::default()]);
            let t = sim::state::tempo(&w.players[0]).expect("a Champion has a tempo");
            let Some((now, beat, colour)) = tempo_bar(&t) else {
                continue;
            };
            assert!((0.0..=100.0).contains(&now), "{t:?}");
            if let Some((from, to)) = beat {
                assert!(0.0 <= from && from < to && to <= 100.0, "{t:?}");
            }
            let n = (0..3)
                .position(|n| hit_colour(n) == colour)
                .expect("a hit's colour");
            assert_eq!(n as u8, t.next, "{t:?}");
            seen[n] = true;
        }
        assert!(
            seen.iter().all(|s| *s),
            "the windows into each hit: {seen:?}"
        );
    }

    #[test]
    fn only_the_champion_has_momentum() {
        for class in sim::class::ALL_CLASSES {
            let p = sim::state::Player::new(class);
            assert_eq!(
                momentum_of(&p).is_some(),
                class == sim::Class::Champion,
                "{} disagrees about having momentum",
                class.name()
            );
        }
    }

    #[test]
    fn only_the_class_with_a_meter_has_one() {
        for class in sim::class::ALL_CLASSES {
            let p = sim::state::Player::new(class);
            assert_eq!(
                meter_of(&p).is_some(),
                class == sim::Class::DualMage,
                "{} disagrees about having a meter",
                class.name()
            );
        }
    }
}

#[cfg(test)]
mod stepping {
    use super::*;
    use sim::{Input, World};

    /// Play the rehearsed double and collect the readout for every frame.
    fn readouts() -> Vec<String> {
        let mut w = World::with_classes([sim::Class::Elementalist, sim::Class::Bulwark]);
        let mut out = Vec::new();
        for i in 0..40u32 {
            w.advance([crate::rehearsal(i, &w), Input::default()]);
            out.push(step_lines(&w));
        }
        out
    }

    #[test]
    fn the_readout_names_the_frame_she_is_caught_on() {
        // **The one thing stepping has to tell you.** A structure jump chains
        // because a rising stone overtakes her feet and re-grounds her while
        // she is still going up, which is a state nothing else in the game
        // produces -- the floor does not move. It lasts one frame and it is
        // invisible; if the readout does not say so, stepping through a double
        // shows you a number going up and teaches nothing.
        let caught: Vec<usize> = readouts()
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains("CAUGHT"))
            .map(|(i, _)| i)
            .collect();
        assert!(
            !caught.is_empty(),
            "stepping through a rehearsed double never showed a catch"
        );
        // Twice, because it is a double: one catch per eruption.
        assert!(
            caught.len() >= 2,
            "a double caught her on {} frame(s); the second stone's eruption is \
             the whole difference from a single",
            caught.len()
        );
    }

    #[test]
    fn the_readout_carries_the_stones_and_their_ages() {
        // The other half of stepping blind: the technique is timed off the
        // stone's rise, so the stone's age and how far out it is have to be on
        // screen or the frame numbers mean nothing.
        let mid = &readouts()[12];
        assert!(mid.contains("stone 0"), "no stone in the readout: {mid}");
        assert!(mid.contains("age"), "no age in the readout: {mid}");
        assert!(mid.contains("climbing"), "no climb rate: {mid}");
    }
}
