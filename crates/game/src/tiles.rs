//! **The button tiles**, bottom centre: one a click, lying as the mouse's
//! buttons do, and the small line over them of what can be done here. What
//! they say is `view::hud`'s, from the simulation's own tables; this draws it.
//! They wait while the hunter speaks ([`crate::voice::Hushed`]), and the
//! landing screen puts them away with the rest (`front::hide_hud`).

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::hud::Banner;
use crate::novice::KitText;
use crate::typeface;

#[derive(Component)]
pub struct Row;
#[derive(Component)]
pub struct Line;
#[derive(Component)]
pub struct Frame(usize);
/// The drawn mouse at the head of a click's tile, and the key cap at the head
/// of a key's.
#[derive(Component)]
pub struct Mouse(usize);
#[derive(Component)]
pub struct Cap(usize);
/// One of the mouse's three buttons: the tile, and which (`L`, `M`, `R`).
#[derive(Component)]
pub struct Button(usize, &'static str);

/// The mouse's size at 1280 x 760 (px).
const MOUSE: Vec2 = Vec2::new(17.0, 24.0);

/// **A mouse, drawn from boxes**: its body, the two buttons across the top and
/// the wheel between them. One button is filled.
fn mouse(tile: &mut ChildSpawnerCommands, i: usize) {
    drawn(tile, Some(i), None, 1.0);
}

/// The same mouse, drawn for what is not a tile (`course_hint`): with the
/// button `lit` (`L`, `M` or `R`) filled, and nothing of the tiles' to update.
pub fn mouse_lit(tile: &mut ChildSpawnerCommands, lit: &'static str, grow: f32) {
    drawn(tile, None, Some(lit), grow);
}

fn drawn(
    tile: &mut ChildSpawnerCommands,
    tile_of: Option<usize>,
    lit: Option<&'static str>,
    grow: f32,
) {
    let i = tile_of.unwrap_or(0);
    let part = |left: f32, top: f32, wide: f32, tall: f32| Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(left),
        top: Val::Percent(top),
        width: Val::Percent(wide),
        height: Val::Percent(tall),
        ..default()
    };
    let mut body = tile.spawn((
        Node {
            width: Val::Px(MOUSE.x * grow),
            height: Val::Px(MOUSE.y * grow),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BorderColor(typeface::CREAM),
        BorderRadius::all(Val::Percent(48.0)),
    ));
    if tile_of.is_some() {
        body.insert(Mouse(i));
    }
    body.with_children(|body| {
        // The buttons' lower edge, and the seam between them.
        body.spawn((
            part(0.0, 45.0, 100.0, 5.0),
            BackgroundColor(typeface::CREAM),
        ));
        body.spawn((part(47.0, 0.0, 6.0, 45.0), BackgroundColor(typeface::CREAM)));
        let round = Val::Percent(100.0);
        let none = Val::Px(0.0);
        for (which, node, radius) in [
            (
                "L",
                part(0.0, 0.0, 47.0, 45.0),
                BorderRadius::new(round, none, none, none),
            ),
            (
                "R",
                part(53.0, 0.0, 47.0, 45.0),
                BorderRadius::new(none, round, none, none),
            ),
            ("M", part(33.0, 10.0, 34.0, 30.0), BorderRadius::all(round)),
        ] {
            let fill = if lit == Some(which) {
                typeface::GOLD
            } else {
                Color::NONE
            };
            let mut button = body.spawn((node, radius, BackgroundColor(fill)));
            if tile_of.is_some() {
                button.insert(Button(i, which));
            }
        }
    });
}

/// A word on a tile: its key's letter, its name or what it does.
#[derive(Component)]
pub struct Word(usize, usize);

pub(crate) const GROUND: Color = Color::srgba(0.04, 0.05, 0.07, 0.72);
pub(crate) const EDGE: Color = Color::srgba(0.85, 0.72, 0.47, 0.8);
/// How faint a tile's words are while its move is held back.
const DIM: f32 = 0.35;
/// Each word's size at 1280 x 760, and the smallest it is let go.
const SIZES: [(f32, f32); 3] = [(13.0, 10.0), (19.0, 12.0), (15.0, 11.0)];
/// A tile at 1280 x 760, and the narrowest it is let go (px).
const WIDE: f32 = 132.0;
const NARROW: f32 = 94.0;
/// How tall a tile is at 1280 x 760, and the lowest it is let go (px).
const TALL: f32 = 74.0;
const LOW: f32 = 54.0;

fn scale(w: f32, h: f32) -> f32 {
    (w / 1280.0).min(h / 760.0).min(1.5)
}

/// **How far up from the bottom of a `w` by `h` screen the tiles and the line
/// over them reach**: what else is painted on the screen keeps above it.
pub fn clear(w: f32, h: f32) -> f32 {
    let k = scale(w, h);
    // The row's own margin, a tile, the gap, a line of words, and air.
    12.0 + (TALL * k).max(LOW) + 6.0 + (typeface::SMALL * k).max(12.0) * 1.2 + 8.0
}

pub fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(12.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            },
            crate::voice::Hushed,
            Visibility::Inherited,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(""),
                typeface::reading(typeface::SMALL),
                TextColor(typeface::CREAM),
                typeface::SHADOW,
                TextLayout::new_with_justify(JustifyText::Center),
                Line,
            ));
            root.spawn((
                Node {
                    column_gap: Val::Px(6.0),
                    ..default()
                },
                Row,
            ))
            .with_children(|row| {
                for i in 0..4 {
                    row.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            padding: UiRect::axes(Val::Px(2.0), Val::Px(3.0)),
                            display: Display::None,
                            ..default()
                        },
                        BorderColor(EDGE),
                        BorderRadius::all(Val::Px(4.0)),
                        BackgroundColor(GROUND),
                        Frame(i),
                    ))
                    .with_children(|tile| {
                        let word = |k: usize| {
                            (
                                Text::new(""),
                                typeface::reading(SIZES[k].0),
                                TextColor(typeface::CREAM),
                                TextLayout::new_with_no_wrap(),
                                Word(i, k),
                            )
                        };
                        mouse(tile, i);
                        tile.spawn((
                            Node {
                                border: UiRect::all(Val::Px(1.0)),
                                padding: UiRect::axes(Val::Px(6.0), Val::Px(0.0)),
                                min_height: Val::Px(MOUSE.y),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor(typeface::CREAM),
                            BorderRadius::all(Val::Px(4.0)),
                            Cap(i),
                        ))
                        .with_children(|cap| {
                            cap.spawn(word(0));
                        });
                        tile.spawn(word(1));
                        tile.spawn(word(2));
                    });
                }
            });
        });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn update(
    sim: Res<crate::Sim>,
    mut coach: ResMut<crate::tutorial::Coach>,
    voice: Res<crate::voice::Voice>,
    screen: Query<&Window, With<PrimaryWindow>>,
    mut line: Query<(&mut Text, &mut TextFont, &mut TextColor), (With<Line>, Without<Word>)>,
    mut banner: Query<&mut TextFont, (With<Banner>, Without<Line>, Without<Word>)>,
    mut frames: Query<
        (&Frame, &mut Node, &mut BorderColor),
        (Without<KitText>, Without<Mouse>, Without<Cap>),
    >,
    mut cue: Query<&mut Node, With<KitText>>,
    mut mice: Query<
        (&Mouse, &mut Node, &mut BorderColor),
        (Without<KitText>, Without<Cap>, Without<Frame>),
    >,
    mut caps: Query<
        (&Cap, &mut Node, &mut BorderColor),
        (Without<KitText>, Without<Mouse>, Without<Frame>),
    >,
    mut buttons: Query<(&Button, &mut BackgroundColor)>,
    mut words: Query<
        (&Word, &mut Text, &mut TextFont, &mut TextColor),
        (Without<Line>, Without<Banner>),
    >,
) {
    let (Ok(window), Ok((mut text, mut font, mut ink))) = (screen.single(), line.single_mut())
    else {
        return;
    };
    let k = scale(window.width(), window.height());
    // The wagon's cue keeps its place above the tiles and under the
    // crosshair on a small screen.
    for mut node in &mut cue {
        let up = Val::Px((140.0 * window.height() / 760.0).max(92.0).round());
        if node.bottom != up {
            node.bottom = up;
        }
    }
    let me = sim.local_player();
    let tiles = view::hud::tiles(&sim.cur, me);
    let mut said = typeface::set(&view::hud::line(&sim.cur, me, crate::hud::versus(&sim.cur)));
    coach.in_game(sim.opened);
    // What saves them is said alone.
    let dodge = coach.dodge.said(sim.cur.frame, voice.speaking());
    if dodge {
        said = view::hud::DodgeLesson::WORDS.into();
    }
    if text.0 != said {
        text.0 = said;
    }
    let (size, least) = if dodge {
        let [size, least] = view::hud::DodgeLesson::SIZE;
        (size, least)
    } else {
        (typeface::SMALL, 12.0)
    };
    ink.set_if_neq(TextColor(if dodge {
        typeface::GOLD
    } else {
        typeface::CREAM
    }));
    let small = (size * k).max(least).round();
    if font.font_size != small {
        font.font_size = small;
    }
    // The round's banner comes down with a small screen too.
    for mut font in &mut banner {
        let px = (typeface::BANNER * k).max(22.0).round();
        if font.font_size != px {
            font.font_size = px;
        }
    }
    for (frame, mut node, mut edge) in &mut frames {
        let tile = tiles[frame.0];
        let want = if tile.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        let width = Val::Px((WIDE * k).max(NARROW).round());
        let tall = Val::Px((TALL * k).max(LOW).round());
        if node.display != want || node.width != width || node.min_height != tall {
            node.display = want;
            node.width = width;
            node.min_height = tall;
        }
        let ready = tile.is_some_and(|t| t.ready);
        edge.set_if_neq(BorderColor(EDGE.with_alpha(if ready { 0.8 } else { 0.22 })));
    }
    let faint = |i: usize| {
        if tiles[i].is_some_and(|t| t.ready) {
            1.0
        } else {
            DIM
        }
    };
    let key = |i: usize| tiles[i].map_or("", |t| t.key);
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    let grow = k.max(0.75);
    for (mouse, mut node, mut edge) in &mut mice {
        let want = show(matches!(key(mouse.0), "L" | "M" | "R"));
        let size = (
            Val::Px((MOUSE.x * grow).round()),
            Val::Px((MOUSE.y * grow).round()),
        );
        if node.display != want || (node.width, node.height) != size {
            node.display = want;
            (node.width, node.height) = size;
        }
        edge.set_if_neq(BorderColor(typeface::CREAM.with_alpha(faint(mouse.0))));
    }
    for (cap, mut node, mut edge) in &mut caps {
        let want = show(!matches!(key(cap.0), "" | "L" | "M" | "R"));
        let tall = Val::Px((MOUSE.y * grow).round());
        if node.display != want || node.min_height != tall {
            node.display = want;
            node.min_height = tall;
        }
        edge.set_if_neq(BorderColor(typeface::CREAM.with_alpha(faint(cap.0))));
    }
    for (button, mut fill) in &mut buttons {
        let ink = if key(button.0) == button.1 {
            typeface::GOLD.with_alpha(faint(button.0))
        } else {
            Color::NONE
        };
        fill.set_if_neq(BackgroundColor(ink));
    }
    for (word, mut text, mut font, mut colour) in &mut words {
        let Some(tile) = tiles[word.0] else {
            continue;
        };
        let want = [tile.key, tile.name, tile.does][word.1];
        if text.0 != want {
            want.clone_into(&mut text.0);
        }
        let (size, least) = SIZES[word.1];
        let px = (size * k).max(least).round();
        if font.font_size != px {
            font.font_size = px;
        }
        let ink = if word.1 == 0 {
            typeface::GOLD
        } else {
            typeface::CREAM
        };
        colour.set_if_neq(TextColor(ink.with_alpha(if tile.ready {
            1.0
        } else {
            DIM
        })));
    }
}
