//! **The near trunk's head is rock where its table says**
//! (`sim::underfall::root`, `docs/world/trunk25`): all round, the trunk's
//! solids stand within 3 m, measured out from the axis, of the outline the
//! drawing reads (`root::trunk_radius`), and each bough begins inside the
//! shaft. (A bough's section stands 1.4 m off the smooth line at its foot and
//! top; where a ray from the axis grazes it, that is twice as much.)

use sim::underfall::root::{self, BOUGHS};
use sim::{Fx, atlas};

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

/// The furthest from the axis along a bearing that is in any solid, cm.
fn solid_radius(y: i32, turn: u16) -> i32 {
    let d = sim::V3::from_turns(Fx::from_raw(turn as i32));
    let near: Vec<_> = atlas::underfall()
        .solids
        .iter()
        .filter(|s| s.min.y <= cm(y) && s.max.y >= cm(y))
        .collect();
    let mut r = 14_000;
    while r > 0 {
        let x = cm(root::AXIS.0).add(cm(r).mul(d.x));
        let z = cm(root::AXIS.1).add(cm(r).mul(d.z));
        if near.iter().any(|s| s.covers_at(x, z, cm(y), Fx::ZERO)) {
            break;
        }
        r -= 10;
    }
    r
}

#[test]
fn the_head_is_solid_where_the_table_says() {
    let mut worst = (0, 0, 0);
    for y in (7000..13500).step_by(250) {
        for turn in (0..65536u32).step_by(512) {
            let turn = turn as u16;
            let gap = solid_radius(y, turn) - root::trunk_radius(y, turn);
            if gap.abs() > worst.0 {
                worst = (gap.abs(), y, turn);
            }
        }
    }
    println!("worst gap {} cm at y {} turn {}", worst.0, worst.1, worst.2);
    assert!(worst.0 <= 300, "{worst:?}");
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
            assert!(shift <= 320, "{}: a shift of {shift} cm", b.name);
        }
    }
}
