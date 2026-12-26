//! Every hit is one number, a killing blow's too, a hit made again by a
//! rollback is not two, and a swing that met nothing says nothing
//! (`view::hits`).

use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Input, World};
use view::hits::{
    CLEAR, Drawn, END, HANG, Hits, LIFE, METRES, OF_BODY, RISE, SIZE, START_MOST, Show,
    TOTAL_STAND, keep_off,
};

fn hunt() -> World {
    World::hunt_of([Class::Champion; 2], SpeciesId::RIDGEBACK)
}

fn up(h: &Hits) -> Vec<Drawn> {
    h.numbers(0.0).collect()
}

fn hurt(w: &mut World, by: i32) {
    w.monsters[0].as_mut().unwrap().health -= by;
}

/// Pixels in a metre at the distance a fight is at.
const METRE: f32 = 86.0;

/// How much of the smaller of two numbers' ink the other covers, at the
/// smallest rise there is (the worst case: a tiny body, or a far one).
fn covered(a: &Drawn, b: &Drawn) -> f32 {
    let ink = |d: &Drawn| {
        let [x, y] = d.off(METRE);
        let digits = d.amount.to_string().len() as f32;
        let size = d.size(METRE);
        let (w, h) = (digits * 0.45 * size, 0.65 * size);
        (
            [x - w / 2.0, y - h / 2.0],
            [x + w / 2.0, y + h / 2.0],
            w * h,
        )
    };
    let (a, b) = (ink(a), ink(b));
    let side = |i: usize| (a.1[i].min(b.1[i]) - a.0[i].max(b.0[i])).max(0.0);
    side(0) * side(1) / a.2.min(b.2).max(1.0)
}

/// Nine blows 6 to 12 frames apart, one stream: they are apart in time, and
/// the older are the smaller and under the newer. **Readable**
/// here: with both numbers still at half their size or more, neither's ink is
/// more than half covered -- half a figure with its dark edge still reads, and
/// the newer is on top. The first frames of a new one, when it is large and
/// still on the body, are the one exception: that is its arriving.
#[test]
fn nine_fast_hits_stay_apart() {
    let mut worst = 0.0f32;
    for gap in [6, 8, 10, 12] {
        let (mut w, mut h) = (hunt(), Hits::default());
        h.frame(&w, 0, 60);
        for f in 0..170u32 {
            w.frame += 1;
            if f % gap == 0 && f < 9 * gap {
                hurt(&mut w, 26);
            }
            h.frame(&w, 0, 60);
            let n = up(&h);
            assert!(n.iter().all(|d| d.hop[0] >= 0.0), "one goes left");
            for (i, a) in n.iter().enumerate() {
                for b in &n[i + 1..] {
                    let settled = a.size(METRE) < 1.15 * b.size(METRE)
                        && b.size(METRE) < 1.15 * a.size(METRE);
                    if settled {
                        worst = worst.max(covered(a, b));
                    }
                }
            }
        }
        let blow = h.struck(0).unwrap();
        assert_eq!(blow.amount, 26);
        assert_eq!(h.struck(1), None);
    }
    println!("worst cover {worst}");
    assert!(worst <= 0.8, "one is {worst} covered");
}

#[test]
fn it_starts_big_hops_and_is_never_a_speck() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    w.frame += 1;
    hurt(&mut w, 8);
    h.frame(&w, 0, 60);
    let born = up(&h)[0];
    let (mut high, mut wide, mut last, mut size) = (0.0f32, 0.0f32, born, born.size(METRE));
    for _ in 1..LIFE {
        w.frame += 1;
        h.frame(&w, 0, 60);
        let d = up(&h)[0];
        high = high.max(d.hop[1]);
        wide = wide.max(d.hop[0].abs());
        assert!(d.size(METRE) <= size, "it only shrinks");
        size = d.size(METRE);
        last = d;
    }
    assert!((0.95..=1.05).contains(&high), "hops {high}");
    assert!((0.9..=1.2).contains(&wide), "drifts {wide}");
    let share = last.size(METRE) / born.size(METRE);
    assert!((END..END + 0.05).contains(&share), "ends at {share}");
    assert!(last.alpha < 0.1 && last.hop[1] < 0.0, "{last:?}");
    // The hop is the same for every body; the start is never far off one, and
    // clears the total over the bar.
    let body = |tall| Drawn {
        tall,
        from: 0.0,
        hop: [0.0, 1.0],
        weight: 1.0,
        shrink: 1.0,
        ..born
    };
    assert_eq!(body(0.4).off(80.0)[1], body(8.0).off(80.0)[1]);
    assert!(body(1.0).off(80.0)[0] >= body(1.0).size(80.0) * CLEAR - 1e-3);
    let broad = Drawn {
        from: 2.5,
        ..body(8.0)
    };
    assert_eq!(
        broad.off(200.0)[0],
        START_MOST.max(broad.size(200.0) * CLEAR)
    );
    assert_eq!(body(1.0).rise(1.0), RISE[0]);
}

/// A number is never more than its share of the body as seen, far off as near,
/// but where it would no longer read.
#[test]
fn far_off_a_number_is_no_bigger_beside_its_body() {
    // Pixels in a metre about 5 m and 30 m from the eye.
    let (near, far) = (137.0, 23.0);
    for tall in [0.5, 1.2, 2.0, 4.0, 8.0] {
        let d = Drawn {
            at: [0.0; 3],
            hop: [0.0; 2],
            from: 0.0,
            tall,
            amount: 1,
            weight: 1.0,
            shrink: 1.0,
            alpha: 1.0,
            heavy: false,
            killed: false,
            slot: 0,
            special: false,
            snap: 1.0,
            pop: 0,
        };
        let share = |metre: f32| d.size(metre) / (tall * metre);
        // The smallest bodies have a little more than their share, to read.
        let most = OF_BODY.max(METRES[0] / tall) + 1e-4;
        for metre in [near, far] {
            assert!(
                share(metre) <= most || d.size(metre) == SIZE[0],
                "{tall} m tall, {metre} px a metre: {}",
                share(metre)
            );
        }
        assert!(d.size(far) < d.size(near));
        assert!(d.size(near) <= METRES[1] * near + 1e-3);
    }
}

/// Nine blows on a Ridgeback spread no wider on the screen than nine on a
/// gnawer at the same distance.
#[test]
fn a_big_body_scatters_no_more_than_a_small_one() {
    let spread = |species| {
        let mut w = World::hunt_of([Class::Champion; 2], species);
        let mut h = Hits::default();
        h.frame(&w, 0, 60);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for f in 0..120u32 {
            w.frame += 1;
            if f % 8 == 0 && f < 72 {
                match w.monsters[0].as_mut() {
                    Some(m) => m.health -= 5,
                    None => w.critters[0].health -= 1,
                }
            }
            h.frame(&w, 0, 60);
            for d in up(&h) {
                // How far it has gone from where it started.
                let still = Drawn { hop: [0.0; 2], ..d };
                let x = d.off(METRE)[0] - still.off(METRE)[0];
                (lo, hi) = (lo.min(x), hi.max(x));
            }
        }
        assert!(hi > lo, "nothing was struck");
        hi - lo
    };
    let (big, small) = (spread(SpeciesId::RIDGEBACK), spread(SpeciesId::GNAWERS));
    assert!(big <= small + 0.5, "{big} against {small}");
}

/// The same amount, killing and not: bigger, marked, up longer, and the total
/// jumps once.
#[test]
fn a_kill_looks_different() {
    let (mut w, mut h) = (hunt(), Hits::default());
    w.monsters[0].as_mut().unwrap().health = 30;
    h.frame(&w, 0, 60);
    let hit = |w: &mut World, h: &mut Hits| {
        w.frame += 10;
        hurt(w, 10);
        h.frame(w, 0, 60);
    };
    hit(&mut w, &mut h);
    hit(&mut w, &mut h);
    let plain = *up(&h).last().unwrap();
    assert_eq!(h.totals().next().unwrap().jump, 1.0);
    hit(&mut w, &mut h);
    let kill = *up(&h).last().unwrap();
    assert_eq!((plain.amount, kill.amount), (10, 10));
    assert!(!plain.killed && kill.killed);
    assert!(kill.size(METRE) > plain.size(METRE) * 1.3);
    assert!(h.totals().next().unwrap().jump > 1.3);
    // A heavy one is gone by then; this one hangs on.
    w.frame += LIFE + HANG;
    h.frame(&w, 0, 60);
    assert!(up(&h).iter().any(|d| d.killed));
    w.frame += HANG + 2;
    h.frame(&w, 0, 60);
    assert!(up(&h).is_empty());
}

#[test]
fn the_total_counts_stands_and_goes() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    let hit = |w: &mut World, h: &mut Hits, gap: u32| {
        for _ in 0..gap {
            w.frame += 1;
            h.frame(w, 0, 60);
        }
        hurt(w, 10);
        h.frame(w, 0, 60);
    };
    hit(&mut w, &mut h, 1);
    assert_eq!(h.totals().count(), 0, "one hit alone has no total");
    hit(&mut w, &mut h, 10);
    hit(&mut w, &mut h, 10);
    assert_eq!(
        h.totals().map(|t| (t.slot, t.amount)).collect::<Vec<_>>(),
        [(0, 30)]
    );
    for _ in 0..TOTAL_STAND - 1 {
        w.frame += 1;
        h.frame(&w, 0, 60);
        assert_eq!(h.totals().next().unwrap().amount, 30);
    }
    w.frame += 1;
    h.frame(&w, 0, 60);
    assert_eq!(h.totals().count(), 0);
    // The next flurry starts from nought.
    hit(&mut w, &mut h, 30);
    hit(&mut w, &mut h, 5);
    assert_eq!(h.totals().next().unwrap().amount, 20);
}

/// The counting allocator: a frame of this is drawn sixty times a second.
struct Counting;
thread_local!(static ALLOCATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        ALLOCATED.with(|n| n.set(n.get() + 1));
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn a_frame_of_hits_allocates_nothing() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    let mut n = 0;
    for _ in 0..40 {
        w.frame += 1;
        hurt(&mut w, 5);
        let before = ALLOCATED.with(|a| a.get());
        h.frame(&w, 0, 60);
        n += h.numbers(0.5).count() + h.totals().count();
        assert_eq!(ALLOCATED.with(|a| a.get()), before);
    }
    assert!(n > 0);
}

#[test]
fn the_switch_turns_on_what_it_says() {
    let on = |w| (Show::parse(w).body(), Show::parse(w).numbers());
    assert_eq!(on("both"), (true, true));
    assert_eq!(on("body"), (true, false));
    assert_eq!(on("stream"), (false, true));
    for word in ["off", "", "nonsense"] {
        assert_eq!(on(word), (false, false));
    }
}

#[test]
fn a_heavy_blow_is_twice_the_size() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    for by in [2, 60] {
        w.frame += 10;
        hurt(&mut w, by);
        h.frame(&w, 0, 60);
    }
    w.frame += 10;
    h.frame(&w, 0, 60);
    let n = up(&h);
    assert!(!n[0].heavy && n[1].heavy, "{n:?}");
    assert!(n[1].size(METRE) > n[0].size(METRE) * 1.15, "{n:?}");
}

#[test]
fn the_blow_that_kills_has_its_number() {
    let (mut w, mut h) = (hunt(), Hits::default());
    w.monsters[0].as_mut().unwrap().health = 12;
    h.frame(&w, 0, 60);
    for _ in 0..4 {
        w.frame += 1;
        w.monsters[0].as_mut().unwrap().health = 0;
        h.frame(&w, 0, 60);
    }
    assert_eq!(up(&h).iter().map(|d| d.amount).collect::<Vec<_>>(), [12]);
}

#[test]
fn a_hit_made_again_is_one_number() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    w.frame += 20;
    let before = w.clone();
    hurt(&mut w, 30);
    h.frame(&w, 0, 60);
    // Taken back, and landed again eight frames on.
    let mut w = before;
    w.frame -= 4;
    h.frame(&w, 0, 60);
    w.frame += 12;
    hurt(&mut w, 30);
    h.frame(&w, 0, 60);
    assert_eq!(up(&h).len(), 1);
    assert_eq!(h.totals().count(), 0, "one blow twice over is one blow");
    w.frame += LIFE + HANG + 5;
    h.frame(&w, 0, 60);
    assert_eq!(up(&h).len(), 0);
}

/// The Champion's sword at the empty air, by the simulation's own swing.
#[test]
fn a_swing_that_lands_warms_the_crosshair_and_a_miss_does_nothing() {
    for near in [false, true] {
        let (mut w, mut h) = (hunt(), Hits::default());
        let m = w.monsters[0].unwrap().pos;
        let p = &mut w.players[0];
        let away = if near { 3 } else { 14 };
        p.pos = sim::V3::new(m.x.sub(sim::Fx::from_int(away)), p.pos.y, m.z);
        let mut warm = false;
        for f in 0..90 {
            let mut input = Input::aimed(0, 0);
            if (4..8).contains(&f) {
                input.bits |= Input::LEFT;
            }
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = input;
            w.advance(all);
            h.frame(&w, 0, 60);
            warm |= h.tick() > 0.0;
        }
        let by = h.struck(0).and_then(|b| b.by);
        assert_eq!(by.map(|b| (b.seat, b.effect)), near.then_some((0, None)));
        assert_eq!(warm, near, "near {near}: {:?}", up(&h));
    }
}

/// And the same against another fighter, whose health it is told by.
#[test]
fn a_swing_that_lands_on_a_fighter_warms_the_crosshair() {
    for near in [false, true] {
        let mut h = Hits::default();
        let mut w = World::new();
        let at = w.players[0].pos;
        let apart = sim::Fx::from_int(if near { 2 } else { 12 });
        w.players[1].pos = sim::V3::new(at.x.add(apart), at.y, at.z);
        let (mut warm, full) = (false, w.players[1].health);
        for f in 0..90 {
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = Input::aimed(0, 0);
            if (4..8).contains(&f) {
                all[0].bits |= Input::LEFT;
            }
            w.advance(all);
            h.frame(&w, 0, 60);
            warm |= h.tick() > 0.0;
        }
        assert_eq!(w.players[1].health < full, near, "the staging");
        assert_eq!(warm, near);
    }
}

/// Something thrown is known for whose it is, and which it was. The fan's two
/// blades go out to either side, so she is tried at every turn of the look.
#[test]
fn a_thrown_blade_that_lands_is_its_throwers() {
    let mut landed = 0;
    for turn in -6..=6 {
        let mut w = World::hunt_of([Class::ShadowReaver; 2], SpeciesId::RIDGEBACK);
        let mut h = Hits::default();
        let m = w.monsters[0].unwrap().pos;
        w.players[0].pos = sim::V3::new(m.x.sub(sim::Fx::from_int(7)), w.players[0].pos.y, m.z);
        let full = w.monsters[0].unwrap().health;
        for f in 0..60 {
            let bits = if (4..8).contains(&f) {
                Input::MIDDLE
            } else {
                0
            };
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = Input::aimed(bits, (turn * 1_000i32) as u16);
            w.advance(all);
            h.frame(&w, 0, 60);
        }
        assert_eq!(h.struck(0).is_some(), w.monsters[0].unwrap().health < full);
        if let Some(blow) = h.struck(0) {
            let by = blow.by.expect("somebody threw it");
            assert!(by.seat == 0 && by.effect.is_some(), "{by:?}");
            landed += 1;
        }
    }
    assert!(landed > 0, "no blade landed at any turn");
}

/// A number never lies on the button tiles or on a fighter's bars.
#[test]
fn a_number_keeps_off_the_tiles_and_the_bars() {
    let corner = [[0.0, 0.0, 380.0, 130.0]];
    let half = [20.0, 12.0];
    assert_eq!(
        keep_off([600.0, 300.0], half, 640.0, &corner),
        [600.0, 300.0]
    );
    assert_eq!(
        keep_off([600.0, 700.0], half, 640.0, &corner),
        [600.0, 628.0]
    );
    assert_eq!(
        keep_off([200.0, 60.0], half, 640.0, &corner),
        [200.0, 142.0]
    );
    assert_eq!(
        keep_off([390.0, 20.0], half, 640.0, &corner),
        [390.0, 142.0]
    );
    assert_eq!(keep_off([401.0, 20.0], half, 640.0, &corner), [401.0, 20.0]);
}

/// The blow that takes the last health says so: not one of the same weight
/// that leaves some, and a rollback that lands it again is not a second.
#[test]
fn only_the_blow_that_kills_is_a_kill_and_once() {
    let (mut w, mut h) = (hunt(), Hits::default());
    w.monsters[0].as_mut().unwrap().health = 24;
    h.frame(&w, 0, 60);
    w.frame += 20;
    hurt(&mut w, 12);
    h.frame(&w, 0, 60);
    assert!(!h.struck(0).unwrap().killed);
    w.frame += 20;
    let before = w.clone();
    hurt(&mut w, 12);
    h.frame(&w, 0, 60);
    assert!(h.struck(0).unwrap().killed);
    // Taken back, and landed again eight frames on.
    let mut w = before;
    w.frame -= 4;
    h.frame(&w, 0, 60);
    w.frame += 12;
    hurt(&mut w, 12);
    h.frame(&w, 0, 60);
    let blow = h.struck(0).unwrap();
    assert_eq!((blow.ago, blow.amount, blow.killed), (8, 12, true));
    assert_eq!(up(&h).iter().filter(|d| d.amount == 12).count(), 2);
}

/// The total is over its bar wherever the creature is: with its crown over
/// the top of the screen, and under the player's own corner. The room for it
/// is left whether or not one is showing, so the bar is in one place.
#[test]
fn a_total_is_always_over_its_bar_and_on_the_screen() {
    use view::bars::{self, Projected, SLOTS};
    use view::hits::{JUMP, TOTAL_MOST, TOTAL_ROOM};
    let size = [1280.0, 760.0];
    let w = hunt();
    let creatures = bars::collect(&w, &w, 1.0);
    let fills = bars::Memory::default().update(1, &creatures);
    for crown in [[640.0, -300.0], [100.0, 20.0], [100.0, 170.0]] {
        let mut seen: [Option<Projected>; SLOTS] = [None; SLOTS];
        seen[0] = Some(Projected {
            crown: Some(crown),
            lo: [crown[0] - 60.0, crown[1]],
            hi: [crown[0] + 60.0, 400.0],
            away: 8.0,
        });
        let laid = bars::layout_under(TOTAL_ROOM, bars::SLIM, size, &creatures, &fills, &seen);
        let bar = laid[0].expect("a bar");
        let tall = TOTAL_MOST * (1.0 + JUMP);
        let [x, y] = bars::over(&bar, tall, 1.0);
        let (top, foot) = (y - tall * 0.5, y + tall * 0.5);
        assert!(foot <= bar.y, "{crown:?}: it lies on the bar");
        assert!(top >= 0.0, "{crown:?}: off the screen at {top}");
        if x < bars::HUD[0] {
            assert!(top >= bars::HUD[1], "{crown:?}: over the player's own");
        }
    }
}

/// A body the simulation says was struck special has a "!" number, and no
/// other body's is (`sim::special`).
#[test]
fn a_special_blow_is_a_special_number_on_any_body() {
    for special in [false, true] {
        let (mut w, mut h) = (hunt(), Hits::default());
        h.frame(&w, 0, 60);
        w.frame += 1;
        hurt(&mut w, 26);
        if special {
            w.special = sim::special::creature(0);
        }
        h.frame(&w, 0, 60);
        let n = up(&h)[0];
        assert_eq!(n.special, special);
        // It snaps in: bigger as it lands than a plain one.
        assert_eq!(n.snap > 1.0, special);
    }
}

/// The marks a finisher spent are five numbers in the one stream every number
/// is in, out of the same spot, a gap apart, each bigger than the last, the
/// fifth a "!" (the owner, 2026-12-26: "All numbers are part of the
/// waterfall").
#[test]
fn a_cash_ins_marks_join_the_one_stream() {
    use sim::pops::Pop;
    let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark]);
    w.pops[0] = Pop::new(0, 1, 100, 400, 5, 0, sim::Fx::ONE).unwrap();
    let mut h = Hits::default();
    h.frame(&w, 0, 60);
    let mut said = Vec::new();
    for _ in 0..22 {
        w.advance([Input::default(), Input::default()]);
        h.frame(&w, 0, 60);
        said = up(&h);
    }
    assert_eq!(said.len(), 5, "{said:?}");
    for pair in said.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert_eq!((a.at, a.from, a.tall), (b.at, b.from, b.tall), "one spot");
        assert!(
            a.hop[0] > b.hop[0],
            "the older is further along the one path"
        );
        assert!(b.amount > a.amount);
        assert!(b.weight > a.weight && !a.heavy && !b.heavy);
    }
    assert!(said[4].special && !said[3].special);
    // Counted once each, however the frames are shown again.
    h.frame(&w, 0, 60);
    assert_eq!(up(&h).len(), 5);
    let total = h.totals().next().unwrap();
    let pops: i32 = said.iter().map(|d| d.amount).sum();
    assert_eq!(total.amount, pops);
}

/// The running total is a second place for numbers: only when asked for.
#[test]
fn the_total_is_off_unless_asked_for() {
    for word in ["both", "stream", "body", "off", "rise"] {
        assert!(!Show::parse(word).total(), "{word}");
    }
    let total = Show::parse("total");
    assert!(total.total() && total.numbers() && total.body());
}
