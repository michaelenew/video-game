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

/// The hung stones over it, as the course has them: centre and top radius,
/// centimetres. Every floating stand from nine to twenty-three metres up whose
/// middle is over water deep enough to land in, so a stone moved further over
/// the pool, or a new one hung there, is asked the same as the rest. A body
/// leaves one a metre to three past its rim.
fn stones() -> Vec<(i32, i32, i32)> {
    use sim::underfall::course::{self, Form, Sort};
    let l = layout::land();
    let over: Vec<_> = course::course()
        .stands
        .iter()
        .filter(|s| matches!(s.sort, Sort::Float) && (900..2300).contains(&s.top))
        .filter(|s| bed(&l, s.at.0 / 50, s.at.1 / 50) <= -160)
        .map(|s| {
            let r = match &s.form {
                Form::Disc { r } => *r,
                _ => 300,
            };
            (s.at.0, s.at.1, r)
        })
        .collect();
    // A course with none over the pool would ask nothing.
    assert!(over.len() >= 4, "{} stones over the pool", over.len());
    over
}

#[test]
fn a_fall_off_the_stones_lands_in_deep_water() {
    // The old climb's: no stone hangs over the pool now. For the coordinator to rule
    // (`docs/world/climb25/README.md`); it runs with `seam::LAID` false.
    if sim::underfall::seam::LAID {
        return;
    }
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

    for (sx, sz, r) in stones() {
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
        // The lookout's shelf is rock with walls for faces (`underfall::shelf`,
        // its faces are meant to be too steep to climb): the bank is
        // everywhere else, and a swimmer's is the pool's.
        if sim::underfall::shelf::near((x * 50, z * 50), 300) {
            continue;
        }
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

/// **A body that leaves a stone over the pool is not hurt by the water**:
/// every mover, off each stone over it, sixteen ways, walked off and jumped off.
/// Counted apart, and printed: those who came down on another stone, and those
/// who went back toward the shore and met the bank, which is shallow.
#[test]
fn a_body_off_the_stones_is_caught_by_the_pool() {
    // The old climb's: no stone hangs over the pool now. For the coordinator to rule
    // (`docs/world/climb25/README.md`); it runs with `seam::LAID` false.
    if sim::underfall::seam::LAID {
        return;
    }
    use sim::arena::ArenaId;
    use sim::{Input, V3, World};
    let cm = |v: Fx| (v.raw() as i64 * 100 / 65536) as i32;
    let l = layout::land();
    let (mut caught, mut hurt) = (0, Vec::new());
    let (mut stone, mut shore) = (Vec::new(), Vec::new());
    for class in sim::class::MOVERS {
        let mut w = World::arrive(
            [class; 2],
            sim::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        w.monsters = [None; sim::monster::MAX_MONSTERS];
        w.bred.on = false;
        let o = w.map_origin();
        for (sx, sz, _) in stones() {
            let (x, z) = (Fx::ratio(sx, 100).sub(o.x), Fx::ratio(sz, 100).sub(o.z));
            let top = w.terrain().ground_under(V3::new(x, Fx::from_int(23), z));
            assert!(cm(top) > 900, "a stone at ({sx}, {sz}): {}", cm(top));
            for k in 0..16u16 {
                for jump in [false, true] {
                    let p = &mut w.players[0];
                    p.pos = V3::new(x, top, z);
                    p.vel = V3::ZERO;
                    p.grounded = true;
                    p.fall_over = top;
                    p.ledge = sim::state::Ledge::NONE;
                    p.health = 1000;
                    let mut off = false;
                    for _ in 0..600 {
                        let keys = if off {
                            0
                        } else {
                            Input::W | if jump { Input::SPACE } else { 0 }
                        };
                        w.advance([Input::looking_at(keys, k * 4096, 0), Input::new(0)]);
                        let p = &w.players[0];
                        // Off it: three metres under its top and falling.
                        off |= p.pos.y.raw() < top.sub(Fx::from_int(3)).raw();
                        if off && (p.grounded || sim::water::afloat(p, &w.terrain())) {
                            break;
                        }
                    }
                    let p = &w.players[0];
                    let at = p.pos.add(o);
                    let what = (class.name(), sx, sz, k, jump, p.health, cm(at.y));
                    let bed = cm(l.height(at.x, at.z));
                    if cm(at.y) > bed + 30 && p.grounded {
                        stone.push(p.health);
                    } else if bed > -160 {
                        // The bank: back toward the shore, and never far.
                        shore.push(p.health);
                        assert!(cm(at.z) < 55200, "shallow, and not the bank: {what:?}");
                    } else if p.health < 1000 {
                        hurt.push(what);
                    } else {
                        caught += 1;
                    }
                }
            }
        }
    }
    let least = |v: &[i32]| v.iter().copied().min().unwrap_or(1000);
    let harmed = |v: &[i32]| v.iter().filter(|&&h| h < 1000).count();
    println!(
        "caught by the pool {caught}, hurt in it {}; on another stone {} ({} hurt, least health {}); on the bank {} ({} hurt, least {})",
        hurt.len(),
        stone.len(),
        harmed(&stone),
        least(&stone),
        shore.len(),
        harmed(&shore),
        least(&shore)
    );
    assert!(caught > 100, "{caught}");
    assert!(hurt.is_empty(), "{} hurt: {:?}", hurt.len(), &hurt[..1]);
}
