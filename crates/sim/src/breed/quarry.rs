//! **The quarry's tail** (`docs/world/creatures/quarry/design.md`, step 1): the
//! last forty metres of one long burrower, up out of the ground and fighting.
//!
//! It is a body of the generator's ([`GENOME`]: limbless, plated, a burrower)
//! that lies along a curve instead of a straight chain, with its hide as
//! fourteen **plates** that crack, are opened and come off.
//!
//! **It is one of the pool's four records** ([`super::world::Live`]), and no byte
//! of the snapshot beyond it: a tail has no eyes to remember a glance with, so
//! what it is doing and how its plates are lie where an animal keeps those
//! ([`Tail::of`], [`Tail::keep`]). Everything that meets a creature of the pool
//! -- a swing, a shot, a stone, the hit's flash -- meets this one.
//!
//! **Where it is, is a function**: the move, its frame, where it was aimed and
//! what it was doing before give four points, and the points a curve
//! ([`points`]). What is drawn, what is struck and what strikes are all read
//! off that.

use super::strike::{Hit, Sphere};
use super::world::{Live, MAX_BALLS, PartBox};
use super::*;
use crate::beast::MAX_PARTS;
use crate::fixed::{cos_turns, sin_turns};
use crate::heave;
use crate::math::{V3, atan2_turns, smoothstep, wide_flat_dist, wide_len};
use crate::tuning as t;

/// Its row: past every animal's of the table, which it is not one of.
pub const QUARRY: usize = super::world::ALL;

/// What it is made of.
pub const GENOME: Genome = Genome {
    stance: Stance::Limbless,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: super::Tail::Level,
    },
    limbs: [None; STATIONS],
    minors: Minors {
        jaw: Jaw::Maw,
        crown: Crown::None,
        tail_tip: TailTip::Blade,
        hide: Hide::Plates,
        back: Back::Ridge,
    },
    sliders: Sliders {
        size: Fx::ONE,
        mass: fx(7, 10),
        pitch: Fx::ZERO,
        speed: fx(3, 5),
        reaction: fx(2, 5),
        aggression: fx(1, 4),
        tempo: fx(3, 10),
        guard: fx(3, 10),
    },
    form: Form {
        burrow: Burrow::Always,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
};

/// Is this record the quarry's?
pub fn is(l: &Live) -> bool {
    l.kind as usize == QUARRY
}

/// How many pieces the tail is, and so how many plates.
pub const PLATES: usize = 14;

/// What it is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Doing {
    /// Under the ground, on its way to somebody.
    Under = 0,
    /// Breaking out: the ground works, then it is up.
    Burst = 1,
    /// Up, over whoever is there, choosing.
    Loom = 2,
    /// Reared, brought down along its aim, and lying there.
    Slam = 3,
    /// Swung low from one side to the other.
    Sweep = 4,
    /// Something has it fast to the ground.
    Held = 5,
    /// Going under.
    Dive = 6,
    /// Dead, and down.
    Dead = 7,
}

impl Doing {
    fn of(n: u8) -> Doing {
        match n {
            1 => Doing::Burst,
            2 => Doing::Loom,
            3 => Doing::Slam,
            4 => Doing::Sweep,
            5 => Doing::Held,
            6 => Doing::Dive,
            7 => Doing::Dead,
            _ => Doing::Under,
        }
    }
}

/// How a plate is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plate {
    Whole,
    Cracked,
    /// The socket under it shows.
    Off,
}

/// One thing it was doing: the move, how far into it, and its aim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Stage {
    doing: Doing,
    frame: i32,
    /// Which way, turns, and how far, metres.
    aim: Fx,
    far: Fx,
}

/// **The tail as it is worked with**: the record, unpacked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tail {
    now: Stage,
    was: Stage,
    /// How much of each plate is left, 255 whole; and how far it is open.
    plate: [u8; PLATES],
    open: [u8; PLATES],
    /// Frames it is still held, and until it can be held again.
    hold: u16,
    again: u16,
    /// How spent it is, frames of rest it owes.
    spent: u16,
    /// The move before this one, so it is not a third time the same.
    twice: bool,
    /// The seat it is after, and how many blows running it has chosen them.
    after: u8,
    times: u8,
    rng: u32,
    /// The line it goes along, and how far.
    way: Way,
}

fn low(v: i16) -> [u8; 2] {
    v.to_le_bytes()
}

impl Tail {
    pub fn of(l: &Live) -> Tail {
        let s = &l.brain.seen;
        let mut bytes = [0u8; 2 * PLATES];
        for (n, g) in s[..2].iter().enumerate() {
            let words = [
                low(g.x),
                low(g.y),
                low(g.z),
                low(g.vx),
                low(g.vz),
                g.frame.to_le_bytes(),
                g.size.to_le_bytes(),
            ];
            for (k, w) in words.iter().enumerate() {
                bytes[n * PLATES + 2 * k] = w[0];
                bytes[n * PLATES + 2 * k + 1] = w[1];
            }
        }
        let mut plate = [0; PLATES];
        let mut open = [0; PLATES];
        plate.copy_from_slice(&bytes[..PLATES]);
        open.copy_from_slice(&bytes[PLATES..]);
        Tail {
            now: Stage {
                doing: Doing::of(l.brain.last),
                frame: l.act_a as i32,
                aim: Fx::from_raw(l.act_b as i32),
                far: Fx::from_raw(l.dist),
            },
            was: Stage {
                doing: Doing::of(l.index),
                frame: l.share as i32,
                aim: Fx::from_raw(l.wall as i16 as i32),
                far: Fx::from_raw((l.roll[0] as i32) << 8),
            },
            plate,
            open,
            hold: s[2].frame,
            again: s[2].size,
            spent: s[2].x as u16,
            twice: s[2].flags != 0,
            after: s[2].y as u8,
            times: s[2].z as u8,
            rng: l.brain.rng[0],
            way: Way::of(l.brain.rng[1]),
        }
    }

    pub fn keep(&self, l: &mut Live) {
        let mut bytes = [0u8; 2 * PLATES];
        bytes[..PLATES].copy_from_slice(&self.plate);
        bytes[PLATES..].copy_from_slice(&self.open);
        let word = |k: usize| [bytes[2 * k], bytes[2 * k + 1]];
        for (n, g) in l.brain.seen[..2].iter_mut().enumerate() {
            let at = n * PLATES / 2;
            g.x = i16::from_le_bytes(word(at));
            g.y = i16::from_le_bytes(word(at + 1));
            g.z = i16::from_le_bytes(word(at + 2));
            g.vx = i16::from_le_bytes(word(at + 3));
            g.vz = i16::from_le_bytes(word(at + 4));
            g.frame = u16::from_le_bytes(word(at + 5));
            g.size = u16::from_le_bytes(word(at + 6));
        }
        let s = &mut l.brain.seen[2];
        s.frame = self.hold;
        s.size = self.again;
        s.x = self.spent as i16;
        s.flags = self.twice as u8;
        s.y = self.after as i16;
        s.z = self.times as i16;
        l.brain.last = self.now.doing as u8;
        l.act_a = self.now.frame.min(i16::MAX as i32) as i16;
        l.act_b = turn16(self.now.aim);
        l.dist = self.now.far.raw();
        l.index = self.was.doing as u8;
        l.share = self.was.frame.clamp(0, u16::MAX as i32) as u16;
        l.wall = turn16(self.was.aim) as u16;
        l.roll[0] = (self.was.far.raw() >> 8).clamp(0, i16::MAX as i32) as i16;
        l.brain.rng[0] = self.rng;
        l.brain.rng[1] = self.way.word();
        l.facing = l.act_b;
    }

    pub fn doing(&self) -> Doing {
        self.now.doing
    }

    pub fn frame(&self) -> i32 {
        self.now.frame
    }

    /// The seat it is after.
    pub fn after(&self) -> usize {
        self.after as usize
    }

    /// **Who the next blow is for**: anybody it can reach, by its own dice,
    /// and nobody three times running while there is somebody else. The
    /// nearest of a crew would otherwise be the only one it ever fought.
    fn choose(&mut self, root: V3, fighters: &[(u8, V3)]) {
        let reach = t::quarry_reach().add(PAST);
        let may = |&(seat, at): &(u8, V3), after: u8, times: u8| {
            wide_flat_dist(root, at) <= reach && (seat != after || times < 2)
        };
        let (after, times) = (self.after, self.times);
        let among = fighters.iter().filter(|f| may(f, after, times)).count();
        // No dice for one: there is nothing to choose.
        let pick = if among > 1 {
            self.roll(among as u32)
        } else {
            0
        };
        let chosen = fighters
            .iter()
            .filter(|f| may(f, after, times))
            .nth(pick as usize)
            .map(|f| f.0);
        if let Some(seat) = chosen {
            self.times = if seat == after {
                times.saturating_add(1)
            } else {
                1
            };
            self.after = seat;
        }
    }

    /// Turn to something else, from the pose it is in.
    fn turn_to(&mut self, doing: Doing) {
        // Cut short having hardly left the one before, it is still nearer that
        // one's pose than its own.
        if self.now.frame >= BLENDS / 2 {
            self.was = self.now;
        }
        self.now = Stage {
            doing,
            frame: 0,
            ..self.now
        };
    }

    pub fn plate(&self, n: usize) -> Plate {
        match self.plate[n] {
            0 => Plate::Off,
            1..=127 => Plate::Cracked,
            _ => Plate::Whole,
        }
    }

    /// How far plate `n` stands open, nought to one.
    pub fn open(&self, n: usize) -> Fx {
        Fx::ratio(self.open[n] as i32, 255)
    }

    /// Is any of it lying where it can be got at?
    pub fn down(&self) -> bool {
        match self.now.doing {
            Doing::Held | Doing::Dead => true,
            Doing::Slam => {
                let at = self.now.frame - t::quarry_rear() - STRIKES;
                (0..t::quarry_down()).contains(&at)
            }
            _ => false,
        }
    }

    /// **May it be held?** Only while it is down, and not again too soon.
    pub fn may_be_held(&self) -> bool {
        self.now.doing != Doing::Dead
            && self.now.doing != Doing::Held
            && self.down()
            && self.again == 0
    }

    /// Hold it: whether it is.
    pub fn hold(&mut self) -> bool {
        if !self.may_be_held() {
            return false;
        }
        self.turn_to(Doing::Held);
        self.hold = t::quarry_hold().clamp(0, u16::MAX as i32) as u16;
        true
    }

    /// Let it go, if it is held.
    pub fn free(&mut self) {
        if self.now.doing == Doing::Held {
            self.hold = 0;
        }
    }

    /// Take plate `n` off: the developer's hook, and a test's.
    pub fn strip(&mut self, n: usize) {
        self.plate[n] = 0;
    }

    /// Crack plate `n`, if it is whole: the developer's hook.
    pub fn crack(&mut self, n: usize) {
        if self.plate(n) == Plate::Whole {
            self.plate[n] = 100;
        }
    }

    /// Force a cracked plate open by `share` of the way. Whether it gave.
    pub fn open_plate(&mut self, n: usize, share: Fx) -> bool {
        if self.plate(n) != Plate::Cracked {
            return false;
        }
        let more = share.mul(Fx::from_int(255)).to_int().clamp(0, 255) as u8;
        self.open[n] = self.open[n].saturating_add(more);
        true
    }

    fn roll(&mut self, of: u32) -> u32 {
        // A step of a linear generator; its high bits are the good ones.
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng >> 16) % of
    }
}

fn turn16(v: Fx) -> i16 {
    v.raw() as i16
}

// ---------------------------------------------------------------------------
// Where it is
// ---------------------------------------------------------------------------

/// Frames from reared to down: a blow is quick, its warning is not.
pub const STRIKES: i32 = 13;
/// Frames of the swing, and of coming up after a blow.
pub const SWINGS: i32 = 38;
const RISES: i32 = 40;
/// Frames the ground works before it breaks out is a knob; frames it is
/// breaking out, and going under.
const BREAKS: i32 = 24;
const DIVES: i32 = 50;
/// Frames in which it leaves the pose it was in for the next move's.
const BLENDS: i32 = 14;

/// Four points of a curve off the root: ahead, up and to the side, metres.
type Pose = [V3; 4];

const fn at(x: i32, y: i32, z: i32) -> V3 {
    V3::new(fx(x, 10), fx(y, 10), fx(z, 10))
}

const BURIED: Pose = [
    at(0, -70, 0),
    at(-30, -90, 0),
    at(-60, -110, 0),
    at(-90, -130, 0),
];
/// **Up, and coiled**: leant back and bent to one side, its end brought round
/// the other way and hanging over whoever it is after. A post seen end-on is a
/// stick; this shows its curve from where he stands. `far` is how far off it
/// takes him to be, and `f` the frame of standing there, over which the coil
/// tightens and slackens. It never goes across: on the way it would be the
/// straight post again, and it did, in the film.
fn looms(far: Fx, f: i32) -> Pose {
    let bend = fx(9, 10).add(cos_turns(Fx::ratio(f % COILS, COILS)).mul(fx(1, 10)));
    let bob = sin_turns(Fx::ratio(f % 97, 97));
    // Short of him, so its end is in front of his eyes and not over his head.
    let out = far.mul(fx(13, 20)).max(fx(12, 1)).min(fx(20, 1));
    [
        ROOT,
        V3::new(fx(-4, 1), fx(13, 1), bend.mul(fx(10, 1))),
        V3::new(out.mul(fx(7, 20)), fx(17, 1), bend.mul(fx(15, 2))),
        V3::new(out, fx(17, 2).add(bob), bend.mul(fx(-7, 2))),
    ]
}
/// Where every pose of it that stands starts from: under the floor.
const ROOT: V3 = at(0, -40, 0);
/// Frames it takes to tighten and slacken.
const COILS: i32 = 90;
/// How fast its end draws in and out after him while it stands there, metres
/// a frame: it does not leap to somebody else.
const FOLLOWS: Fx = fx(1, 10);
const REARS: Pose = [
    at(0, -40, 0),
    at(-90, 150, 0),
    at(-60, 280, 0),
    at(70, 270, 0),
];
/// Down by the root and along at a man's middle: somebody standing anywhere
/// from nine metres out is struck, and past the middle a jump clears it.
const LOW: Pose = [at(0, -40, 0), at(40, 80, 0), at(180, 8, 0), at(330, 13, 0)];
const LIES: Pose = [
    at(0, -40, 0),
    at(80, 34, 10),
    at(200, 9, 40),
    at(330, 7, -20),
];

/// Brought down `far` metres ahead: **steeply by the root, and lying along the
/// ground for its outer half**, so there is a length of it to work on and not
/// a tip. It cannot be laid shorter than it is long: somebody nearer than
/// [`LAID`] is under the middle of it and not its end.
fn downed(far: Fx) -> Pose {
    let out = far.max(LAID);
    // Short of its whole reach it arches higher, so there is as much of it
    // either way.
    let over = fx(31, 1).sub(out).max(Fx::ZERO);
    [
        ROOT,
        V3::new(
            out.mul(fx(1, 20)),
            fx(10, 1).add(over.mul(fx(3, 10))),
            Fx::ZERO,
        ),
        // Under the floor, so the curve comes down to it early and stays.
        V3::new(out.mul(fx(3, 10)), fx(-2, 1), Fx::ZERO),
        V3::new(out, fx(9, 10), Fx::ZERO),
    ]
}

/// The shortest it lays itself, metres.
const LAID: Fx = fx(24, 1);

fn mixed(a: &Pose, b: &Pose, k: Fx) -> Pose {
    std::array::from_fn(|i| a[i].add(b[i].sub(a[i]).scale(k)))
}

/// A pose turned about its root by `by` turns.
fn swung(p: &Pose, by: Fx) -> Pose {
    let (s, c) = (sin_turns(by), cos_turns(by));
    p.map(|v| V3::new(v.x.mul(c).sub(v.z.mul(s)), v.y, v.x.mul(s).add(v.z.mul(c))))
}

/// How far to the side a sweep is drawn back, turns.
const DRAWN: Fx = fx(7, 25);

/// The pose of a stage, off the root, ahead along its aim.
fn pose(s: &Stage) -> Pose {
    let f = s.frame;
    let to = |from: i32, over: i32| smoothstep(Fx::ratio((f - from).clamp(0, over), over.max(1)));
    let sway = |every: i32, by: Fx| sin_turns(Fx::ratio(f % every, every)).mul(by);
    match s.doing {
        Doing::Under => BURIED,
        Doing::Burst => mixed(&BURIED, &looms(s.far, 0), to(t::quarry_warns(), BREAKS)),
        Doing::Dive => mixed(&looms(s.far, 0), &BURIED, to(0, DIVES)),
        Doing::Loom => looms(s.far, f),
        Doing::Slam => {
            let rear = t::quarry_rear();
            let down = downed(s.far);
            if f < rear {
                // Up in the first half, and hanging there.
                mixed(&looms(s.far, 0), &REARS, to(0, rear * 2 / 3))
            } else if f < rear + STRIKES {
                // Faster and faster.
                let k = Fx::ratio(f - rear, STRIKES);
                mixed(&REARS, &down, k.mul(k))
            } else {
                mixed(
                    &down,
                    &looms(s.far, 0),
                    to(rear + STRIKES + t::quarry_down(), RISES),
                )
            }
        }
        Doing::Sweep => {
            let cock = t::quarry_cocks();
            if f < cock {
                mixed(&looms(s.far, 0), &swung(&LOW, DRAWN), to(0, cock * 2 / 3))
            } else {
                let turn = DRAWN.sub(DRAWN.add(DRAWN).mul(to(cock, SWINGS)));
                mixed(
                    &swung(&LOW, turn),
                    &looms(s.far, 0),
                    to(cock + SWINGS, RISES),
                )
            }
        }
        Doing::Held => {
            // It bucks: the middle heaves, the end stays where it is pinned.
            let mut p = downed(s.far);
            let heave = |every: i32| sin_turns(Fx::ratio(f % every, every)).abs();
            p[1].y = p[1].y.add(heave(46).mul(fx(5, 2)));
            p[2].y = p[2].y.add(heave(34).mul(fx(3, 2)));
            p[2].z = sway(58, fx(3, 2));
            p
        }
        Doing::Dead => LIES,
    }
}

/// **The four points of its curve this frame**, off the root, in the world's
/// axes: the pose of what it is doing, come out of the one it was in.
fn points(tail: &Tail) -> Pose {
    let now = swung(&pose(&tail.now), tail.now.aim);
    // A fall is slower than a change of mind.
    let over = if tail.now.doing == Doing::Dead {
        DIVES
    } else {
        BLENDS
    };
    if tail.now.frame >= over {
        return now;
    }
    let was = swung(&pose(&tail.was), tail.was.aim);
    mixed(&was, &now, smoothstep(Fx::ratio(tail.now.frame, over)))
}

/// The curve at `u` of its length.
fn along(p: &Pose, u: Fx) -> V3 {
    let v = Fx::ONE.sub(u);
    let three = Fx::from_int(3);
    let w = [
        v.mul(v).mul(v),
        three.mul(v).mul(v).mul(u),
        three.mul(v).mul(u).mul(u),
        u.mul(u).mul(u),
    ];
    let mut out = V3::ZERO;
    for (k, at) in w.iter().zip(p) {
        out = out.add(at.scale(*k));
    }
    out
}

/// Half its thickness at `u`: a cart's width at the root, a man's at the tip.
pub fn girth(u: Fx) -> Fx {
    t::quarry_thick().sub(t::quarry_tapers().mul(u).mul(u))
}

/// One piece of it: its middle, which way it runs, its back, and its sizes.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub at: V3,
    pub along: V3,
    pub up: V3,
    pub long: Fx,
    pub girth: Fx,
}

/// **The pieces it is this frame**, root first, in the world.
pub fn pieces(l: &Live) -> [Piece; PLATES] {
    let tail = Tail::of(l);
    let p = points(&tail);
    let root = l.pos();
    let mut from = along(&p, Fx::ZERO);
    std::array::from_fn(|i| {
        let to = along(&p, Fx::ratio(i as i32 + 1, PLATES as i32));
        let way = to.sub(from);
        let long = wide_len(way);
        let ahead = way.scale(Fx::ONE.div(long.max(fx(1, 10))));
        let middle = from.add(to).scale(fx(1, 2));
        from = to;
        // Its back is the outside of the bend: up where it lies, and behind
        // where it stands.
        let aim = tail.now.aim;
        let side = V3::new(sin_turns(aim).neg(), Fx::ZERO, cos_turns(aim));
        let up = side.cross(ahead).normalized();
        let up = if up == V3::ZERO {
            V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)
        } else {
            up
        };
        let u = Fx::ratio(2 * i as i32 + 1, 2 * PLATES as i32);
        Piece {
            at: root.add(middle),
            along: ahead,
            up: if long > Fx::ZERO { up } else { V3::ZERO },
            long: long.mul(fx(1, 2)),
            girth: girth(u),
        }
    })
}

/// How many boxes it is drawn as, always the same number.
pub const BOXES: usize = PLATES * 3 + 4;
const _: () = assert!(BOXES <= MAX_PARTS);

/// Half a plate's thickness and how far out its middle stands, of the girth.
const PLATE_THICK: Fx = fx(7, 25);
const PLATE_OUT: Fx = fx(49, 50);

/// **The plate down one flank of a piece**, `s` the side, one or less one. The
/// picture draws one on every piece; the boxes have room for the thick half.
pub fn flank(p: &Piece, s: Fx) -> PartBox {
    let side = p.along.cross(p.up);
    // Seven tenths of the way round from the back.
    let (c, k) = (fx(17, 50), fx(47, 50).mul(s));
    let out = p.up.scale(c).add(side.scale(k));
    PartBox {
        centre: p.at.add(out.scale(p.girth.mul(PLATE_OUT))),
        axes: [p.along, p.along.cross(out), out],
        half: V3::new(
            p.long.mul(fx(23, 25)),
            p.girth.mul(fx(11, 20)),
            p.girth.mul(PLATE_THICK),
        ),
        name: "shell",
    }
}

/// **It as boxes**, for the picture: a core and a back plate a piece, plates down
/// both flanks of the thick half, and four spines. A plate that is off is a
/// box of nothing, so the count never changes.
pub fn boxes(l: &Live, out: &mut [PartBox; MAX_PARTS]) -> usize {
    let tail = Tail::of(l);
    let pieces = pieces(l);
    let mut n = 0;
    let mut put = |centre: V3, axes: [V3; 3], half: V3, name: &'static str| {
        out[n] = PartBox {
            centre,
            axes,
            half,
            name,
        };
        n += 1;
    };
    for p in &pieces {
        let side = p.along.cross(p.up);
        let g = p.girth.mul(fx(43, 50));
        put(
            p.at,
            [p.along, side, p.up],
            V3::new(p.long.mul(fx(27, 25)), g, g),
            "tail",
        );
    }
    for (i, p) in pieces.iter().enumerate() {
        let side = p.along.cross(p.up);
        // It stands off as it is opened.
        let off = p
            .girth
            .mul(PLATE_OUT)
            .add(tail.open(i).mul(p.girth).mul(fx(1, 2)));
        let gone = tail.plate(i) == Plate::Off;
        let size = V3::new(
            p.long.mul(fx(23, 25)),
            p.girth.mul(fx(31, 50)),
            p.girth.mul(PLATE_THICK),
        );
        put(
            p.at.add(p.up.scale(off)),
            [p.along, side, p.up],
            if gone { V3::ZERO } else { size },
            "shell",
        );
    }
    for p in &pieces[..PLATES / 2] {
        for s in [Fx::ONE.neg(), Fx::ONE] {
            let b = flank(p, s);
            put(b.centre, b.axes, b.half, b.name);
        }
    }
    for i in [1, 4, 7, 10] {
        let p = &pieces[i];
        let gone = tail.plate(i) == Plate::Off;
        let half = V3::new(
            p.long.mul(fx(3, 10)),
            p.girth.mul(fx(3, 25)),
            p.girth.mul(fx(2, 5)),
        );
        put(
            p.at.add(p.up.scale(p.girth.mul(fx(29, 20)))),
            [p.along, p.along.cross(p.up), p.up],
            if gone { V3::ZERO } else { half },
            "ridge",
        );
    }
    n
}

/// **It as balls**, for a blow to be tested against: two a piece, and none of
/// what is under the ground.
pub fn balls(l: &Live, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
    let mut n = 0;
    for p in &pieces(l) {
        for s in [fx(-1, 2), fx(1, 2)] {
            let c = p.at.add(p.along.scale(p.long.mul(s)));
            if c.y.add(p.girth) > l.pos().y {
                out[n] = (c, p.girth);
                n += 1;
            }
        }
    }
    n
}

/// A ball round its root that holds it in any pose.
pub fn bound() -> Fx {
    fx(48, 1)
}

/// The piece nearest a point: whose plate a blow that met it there is on.
pub fn piece_at(l: &Live, point: V3) -> usize {
    let mut best = (0, Fx::MAX);
    for (i, p) in pieces(l).iter().enumerate() {
        let d = wide_len(p.at.sub(point)).sub(p.girth);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// **The nearest plate that is down and not off**, from somewhere: what a crew
/// works on. `None` while it is up.
pub fn workable(l: &Live, from: V3) -> Option<usize> {
    let tail = Tail::of(l);
    if !tail.down() {
        return None;
    }
    pieces(l)
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            tail.plate(*i) != Plate::Off && p.at.y.sub(p.girth).sub(l.pos().y) < fx(4, 1)
        })
        .min_by_key(|(_, p)| wide_len(p.at.sub(from)).raw())
        .map(|(i, _)| i)
}

/// **The outer face of plate `n`** and which way it faces: where a blade
/// goes into it. With the plate off, the hide under it.
pub fn plate_face(l: &Live, n: usize) -> (V3, V3) {
    let tail = Tail::of(l);
    let p = pieces(l)[n.min(PLATES - 1)];
    let out = if tail.plate(n.min(PLATES - 1)) == Plate::Off {
        p.girth.mul(fx(43, 50))
    } else {
        p.girth
            .mul(PLATE_OUT)
            .add(tail.open(n.min(PLATES - 1)).mul(p.girth).mul(fx(1, 2)))
            .add(p.girth.mul(PLATE_THICK))
    };
    (p.at.add(p.up.scale(out)), p.up)
}

/// **The socket under plate `n`**, once it is off: where an iron holds.
pub fn socket(l: &Live, n: usize) -> Option<V3> {
    if Tail::of(l).plate(n) != Plate::Off {
        return None;
    }
    let p = pieces(l)[n];
    Some(p.at.add(p.up.scale(p.girth.mul(fx(3, 5)))))
}

// ---------------------------------------------------------------------------
// What it does
// ---------------------------------------------------------------------------

/// A fresh one, under the ground at `root`.
pub fn born(root: V3, seed: u32) -> Live {
    let mut l = Live {
        x: root.x.raw(),
        y: root.y.raw(),
        z: root.z.raw(),
        kind: QUARRY as u8,
        health: t::quarry_health().clamp(1, i16::MAX as i32) as i16,
        ..Live::EMPTY
    };
    let under = Stage {
        doing: Doing::Under,
        frame: 0,
        aim: Fx::ZERO,
        far: fx(20, 1),
    };
    Tail {
        now: under,
        was: under,
        plate: [255; PLATES],
        open: [0; PLATES],
        hold: 0,
        again: 0,
        spent: 0,
        twice: false,
        after: 0,
        times: 0,
        way: Way::NONE,
        rng: seed.wrapping_mul(2_654_435_769) | 1,
    }
    .keep(&mut l);
    l
}

/// How far past where it can lay itself somebody is still worth staying for,
/// metres.
const PAST: Fx = fx(8, 1);

/// The nearest it lays itself down from its root, and the furthest, metres.
const NEAREST: Fx = fx(13, 1);

fn aimed(root: V3, him: V3) -> (Fx, Fx) {
    let d = him.sub(root);
    let far = wide_flat_dist(root, him);
    (
        atan2_turns(d.z, d.x),
        far.max(NEAREST).min(t::quarry_reach()),
    )
}

/// **Where a tail on a line is**: which one, one more than its index and
/// nought for none, and how far along it. A word of the record: five bits and
/// twenty-seven, 1/1024 m.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Way {
    line: u8,
    far: Fx,
}

impl Way {
    const NONE: Way = Way {
        line: 0,
        far: Fx::ZERO,
    };

    fn of(word: u32) -> Way {
        Way {
            line: (word >> 27) as u8,
            far: Fx::from_raw(((word & 0x7FF_FFFF) << 6) as i32),
        }
    }

    fn word(self) -> u32 {
        (self.line as u32) << 27 | (self.far.raw().max(0) as u32 >> 6) & 0x7FF_FFFF
    }

    /// A frame further on at `pace` metres a second, or at the end.
    fn on(self, pace: Fx) -> Way {
        let far = self.far.add(pace.mul(crate::DT));
        Way {
            far: far.min(heave::length(self.line)),
            ..self
        }
    }

    /// Is it on a line, and at the end of it?
    fn done(self) -> bool {
        self.line != 0 && self.far.add(fx(1, 100)) >= heave::length(self.line)
    }
}

/// The most it goes at on a line with people over it, whatever the knob says:
/// the pace the ground was made to lift them at.
const UNDER_PEOPLE: Fx = fx(11, 1);

/// Its root where `way` says.
fn put(l: &mut Live, way: Way, origin: V3, floor: &impl Fn(V3) -> Fx) {
    let to = heave::along(way.line, way.far).0.sub(origin);
    (l.x, l.z) = (to.x.raw(), to.z.raw());
    l.y = floor(V3::new(to.x, l.pos().y, to.z)).raw();
}

/// **Is it through the ground**, this frame or since it last was under? What
/// opens the hole it stands in (`crate::heave::Heave::open`).
pub fn breaks_out(l: &Live) -> bool {
    let tail = Tail::of(l);
    match tail.doing() {
        Doing::Under => false,
        Doing::Burst => tail.frame() >= t::quarry_warns(),
        _ => l.alive(),
    }
}

/// **Which line it goes along and how far its root has come**, metres, if it
/// goes along one: what the ground breaks by ([`crate::heave`]).
pub fn on_the_line(l: &Live) -> Option<(u8, Fx)> {
    let way = Way::of(l.brain.rng[1]);
    (is(l) && way.line != 0).then_some((way.line, way.far))
}

/// **A fresh one under a line** ([`crate::heave::Heave::line`]), `far` metres
/// along it, at the height `floor` gives.
pub fn born_on(line: u8, far: Fx, seed: u32, origin: V3, floor: impl Fn(V3) -> Fx) -> Live {
    let mut l = born(V3::ZERO, seed);
    let mut tail = Tail::of(&l);
    tail.way = Way {
        line,
        far: far.max(Fx::ZERO).min(heave::length(line)),
    };
    tail.keep(&mut l);
    let way = Way::of(l.brain.rng[1]);
    put(&mut l, way, origin, &floor);
    l
}

/// **A frame of it**: go on with what it is doing, or choose. `fighters` are
/// where the living ones stand; `floor` is the ground's height. What it has
/// out, and what that does.
///
/// `origin` is where this place is on the map, which its line is laid on.
pub fn step(
    l: &mut Live,
    fighters: &[(u8, V3)],
    origin: V3,
    floor: impl Fn(V3) -> Fx,
) -> Option<(Hit, i32)> {
    let mut tail = Tail::of(l);
    l.age = l.age.wrapping_add(1);
    let root = l.pos();
    // Who it is after, or with them gone, whoever is nearest.
    let him = fighters
        .iter()
        .find(|f| f.0 == tail.after)
        .or_else(|| {
            fighters
                .iter()
                .min_by_key(|f| wide_flat_dist(root, f.1).raw())
        })
        .copied();
    if let Some((seat, _)) = him
        && seat != tail.after
    {
        (tail.after, tail.times) = (seat, 0);
    }
    let him = him.map(|f| f.1);
    tail.now.frame += 1;
    tail.again = tail.again.saturating_sub(1);
    tail.spent = tail.spent.saturating_sub(1);
    // An opened plate closes, unless something keeps at it.
    let shuts = (255 / t::quarry_shuts().max(1)).max(1) as u8;
    for o in tail.open.iter_mut() {
        *o = o.saturating_sub(shuts);
    }
    let f = tail.now.frame;
    match tail.now.doing {
        Doing::Under => {
            // On a line it goes where that goes, so it is whoever it comes to.
            let nearest = || {
                fighters
                    .iter()
                    .min_by_key(|f| wide_flat_dist(root, f.1).raw())
            };
            let on_a_line = tail.way.line != 0;
            let him = match nearest().filter(|_| on_a_line) {
                Some(&(seat, at)) => {
                    tail.after = seat;
                    Some(at)
                }
                None => him,
            };
            if let Some(him) = him {
                let (aim, _) = aimed(root, him);
                let far = wide_flat_dist(root, him);
                (tail.now.aim, tail.now.far) = (aim, far);
                // On a line, under him and past, so that he stands on the ground
                // it has broken: up once he is far enough behind.
                let ends = tail.way.far >= heave::length(tail.way.line.max(1));
                let past = on_a_line && {
                    let way = heave::along(tail.way.line, tail.way.far).1;
                    let to = him.sub(root);
                    to.x.mul(way.x).add(to.z.mul(way.z)) < Fx::ZERO && far >= t::quarry_passes()
                };
                let short = on_a_line && !past && !ends;
                // To a good way off him, and up.
                if (far > t::quarry_comes_up() || short) && on_a_line {
                    // On its line, as far as that goes, and never back.
                    tail.way = tail.way.on(t::quarry_swims().min(UNDER_PEOPLE));
                    put(l, tail.way, origin, &floor);
                } else if far > t::quarry_comes_up() {
                    let step = t::quarry_swims().mul(crate::DT);
                    let to =
                        root.add(V3::new(cos_turns(aim), Fx::ZERO, sin_turns(aim)).scale(step));
                    (l.x, l.z) = (to.x.raw(), to.z.raw());
                    l.y = floor(to).raw();
                } else if f > t::quarry_stays_under() {
                    tail.turn_to(Doing::Burst);
                }
            }
        }
        Doing::Burst if f >= t::quarry_warns() + BREAKS => {
            tail.turn_to(Doing::Loom);
            tail.choose(root, fighters);
        }
        Doing::Dive if f >= DIVES => tail.turn_to(Doing::Under),
        Doing::Loom => {
            if let Some(him) = him {
                let (aim, far) = aimed(root, him);
                // Turning to him, no faster than its weight allows.
                let off = crate::math::wrap_turns(aim.sub(tail.now.aim));
                let most = t::quarry_turns().mul(crate::DT);
                tail.now.aim = tail.now.aim.add(off.max(most.neg()).min(most));
                let nearer = far.sub(tail.now.far).max(FOLLOWS.neg()).min(FOLLOWS);
                tail.now.far = tail.now.far.add(nearer);
                let gone = wide_flat_dist(root, him) > t::quarry_reach().add(PAST);
                // At its line's end there is nowhere to go on to.
                let stays = gone && tail.way.done();
                if f > t::quarry_looms() && tail.spent == 0 && !stays {
                    // Near its root a blow down does not reach him.
                    let sweeps = far <= NEAREST || tail.roll(100) < 45;
                    let last = tail.was.doing;
                    let next = match (gone, sweeps) {
                        (true, _) => Doing::Dive,
                        (_, true) => Doing::Sweep,
                        _ => Doing::Slam,
                    };
                    // Not a third time the same.
                    let next = match (next == last && tail.twice, next) {
                        (true, Doing::Slam) => Doing::Sweep,
                        (true, Doing::Sweep) => Doing::Slam,
                        _ => next,
                    };
                    tail.twice = next == last;
                    tail.turn_to(next);
                    // After the turn, so the pose it leaves is the one seen.
                    tail.now.far = far;
                    l.struck = 0;
                }
            }
        }
        Doing::Slam => {
            // It follows him while it is reared, and commits a beat before.
            if f < t::quarry_rear() - t::quarry_commits()
                && let Some(him) = him
            {
                let (aim, far) = aimed(root, him);
                (tail.now.aim, tail.now.far) = (aim, far);
            }
            if f >= t::quarry_rear() + STRIKES + t::quarry_down() + RISES {
                loom_again(&mut tail, Doing::Slam);
                tail.choose(root, fighters);
            }
        }
        Doing::Sweep if f >= t::quarry_cocks() + SWINGS + RISES => {
            loom_again(&mut tail, Doing::Sweep);
            tail.choose(root, fighters);
        }
        Doing::Held => {
            tail.hold = tail.hold.saturating_sub(1);
            if tail.hold == 0 {
                tail.again = t::quarry_held_again().clamp(0, u16::MAX as i32) as u16;
                loom_again(&mut tail, Doing::Held);
                tail.choose(root, fighters);
            }
        }
        _ => {}
    }
    tail.keep(l);
    out(l, &tail)
}

/// Back up over them, remembering what it was at.
fn loom_again(tail: &mut Tail, was: Doing) {
    tail.turn_to(Doing::Loom);
    tail.was.doing = was;
    tail.spent = t::quarry_rests().clamp(0, u16::MAX as i32) as u16;
}

/// The frame of a slam on which it lands.
pub fn lands_at() -> i32 {
    t::quarry_rear() + STRIKES
}

/// What it has out this frame. **A slam is the body first**: it strikes as it
/// comes down and as it lands, and only from the frame after does the ground it
/// landed on shake, so whoever it falls on is struck by the tail and not by
/// the dust.
fn out(l: &Live, tail: &Tail) -> Option<(Hit, i32)> {
    let f = tail.now.frame;
    let (first, damage) = match tail.now.doing {
        Doing::Slam => {
            let land = lands_at();
            if (land - 3..=land).contains(&f) {
                (PLATES / 3, t::quarry_slam())
            } else if (land + 1..land + 4).contains(&f) {
                (PLATES, t::quarry_shake())
            } else {
                return None;
            }
        }
        Doing::Sweep => {
            let from = t::quarry_cocks();
            (from + 3..from + SWINGS - 3)
                .contains(&f)
                .then_some((PLATES / 3, t::quarry_sweep()))?
        }
        Doing::Burst => {
            let from = t::quarry_warns();
            (from..from + 8)
                .contains(&f)
                .then_some((0, t::quarry_bursts()))?
        }
        _ => return None,
    };
    let mut hit = Hit::EMPTY;
    let mut put = |s: Sphere| {
        if hit.count < hit.spheres.len() {
            hit.spheres[hit.count] = s;
            hit.count += 1;
        }
    };
    if tail.now.doing == Doing::Burst {
        put(Sphere {
            at: l.pos(),
            radius: t::quarry_thick().mul(fx(3, 2)),
            height: fx(4, 1),
        });
        return Some((hit, damage));
    }
    let pieces = pieces(l);
    if tail.now.doing == Doing::Slam && first == PLATES {
        // The ground it landed on: jumped, or stood well off.
        put(Sphere {
            at: V3::new(pieces[PLATES - 1].at.x, l.pos().y, pieces[PLATES - 1].at.z),
            radius: t::quarry_shock(),
            height: super::strike::SHOCK_HEIGHT,
        });
    }
    for p in &pieces[first..] {
        put(Sphere {
            at: p.at,
            radius: p.girth.max(p.long),
            height: Fx::ZERO,
        });
    }
    Some((hit, damage))
}

/// **A blow on it**, that met it at `point`: on the plate there, and through
/// it. What it took of its health.
///
/// **Its plates are its health too**: one coming off takes a set share, once,
/// so a class that can break plates gets somewhere, and how far is written on
/// its back. A cracked one is opened a little by each blow, so following up at
/// once pays.
pub fn hurt(l: &mut Live, damage: i32, point: V3) -> i32 {
    if l.health <= 0 || damage <= 0 {
        return 0;
    }
    let n = piece_at(l, point);
    let mut tail = Tail::of(l);
    let open = tail.open(n);
    let through = match tail.plate(n) {
        Plate::Whole => t::quarry_through_whole(),
        Plate::Cracked => {
            t::quarry_through_cracked().add(Fx::ONE.sub(t::quarry_through_cracked()).mul(open))
        }
        Plate::Off => t::quarry_through_off(),
    };
    // On the plate, twice over while it stands open.
    let on = damage.min(100_000) * 255 / t::quarry_plate().max(1);
    let on = on + Fx::from_int(on.min(255)).mul(open).to_int();
    let on = on.clamp(1, 255) as u8;
    let whole = tail.plate(n) == Plate::Whole;
    let was_off = tail.plate(n) == Plate::Off;
    // A plate cracks before it breaks: one blow never does both.
    let left = tail.plate[n].saturating_sub(on);
    tail.plate[n] = if whole { left.max(1) } else { left };
    let mut dealt = Fx::from_int(damage).mul(through).to_int().max(1);
    // Only the blow that takes it off.
    if !was_off && tail.plate(n) == Plate::Off {
        dealt += t::quarry_plate_takes();
    }
    if !whole {
        tail.open_plate(n, t::quarry_blow_opens());
    }
    let dealt = dealt.min(l.health as i32);
    l.health -= dealt as i16;
    if l.health <= 0 {
        tail.turn_to(Doing::Dead);
    }
    tail.keep(l);
    dealt
}
