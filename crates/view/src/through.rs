//! **A long body out of the eye's way**: how far a piece of it is to be seen
//! through, because it stands on the line from the eye to the fighter or
//! about the eye itself. The quarry's tail asks; the camera is not moved, for
//! aiming starts from it.

type P = [f32; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(a: P, d: P, k: f32) -> P {
    [a[0] + d[0] * k, a[1] + d[1] * k, a[2] + d[2] * k]
}

/// The nearest the segments `a`..`b` and `c`..`d` come.
fn apart(a: P, b: P, c: P, d: P) -> f32 {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(a, c));
    let (uu, uv, vv) = (dot(u, u).max(1e-6), dot(u, v), dot(v, v).max(1e-6));
    let (uw, vw) = (dot(u, w), dot(v, w));
    let det = uu * vv - uv * uv;
    let s = if det > 1e-6 {
        ((uv * vw - vv * uw) / det).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let t = ((uv * s + vw) / vv).clamp(0.0, 1.0);
    let s = ((uv * t - uw) / uu).clamp(0.0, 1.0);
    let off = sub(along(a, u, s), along(c, v, t));
    dot(off, off).sqrt()
}

/// How far short of the fighter the line stops, as a share of it: what is
/// beside them or past them, the plate they are striking, stays solid.
const SHORT: f32 = 0.85;

/// **How far out of the way** a piece from `a` to `b`, `radius` thick, is to
/// be: nought solid, one as faint as it goes. `to` is the fighter's middle.
pub fn wanted(a: P, b: P, radius: f32, eye: P, to: P) -> f32 {
    let end = along(eye, sub(to, eye), SHORT);
    let in_line = 1.0 - (apart(a, b, eye, end) - radius) / 0.8;
    let at_eye = (3.0 - (apart(a, b, eye, eye) - radius)) / 2.0;
    in_line.max(at_eye).clamp(0.0, 1.0)
}

/// The steps of faintness there are, solid among them.
pub const LEVELS: usize = 4;

/// A piece's faintness on its way: what it shows, and which step that is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Faint {
    shown: f32,
    pub level: usize,
}

impl Faint {
    /// `frames` of the simulation on, toward `wanted`. Quick to get out of
    /// the way, slower back, and a step is left only well past its edge, so
    /// nothing on the edge of one flickers.
    pub fn toward(&mut self, wanted: f32, frames: u32) {
        let by = frames.min(60) as f32;
        self.shown += (wanted - self.shown).clamp(-0.06 * by, 0.16 * by);
        const EDGES: [f32; LEVELS - 1] = [0.15, 0.45, 0.75];
        const SLACK: f32 = 0.07;
        while self.level < LEVELS - 1 && self.shown > EDGES[self.level] + SLACK {
            self.level += 1;
        }
        while self.level > 0 && self.shown < EDGES[self.level - 1] - SLACK {
            self.level -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: P = [0.0, 3.0, 0.0];
    const TO: P = [0.0, 1.0, 8.0];

    #[test]
    fn what_is_between_or_on_the_eye_gives_way() {
        // Across the line, half way.
        assert_eq!(wanted([-3.0, 2.0, 4.0], [3.0, 2.0, 4.0], 1.0, EYE, TO), 1.0);
        // Round the eye.
        assert_eq!(
            wanted([-1.0, 3.0, -1.0], [1.0, 3.0, -1.0], 1.0, EYE, TO),
            1.0
        );
        // Past the fighter, and well to a side.
        assert_eq!(
            wanted([-3.0, 1.0, 11.0], [3.0, 1.0, 11.0], 1.0, EYE, TO),
            0.0
        );
        assert_eq!(wanted([7.0, 1.0, 2.0], [7.0, 1.0, 8.0], 1.0, EYE, TO), 0.0);
    }

    #[test]
    fn a_piece_on_an_edge_does_not_flicker() {
        let mut f = Faint::default();
        let mut changes = 0;
        for i in 0..200 {
            let was = f.level;
            f.toward(if i % 2 == 0 { 0.43 } else { 0.47 }, 1);
            changes += (f.level != was) as usize;
        }
        assert!(changes <= 2, "{changes}");
        for _ in 0..60 {
            f.toward(0.0, 1);
        }
        assert_eq!(f.level, 0);
    }
}
