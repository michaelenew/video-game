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
/// A word on a tile: its key's letter, its name or what it does.
#[derive(Component)]
pub struct Word(usize, usize);

const GROUND: Color = Color::srgba(0.04, 0.05, 0.07, 0.72);
const EDGE: Color = Color::srgba(0.85, 0.72, 0.47, 0.8);
/// How faint a tile's words are while its move is held back.
const DIM: f32 = 0.35;
/// Each word's size at 1280 x 760, and the smallest it is let go.
const SIZES: [(f32, f32); 3] = [(13.0, 10.0), (19.0, 12.0), (15.0, 11.0)];
/// A tile at 1280 x 760, and the narrowest it is let go (px).
const WIDE: f32 = 132.0;
const NARROW: f32 = 94.0;

fn scale(w: f32, h: f32) -> f32 {
    (w / 1280.0).min(h / 760.0).min(1.5)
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
                        for (k, (size, _)) in SIZES.iter().enumerate() {
                            tile.spawn((
                                Text::new(""),
                                typeface::reading(*size),
                                TextColor(typeface::CREAM),
                                TextLayout::new_with_no_wrap(),
                                Word(i, k),
                            ));
                        }
                    });
                }
            });
        });
}

#[allow(clippy::type_complexity)] // a Bevy system
pub fn update(
    sim: Res<crate::Sim>,
    screen: Query<&Window, With<PrimaryWindow>>,
    mut line: Query<(&mut Text, &mut TextFont), (With<Line>, Without<Word>)>,
    mut banner: Query<&mut TextFont, (With<Banner>, Without<Line>, Without<Word>)>,
    mut frames: Query<(&Frame, &mut Node, &mut BorderColor), Without<KitText>>,
    mut cue: Query<&mut Node, With<KitText>>,
    mut words: Query<
        (&Word, &mut Text, &mut TextFont, &mut TextColor),
        (Without<Line>, Without<Banner>),
    >,
) {
    let (Ok(window), Ok((mut text, mut font))) = (screen.single(), line.single_mut()) else {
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
    let said = typeface::set(&view::hud::line(&sim.cur, me, crate::hud::versus(&sim.cur)));
    if text.0 != said {
        text.0 = said;
    }
    let small = (typeface::SMALL * k).max(12.0).round();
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
        let tall = Val::Px((66.0 * k).max(46.0).round());
        if node.display != want || node.width != width || node.min_height != tall {
            node.display = want;
            node.width = width;
            node.min_height = tall;
        }
        let ready = tile.is_some_and(|t| t.ready);
        edge.set_if_neq(BorderColor(EDGE.with_alpha(if ready { 0.8 } else { 0.22 })));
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
