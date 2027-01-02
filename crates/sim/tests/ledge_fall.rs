//! **A bred animal that runs off an edge falls** (`Actor::fell`, `world::fall_from`,
//! the layout in `world::THROWN`): a body whose floor drops away under it by
//! more than a step it can climb (`tuning::step_up`) is thrown in its Air
//! phase at the speed it was going, lands, lies, rises and stands; and a land
//! body that lands in water deeper than it can stand in is swept out of the
//! fight (`Pool::swept`): not slain, no carcass, no reward.
//!
//! The ground here is a place of a few lines (`Ledge`): a flat box ten metres
//! across, and what is below it, and the pool is driven on its own with the
//! fighter a plain `Subject`, so what the fight does is the animal's alone.

use sim::V3;
use sim::breed::homes;
use sim::breed::place::Place;
use sim::breed::senses::Subject;
use sim::breed::world::{self, NONE, Pool, THROWN, Tumble, swept_bit};
use sim::fixed::Fx;
use sim::irons::CartPull;

/// The tall kind that charges with a Rush (2.7 m of it is the point: the size
/// gate is for being struck, not for falling).
const CHARGER: usize = 23;
/// The Rush, in its kit.
const RUSH: u8 = 5;

fn m(n: i32) -> Fx {
    Fx::from_int(n)
}

/// A box, `x` from 0 to 10 and `z` within 5, its top `top` metres up; the
/// ground below it is at nought, with `water` metres of lake over it if there
/// is any.
struct Ledge {
    top: Fx,
    water: Option<Fx>,
}

impl Ledge {
    fn on(&self, at: V3) -> bool {
        at.x >= m(0) && at.x <= m(10) && at.z.abs() <= m(5)
    }

    /// A 15 m drop into 3 m of water.
    fn lake() -> Ledge {
        Ledge {
            top: m(15),
            water: Some(m(3)),
        }
    }
}

impl Place for Ledge {
    fn floor(&self, at: V3) -> Fx {
        if self.on(at) { self.top } else { Fx::ZERO }
    }
    fn water(&self, at: V3) -> Option<Fx> {
        if self.on(at) { None } else { self.water }
    }
    fn roof(&self, _: V3) -> Option<Fx> {
        None
    }
    fn wall(&self, _: V3, _: V3, _: Fx) -> Fx {
        Fx::ZERO
    }
}

/// One animal, one fighter, the box between them.
struct Fight {
    place: Ledge,
    pool: Pool,
    origin: V3,
    kind: usize,
    now: i32,
    /// The fighter stands in the lane, and steps aside as the Rush begins.
    aside: bool,
    /// Where the fighter is left to stand when it is not in the lane.
    gone: bool,
}

impl Fight {
    fn new(place: Ledge, kind: usize) -> Fight {
        let (hx, hz) = homes::home(kind);
        let mut pool = Pool::NONE;
        pool.on = true;
        Fight {
            // The animal's home is where the map puts it, less the origin:
            // one metre in from the box's west edge.
            origin: V3::new(m(hx - 1), Fx::ZERO, m(hz)),
            place,
            pool,
            kind,
            now: 0,
            aside: false,
            gone: false,
        }
    }

    fn fighter(&self) -> Subject {
        let top = self.place.top;
        let at = if self.gone {
            V3::new(m(500), top, m(500))
        } else if self.aside {
            V3::new(m(6), top, m(4))
        } else {
            V3::new(m(6), top, Fx::ZERO)
        };
        Subject::standing(at, V3::ZERO)
    }

    fn step(&mut self) {
        let f = self.fighter();
        let seen = |_: V3, _: Fx| false;
        self.pool.step(
            self.now,
            &[f],
            &self.place,
            self.origin,
            self.kind..self.kind + 1,
            &seen,
            &CartPull::default(),
        );
        self.now += 1;
        // The fighter steps out of the lane the frame the Rush starts.
        if let Some(s) = self.pool.slot_of(self.kind) {
            let l = self.pool.live[s];
            if l.act == 3 && l.index == RUSH {
                self.aside = true;
            }
        }
    }

    fn live(&self) -> Option<world::Live> {
        self.pool.slot_of(self.kind).map(|s| self.pool.live[s])
    }

    /// Step until `done`, at most `most` frames: whether it did.
    fn until(&mut self, most: i32, mut done: impl FnMut(&Fight) -> bool) -> bool {
        for _ in 0..most {
            self.step();
            if done(self) {
                return true;
            }
        }
        false
    }

    /// A number of the whole pool as the snapshot hashes it.
    fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        self.pool.fold(|w| {
            h = (h ^ w).wrapping_mul(0x0100_0000_01b3).rotate_left(23);
        });
        h
    }
}

fn falling(f: &Fight) -> bool {
    f.live().is_some_and(|l| l.act == THROWN)
}

#[test]
fn the_sweep_costs_no_byte_and_every_kind_that_can_be_swept_has_its_own_bit() {
    use sim::breed::Medium;
    assert_eq!(
        std::mem::size_of::<Pool>(),
        world::LIVE * std::mem::size_of::<world::Live>() + 48
    );
    assert_eq!(THROWN, 4);
    // A land body that is not a swarm can be swept. In one place, each its own.
    for places in [0..world::KINDS, world::KINDS..world::ALL] {
        let mut taken = [None; 32];
        for kind in places {
            let g = world::genome_of(kind);
            let swims = sim::breed::plan::assess(g).caps.swims;
            if swims || g.form.medium != Medium::Land || g.mind.swarm.count > 0 {
                continue;
            }
            let bit = swept_bit(kind).trailing_zeros() as usize;
            assert_eq!(
                taken[bit], None,
                "kinds {kind} and {:?} share a bit",
                taken[bit]
            );
            taken[bit] = Some(kind);
        }
    }
}

#[test]
fn a_charge_dodged_at_the_lip_goes_over_falls_and_is_swept_out_of_the_fight() {
    let mut f = Fight::new(Ledge::lake(), CHARGER);
    assert!(f.until(900, falling), "it never went over the edge");
    let start = f.live().unwrap();
    assert_eq!(start.tumble(), Some(Tumble::Air(0)));
    assert_eq!(start.health as i32, world::health_of(CHARGER));
    // It goes over from the height it was standing at, at its run.
    assert_eq!(start.pos().y, m(15), "it was put down a floor first");
    assert!(start.roll != [0, 0], "no speed carried over");

    // Aloft for many frames, falling smoothly: no step of more than a
    // fraction of a metre and never up.
    let mut y = start.pos().y;
    let mut air = 0;
    let mut most = Fx::ZERO;
    loop {
        f.step();
        let Some(l) = f.live() else { break };
        assert_eq!(l.act, THROWN);
        assert!(
            matches!(l.tumble(), Some(Tumble::Air(_))),
            "{:?}",
            l.tumble()
        );
        let dy = y.sub(l.pos().y);
        assert!(dy >= Fx::ZERO, "it rose");
        most = most.max(dy);
        assert!(dy < Fx::ratio(1, 2), "a teleport of {dy:?} m");
        y = l.pos().y;
        air += 1;
        assert!(air < 300, "it never landed");
    }
    assert!(air >= 20, "{air} frames aloft over fifteen metres");
    assert!(most > Fx::ratio(1, 10));
    // Gone: not in the pool, not dead, no carcass, no reward.
    assert!(f.live().is_none());
    assert!(f.pool.live.iter().all(|l| l.kind == NONE));
    assert!(!f.pool.is_slain(CHARGER));
    assert_eq!(f.pool.slain, 0);
    assert!(f.pool.carcasses.iter().all(|c| *c == world::Carcass::NONE));
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    // It does not come back while the fighter stays by its home.
    assert!(!f.until(600, |f| f.live().is_some()), "it woke again");
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    // The fighter leaves the whole place: it is put back, and is at home
    // again when the fighter returns.
    f.gone = true;
    f.step();
    assert_eq!(f.pool.swept, 0, "still swept with nobody near");
    f.gone = false;
    f.aside = false;
    assert!(f.until(5, |f| f.live().is_some()), "it never woke again");
    assert!(f.live().unwrap().alive());
}

#[test]
fn a_charge_over_a_drop_onto_dry_ground_lands_lies_and_stands() {
    let mut f = Fight::new(
        Ledge {
            top: m(15),
            water: None,
        },
        CHARGER,
    );
    assert!(f.until(900, falling));
    let health = f.live().unwrap().health;
    let (mut air, mut floor, mut rise) = (0, 0, 0);
    while f.until(1, |_| true) {
        let l = f.live().expect("it left the pool on dry ground");
        assert_eq!(l.health, health, "the fall cost health");
        match l.tumble() {
            Some(Tumble::Air(_)) => air += 1,
            Some(Tumble::Floor(_)) => {
                assert_eq!(rise, 0);
                floor += 1;
                assert_eq!(l.pos().y, Fx::ZERO, "it lies on the ground below");
            }
            Some(Tumble::Rise(_)) => rise += 1,
            None => break,
        }
        assert!(air + floor + rise < 900);
    }
    assert!(air >= 20 && floor > 0 && rise > 0, "{air} {floor} {rise}");
    let l = f.live().unwrap();
    assert!(l.alive() && l.act != THROWN);
    assert_eq!(l.pos().y, Fx::ZERO);
    assert_eq!(f.pool.swept, 0);
}

#[test]
fn shallow_water_is_landed_in_and_got_up_from() {
    let mut f = Fight::new(
        Ledge {
            top: m(15),
            water: Some(Fx::ratio(3, 10)),
        },
        CHARGER,
    );
    assert!(f.until(900, falling));
    assert!(f.until(900, |f| f.live().is_some_and(|l| l.act != THROWN)));
    assert!(f.live().unwrap().alive());
    assert_eq!(f.pool.swept, 0, "swept from water it could stand in");
}

#[test]
fn the_same_charge_on_flat_ground_or_over_a_small_step_does_not_fall() {
    // Flat, and over a step of half a metre, and of a step's whole height.
    for top in [Fx::ZERO, Fx::ratio(1, 2), sim::tuning::step_up()] {
        let mut f = Fight::new(Ledge { top, water: None }, CHARGER);
        let mut rushed = false;
        for _ in 0..900 {
            f.step();
            if let Some(l) = f.live() {
                assert_ne!(l.act, THROWN, "fell over a drop of {top:?} m");
                rushed |= l.act == 3 && l.index == RUSH;
            }
        }
        assert!(rushed, "it never charged, top {top:?}");
        assert_eq!(f.pool.swept, 0);
    }
}

#[test]
fn a_fall_is_the_same_after_a_rollback_and_so_is_its_sweeping() {
    let mut f = Fight::new(Ledge::lake(), CHARGER);
    assert!(f.until(900, falling));
    for _ in 0..10 {
        f.step();
    }
    assert!(falling(&f), "mid-air");
    // A snapshot, and the frames after it, twice over.
    let (pool, now, aside, gone) = (f.pool, f.now, f.aside, f.gone);
    let mut first = Vec::new();
    for _ in 0..200 {
        f.step();
        first.push(f.hash());
    }
    f.pool = pool;
    f.now = now;
    f.aside = aside;
    f.gone = gone;
    assert!(falling(&f));
    let mut second = Vec::new();
    for _ in 0..200 {
        f.step();
        second.push(f.hash());
    }
    assert_eq!(first, second);
    // It was swept in them, and the sweeping moves the hash.
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    assert!(first.windows(2).any(|w| w[0] != w[1]));
}
