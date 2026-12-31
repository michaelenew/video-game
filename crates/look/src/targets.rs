//! **The marks on a challenge course's targets** (`sim::targets`): which
//! colour and which edge each button's board has, and its face as flat shapes.
//! The game raises these into meshes (`game::targets`) and the sheet
//! (`--example targets`) paints the same list, so the sheet is the face.
//!
//! **A button is said three times**, so that no one of them has to be seen:
//! the lit side of the mouse, the board's edge (round, six-cornered, a star)
//! and its colour, the three apart in lightness as well as hue. A face is
//! drawn unlit: a mark is a sign, and reads the same in shade as in sun.

use std::f32::consts::TAU;

/// Roll in radians of the face that refused a blow. It kicks immediately,
/// swings past centre and settles on its pin. The post stays planted.
pub fn rock(remaining: f32) -> f32 {
    let k = remaining.clamp(0.0, 1.0);
    0.42 * k * ((1.0 - k) * TAU * 1.5).cos()
}

/// The button plate swings towards the viewer around a pin near the
/// right edge. A second pivot keeps the button upright. In face widths,
/// measured from the middle of the stationary strike surface.
pub fn swing(remaining: f32) -> [f32; 2] {
    let open = ((1.0 - remaining) * 4.0)
        .min(remaining * 2.5)
        .clamp(0.0, 1.0);
    let angle = 0.48 * TAU * (open * TAU * 0.25).sin();
    let (sin, cos) = angle.sin_cos();
    [0.44 * (1.0 - cos), 0.44 * sin]
}

/// Leave room for two plates to open together, even when seen side on.
/// Use the whole target width as an upper bound on each face.
pub fn room_to_swing(at: [i32; 3], width: i32, other: [i32; 3], other_width: i32) -> bool {
    let dx = at[0] - other[0];
    let dz = at[2] - other[2];
    dx * dx + dz * dz >= (2 * (width + other_width)).pow(2)
}

/// The three clicks, as the mouse lies under the hand: 0 left, 1 middle,
/// 2 right.
pub const CLICKS: usize = 3;

/// The board of each button, sRGB: vermilion, straw yellow, deep blue.
pub const BOARD: [[f32; 3]; CLICKS] = [[0.95, 0.30, 0.03], [1.00, 0.82, 0.05], [0.05, 0.36, 0.95]];
/// The mouse drawn on a board, and the rim of everything.
pub const INK: [f32; 3] = [0.05, 0.04, 0.06];
/// The button asked, and how much brighter than it is written it is given
/// out, so that the tonemapper leaves it white.
pub const LIT: [f32; 3] = [1.0, 1.0, 0.96];
pub const LIT_GAIN: f32 = 3.0;
/// The buttons not asked.
pub const UNLIT: [f32; 3] = [0.13, 0.10, 0.13];
/// The heavy ring of a blow held to its end.
pub const RING: [f32; 3] = [0.90, 0.90, 0.95];
/// A flame, its heart, and the ticks of a blow on the beat.
pub const FLAME: [f32; 3] = [1.00, 0.42, 0.04];
pub const HEART: [f32; 3] = [1.00, 0.88, 0.30];
pub const GOLD: [f32; 3] = [1.00, 0.76, 0.16];
/// The one not to be struck: charred planks, and their bare ends.
pub const CHAR: [f32; 3] = [0.16, 0.13, 0.12];
pub const BARE: [f32; 3] = [0.95, 0.93, 0.88];
/// Timber, a heavy one's pale barrel and the dark iron round it, straw and its
/// binding, a mending one's coil (and its middle turn), a balloon's paper, a
/// hung one's shadow.
pub const TIMBER: [f32; 3] = [0.45, 0.26, 0.13];
pub const PALE_WOOD: [f32; 3] = [0.87, 0.71, 0.47];
pub const IRON: [f32; 3] = [0.10, 0.11, 0.14];
pub const STRAW: [f32; 3] = [0.90, 0.72, 0.30];
pub const TWINE: [f32; 3] = [0.34, 0.18, 0.08];
pub const COIL: [f32; 3] = [0.20, 0.95, 0.30];
pub const COIL_DEEP: [f32; 3] = [0.08, 0.66, 0.22];
pub const PAPER: [f32; 3] = [0.95, 0.92, 0.82];
pub const SHADOW: [f32; 3] = [0.10, 0.09, 0.09];

/// One flat shape of a face: a colour and its corners, in a board no further
/// than a half from its middle, x to the right and y up. Every shape is seen
/// whole from the mean of its corners (the fan it is filled with). Later
/// shapes lie over earlier ones.
#[derive(Clone, Debug)]
pub struct Shape {
    pub colour: [f32; 3],
    pub at: Vec<[f32; 2]>,
}

/// A button's board edge, reaching `r` from the middle at its furthest: a
/// round board, a six-cornered one, a star of eight blunt points.
pub fn edge(click: usize, r: f32) -> Vec<[f32; 2]> {
    let (n, turn, inner) = match click {
        0 => (48, 0.0, 1.0),
        1 => (6, 0.0, 1.0),
        _ => (16, TAU / 16.0, 0.76),
    };
    (0..n)
        .map(|i| {
            let a = turn + TAU * i as f32 / n as f32;
            let rr = if i % 2 == 0 { r } else { r * inner };
            [a.cos() * rr, a.sin() * rr]
        })
        .collect()
}

/// The wood and iron bullseye behind the swinging plate stays in reach
/// for a second blow, even if one arrives while the plate is still out.
pub fn bullseye() -> Vec<Shape> {
    [
        (IRON, 0.5),
        (PALE_WOOD, 0.43),
        (TIMBER, 0.3),
        (PALE_WOOD, 0.2),
        (IRON, 0.1),
    ]
    .into_iter()
    .map(|(colour, radius)| Shape {
        colour,
        at: edge(0, radius),
    })
    .collect()
}

/// A part of the mouse's outline (a soft-cornered egg of `half`, its middle
/// `mid` up), cut to the columns `x` and rows `y`.
fn part(half: [f32; 2], mid: f32, x: (f32, f32), y: (f32, f32)) -> Vec<[f32; 2]> {
    (0..48)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / 48.0).sin_cos();
            let soft = |v: f32| v.signum() * v.abs().powf(0.65);
            [
                (soft(c) * half[0]).clamp(x.0, x.1),
                (mid + soft(s) * half[1]).clamp(y.0, y.1),
            ]
        })
        .collect()
}

/// An upright bar with cut corners.
fn stadium(w: f32, lo: f32, hi: f32) -> Vec<[f32; 2]> {
    let c = w * 0.5;
    vec![
        [-w + c, lo],
        [w - c, lo],
        [w, lo + c],
        [w, hi - c],
        [w - c, hi],
        [-w + c, hi],
        [-w, hi - c],
        [-w, lo + c],
    ]
}

/// **A button's face**: the board and a mouse on it with that button lit; a
/// broad arrow up over a smaller mouse for a blow thrown leaving the floor; a
/// heavy ring all round for one held to its end. Never further than a half
/// from the middle.
pub fn face(click: usize, takeoff: bool, held: bool) -> Vec<Shape> {
    let mut out = plain(click, takeoff, held);
    if takeoff {
        let s = fit(click, held);
        for (colour, by) in [(INK, 0.03), (LIT, 0.0)] {
            out.push(Shape {
                colour,
                at: vec![
                    [(-0.25 - by) * s, (0.17 - by * 0.6) * s],
                    [(0.25 + by) * s, (0.17 - by * 0.6) * s],
                    [0.0, (0.41 + by) * s],
                ],
            });
        }
    }
    out
}

/// **A button's face with a flame over the mouse**: that click, burning (the
/// Elementalist's wind blown through her fire).
pub fn burning(click: usize) -> Vec<Shape> {
    // A tongue with a lick to each side, seen whole from its middle.
    const TONGUE: [[f32; 2]; 11] = [
        [-0.06, 0.40],
        [-0.14, 0.20],
        [-0.29, 0.34],
        [-0.27, 0.05],
        [-0.17, -0.22],
        [0.00, -0.30],
        [0.17, -0.22],
        [0.27, 0.05],
        [0.25, 0.42],
        [0.10, 0.30],
        [0.00, 0.60],
    ];
    let mut out = plain(click, true, false);
    let s = fit(click, false);
    for (colour, size, up) in [
        (INK, 0.42, 0.24),
        (FLAME, 0.34, 0.238),
        (HEART, 0.18, 0.205),
    ] {
        out.push(Shape {
            colour,
            at: TONGUE
                .iter()
                .map(|p| [p[0] * size * s, (up + p[1] * size) * s])
                .collect(),
        });
    }
    out
}

/// **A button's face in a ring of gold ticks**: that click, on the beat.
pub fn on_beat(click: usize) -> Vec<Shape> {
    const TICKS: usize = 12;
    let mut out = vec![Shape {
        colour: INK,
        at: edge(0, 0.5),
    }];
    for i in 0..TICKS {
        let (s, c) = (TAU * i as f32 / TICKS as f32).sin_cos();
        let at = [(0.395, -0.04), (0.485, -0.05), (0.485, 0.05), (0.395, 0.04)]
            .map(|(r, a)| [c * r - s * a, s * r + c * a]);
        out.push(Shape {
            colour: GOLD,
            at: at.to_vec(),
        });
    }
    out.extend(plain(click, false, false).into_iter().map(|s| Shape {
        colour: s.colour,
        at: s.at.iter().map(|p| p.map(|v| v * 0.76)).collect(),
    }));
    out
}

/// **The one not to be struck**: two charred planks crossed, their ends bare.
/// The only cross among round boards, and no mouse on it.
pub fn wrong() -> Vec<Shape> {
    let mut out = Vec::new();
    for turn in [1.0f32, -1.0] {
        let mut plank = |colour, wide: f32, from: f32, to: f32| {
            let d = std::f32::consts::FRAC_1_SQRT_2;
            let at = [(-wide, from), (wide, from), (wide, to), (-wide, to)]
                .map(|(a, l)| [d * (l * turn + a), d * (l - a * turn)]);
            out.push(Shape {
                colour,
                at: at.to_vec(),
            });
        };
        plank(INK, 0.115, -0.485, 0.485);
        plank(CHAR, 0.09, -0.46, 0.46);
        plank(BARE, 0.09, -0.46, -0.33);
        plank(BARE, 0.09, 0.33, 0.46);
    }
    out
}

/// How large a mouse goes on a button's board: the star's and the hexagon's
/// flats are nearer the middle than a circle's.
fn fit(click: usize, held: bool) -> f32 {
    [1.0, 0.98, 0.93][click.min(CLICKS - 1)] * if held { 0.40 } else { 0.5 } / 0.5
}

/// The board and the mouse, lower and smaller if something goes `over` it.
fn plain(click: usize, over: bool, held: bool) -> Vec<Shape> {
    let click = click.min(CLICKS - 1);
    let mut out = Vec::new();
    let mut add = |colour, at| out.push(Shape { colour, at });
    // The board, inside its ring if it has one.
    let board = if held { 0.40 } else { 0.5 };
    if held {
        add(INK, edge(click, 0.5));
        add(RING, edge(click, 0.48));
    }
    add(INK, edge(click, board + if held { 0.035 } else { 0.0 }));
    add(BOARD[click], edge(click, board - 0.03));
    // The mouse: as large as fits, or lower and smaller under an arrow.
    let fit = fit(click, held);
    let (k, mid) = if over {
        (0.70 * fit, -0.11 * fit)
    } else {
        (fit, 0.0)
    };
    let half = [0.30 * k, 0.39 * k];
    add(INK, part(half, mid, (-1.0, 1.0), (-1.0, 1.0)));
    let rim = 0.036 * k;
    let inner = [half[0] - rim, half[1] - rim];
    // The buttons take more than half of it, and under them the board shows
    // through: only the buttons are light and dark.
    let waist = mid - 0.07 * k;
    let gap = 0.018 * k;
    add(
        BOARD[click],
        part(inner, mid, (-1.0, 1.0), (-1.0, waist - 2.0 * gap)),
    );
    for (button, x) in [(0, (-1.0, -gap)), (2, (gap, 1.0))] {
        let colour = if button == click { LIT } else { UNLIT };
        add(colour, part(inner, mid, x, (waist, 1.0)));
    }
    // The wheel: over the split, and broad when it is the one asked.
    let (w, lo, hi) = if click == 1 {
        (0.110 * k, waist, mid + inner[1] + 0.015 * k)
    } else {
        (0.032 * k, mid + 0.07 * k, mid + 0.22 * k)
    };
    add(INK, stadium(w + 0.026 * k, lo - 0.026 * k, hi + 0.026 * k));
    add(if click == 1 { LIT } else { UNLIT }, stadium(w, lo, hi));
    out
}

/// One half of a face, the left (`side` 0) or the right (1): what a face
/// breaks into.
pub fn half(shapes: &[Shape], side: usize) -> Vec<Shape> {
    let (lo, hi) = if side == 0 { (-1.0, 0.0) } else { (0.0, 1.0) };
    shapes
        .iter()
        .map(|s| Shape {
            colour: s.colour,
            at: s.at.iter().map(|&[x, y]| [x.clamp(lo, hi), y]).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_face_rocks_back_and_settles() {
        // A normal blow spends the first tick before the picture is drawn.
        assert!(rock(23.0 / 24.0) > 0.35);
        assert!(rock(16.0 / 24.0) < -0.25);
        assert!((0.10..0.16).contains(&rock(8.0 / 24.0)));
        assert_eq!(rock(0.0), 0.0);
    }

    #[test]
    fn the_button_clears_the_hunter_then_returns_on_its_pin() {
        // Trial at 800x450. The hunter and companion hide 22 px of
        // a 34 px face. Leave the middle half of the face in clear view.
        for tick in 0..=24 {
            let [side, out] = swing(1.0 - tick as f32 / 24.0);
            assert!(((side - 0.44).hypot(out) - 0.44).abs() < 0.0001);
            assert!(out >= 0.0);
            if (3..=18).contains(&tick) {
                assert!((side - 0.25) * 34.0 > 11.0);
            }
        }
        assert_eq!(swing(0.0), [0.0; 2]);
        assert_eq!(swing(1.0), [0.0; 2]);
    }

    #[test]
    fn adjacent_flame_targets_rock_in_place_but_the_trial_opens() {
        assert!(!room_to_swing([100, 40, -970], 80, [30, 40, -1040], 80));
        assert!(room_to_swing([-2110, 40, 0], 110, [-990, 40, 560], 110));
    }

    /// Nothing drawn reaches past what is struck, and every shape runs the way
    /// round that is seen: a face is drawn from the front only.
    #[test]
    fn the_three_later_marks_stay_on_their_board() {
        let far = |shapes: Vec<Shape>| {
            for s in &shapes {
                let round: f32 = (0..s.at.len())
                    .map(|i| (s.at[i], s.at[(i + 1) % s.at.len()]))
                    .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
                    .sum();
                assert!(round > 0.0, "{:?} is seen from behind", s.colour);
            }
            shapes
                .iter()
                .flat_map(|s| &s.at)
                .map(|p| p[0].hypot(p[1]))
                .fold(0.0, f32::max)
        };
        for c in 0..CLICKS {
            assert!(far(burning(c)) <= 0.501 && far(on_beat(c)) <= 0.501, "{c}");
        }
        assert!(far(wrong()) <= 0.501);
    }

    #[test]
    fn the_three_boards_differ_in_edge_and_in_lightness() {
        let light = |c: [f32; 3]| 0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2];
        for (a, one) in BOARD.iter().enumerate() {
            for (b, other) in BOARD.iter().enumerate().skip(a + 1) {
                assert_ne!(edge(a, 0.5).len(), edge(b, 0.5).len());
                assert!((light(*one) - light(*other)).abs() > 0.08);
            }
        }
    }

    /// The drawing is never larger than the target's box, which the game
    /// makes one face across at least.
    #[test]
    fn a_face_stays_within_its_board() {
        for click in 0..CLICKS {
            for takeoff in [false, true] {
                for held in [false, true] {
                    for s in face(click, takeoff, held) {
                        for [x, y] in s.at {
                            assert!(x.hypot(y) <= 0.501, "{click} {takeoff} {held}: {x} {y}");
                        }
                    }
                }
            }
        }
    }
}
