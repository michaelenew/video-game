//! **The plunge pool at the climb's foot** (`underfall::layout::PLUNGE`): deep
//! enough under the hung stones that a fall there is free, a bank a swimmer
//! walks out on, and the dry ground beside it where it was.

use sim::Fx;
use sim::underfall::layout::{self, APRON, PLUNGE};
use sim::valley::land::Land;

fn half(v: i32) -> Fx {
    Fx::ratio(v, 2)
}

fn bed(l: &Land, x: i32, z: i32) -> i32 {
    l.sample(half(x), half(z)).height.raw() * 100 / 65536
}

/// The land as it was before the fall dug.
fn undug() -> Land {
    let mut m = layout::mounds();
    m.truncate(m.len() - PLUNGE.len());
    layout::land_with(&m)
}

/// Every half metre of the ground round the pool, in half metres.
fn ground() -> impl Iterator<Item = (i32, i32)> {
    (1070..1150).flat_map(|z| (-60..70).map(move |x| (x, z)))
}

/// The hung stones over it: centre and top radius, centimetres. A body leaves
/// one a metre to three past its rim.
const STONES: [(i32, i32, i32); 5] = [
    (1460, 55440, 280),
    (-660, 55260, 320),
    (-200, 55900, 220),
    (940, 56200, 300),
    (-1300, 54630, 330),
];

#[test]
fn a_fall_off_the_stones_lands_in_deep_water() {
    let l = layout::land();
    let bays = |x: i32, z: i32| {
        (1104..=1122).contains(&z) && ((-34..=0).contains(&x) || (10..=40).contains(&x))
    };
    let (mut deep, mut all) = (0, 0);
    for (x, z) in ground().filter(|&(x, z)| bays(x, z)) {
        all += 1;
        deep += i32::from(bed(&l, x, z) <= -180);
        assert!(
            bed(&l, x, z) <= -160,
            "{} deep at ({}, {})",
            -bed(&l, x, z),
            x / 2,
            z / 2
        );
    }
    assert!(100 * deep >= 95 * all, "{deep} of {all} at 1.8 m or more");

    for (sx, sz, r) in STONES {
        let (mut wet, mut n) = (0, 0);
        for (x, z) in ground() {
            // The shore side of a stone near the bank is the bank; the west
            // bay's corner runs south beside it.
            let d2 = (x * 50 - sx).pow(2) + (z * 50 - sz).pow(2);
            if d2 < (r + 300).pow(2) && (z >= 1102 || x <= -24) {
                n += 1;
                wet += i32::from(bed(&l, x, z) <= -160);
            }
        }
        println!("round the stone at ({sx}, {sz}): {wet} of {n} deep");
        assert!(100 * wet >= 80 * n, "({sx}, {sz}): {wet} of {n}");
    }
}

#[test]
fn it_only_digs_and_leaves_the_shore_alone() {
    let (l, was) = (layout::land(), undug());
    for (x, z) in ground() {
        let (now, before) = (bed(&l, x, z), bed(&was, x, z));
        assert!(now <= before + 1, "raised at ({}, {})", x / 2, z / 2);
        if now < before - 1 {
            assert!(now >= -310, "{now} at ({}, {})", x / 2, z / 2);
        }
        let apron = (x * 50 - APRON.x).pow(2) + (z * 50 - APRON.z).pow(2) <= APRON.radius.pow(2);
        let jumps = z <= 1094 && (-22..=32).contains(&x);
        if apron || jumps {
            assert!(
                before - now <= 12,
                "{} cm dug out of the shore at ({}, {})",
                before - now,
                x / 2,
                z / 2
            );
        }
    }
}

#[test]
fn the_bank_is_walked_out_on_everywhere() {
    let l = layout::land();
    let most = sim::tuning::terrain_steepest();
    let mut worst = Fx::ZERO;
    for (x, z) in ground() {
        worst = worst.max(l.steepness(half(x), half(z)));
        assert!(
            l.steepness(half(x), half(z)).raw() < most.raw(),
            "too steep at ({}, {})",
            x / 2,
            z / 2
        );
    }
    println!("the steepest is {worst:?} of {most:?}");
}
