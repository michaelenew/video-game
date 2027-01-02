//! **A voice on the screen**: the dying hunter's orders
//! (`sim::underfall::orders`), and the camp's at the top of the climb, the
//! captain and five hunters (`sim::underfall::camp`). The summit choice shows its key below the words.
//! A black fade rises from the bottom edge across the whole width, the speaker's name
//! stands over the words, and while it shows nothing else talks: whatever
//! carries [`Hushed`] is hidden until the line is done.
//!
//! The fade uses the picture's clock; `sim::wreck::Camp::saying` follows the
//! simulation clock.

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
/// What the choosing key does, under a hunter's line.
#[derive(Component)]
pub struct Prompt;
/// A letter of the speaker's name (`false`), or the space that sets two
/// apart (`true`): bevy has no letter spacing.
#[derive(Component)]
pub struct Name(bool);

/// How long the fade takes, in or out (s).
const FADE: f32 = 0.33;
/// The fade's height, as a share of the screen's: high enough that the
/// speaker's name stands on real dark rather than on its edge (the owner).
const SHARE: f32 = 0.34;
/// How black it is at the bottom edge.
const DARKEST: f32 = 0.98;
/// Texels up the fade.
const STEPS: u32 = 256;

#[derive(Resource, Default)]
pub struct Voice {
    /// How far the fade is in, 0 to 1.
    level: f32,
    /// Whose name stands over the words.
    who: &'static str,
}

impl Voice {
    /// Somebody is being heard, or their words are still fading.
    pub fn speaking(&self) -> bool {
        self.level > 0.0
    }
}

/// **The fade's shape**: how black it is `t` of the way up it, `t` from 0 at
/// the bottom edge to 1 at its top. Flat at both ends, so neither shows as a
/// line, and held dark low down, where the words are.
fn shade(t: f32) -> f32 {
    let s = t.clamp(0.0, 1.0).powi(2);
    DARKEST * (1.0 - s * s * (3.0 - 2.0 * s))
}

/// The speaker's name, against words of `px`: never under 14.
fn name_size(px: f32) -> f32 {
    (px * 0.75).max(14.0)
}

/// How high the fade stands on a screen `h` tall under words and name `tall`
/// from the bottom edge: the top of the name is never past [`NAME_AT`] of it.
fn fade_height(h: f32, tall: f32) -> f32 {
    (h * SHARE).max(tall / NAME_AT)
}

/// The furthest up the fade that the top of the name may stand.
const NAME_AT: f32 = 0.46;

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

/// **What the fade holds up this frame**: who speaks and the line under the
/// name, or -- once the captain is done and the Recruit stands within his
/// reach -- the prompt alone, the only way on (`[X] Go with the column`),
/// with neither name nor words. It lasts exactly as long as `leave` holds,
/// which the sim ends on leaving his reach.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Held {
    /// The fade is up.
    speaking: bool,
    /// The name and the words show (somebody is saying something).
    said: bool,
}

fn held(says: bool, due_worded: bool, leave: bool) -> Held {
    Held {
        speaking: says || due_worded || leave,
        said: says || (due_worded && !leave),
    }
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

/// A letter of the name, or a gap: the spans [`Name`] sets apart.
fn spans(line: &mut ChildSpawnerCommands, name: &str) {
    for c in titled(name).chars().skip(1) {
        for (s, gap) in [(' ', true), (c, false)] {
            line.spawn((
                TextSpan::new(s.to_string()),
                name_font(),
                TextColor(Color::NONE),
                Name(gap),
            ));
        }
    }
}

fn name_font() -> TextFont {
    TextFont {
        font: typeface::NAMES,
        ..default()
    }
}

fn initial(name: &str) -> String {
    titled(name).chars().take(1).collect()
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
            block
                .spawn((
                    Text::new(""),
                    name_font(),
                    TextColor(Color::NONE),
                    TextLayout::new_with_no_wrap(),
                    Name(false),
                ))
                .with_children(|line| spans(line, ""));
            for prompt in [false, true] {
                let mut text = block.spawn((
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
                ));
                if prompt {
                    text.insert(Prompt);
                } else {
                    text.insert(Words);
                }
            }
        });
}

/// The line being said, faded in and out, and everything else hushed while it
/// is.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn update(
    mut commands: Commands,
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
    mut words: Query<
        (
            &mut Text,
            &mut TextFont,
            &mut TextShadow,
            Has<Prompt>,
            &mut Node,
        ),
        (
            Or<(With<Words>, With<Prompt>)>,
            Without<Name>,
            Without<Block>,
            Without<Shade>,
        ),
    >,
    mut names: Query<(&Name, &mut TextFont), (Without<Words>, Without<Prompt>)>,
    heading: Query<Entity, (With<Name>, With<Text>)>,
    mut titles: Query<&mut Text, (With<Name>, Without<Words>, Without<Prompt>)>,
    mut colours: Query<
        (&mut TextColor, Has<Words>, Has<Name>),
        Or<(With<Words>, With<Name>, With<Prompt>)>,
    >,
    mut hushed: Query<&mut Visibility, With<Hushed>>,
) {
    let camp = sim.camp.as_ref();
    let says = camp.and_then(|c| c.saying(&sim.cur));
    // Maren hushes the action row while the player can still use X.
    // Put that one live interaction in her prompt slot until control
    // of the line passes back to the tiles.
    let prompt = camp.and_then(|c| {
        c.prompt(&sim.cur)
            .map(String::from)
            .or_else(|| crate::novice::pickup::during_orders(c, &sim.cur, sim.morph.is_some()))
    });
    // A line due and not yet heard (the frame between two) is still his turn,
    // but the fade never rises with no words to stand on it: a game stopped
    // before its first frame has a line due and none said.
    let due = camp.is_some() && orders::due(&sim.cur, 0).is_some();
    let worded = words
        .iter()
        .any(|(text, _, _, prompt, _)| !prompt && !text.0.is_empty());
    let leave = says.is_none() && camp.is_some_and(|c| c.prompt(&sim.cur).is_some());
    let Held {
        speaking,
        said: lines,
    } = held(says.is_some(), due && worded, leave);
    let level = step(voice.level, speaking, time.delta_secs());
    voice.level = level;
    let quiet = !speaking && !due && level <= 0.0;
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
    let Ok(window) = screen.single() else {
        return;
    };
    let (w, h) = (window.width(), window.height());
    let px = typeface::spoken(w, h);
    // Another speaker: their name over the words.
    if let Some(said) = says
        && said.who != voice.who
        && let Ok(line) = heading.single()
        && let Ok(mut first) = titles.get_mut(line)
    {
        voice.who = said.who;
        first.0 = initial(said.who);
        commands
            .entity(line)
            .despawn_related::<Children>()
            .with_children(|c| spans(c, said.who));
    }
    let a = level * level * (3.0 - 2.0 * level);
    for (mut text, mut font, mut shadow, is_prompt, mut node) in &mut words {
        let set = match (is_prompt, says) {
            (false, Some(said)) => Some(typeface::tie(&typeface::set(said.says))),
            (true, Some(_)) => Some(typeface::set(prompt.as_deref().unwrap_or(""))),
            // Fading out: the words stay as they were.
            (false, None) if leave => Some(String::new()),
            (false, None) => None,
            (true, None) if leave => Some(typeface::set(prompt.as_deref().unwrap_or(""))),
            (true, None) => Some(String::new()),
        };
        if let Some(set) = set
            && text.0 != set
        {
            text.0 = set;
        }
        let size = if is_prompt { (px * 0.8).round() } else { px };
        if font.font_size != size {
            font.font_size = size;
        }
        let show = if text.0.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != show {
            node.display = show;
        }
        shadow.color = Color::BLACK.with_alpha(0.7 * a);
    }
    for (name, mut font) in &mut names {
        let letter = name_size(px);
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
    // A third of the screen, or higher where the words wrap to more lines
    // than that holds (a tall phone, a small window): the name stays on dark.
    let tall = margin + size.size().y * size.inverse_scale_factor();
    let height = Val::Px(fade_height(h, tall).round());
    if fade.height != height {
        fade.height = height;
    }
    // Eased, so it neither starts nor stops with a jerk.
    image.color = Color::WHITE.with_alpha(a);
    for (mut colour, is_words, is_name) in &mut colours {
        let ink = if is_words {
            typeface::CREAM
        } else {
            typeface::GOLD
        };
        // The prompt stands alone when nobody is saying anything.
        let alpha = if is_name && !lines { 0.0 } else { a };
        colour.set_if_neq(TextColor(ink.with_alpha(alpha)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fade_is_darkest_at_the_bottom_and_clear_by_the_top() {
        const { assert!(SHARE <= 0.34) };
        assert!(shade(0.0) >= 0.95);
        assert_eq!(shade(1.0), 0.0);
        let at = |row: u32| shade(row as f32 / (STEPS - 1) as f32);
        for row in 1..STEPS {
            let fall = at(row - 1) - at(row);
            // Never lighter below, and no step that would show as a band.
            assert!((0.0..0.012).contains(&fall), "row {row} falls {fall}");
        }
        assert!(shade(0.95) < 0.03);
    }

    /// The top of the name is on real dark on a desk and on both phones,
    /// whatever the words under it take.
    #[test]
    fn the_name_stands_on_dark() {
        for (h, tall) in [(760.0, 110.0), (285.0, 66.0), (760.0, 150.0)] {
            let t = tall / fade_height(h, tall);
            assert!(shade(t) >= 0.75, "{h} {tall}: {}", shade(t));
        }
        assert_eq!(name_size(15.0), 14.0);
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
    fn the_leaving_prompt_stands_alone_while_the_recruit_is_in_reach() {
        // Nobody speaks, the recruit may leave: the fade is up for the prompt.
        assert_eq!(
            held(false, false, true),
            Held {
                speaking: true,
                said: false
            }
        );
        // Out of reach (or before he is done) nothing holds it up.
        assert_eq!(
            held(false, false, false),
            Held {
                speaking: false,
                said: false
            }
        );
        // A line being said is the name and the words, as before.
        assert_eq!(
            held(true, false, true),
            Held {
                speaking: true,
                said: true
            }
        );
    }

    #[test]
    fn the_name_is_capitalised_word_by_word() {
        assert_eq!(titled("Senior hunter"), "Senior Hunter");
    }
}
