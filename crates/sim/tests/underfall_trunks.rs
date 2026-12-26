//! **The near trunk's head is rock where its table says**
//! (`sim::underfall::root`, `docs/world/trunk25`): all round each bough's
//! section the trunk's solids are within 3 m of it, and each bough begins
//! inside the shaft.

use sim::underfall::root::{self, BOUGHS};
use sim::{Fx, V3, atlas};

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

fn wood(x: i32, z: i32, y: i32) -> bool {
    atlas::underfall()
        .solids
        .iter()
        .any(|s| s.min.y <= cm(y) && s.max.y >= cm(y) && s.covers_at(cm(x), cm(z), cm(y), Fx::ZERO))
}

/// Is a point, from the axis, inside the smooth shape: the shaft or a bough?
fn smooth(x: i32, z: i32, y: i32, slack: i32) -> bool {
    let d = ((x as i64 * x as i64 + z as i64 * z as i64) as u64).isqrt() as i32;
    let turn = sim::math::atan2_turns(cm(z), cm(x)).raw() as u16;
    d <= root::shaft_radius(y, turn) + slack
        || BOUGHS
            .iter()
            .filter_map(|b| root::bough_at(b, y))
            .any(|(cx, cz, r)| {
                let (dx, dz) = ((x - cx) as i64, (z - cz) as i64);
                ((dx * dx + dz * dz) as u64).isqrt() as i32 <= r + slack
            })
}

#[test]
fn the_head_is_solid_where_the_table_says() {
    let mut bad = Vec::new();
    for b in BOUGHS.iter() {
        for y in (b.rows[0].0..13500).step_by(100) {
            let Some((x, z, r)) = root::bough_at(b, y) else {
                continue;
            };
            for turn in (0..65536u32).step_by(1024) {
                let d = V3::from_turns(Fx::from_raw(turn as i32));
                let at = |r: i32| {
                    let v = |f: Fx| (f.to_f32_for_render() * 100.0) as i32;
                    (x + v(cm(r).mul(d.x)), z + v(cm(r).mul(d.z)))
                };
                let (ix, iz) = at(r - 300);
                if !wood(root::AXIS.0 + ix, root::AXIS.1 + iz, y) {
                    bad.push(format!("{} at {y} turn {turn}: air inside", b.name));
                }
                let (ox, oz) = at(r + 300);
                if !smooth(ox, oz, y, 50) && wood(root::AXIS.0 + ox, root::AXIS.1 + oz, y) {
                    bad.push(format!("{} at {y} turn {turn}: wood outside", b.name));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{}:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

#[test]
fn every_bough_begins_inside_the_shaft_and_grows_without_a_step() {
    for b in BOUGHS.iter() {
        let (y, x, z, r) = b.rows[0];
        let d = ((x as i64 * x as i64 + z as i64 * z as i64) as u64).isqrt() as i32;
        let turn = sim::math::atan2_turns(cm(z), cm(x)).raw() as u16;
        assert!(d + r <= root::shaft_radius(y, turn) - 100, "{}", b.name);
        for w in b.rows.windows(2) {
            let shift = (((w[1].1 - w[0].1) as i64).pow(2) + ((w[1].2 - w[0].2) as i64).pow(2))
                .unsigned_abs()
                .isqrt();
            assert!(shift <= 520, "{}: a shift of {shift} cm", b.name);
        }
    }
}
