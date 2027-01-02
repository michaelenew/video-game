//! **A synthetic ledge, and a bred animal charging off it**, as one function
//! of a few numbers (`LedgeCase` -> `run_ledge` -> `LedgeOutcome`), so the
//! Underfall's real lookout can be tried with its own measurements.
//!
//! Shared by `#[path = "support/ledge.rs"] mod ledge;` (see
//! `ledge_fall.rs`, and `docs/context/creatures/knockdown-by-kind.md`).
//! The place is a flat box, its west edge at x = 0, `box_m` long and
//! `width_m` across, its top `drop_m` metres over the floor below, with
//! `water_m` metres of lake over that floor (0: dry). The animal's home is
//! where the map puts its kind, one metre in from the west edge; the fighter
//! stands in the lane and steps aside the frame the Rush begins.

#![allow(dead_code)]

use sim::V3;
use sim::breed::homes;
use sim::breed::place::Place;
use sim::breed::senses::Subject;
use sim::breed::world::{self, Pool, THROWN, Tumble, swept_bit};
use sim::fixed::Fx;
use sim::irons::CartPull;

/// The tall kind that charges with a Rush (2.7 m of it is the point: the size
/// gate is for being struck, not for falling).
pub const CHARGER: usize = 23;
/// The Rush, in its kit.
pub const RUSH: u8 = 5;

/// **Where a kind's Rush is in its kit**, found rather than assumed (kind 23's
/// is [`RUSH`]; kind 29's, the lookout shelf's animal, is another).
pub fn rush_of(kind: usize) -> u8 {
    let (moves, n) = sim::breed::world::moves_of(kind);
    moves[..n]
        .iter()
        .position(|m| m.is_some_and(|m| m.kind == sim::breed::build::MoveKind::Rush))
        .expect("a kind with a Rush") as u8
}

pub fn m(n: i32) -> Fx {
    Fx::from_int(n)
}

#[derive(Clone, Copy, Debug)]
pub struct LedgeCase {
    /// The flat top's length along the lane, metres.
    pub box_m: i32,
    /// Its width across the lane, metres.
    pub width_m: i32,
    /// Height of the top over the water's surface (over the lower floor, if
    /// dry), metres: the top stands `drop_m + water_m` over the floor.
    pub drop_m: i32,
    /// Depth of the water below, metres; 0 for dry.
    pub water_m: f32,
    /// The charging bred kind.
    pub kind: usize,
    /// A fighter who stands in the lane's line and steps aside (`true`), or
    /// one who STANDS there and takes the hit (`false`): the harness then
    /// does what the world's trade does, sets the animal's `struck` bit and
    /// counts the fighter hurt (`Fight::hurt`).
    pub dodge: bool,
    /// The fighter is still by when it lands. False: it leaves the whole
    /// place the frame the animal goes over, so nobody is there to have
    /// beaten it (swept, not credited).
    pub watched: bool,
}

impl LedgeCase {
    /// The original scenario: ten by ten, twelve metres over three of water (the top at fifteen).
    pub fn lake() -> LedgeCase {
        LedgeCase {
            box_m: 10,
            width_m: 10,
            drop_m: 12,
            water_m: 3.0,
            kind: CHARGER,
            dodge: true,
            watched: true,
        }
    }

    /// The top's height over the lower floor.
    pub fn top(&self) -> Fx {
        m(self.drop_m).add(self.depth().unwrap_or(Fx::ZERO))
    }

    pub fn depth(&self) -> Option<Fx> {
        (self.water_m > 0.0).then(|| Fx::ratio((self.water_m * 100.0).round() as i32, 100))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    /// On the floor below (or never fell).
    Dry,
    /// In water it could stand in, and got up.
    Shallow,
    /// Into water too deep: out of the fight.
    Swept,
}

#[derive(Clone, Copy, Debug)]
pub struct LedgeOutcome {
    /// The record was thrown in its Air phase off the edge.
    pub fell: bool,
    /// It began its Rush (whether or not it then fell).
    pub charged: bool,
    pub frames_in_air: u32,
    /// Largest per-frame change of y while airborne, metres.
    pub max_step_m: f32,
    /// It rose at some frame while airborne.
    pub rose: bool,
    pub landed: Landing,
    /// Swept with nobody by: the kind's `Pool::swept` bit.
    pub swept_bit_set: bool,
    /// Swept with a fighter by: the animal is beaten, its slain bit set, as
    /// a kill (but no carcass).
    pub beaten: bool,
    /// The record left the pool (swept or beaten), with no carcass.
    pub record_freed: bool,
    /// Swept unwatched: after the fighter left and came back it woke afresh.
    /// Beaten: it does not wake. Not swept: it lay, rose and stood alive,
    /// not thrown.
    pub woke_again_after_return: bool,
}

/// The ground: a box on a lower floor.
pub struct Ledge {
    pub top: Fx,
    pub water: Option<Fx>,
    pub length: Fx,
    pub half_width: Fx,
}

impl Ledge {
    pub fn of(case: &LedgeCase) -> Ledge {
        Ledge {
            top: case.top(),
            water: case.depth(),
            length: m(case.box_m),
            half_width: Fx::from_int(case.width_m).mul(Fx::ratio(1, 2)),
        }
    }

    fn on(&self, at: V3) -> bool {
        at.x >= Fx::ZERO && at.x <= self.length && at.z.abs() <= self.half_width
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
pub struct Fight {
    pub place: Ledge,
    pub pool: Pool,
    pub origin: V3,
    pub kind: usize,
    pub now: i32,
    /// The fighter stands in the lane, and steps aside as the Rush begins.
    pub dodges: bool,
    pub aside: bool,
    /// The fighter has left the whole place.
    pub gone: bool,
    /// The fighter standing in the lane was hit.
    pub hurt: bool,
    lane_x: Fx,
    side_z: Fx,
}

impl Fight {
    pub fn new(case: &LedgeCase) -> Fight {
        let (hx, hz) = homes::home(case.kind);
        let mut pool = Pool::NONE;
        pool.on = true;
        Fight {
            origin: V3::new(m(hx - 1), Fx::ZERO, m(hz)),
            place: Ledge::of(case),
            pool,
            kind: case.kind,
            now: 0,
            dodges: case.dodge,
            aside: false,
            gone: false,
            hurt: false,
            // Six metres along a ten metre top; on a longer one, four short
            // of the lip, so the Rush is aimed to run the whole way.
            lane_x: m((case.box_m * 6 / 10).max(case.box_m - 4)),
            side_z: m((case.width_m / 2 - 1).max(0)),
        }
    }

    pub fn fighter(&self) -> Subject {
        let top = self.place.top;
        let at = if self.gone {
            V3::new(m(500), top, m(500))
        } else if self.aside {
            V3::new(self.lane_x, top, self.side_z)
        } else {
            V3::new(self.lane_x, top, Fx::ZERO)
        };
        Subject::standing(at, V3::ZERO)
    }

    pub fn step(&mut self) {
        let f = self.fighter();
        let seen = |_: V3, _: Fx| false;
        let stepped = self.pool.step(
            self.now,
            &[f],
            &self.place,
            self.origin,
            self.kind..self.kind + 1,
            &seen,
            &CartPull::default(),
        );
        self.now += 1;
        // The world's trade, for a fighter who stood: a blow that reaches
        // them lands once and is written in the animal's own record.
        if !self.dodges && !self.gone {
            for blow in stepped.blows.iter().flatten() {
                let at = self.fighter().at;
                let slot = blow.slot;
                if self.pool.live[slot].struck & 1 == 0
                    && blow
                        .hit
                        .iter()
                        .any(|s| world::reaches(s, at, m(2), Fx::ratio(1, 2)))
                {
                    self.pool.live[slot].struck |= 1;
                    self.hurt = true;
                }
            }
        }
        // The fighter steps out of the lane the frame the Rush starts.
        if self.dodges
            && let Some(s) = self.pool.slot_of(self.kind)
        {
            let l = self.pool.live[s];
            if l.act == 3 && l.index == rush_of(self.kind) {
                self.aside = true;
            }
        }
    }

    pub fn live(&self) -> Option<world::Live> {
        self.pool.slot_of(self.kind).map(|s| self.pool.live[s])
    }

    /// Step until `done`, at most `most` frames: whether it did.
    pub fn until(&mut self, most: i32, mut done: impl FnMut(&Fight) -> bool) -> bool {
        for _ in 0..most {
            self.step();
            if done(self) {
                return true;
            }
        }
        false
    }

    /// A number of the whole pool as the snapshot hashes it.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        self.pool.fold(|w| {
            h = (h ^ w).wrapping_mul(0x0100_0000_01b3).rotate_left(23);
        });
        h
    }
}

pub fn falling(f: &Fight) -> bool {
    f.live().is_some_and(|l| l.act == THROWN)
}

/// Run the charge for up to 900 frames; if it goes over, follow the fall
/// through landing (or the sweep) and what comes after.
pub fn run_ledge(case: &LedgeCase) -> LedgeOutcome {
    let mut f = Fight::new(case);
    let mut out = LedgeOutcome {
        fell: false,
        charged: false,
        frames_in_air: 0,
        max_step_m: 0.0,
        rose: false,
        landed: Landing::Dry,
        swept_bit_set: false,
        beaten: false,
        record_freed: false,
        woke_again_after_return: false,
    };
    for _ in 0..900 {
        f.step();
        if let Some(l) = f.live() {
            out.charged |= l.act == 3 && l.index == rush_of(case.kind);
            if l.act == THROWN {
                out.fell = true;
                // Nobody by when it lands: the fighter has gone.
                f.gone = !case.watched;
                break;
            }
        }
    }
    if !out.fell {
        return out;
    }
    let mut y = f.live().unwrap().pos().y;
    let mut most = Fx::ZERO;
    for _ in 0..300 {
        f.step();
        let Some(l) = f.live() else {
            out.record_freed = true;
            break;
        };
        if !matches!(l.tumble(), Some(Tumble::Air(_))) {
            break;
        }
        let dy = y.sub(l.pos().y);
        out.rose |= dy < Fx::ZERO;
        most = most.max(dy);
        y = l.pos().y;
        out.frames_in_air += 1;
    }
    out.max_step_m = most.raw() as f32 / 65536.0;
    out.swept_bit_set = f.pool.swept == swept_bit(case.kind);
    out.beaten = f.pool.is_slain(case.kind);
    if out.record_freed {
        out.landed = Landing::Swept;
        // Swept: it stays out while the fighter stays; the fighter leaves
        // and comes back, and it is at home afresh. Beaten: it is dead,
        // and stays so.
        f.gone = true;
        f.step();
        f.gone = false;
        f.aside = false;
        out.woke_again_after_return = f.until(5, |f| f.live().is_some())
            && f.live().is_some_and(|l| l.alive())
            && f.pool.swept == 0;
    } else {
        out.landed = if case.water_m > 0.0 {
            Landing::Shallow
        } else {
            Landing::Dry
        };
        out.woke_again_after_return = f.until(900, |f| f.live().is_some_and(|l| l.act != THROWN))
            && f.live().is_some_and(|l| l.alive());
    }
    out
}
