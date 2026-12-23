//! **S2 the tussock mat**: the dense first thirty seconds. The top of the pit
//! is a roof over a teeming hollow, so it is a mat: matted root-sod over rock,
//! seep-wet, grazed. A pale green rumpled field at the exit's western
//! shoulder: hummocks 0.6 to 1.4 m, fallen logs, scree, bush clumps, three
//! seep hollows ringed by a rim of lumps 2 to 3 m with a walk-in gap on the
//! lee side. Thin at the exit so the first steps are free, thick forty metres
//! out. Crossing is a rhythm of 1 to 3 m hops, any line works, nothing forces
//! a jump.
//!
//! One outline as data (a closed wobbly polygon: lobes and an inlet), three
//! hollows as blobs, and a rule over them: [`Fill`] spots by pitch and jitter,
//! a kind by weight, a keep by distance from the climb-out and from the
//! hollows. The first runnel is drawn only and was cut.

use super::{Part, kit::*};
use crate::arena::Material;

/// The mat's outline, metres.
pub const OUTLINE: &[(i32, i32)] = &[
    (-52, 590),
    (-58, 588),
    (-66, 591),
    (-72, 588),
    (-81, 590),
    (-90, 593),
    (-95, 600),
    (-93, 607),
    (-96, 613),
    (-91, 619),
    (-84, 622),
    (-80, 616),
    (-74, 621),
    (-66, 624),
    (-58, 621),
    (-53, 616),
    (-56, 611),
    (-50, 606),
    (-52, 600),
    (-49, 595),
];
/// A hollow's outline, metres, about its middle, and where the three stand
/// (metres) with their scale (per mille).
pub const BLOB: [(i32, i32); 8] = [
    (40, 0),
    (30, 30),
    (0, 45),
    (-35, 30),
    (-50, 0),
    (-30, -35),
    (0, -40),
    (35, -30),
];
pub const HOLLOWS: [((i32, i32), i32); 3] = [
    ((-6200, 60600), 900),
    ((-7800, 59900), 1050),
    ((-8700, 61400), 850),
];
/// The exit the mat thins toward, and the distance (cm) it is bare to and
/// thick from.
pub const EXIT: (i32, i32) = (-2400, 57400);
pub const BARE: i32 = 2500;
pub const THICK: i32 = 6500;
/// Pitch, jitter, and the radius and height of a hummock.
pub const SPACING: i32 = 300;
pub const JITTER: i32 = 100;
pub const HUMMOCK_R: (i32, i32) = (95, 170);
pub const HUMMOCK_H: (i32, i32) = (60, 140);
/// Kind weights (per mille, cumulative): hummock, log, scree, bush.
pub const KINDS: [i32; 4] = [600, 750, 900, 1000];
/// A hollow's rim: pitch of its lumps, their radius and height range, the
/// gap on the lee (west) side in thousandths of a turn either side of west.
pub const RIM_PITCH: i32 = 270;
pub const RIM_R: i32 = 125;
pub const RIM_H: (i32, i32) = (200, 300);
pub const LEE_GAP: i32 = 80;
/// How far from a hollow's edge a hummock keeps.
pub const HOLLOW_CLEAR: i32 = 180;

/// **Hummocks set into the holes between other hummocks**, which a body could
/// walk into and only jump out of: middle, radius and height over the lid,
/// centimetres. Found by `tests/shelf.rs`, which tries every corner.
pub const PLUGS: [(i32, i32, i32, i32); 5] = [
    (-8420, 60740, 170, 110),
    (-7200, 60070, 150, 90),
    (-6678, 61668, 150, 80),
    (-6490, 61770, 130, 100),
    (-7019, 60133, 120, 90),
];

fn blob(c: ((i32, i32), i32)) -> Vec<(i32, i32)> {
    let ((cx, cz), scale) = c;
    BLOB.iter()
        .map(|&(x, z)| (cx + x * scale / 100, cz + z * scale / 100))
        .collect()
}

/// The mat.
pub fn part() -> Part {
    let outline = metres(OUTLINE);
    let blobs: Vec<Vec<(i32, i32)>> = HOLLOWS.iter().map(|&h| blob(h)).collect();
    let in_hollow = |x: i32, z: i32| {
        blobs
            .iter()
            .any(|b| inside(b, x, z) || edge(b, x, z) < HOLLOW_CLEAR)
    };
    let keep = |x: i32, z: i32, _e: i32| {
        if in_hollow(x, z) {
            return false;
        }
        let d = dist((x, z), EXIT);
        let thick = ((d - BARE) * 1000 / (THICK - BARE)).clamp(0, 1000);
        (mix(0xb9, x, z) % 1000) as i32 <= thick
    };
    let fill = Fill {
        outline: &outline,
        seed: 0xb2,
        spacing: SPACING,
        jitter: JITTER,
        r_min: HUMMOCK_R.0,
        r_max: HUMMOCK_R.1,
        share: 600,
        clear: 80,
        height: &|_, _, _, _| 1,
        keep: &keep,
        material: Material::Grass,
    };
    let mut solids = Vec::new();
    for (x, z, e, n) in fill.spots() {
        let kind = noise(0xb7, x, z);
        let r = (e * 600 / 1000).clamp(HUMMOCK_R.0, HUMMOCK_R.1);
        if kind < KINDS[0] {
            let h = HUMMOCK_H.0 + (HUMMOCK_H.1 - HUMMOCK_H.0) * n / 1000;
            solids.push(lump(x, z, h, r, Material::Grass));
        } else if kind < KINDS[1] {
            let turn = jit(0xb8, x, z, 500);
            solids.push(slab(
                x,
                z,
                TOP - SINK,
                TOP + 45 + n / 20,
                110 + n / 6,
                32 + n / 20,
                turn,
                Material::Wood,
            ));
        } else if kind < KINDS[2] {
            solids.push(lump(x, z, 30 + n / 25, 40 + n / 14, Material::Rock));
        } else {
            solids.push(lump(x, z, 80 + n / 25, 70 + n / 20, Material::Grass));
        }
    }
    // The rims of the hollows.
    for (k, b) in blobs.iter().enumerate() {
        let mut ring: Vec<(i32, i32)> = b.clone();
        ring.push(b[0]);
        let mut s = 0;
        let total = length(&ring);
        let centre = HOLLOWS[k].0;
        while s < total {
            if let Some((p, _)) = along(&ring, s) {
                let bearing = heading(p.0 - centre.0, p.1 - centre.1).rem_euclid(1000);
                // West is half a turn: the lee, where a body walks in.
                let lee = (bearing - 500).abs() < LEE_GAP;
                if !lee && inside(&outline, p.0, p.1) {
                    let n = noise(0xba, k as i32, s);
                    let h = RIM_H.0 + (RIM_H.1 - RIM_H.0) * n / 1000;
                    solids.push(lump(p.0, p.1, h, RIM_R, Material::Grass));
                }
            }
            s += RIM_PITCH;
        }
    }
    // Grazed away where the worn way goes through.
    solids.retain(super::way::leaves);
    solids.extend(PLUGS.map(|(x, z, r, h)| lump(x, z, h, r, Material::Grass)));
    Part {
        solids,
        drifts: Vec::new(),
    }
}
