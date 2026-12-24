//! Every hit is one number, a killing blow's too, a hit made again by a
//! rollback is not two, and a swing that met nothing is known for one
//! (`view::hits`).

use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Input, World};
use view::hits::{
    Drawn, END, HANG, Hits, LIFE, OF_BODY, RISE_LEAST, RISE_MOST, SIZE, Show, TOTAL_STAND, keep_off,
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

/// How much of the smaller of two numbers' ink the other covers, at the
/// smallest rise there is (the worst case: a tiny body, or a far one).
fn covered(a: &Drawn, b: &Drawn) -> f32 {
    let ink = |d: &Drawn| {
        let [x, y] = d.off(0.0);
        let digits = d.amount.to_string().len() as f32;
        let size = d.size(0.0);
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

/// Nine blows 6 to 12 frames apart, as a fast string lands them. **Readable**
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
                    let settled =
                        a.size(0.0) < 1.15 * b.size(0.0) && b.size(0.0) < 1.15 * a.size(0.0);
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
    assert!(worst <= 0.35, "one is {worst} covered");
}

#[test]
fn it_starts_big_hops_about_a_body_and_is_never_a_speck() {
    let (mut w, mut h) = (hunt(), Hits::default());
    h.frame(&w, 0, 60);
    w.frame += 1;
    hurt(&mut w, 8);
    h.frame(&w, 0, 60);
    let born = up(&h)[0];
    let (mut high, mut wide, mut last, mut size) = (0.0f32, 0.0f32, born, born.size(0.0));
    for _ in 1..LIFE {
        w.frame += 1;
        h.frame(&w, 0, 60);
        let d = up(&h)[0];
        high = high.max(d.hop[1]);
        wide = wide.max(d.hop[0].abs());
        assert!(d.size(0.0) <= size, "it only shrinks");
        size = d.size(0.0);
        last = d;
    }
    assert!((0.95..=1.05).contains(&high), "rises {high} of a body");
    assert!((0.9..=1.3).contains(&wide), "drifts {wide}");
    // It ends near half the size it began at, and all but faded away.
    let share = last.size(0.0) / born.size(0.0);
    assert!((END..END + 0.05).contains(&share), "ends at {share}");
    assert!(last.alpha < 0.1 && last.hop[1] < 0.0, "{last:?}");
    // A third of the body, held: a gnawer's reads, a Ridgeback's does not
    // fill the screen.
    let body = |tall| Drawn {
        tall,
        weight: 1.0,
        ..born
    };
    assert_eq!(body(0.4).size(60.0), SIZE[0]);
    assert!((body(3.0).size(60.0) - 3.0 * 60.0 * OF_BODY).abs() < 0.01);
    assert_eq!(body(8.0).size(60.0), SIZE[1]);
    assert_eq!(body(0.4).rise(60.0), RISE_LEAST);
    assert_eq!(body(8.0).rise(60.0), RISE_MOST);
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
    assert!(n[1].size(0.0) > n[0].size(0.0) * 1.35, "{n:?}");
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
fn a_swing_at_nothing_is_a_miss_and_one_that_lands_is_not() {
    for near in [false, true] {
        let (mut w, mut h) = (hunt(), Hits::default());
        let m = w.monsters[0].unwrap().pos;
        let p = &mut w.players[0];
        let away = if near { 3 } else { 14 };
        p.pos = sim::V3::new(m.x.sub(sim::Fx::from_int(away)), p.pos.y, m.z);
        let mut missed = false;
        for f in 0..90 {
            let mut input = Input::aimed(0, 0);
            if (4..8).contains(&f) {
                input.bits |= Input::LEFT;
            }
            let mut all = [Input::default(); MAX_PLAYERS];
            all[0] = input;
            w.advance(all);
            h.frame(&w, 0, 60);
            missed |= h.miss() > 0.0;
        }
        let by = h.struck(0).and_then(|b| b.by);
        assert_eq!(by.map(|b| (b.seat, b.effect)), near.then_some((0, None)));
        assert_eq!(missed, !near, "near {near}: {:?}", up(&h));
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
