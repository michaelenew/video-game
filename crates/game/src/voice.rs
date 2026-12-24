//! **A voice on the screen**: the dying hunter's orders
//! (`sim::underfall::orders`), the one place anything speaks. A black fade
//! rises from the bottom edge across the whole width, the speaker's name
//! stands over the words, and while it shows nothing else talks: whatever
//! carries [`Hushed`] is hidden until the line is done.
//!
//! The fade in and out is the picture's own clock; which line is said is the
//! world's (`sim::wreck::Camp::saying`).

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::PrimaryWindow;
use sim::underfall::orders;

use crate::typeface;

/// Anything that is read at leisure -- the kit's line, the readout at the
/// bottom left, the place's name -- and waits while somebody speaks. What a
/// fighter must react to does not carry it.
#[derive(Component)]
pub struct Hushed;

#[derive(Component)]
pub struct Shade;
#[derive(Component)]
pub struct Block;
#[derive(Component)]
pub struct Words;
/// A letter of the speaker's name (`false`), or the space that sets two
/// apart (`true`): bevy has no letter spacing.
#[derive(Component)]
pub struct Name(bool);

/// How long the fade takes, in or out (s).
const FADE: f32 = 0.33;
/// The fade's height, as a share of the screen's: clear by about a quarter.
const SHARE: f32 = 0.27;
/// How black it is at the bottom edge.
const DARKEST: f32 = 0.97;
/// Texels up the fade.
const STEPS: u32 = 256;

#[derive(Resource, Default)]
pub struct Voice {
    /// How far the fade is in, 0 to 1.
    level: f32,
}

/// **The fade's shape**: how black it is `t` of the way up it, `t` from 0 at
/// the bottom edge to 1 at its top. Flat at both ends, so neither shows as a
/// line, and held dark low down, where the words are.
fn shade(t: f32) -> f32 {
    let s = t.clamp(0.0, 1.0).powf(1.5);
    DARKEST * (1.0 - s * s * (3.0 - 2.0 * s))
}

fn shade_image() -> Image {
    let data = (0..STEPS)
        .flat_map(|row| {
            let t = 1.0 - row as f32 / (STEPS - 1) as f32;
            [0, 0, 0, (shade(t) * 255.0).round() as u8]
        })
        .collect();
    Image::new(
        Extent3d {
            width: 1,
            height: STEPS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The fade's level `dt` seconds on. A long frame moves it no further than a
/// tenth of a second would, so it never pops.
fn step(level: f32, speaking: bool, dt: f32) -> f32 {
    let by = dt.min(0.1) / FADE;
    (level + if speaking { by } else { -by }).clamp(0.0, 1.0)
}

/// A speaker's name, each word capitalised: what small capitals are cut for.
pub fn titled(name: &str) -> String {
    name.split(' ')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Spawned in every game and hidden until somebody speaks: the recruit's can be
/// opened from inside any other (`crate::open`).
pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        ImageNode {
            image: images.add(shade_image()),
            image_mode: NodeImageMode::Stretch,
            color: Color::NONE,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(0.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(SHARE * 100.0),
            ..default()
        },
        // Under the bars and the crosshair, over the world.
        GlobalZIndex(-1),
        Visibility::Hidden,
        Shade,
    ));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            Block,
        ))
        .with_children(|block| {
            let name = titled(orders::SPEAKER);
            let mut letters = name.chars();
            let first = letters.next().map(String::from).unwrap_or_default();
            let font = TextFont {
                font: typeface::NAMES,
                ..default()
            };
            block
                .spawn((
                    Text::new(first),
                    font.clone(),
                    TextColor(Color::NONE),
                    TextLayout::new_with_no_wrap(),
                    Name(false),
                ))
                .with_children(|line| {
                    for c in letters {
                        for (s, gap) in [(' ', true), (c, false)] {
                            line.spawn((
                                TextSpan::new(s.to_string()),
                                font.clone(),
                                TextColor(Color::NONE),
                                Name(gap),
                            ));
                        }
                    }
                });
            block.spawn((
                Text::new(""),
                typeface::reading(31.0),
                TextColor(Color::NONE),
                TextShadow {
                    offset: Vec2::new(1.0, 1.5),
                    color: Color::NONE,
                },
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    max_width: Val::Percent(84.0),
                    ..default()
                },
                Words,
            ));
        });
}

/// The line being said, faded in and out, and everything else hushed while it
/// is.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn update(
    sim: Res<crate::Sim>,
    time: Res<Time>,
    screen: Query<&Window, With<PrimaryWindow>>,
    mut voice: ResMut<Voice>,
    mut shades: Query<
        (&mut ImageNode, &mut Node, &mut Visibility),
        (With<Shade>, Without<Block>, Without<Hushed>),
    >,
    mut blocks: Query<
        (&mut Node, &ComputedNode, &mut Visibility),
        (With<Block>, Without<Shade>, Without<Hushed>),
    >,
    mut words: Query<(&mut Text, &mut TextFont, &mut TextShadow), (With<Words>, Without<Name>)>,
    mut names: Query<(&Name, &mut TextFont), Without<Words>>,
    mut colours: Query<(&mut TextColor, Has<Words>), Or<(With<Words>, With<Name>)>>,
    mut hushed: Query<&mut Visibility, With<Hushed>>,
) {
    // The rock's offer at the top of the climb wins over the hunter.
    let camp = sim.camp.as_ref().filter(|_| !sim.cur.may_step_up(0));
    let says = camp.and_then(|c| c.saying(&sim.cur));
    // A line due and not yet heard (the frame between two) is still his turn.
    let speaking = says.is_some() || camp.is_some() && orders::due(&sim.cur, 0).is_some();
    let level = step(voice.level, speaking, time.delta_secs());
    voice.level = level;
    let quiet = !speaking && level <= 0.0;
    for mut v in &mut hushed {
        v.set_if_neq(if quiet {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let (Ok((mut image, mut fade, mut shown)), Ok((mut block, size, mut said))) =
        (shades.single_mut(), blocks.single_mut())
    else {
        return;
    };
    let want = if level > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    shown.set_if_neq(want);
    said.set_if_neq(want);
    let (Ok(window), Ok((mut text, mut font, mut shadow))) = (screen.single(), words.single_mut())
    else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    let px = typeface::spoken(w, h);
    if let Some(says) = says {
        let set = typeface::set(says);
        if text.0 != set {
            text.0 = set;
        }
    }
    if font.font_size != px {
        font.font_size = px;
    }
    for (name, mut font) in &mut names {
        let letter = (px * 0.75).max(12.0);
        let size = if name.0 { letter * 0.5 } else { letter };
        if font.font_size != size {
            font.font_size = size;
        }
    }
    let margin = (h * 0.052).round();
    // And a little air between the name and the words.
    let air = Val::Px((px * 0.15).round());
    if block.bottom != Val::Px(margin) || block.row_gap != air {
        block.bottom = Val::Px(margin);
        block.row_gap = air;
    }
    // A quarter of the screen, or higher where the words wrap to more lines
    // than that holds (a tall phone, a small window): the name stays on dark.
    let tall = margin + size.size().y * size.inverse_scale_factor();
    let height = Val::Px((h * SHARE).max(tall * 1.5).round());
    if fade.height != height {
        fade.height = height;
    }
    // Eased, so it neither starts nor stops with a jerk.
    let a = level * level * (3.0 - 2.0 * level);
    image.color = Color::WHITE.with_alpha(a);
    shadow.color = Color::BLACK.with_alpha(0.7 * a);
    for (mut colour, is_words) in &mut colours {
        let ink = if is_words {
            typeface::CREAM
        } else {
            typeface::GOLD
        };
        colour.set_if_neq(TextColor(ink.with_alpha(a)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fade_is_darkest_at_the_bottom_and_clear_by_a_quarter_of_the_screen() {
        const { assert!(SHARE <= 0.27) };
        assert!(shade(0.0) >= 0.95);
        assert_eq!(shade(1.0), 0.0);
        let at = |row: u32| shade(row as f32 / (STEPS - 1) as f32);
        for row in 1..STEPS {
            let fall = at(row - 1) - at(row);
            // Never lighter below, and no step that would show as a band.
            assert!((0.0..0.012).contains(&fall), "row {row} falls {fall}");
        }
        // No edge where it ends, and dark where the words sit.
        assert!(shade(0.95) < 0.02);
        assert!(shade(0.3) > 0.8);
    }

    #[test]
    fn it_fades_in_and_out_over_about_a_third_of_a_second() {
        let run = |from: f32, speaking: bool| {
            (0..).scan(from, move |l, _| {
                *l = step(*l, speaking, 1.0 / 60.0);
                Some(*l)
            })
        };
        let up = run(0.0, true).position(|l| l >= 1.0).unwrap();
        let down = run(1.0, false).position(|l| l <= 0.0).unwrap();
        assert!(
            (18..=22).contains(&up) && (18..=22).contains(&down),
            "{up} {down}"
        );
        assert!(step(0.0, true, 5.0) < 0.5);
    }

    /// The next line follows the one before directly, so nothing that was
    /// hushed comes back between them.
    #[test]
    fn the_hunter_has_a_line_due_on_every_frame_until_he_is_done() {
        let mut w = sim::World::new();
        w.arena = sim::underfall::START;
        w.players[0].pos = orders::hunter(&w);
        for f in 0..orders::QUIET {
            w.frame = f;
            assert!(orders::due(&w, 0).is_some(), "silent on frame {f}");
        }
        w.frame = orders::QUIET;
        assert!(orders::due(&w, 0).is_none());
    }

    #[test]
    fn the_name_is_capitalised_word_by_word() {
        assert_eq!(titled("Senior hunter"), "Senior Hunter");
    }
}
