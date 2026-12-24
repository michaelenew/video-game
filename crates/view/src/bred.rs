//! **Where a bred creature's grown skin goes** (`game::bredskin`, the Look
//! plan of 2026-12-23): one joint a part, moved from the part's box at rest
//! to its box now. The boxes are the simulation's (`breed::world::boxes`),
//! the ones a blow is tested against, so the skin goes where the hit goes
//! and nothing here decides how an animal moves.
//!
//! Engine-free, and nothing allocates.

use sim::breed::world::PartBox;

/// A box as a frame: its middle, its turn (`x` along the part, `y` up, `z`
/// across), and its half-size along those.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: [f32; 3],
    /// Columns: along, up, across.
    pub turn: [[f32; 3]; 3],
    pub half: [f32; 3],
}

/// A joint's transform, to be composed with the inverse of its part's rest
/// frame ([`Frame::inverse_point`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub at: [f32; 3],
    /// A unit quaternion, `x y z w`.
    pub turn: [f32; 4],
    pub scale: [f32; 3],
}

impl Joint {
    pub const HIDDEN: Joint = Joint {
        at: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
        scale: [0.0; 3],
    };
}

fn f(v: sim::V3) -> [f32; 3] {
    let k = |x: sim::Fx| x.raw() as f32 / 65536.0;
    [k(v.x), k(v.y), k(v.z)]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: [f32; 3]) -> Option<[f32; 3]> {
    let l = dot(a, a).sqrt();
    (l > 1e-5).then(|| [a[0] / l, a[1] / l, a[2] / l])
}

impl Frame {
    /// The frame of a box, or `None` for a box with no axis.
    pub fn of(b: &PartBox) -> Option<Frame> {
        let along = unit(f(b.axes[0]))?;
        let w = f(b.axes[2]);
        let d = dot(w, along);
        let up = unit([
            w[0] - along[0] * d,
            w[1] - along[1] * d,
            w[2] - along[2] * d,
        ])?;
        let across = [
            along[1] * up[2] - along[2] * up[1],
            along[2] * up[0] - along[0] * up[2],
            along[0] * up[1] - along[1] * up[0],
        ];
        let h = f(b.half);
        Some(Frame {
            at: f(b.centre),
            turn: [along, up, across],
            half: [h[0], h[2], h[1]],
        })
    }

    /// A point of the body in this frame: what a joint's inverse bind does.
    pub fn inverse_point(&self, p: [f32; 3]) -> [f32; 3] {
        let d = [p[0] - self.at[0], p[1] - self.at[1], p[2] - self.at[2]];
        [
            dot(d, self.turn[0]),
            dot(d, self.turn[1]),
            dot(d, self.turn[2]),
        ]
    }

    /// The joint that carries what was at `rest` to where this frame is: its
    /// place, its turn, and how much its box has grown since.
    pub fn joint(&self, rest: &Frame) -> Joint {
        Joint {
            at: self.at,
            turn: quaternion(&self.turn),
            scale: std::array::from_fn(|k| (self.half[k] / rest.half[k].max(1e-3)).clamp(0.2, 4.0)),
        }
    }
}

/// The unit quaternion of a rotation whose columns are `m`.
fn quaternion(m: &[[f32; 3]; 3]) -> [f32; 4] {
    // `r(row, column)`.
    let r = |i: usize, j: usize| m[j][i];
    let trace = r(0, 0) + r(1, 1) + r(2, 2);
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            (r(2, 1) - r(1, 2)) / s,
            (r(0, 2) - r(2, 0)) / s,
            (r(1, 0) - r(0, 1)) / s,
            0.25 * s,
        ]
    } else {
        let i = if r(0, 0) > r(1, 1) && r(0, 0) > r(2, 2) {
            0
        } else if r(1, 1) > r(2, 2) {
            1
        } else {
            2
        };
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let s = (1.0 + r(i, i) - r(j, j) - r(k, k)).max(0.0).sqrt() * 2.0;
        let mut q = [0.0; 4];
        q[i] = 0.25 * s;
        q[j] = (r(j, i) + r(i, j)) / s;
        q[k] = (r(k, i) + r(i, k)) / s;
        q[3] = (r(k, j) - r(j, k)) / s;
        q
    }
}

/// Where a point bound to a joint is drawn.
pub fn carried(joint: &Joint, rest: &Frame, p: [f32; 3]) -> [f32; 3] {
    let local = rest.inverse_point(p);
    let v: [f32; 3] = std::array::from_fn(|k| local[k] * joint.scale[k]);
    let [x, y, z, w] = joint.turn;
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let t = cross([x, y, z], v);
    let t = [2.0 * t[0], 2.0 * t[1], 2.0 * t[2]];
    let u = cross([x, y, z], t);
    std::array::from_fn(|k| joint.at[k] + v[k] + w * t[k] + u[k])
}

/// How many grids a body is baked at.
pub const LODS: usize = 3;

/// How far from the camera each grid gives way to the next, for a body about
/// four metres long (the Lakestilts'); a longer one keeps its finer grids
/// proportionally further.
const LOD_AT: [f32; LODS - 1] = [14.0, 60.0];
/// Past this far a body casts no shadow.
pub const SHADOW_AT: f32 = 40.0;
/// The share of a line's distance a body must come back inside it by.
const HOLD: f32 = 0.12;

/// Past `at`, with the gap that keeps a body on the line from flickering.
pub fn beyond(was: bool, d: f32, at: f32) -> bool {
    if was { d > at * (1.0 - HOLD) } else { d > at }
}

/// Which grid a body of `length` metres at `d` is drawn from, given the one
/// it had.
pub fn grid(was: usize, d: f32, length: f32) -> usize {
    let far = (length / 4.0).clamp(1.0, 2.0);
    let mut g = was.min(LODS - 1);
    while g < LODS - 1 && d > LOD_AT[g] * far {
        g += 1;
    }
    while g > 0 && !beyond(true, d, LOD_AT[g - 1] * far) {
        g -= 1;
    }
    g
}
