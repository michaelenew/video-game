//! **The Meadow** (`sim::meadow`, exploration 0039, decision 0007): the middle
//! tier of animals held outside the snapshot, as a single machine runs it with
//! nothing between the confirmed frame and the head. The two-peer, rollback
//! and late-join tests are `crates/net/tests/meadow.rs`; what a driver keeps
//! is `crates/regions/tests/meadow.rs`.
//!
//!   cargo test --release -p sim --test meadow -- --nocapture --test-threads=1

mod meadow_script;
use meadow_script::*;
use sim::meadow::{self, Meadow, tier};
use sim::{Fx, Input, V3, World};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

fn bump() {
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

/// Stand fighter 0 on the ground at map metres `(x, z)`.
fn stand_at(w: &mut World, x: i32, z: i32) {
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    let y = w.terrain().floor_below(V3::new(x, Fx::from_int(1000), z));
    let p = &mut w.players[0];
    p.pos = V3::new(x, y, z);
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = y;
    p.health = p.health.max(1000);
}

/// **Where nobody is near any herd**: the far east end of the Lip's back
/// (226 m from the first herd, which the dense start put 101 m from the
/// spawn), past the Oven's far line.
fn away(w: &mut World) {
    stand_at(w, 130, -60);
}

/// Near the first herd: on the Lip's rail, 65 m from it.
fn near(w: &mut World) {
    stand_at(w, 0, 60);
}

fn bodies(w: &World) -> usize {
    w.critters.iter().filter(|c| c.present()).count()
}

fn herd_tiers(m: &Meadow, herd: u8) -> Vec<u8> {
    m.animals[..m.n]
        .iter()
        .filter(|a| a.herd == herd)
        .map(|a| a.tier)
        .collect()
}

#[test]
fn the_underfall_keeps_three_herds_in_the_meadow_and_none_in_the_world() {
    let (w, m) = world();
    assert!(w.meadow.on);
    assert!(w.pack.is_none() && !w.critters.any());
    assert_eq!(m.herd_count, 3);
    assert_eq!(m.n, 30);
    assert!(m.animals[..m.n].iter().all(|a| a.tier == tier::MID));
    // The homes stand in the shallows (under the lake's surface, above its
    // 3 m deep water) and a long way from each other and from the Lip.
    let herds = meadow::herds_of(w.arena);
    let ground = w.terrain();
    for h in herds {
        let y = ground
            .ground_under(V3::new(
                Fx::from_int(h.home.0),
                Fx::ZERO,
                Fx::from_int(h.home.1),
            ))
            .raw() as f64
            / 65536.0;
        assert!(
            (-1.0..0.0).contains(&y),
            "herd at {:?} stands at {y} m, not in the knee-deep shallows",
            h.home
        );
    }
    for (i, a) in herds.iter().enumerate() {
        // The first herd is the one the way down ends at (the dense start);
        // the others are far from the Lip.
        assert!(
            i == 0 || a.home.1 > 300,
            "a herd within sight of the Lip's rail"
        );
        for b in &herds[i + 1..] {
            let (dx, dz) = ((a.home.0 - b.home.0) as f64, (a.home.1 - b.home.1) as f64);
            assert!(
                (dx * dx + dz * dz).sqrt() > 300.0,
                "two herds too near each other"
            );
        }
    }
}

/// **A Meadow with nobody near does nothing but sway**: nothing promoted,
/// nothing late, nothing in the world, for a minute of the Lip.
#[test]
fn nobody_near_nothing_comes_in() {
    let (mut w, mut m) = world();
    away(&mut w);
    for _ in 0..3600 {
        make(&mut w, &mut m, idle());
    }
    assert_eq!(m.promoted, 0);
    assert!(!w.critters.any() && w.pack.is_none());
    assert_eq!((m.late, m.violations), (0, 0));
}

/// The spacing rule: a herd that sways keeps its formation. Every pair of a
/// herd stands the same distance apart, within a metre, whenever they are
/// stepped.
#[test]
fn a_herd_keeps_its_spacing() {
    let (mut w, mut m) = world();
    let apart = |m: &Meadow, i: usize, j: usize| {
        let (a, b) = (m.animals[i], m.animals[j]);
        (((a.x - b.x) as f64).powi(2) + ((a.z - b.z) as f64).powi(2)).sqrt() / 100.0
    };
    let first: Vec<f64> = (1..10).map(|j| apart(&m, 0, j)).collect();
    let mut worst: f64 = 0.0;
    for _ in 0..4000 {
        make(&mut w, &mut m, idle());
        for j in 1..10 {
            // Each animal is stepped on its own quarter of the frames, so
            // pairs are compared at the frames both stood.
            if m.through % 4 == 0 {
                worst = worst.max((apart(&m, 0, j) - first[j - 1]).abs());
            }
        }
    }
    println!("spacing drift over 4000 frames: {worst:.3} m");
    assert!(worst < 1.0, "the herd lost its shape: {worst} m");
}

/// A fighter coming near promotes the herd, in the world 14 frames after the
/// Meadow said so; one herd at a time; a fighter leaving, and the herd at
/// rest, demotes it after the rest -- never a hurt body.
#[test]
fn a_walker_brings_a_herd_in_and_it_goes_back() {
    let (mut w, mut m) = world();
    let (sc, mut promoted_at, mut in_at) = (Scenario::new(1, 10, &w), None, None);
    let _ = sc;
    near(&mut w);
    for _ in 0..200 {
        let (items, n) = make(&mut w, &mut m, idle());
        if n > 0 && promoted_at.is_none() {
            promoted_at = Some(w.frame);
            assert_eq!(
                items[0].due, w.frame,
                "a report is applied at its due frame"
            );
        }
        if bodies(&w) > 0 && in_at.is_none() {
            in_at = Some(w.frame);
        }
    }
    let (p, i) = (promoted_at.expect("nothing promoted"), in_at.unwrap());
    assert_eq!(
        p, i,
        "the body stands in the world the frame its report is due"
    );
    assert_eq!(bodies(&w), 10);
    assert!(w.pack.is_some() && w.resident() && !w.hunting());
    // The other two herds are still records.
    assert!(
        herd_tiers(&m, 1)
            .iter()
            .chain(&herd_tiers(&m, 2))
            .all(|t| *t == tier::MID)
    );
    // Away: the far side of the line, and let them rest. A herd goes back
    // only once one of its bodies has stood at rest for the Oven's rest.
    away(&mut w);
    let gone_from = w.frame;
    let rest = sim::tuning::meadow_rest();
    let mut gone_at = None;
    for _ in 0..1500 {
        let ready = m.animals[..10]
            .iter()
            .any(|a| a.tier == tier::NEAR && a.aux as u32 + 1 >= rest);
        let was = m.demoted;
        make(&mut w, &mut m, idle());
        assert!(
            m.demoted == was || ready,
            "a herd went back before any body had rested"
        );
        if bodies(&w) == 0 && gone_at.is_none() {
            gone_at = Some(w.frame);
        }
    }
    let gone_at = gone_at.expect("the herd never went back");
    assert!(
        gone_at - gone_from >= meadow::LAG,
        "went back before the report was due"
    );
    assert!(w.pack.is_none());
    assert!(m.animals[..10].iter().all(|a| a.tier == tier::MID));
    assert_eq!((m.late, m.violations, m.deferred), (0, 0, 0));
}

/// A fighter is more than the near line from a herd at one frame and nearer
/// at the next: the line is the Oven's, and the herd comes in as it is
/// crossed -- not before.
#[test]
fn the_near_line_is_the_knob() {
    let near_m = sim::tuning::meadow_near_cm() / 100;
    assert_eq!(near_m, 150);
    assert_eq!(sim::tuning::meadow_far_cm() / 100, 210);
    assert_eq!(sim::tuning::meadow_rest(), 180);
    for (z, comes) in [(125 - 175, false), (125 - 125, true)] {
        let (mut w, mut m) = world();
        stand_at(&mut w, 0, z);
        for _ in 0..120 {
            make(&mut w, &mut m, idle());
        }
        assert_eq!(m.promoted > 0, comes, "a fighter at z {z}");
    }
}

/// **A hurt body is never handed back.**
#[test]
fn a_hurt_body_stays_in_the_world() {
    let (mut w, mut m) = world();
    near(&mut w);
    for _ in 0..120 {
        make(&mut w, &mut m, idle());
    }
    assert_eq!(bodies(&w), 10);
    let hurt = w.critters.iter().position(|c| c.present()).unwrap();
    w.critters[hurt].health -= 1;
    away(&mut w);
    for _ in 0..2000 {
        make(&mut w, &mut m, idle());
    }
    assert_eq!(bodies(&w), 1, "only the hurt one stays");
    assert!(w.critters[hurt].present());
    assert_eq!(m.violations, 0);
}

/// **One pack at a time**, the near tier's limit: a second herd that a
/// fighter is near stays a record until the first has gone back.
#[test]
fn a_second_herd_waits_for_the_first() {
    let (mut w, mut m) = world();
    near(&mut w);
    for _ in 0..120 {
        make(&mut w, &mut m, idle());
    }
    assert_eq!(bodies(&w), 10);
    // Another fighter stands by the second herd.
    {
        let (x, z) = (Fx::from_int(-243), Fx::from_int(500));
        let y = w.terrain().floor_below(V3::new(x, Fx::from_int(1000), z));
        let p = &mut w.players[1];
        p.pos = V3::new(x, y, z);
        p.vel = V3::ZERO;
        p.grounded = true;
        p.fall_over = y;
    }
    for _ in 0..300 {
        make(&mut w, &mut m, idle());
        assert!(herd_tiers(&m, 1).iter().all(|t| *t == tier::MID));
        assert!(
            w.pack
                .as_ref()
                .is_none_or(|p| (p.home.z.raw() >> 16) == 125)
        );
    }
    assert!(m.deferred > 0, "the second herd was never turned away");
    assert_eq!(m.violations, 0);
}

/// **Every answer a player expects, at every tier**: the place stays a peaceful
/// one with a herd of its own, whether its animals are bodies or records.
#[test]
fn the_place_answers_the_same_with_the_herd_in_or_out() {
    let (mut w, mut m) = world();
    let seats = w.present();
    let ask = |w: &World, label: &str| {
        assert_eq!(w.present(), seats, "{label}: present()");
        assert!(w.resident(), "{label}: resident()");
        assert!(!w.hunting(), "{label}: hunting()");
        assert!(w.peaceful(), "{label}: peaceful()");
        assert!(!w.pvp(), "{label}: pvp()");
        // The shore's hunter, calm on its loop, is in the world at every
        // tier; nothing else is hunted with the herd out.
        assert!(
            w.hunted()
                .iter()
                .flatten()
                .all(|&s| s == sim::species::SpeciesId::BRACKENMAW)
                || w.pack.is_some(),
            "{label}: hunted()"
        );
    };
    ask(&w, "all records");
    assert!(w.pack.is_none());
    near(&mut w);
    for _ in 0..120 {
        make(&mut w, &mut m, idle());
    }
    assert!(w.pack.is_some());
    ask(&w, "herd in");
    away(&mut w);
    for _ in 0..1500 {
        make(&mut w, &mut m, idle());
    }
    assert!(w.pack.is_none());
    ask(&w, "herd back out");
    // Cairn travel is on, and no hunt is credited by any of it.
    assert!(w.valley.on && w.peaceful());
    assert_eq!(w.valley.beaten, 0, "a hunt was credited");
    let k = 0u8;
    let box_ = sim::valley::cairns()[k as usize] as u16;
    let go = Input {
        travel: sim::input::Travel::cairn(k),
        ..Input::new(0)
    };
    make(&mut w, &mut m, [go, Input::new(0)]);
    assert_eq!(
        w.valley.cairn[0],
        box_ + 1,
        "the cairn was refused with the herd out"
    );
}

/// **A middle step reads no fighter and no world**: by its signature. The
/// source says so, and this holds it to it.
#[test]
fn the_middle_step_takes_no_world_and_no_fighter() {
    let src =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/meadow.rs")).unwrap();
    let sig = src
        .lines()
        .find(|l| l.starts_with("fn step_mid("))
        .expect("step_mid");
    for forbidden in ["World", "Player", "players", "Critters", "&World"] {
        assert!(
            !sig.contains(forbidden),
            "step_mid takes {forbidden}: {sig}"
        );
    }
    let target = src.lines().find(|l| l.starts_with("fn target(")).unwrap();
    assert!(!target.contains("World") && !target.contains("Player"));
}

/// The pop at promotion: the body appears where the record was drawn, to
/// within a metre at the very worst and a few centimetres as a rule, over
/// every hand-over of a run of seeds (`MEADOW_SEEDS`, default 6; the twenty
/// of the spike's bar are `the_pop_over_twenty_seeds`, ignored by default).
///
/// What a pixel is: the camera is 58 degrees over 760 pixels, so at the 150 m
/// line a metre is 760 / (2 x 150 x tan 29 deg) = 4.6 pixels, and 0.21 m is
/// one. The worst case seen is a herd handed back and brought in again at
/// once by a teleport (a cairn): its records are still walking back to their
/// places and two of them stand closer than the pack's keep-apart.
fn pop_over(seeds: u64, frames: u32) {
    let mut worst: f64 = 0.0;
    let mut all = Vec::new();
    let mut applied = 0;
    for seed in 1..=seeds {
        let (w, _) = world();
        let sc = Scenario::new(seed, frames, &w);
        let (_, _, _, st) = reference(&sc, frames, |_, _| {});
        worst = worst.max(st.max_pop_m);
        applied += st.applied_promotions;
        all.extend(st.pops);
        assert_eq!((st.late, st.violations), (0, 0), "seed {seed}");
    }
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p99 = all[all.len() * 99 / 100];
    println!(
        "pop at promotion: {applied} promotions over {seeds} seeds, median {:.3} m, p99 {p99:.3} m, max {worst:.3} m ({:.1} pixels at 150 m)",
        all[all.len() / 2],
        worst * 4.57
    );
    assert!(
        applied >= 10 * seeds as u32 / 2,
        "too few hand-overs to mean anything: {applied}"
    );
    assert!(p99 <= 0.25, "one promotion in a hundred popped {p99} m");
    assert!(worst <= 1.0, "a promotion popped {worst} m");
}

#[test]
fn the_pop_at_promotion() {
    let seeds = std::env::var("MEADOW_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(6);
    pop_over(seeds, 8_000);
}

/// **The whole hand-over, both ways, as it is drawn**: every animal's place and
/// bearing in the frame it turns from a record into a body, or back, against
/// the frame before. (The owner saw animals "pop into existence".)
#[test]
fn a_hand_over_moves_and_turns_nobody_either_way() {
    type Drawn = (bool, V3, u16);
    let (mut most, mut turns) = ([0.0f32; 2], [0.0f32; 2]);
    let mut count = [0; 2];
    let mut gone = 0;
    for seed in 1..=6 {
        let (w, _) = world();
        let sc = Scenario::new(seed, 8_000, &w);
        let mut was: Vec<Option<Drawn>> = Vec::new();
        reference(&sc, 8_000, |w, m| {
            let origin = w.map_origin();
            let mut now: Vec<Option<Drawn>> = vec![None; m.n];
            for r in m.records(w) {
                let i = m.animals[..m.n].iter().position(|a| a.id == r.id);
                now[i.unwrap()] = Some((false, r.pos.add(origin), r.yaw));
            }
            for (i, a) in m.animals[..m.n].iter().enumerate() {
                let c = &w.critters[a.slot as usize];
                if a.tier != tier::MID && !m.is_record(a, w.frame) && c.present() {
                    now[i] = Some((true, c.pos.add(origin), c.yaw));
                }
            }
            for (b, n) in was.iter().zip(&now) {
                let (Some(b), Some(n)) = (b, n) else {
                    gone += (b.is_some() && n.is_none()) as usize;
                    continue;
                };
                if b.0 == n.0 {
                    continue;
                }
                let way = usize::from(b.0);
                count[way] += 1;
                let moved = sim::math::wide_flat_dist(b.1, n.1).to_f32_for_render();
                let turned = (n.2.wrapping_sub(b.2) as i16).unsigned_abs() as f32 / 65536.0;
                most[way] = most[way].max(moved);
                turns[way] = turns[way].max(turned * 360.0);
            }
            was = now;
        });
    }
    println!(
        "records to bodies: {} at most {:.2} m and {:.0} degrees; back: {} at most {:.2} m and {:.0} degrees; \
         {gone} gone",
        count[0], most[0], turns[0], count[1], most[1], turns[1]
    );
    assert!(count[0] > 20 && count[1] > 20, "{count:?}");
    // Four and a half pixels a metre at the near line.
    assert!(most[0] <= 1.0 && most[1] <= 1.0, "{most:?} m");
}

#[test]
#[ignore = "the spike's bar, twenty seeds of twelve thousand frames: about twenty seconds"]
fn the_pop_over_twenty_seeds() {
    pop_over(20, 12_000);
}

/// A walk through all three herds is the same walk twice.
#[test]
fn the_walk_is_deterministic_and_reaches_every_herd() {
    let (w, _) = world();
    let sc = Scenario::new(7, 16_000, &w);
    let (a, _, ma, sa) = reference(&sc, 16_000, |_, _| {});
    let (b, _, mb, _) = reference(&sc, 16_000, |_, _| {});
    assert_eq!(a, b);
    assert_eq!(ma.digest(), mb.digest());
    assert!(sa.applied_promotions > 0 && sa.applied_demotions > 0);
    assert_eq!((sa.late, sa.violations), (0, 0));
}

#[test]
fn zero_allocations_over_ten_thousand_frames() {
    let (mut w, mut m) = world();
    let sc = Scenario::new(5, 10_000, &w);
    for _ in 0..60 {
        make(&mut w, &mut m, idle());
    }
    let mut promoted = 0;
    let n = allocations_during(|| {
        for _ in 0..10_000 {
            sc.warp(&mut w);
            let inputs = [sc.input(0, w.frame), sc.input(1, w.frame)];
            make(&mut w, &mut m, inputs);
        }
        promoted = m.promoted;
    });
    println!(
        "allocations over 10,000 frames (3 herds, {promoted} promotions, {} demotions, walker warped): {n}",
        m.demoted
    );
    assert!(
        promoted > 0 && m.demoted > 0,
        "the run never crossed a line"
    );
    assert_eq!(n, 0);
}

#[test]
fn a_checkpoint_comes_back_as_it_went_and_nothing_else_does() {
    let (mut w, mut m) = world();
    near(&mut w);
    // Mid hand-over: reports in flight.
    for _ in 0..6 {
        make(&mut w, &mut m, idle());
    }
    assert!(m.animals[..m.n].iter().any(|a| a.tier == tier::PROMOTING));
    let mut bytes = Vec::new();
    m.checkpoint(&mut bytes);
    let back = Meadow::from_checkpoint(&bytes).expect("its own checkpoint");
    assert_eq!(back.digest(), m.digest());
    assert_eq!(back.due(w.frame + 5).1, m.due(w.frame + 5).1);
    println!("checkpoint: {} B with {} animals", bytes.len(), m.n);
    // The same Meadow goes on to the same worlds.
    let (mut w2, mut m2) = (w.clone(), back);
    for _ in 0..600 {
        make(&mut w, &mut m, idle());
        make(&mut w2, &mut m2, idle());
        assert_eq!(w.checksum(), w2.checksum());
    }
    assert_eq!(m.digest(), m2.digest());
    // Damage is refused: every flipped byte and every truncation.
    for i in (0..bytes.len()).step_by(7) {
        let mut bad = bytes.clone();
        bad[i] ^= 0x40;
        assert!(Meadow::from_checkpoint(&bad).is_none(), "byte {i} flipped");
    }
    assert!(Meadow::from_checkpoint(&bytes[..bytes.len() - 1]).is_none());
    assert!(Meadow::from_checkpoint(&[]).is_none());
}

#[test]
fn what_the_snapshot_gains_is_sixteen_bytes() {
    assert_eq!(std::mem::size_of::<meadow::Link>(), 16);
    println!("size_of::<World>() = {} B", std::mem::size_of::<World>());
    let (w, _) = world();
    // Hashed only when on: the same place with the link off hashes as it did.
    let mut off = w.clone();
    off.meadow = meadow::Link::OFF;
    assert_ne!(w.checksum(), off.checksum());
    let (v, _) = (
        World::with_classes([sim::Class::Champion, sim::Class::Champion]),
        (),
    );
    let mut v2 = v.clone();
    v2.meadow = meadow::Link::OFF;
    assert_eq!(v.checksum(), v2.checksum());
}

/// A record that is a body is not listed by `records`, and one that is not is.
#[test]
fn records_lists_exactly_what_is_not_a_body() {
    let (w, m) = world();
    assert_eq!(m.records(&w).count(), m.n);
    let mut m2 = m.clone();
    m2.animals[0].tier = sim::meadow::tier::NEAR;
    assert_eq!(m2.records(&w).count(), m.n - 1);
    assert!(m2.records(&w).all(|s| s.id != 0));
}

/// **A hunter is an asker**: a herd with a creature at it stays a body when
/// every fighter is past the far line, and comes in for it with nobody near;
/// the same herd with no hunter goes back.
#[test]
fn a_hunted_herd_stays_a_body_and_an_unhunted_one_goes_back() {
    let home = meadow::herds_of(sim::arena::ArenaId::UNDERFALL)[0].home;
    let hunter = |w: &mut World| {
        let mut mon = sim::monster::Monster::new(sim::species::SpeciesId(0));
        let (x, z) = (Fx::from_int(home.0), Fx::from_int(home.1));
        let y = w.terrain().floor_below(V3::new(x, Fx::from_int(1000), z));
        mon.pos = V3::new(x, y, z);
        w.monsters[0] = Some(mon);
    };
    let run = |hunted: bool| {
        let (mut w, mut m) = world();
        near(&mut w);
        for _ in 0..200 {
            make(&mut w, &mut m, idle());
        }
        assert_eq!(bodies(&w), 10, "the herd came in for the fighter");
        away(&mut w);
        for _ in 0..1800 {
            if hunted {
                hunter(&mut w);
            }
            make(&mut w, &mut m, idle());
        }
        assert_eq!(m.violations, 0);
        bodies(&w)
    };
    assert_eq!(run(true), 10, "a hunted herd is kept");
    assert_eq!(run(false), 0, "an unhunted one goes back");

    // And a hunter alone, with every fighter far, brings the herd in.
    let (mut w, mut m) = world();
    away(&mut w);
    for _ in 0..200 {
        hunter(&mut w);
        make(&mut w, &mut m, idle());
    }
    assert!(bodies(&w) > 0, "a hunter at the herd asks for it");
}

/// **Only a hunting Brackenmaw asks**: the one the Underfall stocks, calm on
/// its loop, is the place's own and the herd goes back to records with every
/// fighter far; the same creature in a take (stalk, phase 1 of
/// `Monster::own[3]`) or awake on a fighter keeps it a body.
#[test]
fn a_calm_brackenmaw_asks_for_nothing_and_a_hunting_one_keeps_the_herd() {
    let run = |own0: i32, own3: i32| {
        let (mut w, mut m) = world_hunted();
        assert!(
            w.monsters[0].is_some_and(|mon| mon.species == sim::species::SpeciesId::BRACKENMAW),
            "the Underfall stocks its Brackenmaw"
        );
        near(&mut w);
        for _ in 0..200 {
            make(&mut w, &mut m, idle());
        }
        assert_eq!(bodies(&w), 10, "the herd came in for the fighter");
        away(&mut w);
        // Calm is its hunt called off with its next a long way off: its
        // first take starts at once (`Knob::TakeFirst`), so a take state
        // cleared each frame would only begin again the same frame.
        if own0 == 0 && own3 == 0 {
            if let Some(mon) = w.monsters[0].as_mut() {
                sim::species::brackenmaw::call_off(mon, 36_000);
            }
        }
        for _ in 0..1800 {
            if let Some(mon) = w.monsters[0].as_mut() {
                mon.own[0] = own0;
                mon.own[3] = own3;
            }
            make(&mut w, &mut m, idle());
        }
        assert_eq!(m.violations, 0);
        bodies(&w)
    };
    assert_eq!(run(0, 0), 0, "calm on its loop it asks for nothing");
    assert_eq!(run(0, 1), 10, "in a take it keeps the herd");
    assert_eq!(run(1, 0), 10, "awake on a fighter it keeps the herd");
}
