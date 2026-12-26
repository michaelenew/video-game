//! **The top left, and what belongs to its family**: a fighter's name, the
//! health bar under it, the class's meters under that -- one piece -- and the
//! same piece mirrored at the top right for the other side of a versus match,
//! with the score between them. The name is a label: nobody changes class by
//! pressing it (dev mode's picker apart).
//!
//! The pale slice a hit leaves is the creatures' own rule (`view::bars`).

use bevy::asset::{RenderAssetUsages, weak_handle};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::PrimaryWindow;
use view::bars::{self, Creature, Creatures};

use crate::hud::{self, ClassLabel, HealthBar};
use crate::typeface;

/// **Every number of the look, in one place.** Pixels on a screen 760 tall;
/// a smaller screen scales them, down to a floor.
mod look {
    use bevy::prelude::Color;

    pub const SCALE: (f32, f32) = (0.62, 1.3);
    /// A panel's width, its share of a narrow screen taken off the middle.
    pub const WIDE: f32 = 340.0;
    /// Kept between the two panels for the score.
    pub const MIDDLE: f32 = 90.0;
    pub const NAME: (f32, f32) = (20.0, 14.0);
    pub const BAR: (f32, f32) = (18.0, 12.0);
    pub const WORD: (f32, f32) = (14.0, 11.0);
    pub const SCORE: (f32, f32) = (32.0, 22.0);
    pub const PLATE: Color = Color::srgba(0.03, 0.04, 0.06, 0.62);
    /// The frame, the dark inside it, and a black line round the whole, which
    /// is what carries it on pale sand.
    pub const EDGE: Color = Color::srgb(0.66, 0.55, 0.35);
    pub const BACK: Color = Color::srgba(0.04, 0.05, 0.07, 0.92);
    pub const RING: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);
    /// The slice a hit just took.
    pub const LOST: Color = Color::srgb(0.72, 0.53, 0.40);
    /// Health the Blood mage can still get back.
    pub const GREY: Color = Color::srgb(0.42, 0.40, 0.42);
    /// The lighter upper edge of the fill.
    pub const SHINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.24);
    /// Under a quarter: the fill and the frame.
    pub const LOW: Color = Color::srgb(0.90, 0.12, 0.10);
    pub const LOW_EDGE: Color = Color::srgb(1.0, 0.34, 0.24);
    pub const HEART: Color = Color::srgb(0.93, 0.24, 0.25);
    /// The soft dark in the corner behind a piece, at its darkest: no edge of
    /// its own, so that the name stays a label and pale sand carries it.
    pub const SHADE: f32 = 0.72;
    /// The shadow under the name and the score (px, how black).
    pub const DROP: (f32, f32) = (1.5, 0.95);
}

const HEART: Handle<Image> = weak_handle!("2f9a4c11-77d0-4b7e-8c1a-6d3b5e0a9f21");
const SHADE: Handle<Image> = weak_handle!("8d1e5b74-0c2a-4f93-a6e8-91b4c7d02a35");

#[derive(Component)]
pub struct Panel;
#[derive(Component)]
pub struct Name;
#[derive(Component)]
pub struct Plate;
#[derive(Component)]
pub struct Heart;
#[derive(Component)]
pub struct Track(usize);
#[derive(Component)]
pub struct Fill(usize);
#[derive(Component)]
pub struct Lost {
    who: usize,
    mirrored: bool,
}
/// A meter with its word: out of the layout while its class has no meter.
#[derive(Component)]
pub struct Worded;
#[derive(Component)]
pub struct Word;
#[derive(Component)]
pub struct Score(usize);
#[derive(Component)]
pub struct ScoreRoot;

/// What the bars remember of each fighter: the creatures' own memory.
#[derive(Resource, Default)]
pub struct Memory(bars::Memory);

/// Black, deepest in the top left corner and gone by the far edges.
fn shade() -> Image {
    const N: u32 = 64;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for py in 0..N {
        for px in 0..N {
            let (x, y) = (px as f32 / (N - 1) as f32, py as f32 / (N - 1) as f32);
            let d = (x.powi(3) + y.powi(3)).cbrt().min(1.0);
            let a = look::SHADE * (1.0 - d * d * (3.0 - 2.0 * d));
            data.extend([0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: N,
            height: N,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn drop_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(look::DROP.0),
        color: Color::srgba(0.0, 0.0, 0.0, look::DROP.1),
    }
}

/// A heart, as white on nothing, to be tinted.
fn heart() -> Image {
    const N: u32 = 48;
    let inside = |px: f32, py: f32| {
        let x = (px / N as f32 - 0.5) * 2.5;
        let y = (0.5 - py / N as f32) * 2.5 + 0.12;
        let a = x * x + y * y - 1.0;
        a * a * a - x * x * y * y * y <= 0.0
    };
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for py in 0..N {
        for px in 0..N {
            let hit = (0..16)
                .filter(|s| {
                    inside(
                        px as f32 + (s % 4) as f32 / 4.0 + 0.125,
                        py as f32 + (s / 4) as f32 / 4.0 + 0.125,
                    )
                })
                .count();
            data.extend([255, 255, 255, (hit * 255 / 16) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: N,
            height: N,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub struct VitalsPlugin;

impl Plugin for VitalsPlugin {
    fn build(&self, app: &mut App) {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        images.insert(HEART.id(), heart());
        images.insert(SHADE.id(), shade());
        app.init_resource::<Memory>()
            .add_systems(Update, (update, plate));
    }
}

/// **One fighter's piece**: `who` is the HUD's slot, you first. `mirrored`
/// faces left, for the top right, and has no meters: those are its player's.
pub fn panel(parent: &mut ChildSpawnerCommands, who: usize, mirrored: bool, extra: impl Bundle) {
    let side = if mirrored {
        AlignItems::FlexEnd
    } else {
        AlignItems::FlexStart
    };
    parent
        .spawn((
            Node {
                width: Val::Px(look::WIDE),
                flex_direction: FlexDirection::Column,
                align_items: side,
                row_gap: Val::Px(3.0),
                ..default()
            },
            Panel,
            extra,
        ))
        .with_children(|panel| {
            // Out to the screen's own corner, past the HUD's margin.
            let mut behind = Node {
                position_type: PositionType::Absolute,
                top: Val::Px(-18.0),
                width: Val::Percent(135.0),
                height: Val::Percent(150.0),
                min_height: Val::Px(90.0),
                ..default()
            };
            if mirrored {
                behind.right = Val::Px(-18.0);
            } else {
                behind.left = Val::Px(-18.0);
            }
            panel.spawn((
                ImageNode {
                    image: SHADE,
                    image_mode: NodeImageMode::Stretch,
                    flip_x: mirrored,
                    ..default()
                },
                behind,
                ZIndex(-1),
            ));
            let name = (
                Text::new(""),
                TextFont {
                    font: typeface::NAMES,
                    font_size: look::NAME.0,
                    ..default()
                },
                TextColor(typeface::GOLD),
                drop_shadow(),
                TextLayout::new_with_no_wrap(),
                ClassLabel(who),
                Name,
            );
            if mirrored {
                panel.spawn(name);
            } else {
                hud::picker(panel, who, name);
            }
            health(panel, who, mirrored);
            if !mirrored {
                worded(panel, "Balance", |m| hud::spawn_bar(m, who));
                worded(panel, "Momentum", |m| hud::spawn_momentum(m, who, 100.0));
                worded(panel, "Tempo", |m| hud::spawn_tempo(m, who, 100.0));
                worded(panel, "Heart", |m| hud::spawn_heart(m, who));
            }
        });
}

fn health(panel: &mut ChildSpawnerCommands, who: usize, mirrored: bool) {
    let way = if mirrored {
        FlexDirection::RowReverse
    } else {
        FlexDirection::Row
    };
    panel
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: way,
            align_items: AlignItems::Center,
            column_gap: Val::Px(7.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                ImageNode {
                    image: HEART,
                    color: look::HEART,
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node::default(),
                Heart,
            ));
            let round = BorderRadius::all(Val::Px(5.0));
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(look::BAR.0),
                    border: UiRect::all(Val::Px(2.0)),
                    flex_direction: way,
                    ..default()
                },
                BackgroundColor(look::BACK),
                BorderColor(look::EDGE),
                BorderRadius::all(Val::Px(7.0)),
                Outline::new(Val::Px(2.0), Val::ZERO, look::RING),
                Track(who),
            ))
            .with_children(|track| {
                let mut lost = Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    width: Val::Percent(100.0),
                    ..default()
                };
                if mirrored {
                    lost.right = Val::Px(0.0);
                } else {
                    lost.left = Val::Px(0.0);
                }
                track.spawn((
                    lost,
                    BackgroundColor(look::LOST),
                    round,
                    Lost { who, mirrored },
                ));
                track
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        round,
                        HealthBar { who, grey: false },
                        Fill(who),
                    ))
                    .with_children(|fill| {
                        fill.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(40.0),
                                ..default()
                            },
                            BackgroundColor(look::SHINE),
                            round,
                        ));
                    });
                track.spawn((
                    Node {
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(look::GREY),
                    HealthBar { who, grey: true },
                ));
            });
        });
}

/// A meter and the word for it.
fn worded(
    panel: &mut ChildSpawnerCommands,
    word: &str,
    bar: impl FnOnce(&mut ChildSpawnerCommands),
) {
    panel
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(6.0),
                align_items: AlignItems::FlexStart,
                display: Display::None,
                ..default()
            },
            Worded,
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(word),
                typeface::reading(look::WORD.0),
                TextColor(typeface::CREAM),
                typeface::SHADOW,
                Node {
                    width: Val::Px(look::WORD.0 * 5.0),
                    ..default()
                },
                Word,
            ));
            row.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                // The word's middle and the bar's are level.
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            })
            .with_children(bar);
        });
}

/// The score, at the top between the two panels: each side's rounds in its
/// own colour, yours first, on your side.
pub fn score(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|row| {
            let font = typeface::reading(look::SCORE.0);
            row.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderRadius::all(Val::Px(8.0)),
                Plate,
            ))
            .with_children(|plate| {
                plate
                    .spawn((Text::new(""), font.clone(), typeface::SHADOW, ScoreRoot))
                    .with_children(|text| {
                        for i in 0..sim::state::MAX_PLAYERS {
                            text.spawn((
                                TextSpan::new(""),
                                font.clone(),
                                TextColor(Color::NONE),
                                Score(i),
                            ));
                        }
                    });
            });
        });
}

/// The dark the score stands on, where there is a score: its two colours are
/// near those of sand and sky.
pub fn plate(sim: Res<crate::Sim>, mut score: Query<&mut BackgroundColor, With<Plate>>) {
    let dark = if hud::versus(&sim.cur) {
        look::PLATE
    } else {
        Color::NONE
    };
    for mut ground in &mut score {
        ground.set_if_neq(BackgroundColor(dark));
    }
}

/// A number scaled for the screen, never under its floor.
fn at((size, least): (f32, f32), k: f32) -> f32 {
    (size * k).max(least).round()
}

/// Sizes by the screen, the pale slice and the low state by the fight, and a
/// meter's word only while its meter is there.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn update(
    sim: Res<crate::Sim>,
    screen: Query<&Window, With<PrimaryWindow>>,
    mut memory: ResMut<Memory>,
    mut nodes: ParamSet<(
        Query<(&mut Node, Has<hud::RivalRow>), With<Panel>>,
        Query<&mut Node, With<Heart>>,
        Query<(&Track, &mut Node, &mut BorderColor)>,
        Query<(&Lost, &mut Node)>,
        Query<(&mut Node, &Children), With<Worded>>,
        Query<(&Visibility, &mut Node), With<hud::TempoPips>>,
        Query<&mut Node, With<Word>>,
    )>,
    mut fills: Query<(&Fill, &mut BackgroundColor)>,
    mut sizes: Query<(&mut TextFont, Has<Name>, Has<Word>), Or<(With<Name>, With<Word>)>>,
    holders: Query<&Children>,
    bars_shown: Query<
        &Visibility,
        Or<(
            With<hud::MeterRow>,
            With<hud::MomentumRow>,
            With<hud::TempoRow>,
            With<hud::HeartRow>,
        )>,
    >,
    mut spans: Query<
        (&Score, &mut TextSpan, &mut TextColor, &mut TextFont),
        (Without<Name>, Without<Word>),
    >,
) {
    let Ok(window) = screen.single() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    let k = (h / 760.0).clamp(look::SCALE.0, look::SCALE.1);
    // Half a narrow screen, less the score, only when somebody has the other.
    let rival = hud::versus(&sim.cur);
    let room = if rival {
        (w - 36.0 - look::MIDDLE) / 2.0
    } else {
        w - 36.0
    };
    let wide = Val::Px((look::WIDE * k).min(room).round());
    for (mut node, theirs) in &mut nodes.p0() {
        // Unseen is not enough: it would still have its half of the row.
        let display = if theirs && !rival {
            Display::None
        } else {
            Display::Flex
        };
        if node.width != wide || node.display != display {
            node.width = wide;
            node.display = display;
        }
    }
    let bar = at(look::BAR, k);
    for mut node in &mut nodes.p1() {
        let side = Val::Px(bar + 2.0);
        if node.width != side {
            node.width = side;
            node.height = side;
        }
    }
    for (mut font, name, _) in &mut sizes {
        let px = at(if name { look::NAME } else { look::WORD }, k);
        if font.font_size != px {
            font.font_size = px;
        }
    }
    let column = Val::Px((at(look::WORD, k) * 5.0).round());
    for mut node in &mut nodes.p6() {
        if node.width != column {
            node.width = column;
        }
    }

    // The fighters, as the creatures' bars are told of a creature.
    let mut seen: Creatures = [None; bars::SLOTS];
    for (slot, out) in seen.iter_mut().take(sim::state::MAX_PLAYERS).enumerate() {
        let p = &sim.cur.players[hud::seat(&sim, slot)];
        *out = Some(Creature {
            key: 1 + p.class as u32 + if p.kit.is_novice() { 100 } else { 0 },
            crown: [0.0; 3],
            lo: [0.0; 3],
            hi: [0.0; 3],
            health: p.health,
            full: p.full_health(),
            poise: None,
            big: false,
            hunting: false,
            fighting: false,
        });
    }
    let drawn = memory.0.update(sim.cur.frame, &seen);
    let low = |who: usize| {
        let p = &sim.cur.players[hud::seat(&sim, who)];
        view::hud::low(p.health, p.full_health())
    };
    for (track, mut node, mut edge) in &mut nodes.p2() {
        if node.height != Val::Px(bar) {
            node.height = Val::Px(bar);
        }
        edge.set_if_neq(BorderColor(if low(track.0) {
            look::LOW_EDGE
        } else {
            look::EDGE
        }));
    }
    for (lost, mut node) in &mut nodes.p3() {
        let Some(fill) = drawn[lost.who] else {
            continue;
        };
        debug_assert!(lost.mirrored == (node.right == Val::Px(0.0)));
        let wide = Val::Percent(100.0 * fill.ghost.clamp(0.0, 1.0));
        if node.width != wide {
            node.width = wide;
        }
    }
    for (fill, mut colour) in &mut fills {
        let ink = if low(fill.0) {
            look::LOW
        } else {
            hud::seat_colour(&sim.cur, hud::seat(&sim, fill.0))
        };
        colour.set_if_neq(BackgroundColor(ink));
    }

    for (mut node, children) in &mut nodes.p4() {
        let has = children
            .iter()
            .filter_map(|c| holders.get(c).ok())
            .flat_map(|held| held.iter())
            .any(|bar| bars_shown.get(bar).is_ok_and(|v| *v != Visibility::Hidden));
        let want = if has { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (shown, mut node) in &mut nodes.p5() {
        let want = if *shown == Visibility::Hidden {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != want {
            node.display = want;
        }
    }

    let kept = hud::versus(&sim.cur) || crate::dev_mode();
    let present = sim.cur.present();
    let px = at(look::SCORE, k);
    for (slot, mut span, mut colour, mut font) in &mut spans {
        let who = hud::seat(&sim, slot.0);
        let mut said = String::new();
        if kept && slot.0 < present {
            if slot.0 > 0 {
                said.push_str(" \u{2013} ");
            }
            said.push_str(&sim.cur.players[who].rounds_won.to_string());
            if slot.0 + 1 == present && sim.stepping() && crate::dev_mode() {
                said.push_str(&format!("   f{}", sim.cur.frame));
            }
        }
        if span.0 != said {
            span.0 = said;
        }
        if font.font_size != px {
            font.font_size = px;
        }
        colour.set_if_neq(TextColor(hud::seat_colour(&sim.cur, who)));
    }
}
