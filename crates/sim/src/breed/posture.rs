//! Posture: how a plan *stands*. Repair makes a plan legal; this makes it
//! balance, with every foot on the ground, and look like an animal.
//!
//! One principle does the work: **a body at rest is balanced when its
//! centre of mass sits over its feet.** The parts have masses (a box's
//! volume times a density the mass slider sets), the grounded limbs have
//! feet, and when the mass is not over the feet the body has a handful of
//! ways to put it there -- the ones a real animal uses:
//!
//! - **shift** the limbs along the body (bring the hind limbs forward
//!   under the weight), keeping a natural spacing between pairs;
//! - **reach**: lean the limbs so the feet land ahead of or behind the
//!   hips;
//! - **pitch** the torso, which moves the front mass back over the hind
//!   feet (or the reverse);
//! - put the **wings down** and walk on them, a pterosaur, when the weight
//!   is ahead of the only legs;
//! - **drag**: with nothing behind the fore limbs, the rear rests on the
//!   ground and lengthens into a tail that trails.
//!
//! Which mix a creature uses is rolled once from its genome's fingerprint,
//! so the same creature always stands the same way and two creatures with
//! the same problem may solve it differently. The continuous ones are
//! applied together, each a random share of the correction, capped by
//! what the body allows; the binary ones are rolled where they apply.
//!
//! Then the **vertical**: a root height and a pitch at which every
//! grounded limb reaches the floor with a bend between a crouch and nearly
//! straight -- a longer hind pair bends its knees more, which is a hopper,
//! and the tendency is recorded for the move set. A head is carried above
//! the back unless the head kind says low. Everything here is a pure
//! function of the genome; nothing is kept.

use super::build::{Proportions, proportions};
use super::{Build, Genome, HeadKind, Lean, Rng, Role, STATIONS, Stance, Station, fx};
use crate::fixed::{Fx, cos_turns, sin_turns};

/// How one limb pair stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StationPose {
    /// Where it attaches along the torso's axis, metres from the root
    /// (forward positive). Starts at the station's natural place.
    pub attach: Fx,
    /// How far ahead of the hip the foot lands, metres (negative is
    /// behind). Zero stands straight under.
    pub reach: Fx,
    /// Hip to foot, as a share of the limb's standing length: near one is
    /// straight, a half is a crouch. Zero for a limb that does not stand.
    pub extension: Fx,
    /// It carries weight on the ground.
    pub grounded: bool,
    /// A wing that walks on its wrist.
    pub wing_walks: bool,
    /// How far a wing leans toward the floor, nought to one: nought is
    /// folded and held, [`WING_PLANT`] is the wrist touching, one is
    /// leaning its full share of the weight on it. Continuous in the
    /// body's balance, so a lineage's wings go down and come up gradually.
    pub wing_lean: Fx,
    /// It could not reach the ground at any height the rest allowed: it
    /// hangs. Never true of an archetype.
    pub dangles: bool,
}

/// What the balance used, for the tests and the sheet.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Applied {
    pub shift: Fx,
    pub reach: Fx,
    pub pitch: Fx,
    pub wing_walks: bool,
    pub drags: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Posture {
    /// The torso's pitch in turns, nose up positive, after balance.
    pub pitch: Fx,
    /// The root's height off the floor, metres.
    pub root: Fx,
    pub stations: [StationPose; STATIONS],
    /// The rear rests on the ground and trails.
    pub drags: bool,
    /// How much longer the rear is for it, metres.
    pub drag_len: Fx,
    /// Hind limbs longer than fore on a level body: a hopper, nought to
    /// one.
    pub hop: Fx,
    /// Turns the neck is raised above the torso's line.
    pub neck_rise: Fx,
    /// Where the mass sits along the body, world x, metres from the root.
    pub com: Fx,
    /// The feet's span, world x: the support.
    pub support: (Fx, Fx),
    pub balanced: bool,
    pub applied: Applied,
    /// Its legs cannot lift it: the belly is on the floor and the legs
    /// splay out as paddles.
    pub bellied: bool,
    /// Built without its flesh ([`super::build::flesh`]): the plan's tubes,
    /// which are what it judges its own reach by ([`bare`]).
    pub bare: bool,
}

// ---------------------------------------------------------------------------
// Masses
// ---------------------------------------------------------------------------

/// Limbs attach this far down the flank, as a share of the torso's
/// half-height: at the bottom of the body, where every creature in the
/// tables has them.
pub const ATTACH_DOWN: Fx = fx(3, 4);

/// The band of the support the mass must sit inside: a quarter in from
/// each end -- at a fifth, a body stood with its weight so near its
/// forefeet that any blow forward tipped it over them (exploration 0034).
const BAND: Fx = fx(1, 4);

/// A part with mass, at a point along the torso's axis (x) and above it (y).
#[derive(Clone, Copy)]
struct Mass {
    x: Fx,
    y: Fx,
    m: Fx,
}

const MAX_MASSES: usize = 24;

struct Masses {
    items: [Mass; MAX_MASSES],
    count: usize,
}

impl Masses {
    fn push(&mut self, x: Fx, y: Fx, m: Fx) {
        if self.count < MAX_MASSES {
            self.items[self.count] = Mass { x, y, m };
            self.count += 1;
        }
    }

    /// The centre of mass's world x, with the axis pitched by `pitch`.
    fn com(&self, pitch: Fx) -> Fx {
        let (c, s) = (cos_turns(pitch), sin_turns(pitch));
        let mut sum = Fx::ZERO;
        let mut total = Fx::ZERO;
        for it in &self.items[..self.count] {
            // A point (x along the axis, y above it) in the world after the
            // pitch: x cos - y sin.
            let wx = it.x.mul(c).sub(it.y.mul(s));
            sum = sum.add(wx.mul(it.m));
            total = total.add(it.m);
        }
        if total == Fx::ZERO {
            Fx::ZERO
        } else {
            sum.div(total)
        }
    }
}

/// The angle a long neck stands at, in turns above level: 56, 68 or 79
/// degrees for the three steps of [`super::Form::neck`].
fn long_neck_angle(g: &Genome) -> Fx {
    let steps = g.form.neck.min(super::MAX_NECK) as i32;
    fx(1, 8).add(fx(1, 32).mul(Fx::from_int(steps)))
}

fn masses(g: &Genome, p: &Proportions) -> Masses {
    let mut out = Masses {
        items: [Mass {
            x: Fx::ZERO,
            y: Fx::ZERO,
            m: Fx::ZERO,
        }; MAX_MASSES],
        count: 0,
    };
    let rho = fx(1, 2).add(g.sliders.mass);
    let t = p.torso;
    let third = t.mul(fx(1, 3));
    let slab = third
        .mul(p.half_h)
        .mul(p.half_w)
        .mul(Fx::from_int(4))
        .mul(rho);
    // The torso: three boxes from the root forward.
    out.push(Fx::ZERO, Fx::ZERO, slab);
    out.push(third, Fx::ZERO, slab);
    out.push(third.mul(Fx::from_int(2)), Fx::ZERO, slab);
    if p.thorax {
        out.push(t, p.half_h.mul(fx(1, 2)), slab.mul(fx(3, 2)));
    }
    if p.abdomen {
        out.push(
            t.mul(fx(-9, 10)),
            p.half_h.mul(fx(1, 2)),
            // Big, but hollow: a spider's abdomen is lighter than its size.
            slab.mul(Fx::from_int(2)),
        );
    }
    if p.shell {
        out.push(third, p.half_h, slab.mul(Fx::from_int(2)));
    }
    // The head, out on its neck.
    let hh = p.head_half;
    // A head that is the front of the body is built as deep and as wide
    // as the body (`build`): weighed as a small one, a toad's stood its
    // weight far ahead of its forelegs (exploration 0034).
    let head_m = if g.head == HeadKind::Merged {
        hh.mul(p.half_h).mul(p.half_w).mul(Fx::from_int(8)).mul(rho)
    } else {
        hh.mul(hh).mul(hh).mul(Fx::from_int(6)).mul(rho)
    };
    if g.form.neck > 0 && g.head != HeadKind::Merged {
        // A long neck stands up (see `Solver::head`): its head hangs over
        // the shoulders, not out in front of them.
        let a = long_neck_angle(g);
        let (c, s) = (cos_turns(a), sin_turns(a));
        out.push(
            p.front.add(p.neck_len.add(hh).mul(c)),
            p.neck_len.add(hh).mul(s),
            head_m,
        );
        out.push(
            p.front.add(p.neck_len.mul(fx(1, 2)).mul(c)),
            p.neck_len.mul(fx(1, 2)).mul(s),
            head_m.mul(fx(1, 3)).mul(Fx::from_int(2)),
        );
    } else {
        out.push(
            p.front.add(p.neck_len).add(hh),
            p.neck_len.mul(fx(1, 4)),
            head_m,
        );
        out.push(
            p.front.add(p.neck_len.mul(fx(1, 2))),
            p.neck_len.mul(fx(1, 8)),
            head_m.mul(fx(1, 3)),
        );
    }
    // The tail, trailing level.
    if p.tail_len > Fx::ZERO {
        let th = p.tail_th;
        let seg = p
            .tail_len
            .mul(fx(1, 3))
            .mul(th)
            .mul(th)
            .mul(Fx::from_int(4))
            .mul(rho);
        for k in 1..=3 {
            out.push(p.tail_len.neg().mul(Fx::ratio(2 * k - 1, 6)), Fx::ZERO, seg);
        }
    }
    // The limbs, hanging from where they attach; wings are light and
    // swept back.
    for (st, pair) in g.pairs() {
        let i = st.index();
        let l = p.limb[i];
        let girth = p.girth[i];
        if pair.role == Role::Wing {
            let chord = t.mul(fx(2, 5));
            let m = l
                .mul(chord)
                .mul(girth)
                .mul(Fx::from_int(2))
                .mul(rho)
                .mul(fx(3, 10));
            out.push(p.attach[i].sub(l.mul(fx(3, 20))), p.half_h, m);
        } else {
            let m = l.mul(girth).mul(girth).mul(Fx::from_int(8)).mul(rho);
            out.push(p.attach[i], p.half_h.neg().mul(ATTACH_DOWN), m);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The pass
// ---------------------------------------------------------------------------

/// The lean at which a folded wing's wrist reaches the floor and starts
/// to carry weight.
pub const WING_PLANT: Fx = fx(3, 10);

/// A limb is **splayed** -- out to the side, then down -- when it is a
/// spindle or a stub, or on any low-slung body (the Siegeshell's pillars
/// go out eleven metres before they come down).
pub fn splayed(stance: Stance, build: Build) -> bool {
    stance == Stance::Lowslung || matches!(build, Build::Spindle | Build::Stub | Build::Spade)
}

/// A limb's standing length: a column or a sprung leg stands on its whole
/// length, a splayed one on its lower half, a wing walking on its first
/// two segments.
pub fn standing_length(stance: Stance, build: Build, wing_walks: bool, l: Fx) -> Fx {
    if wing_walks {
        // The humerus and forearm: half the wing.
        return l.mul(fx(1, 2));
    }
    if splayed(stance, build) {
        l.mul(fx(1, 2))
    } else {
        l
    }
}

/// How straight a build likes to stand: hip to foot as a share of its
/// standing length. A spindle stands deep in its splay.
fn natural_extension(stance: Stance, build: Build, wing_walks: bool) -> Fx {
    if wing_walks {
        return fx(4, 5);
    }
    match build {
        Build::Column => {
            if splayed(stance, build) {
                fx(4, 5)
            } else {
                fx(9, 10)
            }
        }
        Build::Sprung => fx(5, 6),
        Build::Raptorial => fx(7, 10),
        Build::Spindle => fx(4, 5),
        Build::Stub => fx(7, 10),
        Build::Wing => fx(4, 5),
        Build::Spade => fx(3, 4),
    }
}

/// The most the balance pitches the torso either way, in turns: a level
/// or upright body a good deal, a low-slung one hardly at all.
fn pitch_cap(stance: Stance) -> Fx {
    match stance {
        Stance::Lowslung => fx(1, 50),
        // A level body rears up a little to get its weight back -- a bird
        // standing tall -- not half way to upright.
        Stance::Level => fx(1, 16),
        _ => fx(3, 25),
    }
}

/// The most a limb reaches ahead or behind its hip, as a share of its
/// standing length.
const REACH_CAP: Fx = fx(2, 5);
/// The least a limb bends and the most, as hip-to-foot over standing
/// length.
const EXT_MAX: Fx = fx(97, 100);
const EXT_MIN: Fx = fx(7, 20);

struct Solver<'a> {
    g: &'a Genome,
    p: Proportions,
    masses: Masses,
    rng: Rng,
    pose: Posture,
}

impl Solver<'_> {
    fn grounded(&self) -> impl Iterator<Item = (usize, &StationPose)> {
        self.pose
            .stations
            .iter()
            .enumerate()
            .filter(|(_, s)| s.grounded)
    }

    /// The furthest forward a pair may stand along the body: the torso's
    /// front, or, where the head is the front of the body, under the head
    /// -- a toad's forelegs are (exploration 0034).
    fn front_most(&self) -> Fx {
        if self.g.head == HeadKind::Merged {
            self.p.front.add(self.p.head_half)
        } else {
            self.p.front
        }
    }

    /// A foot's world x: the hip's, plus the reach.
    fn foot_x(&self, i: usize) -> Fx {
        let s = &self.pose.stations[i];
        // A spider's foot lands along its fan, not under its hip
        // (exploration 0035): the feet are spread, and balanced over,
        // where they are.
        let fan = if self.g.limbs[i].is_some_and(|l| l.build == Build::Spindle) && !s.wing_walks {
            super::build::spider_ahead(Station::ALL[i], self.p.limb[i])
        } else {
            Fx::ZERO
        };
        s.attach
            .mul(cos_turns(self.pose.pitch))
            .add(s.reach)
            .add(fan)
    }

    /// The feet's span, with a foot's own length either end, and the rear
    /// contact if it drags.
    fn support(&self) -> (Fx, Fx) {
        let mut lo = Fx::from_int(1_000);
        let mut hi = Fx::from_int(-1_000);
        for (i, _) in self.grounded() {
            let fl = self.p.limb[i].mul(fx(3, 20));
            let x = self.foot_x(i);
            lo = lo.min(x.sub(fl));
            hi = hi.max(x.add(fl));
        }
        if self.pose.drags {
            let rear = self.p.rear.sub(self.pose.drag_len);
            lo = lo.min(rear.mul(cos_turns(self.pose.pitch)));
        }
        if lo > hi {
            (Fx::ZERO, Fx::ZERO)
        } else {
            (lo, hi)
        }
    }

    /// How far the mass is outside the support's inner band: positive is
    /// ahead of it, zero is balanced.
    fn error(&self) -> Fx {
        let com = self.masses.com(self.pose.pitch);
        let (lo, hi) = self.support();
        // A fifth of the span in from each end, but never more than a
        // fifth of the torso: a wide stance is all the steadier for it.
        let band = hi.sub(lo).mul(BAND).min(self.p.torso.mul(fx(1, 5)));
        let (lo, hi) = (lo.add(band), hi.sub(band));
        // Within a hundredth of the torso is balanced: the arithmetic is
        // fixed point and the feet are not points.
        let slack = self.p.torso.mul(fx(1, 100));
        if com > hi.add(slack) {
            com.sub(hi)
        } else if com < lo.sub(slack) {
            com.sub(lo)
        } else {
            Fx::ZERO
        }
    }

    /// The least space between two neighbouring pairs along the body.
    fn spacing(&self, a: usize, b: usize) -> Fx {
        self.p.girth[a]
            .add(self.p.girth[b])
            .mul(Fx::from_int(2))
            .max(self.p.torso.mul(fx(3, 25)))
    }

    /// Shift every grounded pair along the body by up to `want`, keeping
    /// their order, their spacing, and the torso under them. Returns what
    /// it managed.
    fn shift(&mut self, want: Fx) -> Fx {
        let indices: [usize; STATIONS] = [0, 1, 2, 3];
        // The furthest any pair may go, forward (positive) or back.
        let mut room = want.abs();
        for i in indices {
            if !self.pose.stations[i].grounded {
                continue;
            }
            let at = self.pose.stations[i].attach;
            let limit = if want > Fx::ZERO {
                self.front_most().sub(at)
            } else {
                at.sub(self.p.rear_attach)
            };
            room = room.min(limit.max(Fx::ZERO));
        }
        let shift = if want > Fx::ZERO { room } else { room.neg() };
        for i in indices {
            if self.pose.stations[i].grounded {
                self.pose.stations[i].attach = self.pose.stations[i].attach.add(shift);
            }
        }
        // Keep neighbours apart: walk from the hind end forward, each
        // standing pair against the next standing one ahead of it -- not
        // the next station, which may be empty (exploration 0035: a fore
        // and a mid-hind pair grew from one spot).
        let mut behind: Option<usize> = None;
        for k in (0..STATIONS).rev() {
            if !self.pose.stations[k].grounded {
                continue;
            }
            if let Some(b) = behind {
                let gap = self.spacing(b, k);
                let at = self.pose.stations[b].attach;
                if self.pose.stations[k].attach < at.add(gap) {
                    self.pose.stations[k].attach = at.add(gap);
                }
            }
            behind = Some(k);
        }
        shift
    }

    /// Lean every grounded limb so its foot lands up to `want` further
    /// forward (or back), within each limb's cap.
    fn reach(&mut self, want: Fx) -> Fx {
        let mut room = want.abs();
        for (i, s) in self.grounded() {
            let pair = self.g.limbs[i].unwrap();
            let standing = standing_length(self.g.stance, pair.build, s.wing_walks, self.p.limb[i]);
            let cap = standing.mul(REACH_CAP);
            let left = if want > Fx::ZERO {
                cap.sub(s.reach)
            } else {
                cap.add(s.reach)
            };
            room = room.min(left.max(Fx::ZERO));
        }
        let step = if want > Fx::ZERO { room } else { room.neg() };
        for s in self.pose.stations.iter_mut() {
            if s.grounded {
                s.reach = s.reach.add(step);
            }
        }
        step
    }

    /// Pitch the torso, a hundredth of a turn at a time, as long as it
    /// brings the mass toward the support, up to `want` of correction and
    /// the cap either side of where the sliders put it.
    fn pitch(&mut self, want: Fx, base: Fx) -> Fx {
        let step = fx(1, 100);
        let mut done = Fx::ZERO;
        let mut e = self.error();
        for _ in 0..12 {
            if done.abs() >= want.abs() || e == Fx::ZERO {
                break;
            }
            // Try nose up; keep it if the error shrank, else try nose down.
            let mut improved = false;
            for dir in [step, step.neg()] {
                let next = self.pose.pitch.add(dir);
                if next.sub(base).abs() > pitch_cap(self.g.stance) {
                    continue;
                }
                // No animal drops its nose to get its weight back over
                // its hind legs: down by a hair at most.
                if next < base.sub(fx(1, 50)) {
                    continue;
                }
                let before = self.pose.pitch;
                self.pose.pitch = next;
                let e2 = self.error();
                if e2.abs() < e.abs() {
                    done = done.add(e.sub(e2));
                    e = e2;
                    improved = true;
                    break;
                }
                self.pose.pitch = before;
            }
            if !improved {
                break;
            }
        }
        done
    }

    /// Balance: the binary strategies where they apply, then the
    /// continuous ones in a rolled mix, a few rounds.
    fn balance(&mut self) {
        let base = self.pose.pitch;
        let e0 = self.error();
        let wing = self
            .g
            .pairs()
            .find(|(_, p)| p.role == Role::Wing)
            .map(|(st, _)| st.index());
        let has_hind = self.pose.stations[2].grounded || self.pose.stations[3].grounded;
        let has_fore = self.pose.stations[0].grounded || self.pose.stations[1].grounded;

        // Nothing behind the legs to hold the rear up: it drags.
        if !has_hind && has_fore && self.g.stance != Stance::Limbless {
            self.pose.drags = true;
            self.pose.drag_len = self.p.torso.mul(fx(2, 5));
            self.pose.applied.drags = true;
        }
        // Weight ahead of the legs, and wings to lean on: how far ahead,
        // against how far the hind legs could comfortably come under it,
        // is how far the wings lean -- folded and held, the wrist lowered,
        // touching, carrying. Continuous in the body, so a lineage's wings
        // come down and go back up a little at a time.
        if let Some(w) = wing {
            if !self.pose.stations[w].grounded {
                let cap = self.hind_capacity();
                let lean = super::unit(e0.sub(cap.mul(fx(1, 5))).div(cap.max(fx(1, 100))));
                self.pose.stations[w].wing_lean = lean;
                if lean >= WING_PLANT {
                    self.plant(w);
                }
            }
        }

        for _ in 0..6 {
            let e = self.error();
            if e == Fx::ZERO {
                break;
            }
            // A rolled mix: each strategy a share of the correction, and
            // any of them may sit this one out.
            let mut ws = [Fx::ZERO; 3];
            for w in ws.iter_mut() {
                *w = if self.rng.chance(fx(1, 3)) {
                    Fx::ZERO
                } else {
                    self.rng.unit()
                };
            }
            if ws.iter().all(|w| *w == Fx::ZERO) {
                ws[self.rng.below(3)] = Fx::ONE;
            }
            let total = ws[0].add(ws[1]).add(ws[2]).max(fx(1, 100));
            let shares = [
                e.mul(ws[0]).div(total),
                e.mul(ws[1]).div(total),
                e.mul(ws[2]).div(total),
            ];
            // The support moves toward the mass: shift and reach go the
            // way the mass is; the pitch finds its own direction.
            let did_shift = self.shift(shares[0]);
            let did_reach = self.reach(shares[1]);
            let did_pitch = self.pitch(shares[2], base);
            self.pose.applied.shift = self.pose.applied.shift.add(did_shift);
            self.pose.applied.reach = self.pose.applied.reach.add(did_reach);
            self.pose.applied.pitch = self.pose.applied.pitch.add(did_pitch);
            if did_shift == Fx::ZERO && did_reach == Fx::ZERO && did_pitch == Fx::ZERO {
                // Everything is at its cap. The wings, if any, come down
                // even if the roll said not to; then there is nothing more.
                if let Some(w) = wing {
                    if !self.pose.stations[w].grounded && self.error() > Fx::ZERO {
                        let s = &mut self.pose.stations[w];
                        s.wing_lean = s.wing_lean.max(WING_PLANT);
                        self.plant(w);
                        continue;
                    }
                }
                break;
            }
        }
        self.force();
    }

    /// How far the hind legs could come under the weight without strain:
    /// their lean and a sixth of the torso's shift.
    fn hind_capacity(&self) -> Fx {
        let mut cap = Fx::ZERO;
        for i in [Station::MidHind.index(), Station::Hind.index()] {
            if let Some(pair) = self.g.limbs[i] {
                if pair.role.grounded() {
                    let standing =
                        standing_length(self.g.stance, pair.build, false, self.p.limb[i]);
                    cap = cap.max(standing.mul(REACH_CAP));
                }
            }
        }
        cap.add(self.p.torso.mul(fx(1, 6)))
    }

    /// Put a wing's wrist on the floor.
    fn plant(&mut self, w: usize) {
        let s = &mut self.pose.stations[w];
        s.grounded = true;
        s.wing_walks = true;
        s.reach = Fx::ZERO;
        self.pose.applied.wing_walks = true;
    }

    /// Whatever is left, the limbs take regardless of their caps: a body
    /// stands before it looks right. A shift along a pitched body moves
    /// the feet by its cosine, so the step is scaled up for that.
    ///
    /// On a body pitched near the vertical a shift along it is mostly a
    /// change of height, so the step is not scaled past double, and no
    /// limb leaves the torso: a plan that still does not balance after
    /// this is reported as such rather than stood on hips under the floor.
    fn force(&mut self) {
        for _ in 0..3 {
            let e = self.error();
            if e == Fx::ZERO {
                break;
            }
            let c = cos_turns(self.pose.pitch).max(fx(1, 2));
            // The grounded pairs move as one, as far as the frontmost (or
            // hindmost) may: clamped one by one, several pairs ran into the
            // torso's end and stood on one spot, their legs through each
            // other (exploration 0034).
            let mut step = e.div(c);
            for s in self.pose.stations.iter().filter(|s| s.grounded) {
                step = if step > Fx::ZERO {
                    step.min(self.front_most().sub(s.attach).max(Fx::ZERO))
                } else {
                    step.max(self.p.rear_attach.sub(s.attach).min(Fx::ZERO))
                };
            }
            if step == Fx::ZERO {
                break;
            }
            for s in self.pose.stations.iter_mut() {
                if s.grounded {
                    s.attach = s.attach.add(step);
                }
            }
            self.pose.applied.shift = self.pose.applied.shift.add(step);
        }
    }

    /// Hip height at a station: the root's, plus the pitch's lift along
    /// the body, less where the limb hangs on the flank.
    fn hip_height(&self, i: usize, root: Fx, pitch: Fx) -> Fx {
        let at = root.add(self.pose.stations[i].attach.mul(sin_turns(pitch)));
        let hang = self.p.half_h.mul(ATTACH_DOWN);
        // On its belly the legs go up the flank, a thickness and a half
        // off the floor, as `build` hangs them.
        let held_wing = self.g.limbs[i].is_some_and(|l| l.role == Role::Wing)
            && !self.pose.stations[i].wing_walks;
        let hang = if self.pose.bellied && !held_wing {
            hang.min(at.sub(self.p.girth[i].mul(fx(3, 2))))
                .max(self.p.half_h.neg())
        } else {
            hang
        };
        at.sub(hang)
    }

    /// The root heights at which every grounded limb reaches the floor at
    /// this pitch, and the one they would like.
    fn vertical_at(&self, pitch: Fx) -> (Fx, Fx, Fx) {
        let mut lo = self.trunk_low(pitch);
        let mut hi = Fx::from_int(10_000);
        let mut want = Fx::ZERO;
        let mut n = 0;
        for (i, s) in self.grounded() {
            let pair = self.g.limbs[i].unwrap();
            let standing = standing_length(self.g.stance, pair.build, s.wing_walks, self.p.limb[i]);
            let lift = s.attach.mul(sin_turns(pitch));
            let hang = self.p.half_h.mul(ATTACH_DOWN);
            // hip = root + lift - hang must be within [EXT_MIN, EXT_MAX] of standing
            lo = lo.max(standing.mul(EXT_MIN).sub(lift).add(hang));
            hi = hi.min(standing.mul(EXT_MAX).sub(lift).add(hang));
            want = want.add(
                standing
                    .mul(natural_extension(self.g.stance, pair.build, s.wing_walks))
                    .sub(lift)
                    .add(hang),
            );
            n += 1;
        }
        if n > 0 {
            want = want.div(Fx::from_int(n));
        } else {
            want = self.p.half_h;
        }
        (lo, hi, want)
    }

    /// The least root height that keeps the trunk off the floor at this
    /// pitch: the belly, and its ends tipped.
    fn trunk_low(&self, pitch: Fx) -> Fx {
        let mut lo = self.p.half_h; // the belly stays off the floor
        // And so do its ends, tipped: the front of a head that is the
        // front of the body, and the haunch -- a body pitched nose down on
        // short forelegs put its head in the floor, and one pitched up its
        // haunch (exploration 0035). A tenth of the height is the margin.
        let front = if self.g.head == HeadKind::Merged {
            self.p.front.add(self.p.head_half.mul(Fx::from_int(2)))
        } else {
            self.p.front
        };
        let rear = if self.g.segments.abdomen {
            // An abdomen may drag; the haunch it hangs from may not.
            self.p.torso.mul(fx(-1, 6))
        } else {
            self.p.rear
        };
        // A thorax hangs half as deep again as the torso (`build`).
        let deep = if self.p.thorax {
            self.p.half_h.mul(fx(3, 2))
        } else {
            self.p.half_h
        };
        for (x, deep) in [(front, deep), (Fx::ZERO, deep), (rear, self.p.half_h)] {
            let need = deep.sub(x.mul(sin_turns(pitch)));
            lo = lo.max(need.mul(fx(10, 9)));
        }
        lo
    }

    /// **On its belly** (exploration 0034): legs too weak or too short
    /// to hold the body up, it rests on the deepest of its trunk, the legs
    /// out to the sides as paddles, bent as far as the floor makes them.
    fn rest_on_belly(&mut self) {
        self.pose.bellied = true;
        // On the deepest of its trunk: a thorax stands half as deep again
        // as the torso, and lay half under the floor (exploration 0034).
        let deep = if self.p.thorax {
            fx(3, 2)
        } else if self.p.abdomen {
            fx(6, 5)
        } else {
            Fx::ONE
        };
        // On it, not through it: a body whose short legs held it lower
        // than its thorax is deep lay with the thorax in the floor
        // (exploration 0035).
        // A leg too short to reach the floor from there is a paddle held
        // up off it (below).
        self.pose.root = self.p.half_h.mul(deep);
        self.pose.pitch = Fx::ZERO;
        self.feet();
        // Paddles crowded along a short body: a middle pair whose foot is
        // within a foot's length (or two legs' thickness) of a neighbour's
        // is carried, not paddled
        // with -- three pairs of stubs on a short belly stepped on each
        // other (exploration 0035).
        let grounded: [bool; STATIONS] = core::array::from_fn(|i| self.pose.stations[i].grounded);
        let ends = (
            (0..STATIONS).find(|&i| grounded[i]),
            (0..STATIONS).rev().find(|&i| grounded[i]),
        );
        if let (Some(front), Some(hind)) = ends {
            let middle = (front + 1..hind).filter(|&j| grounded[j]);
            for j in middle {
                let x = self.foot_x(j);
                let crowded = [front, hind].into_iter().any(|k| {
                    let room = self.p.limb[j]
                        .add(self.p.limb[k])
                        .mul(fx(3, 20))
                        .max(self.p.girth[j].add(self.p.girth[k]).mul(Fx::from_int(2)));
                    x.sub(self.foot_x(k)).abs() < room
                });
                if crowded {
                    self.pose.stations[j].grounded = false;
                    self.pose.stations[j].extension = Fx::ZERO;
                }
            }
        }
    }

    /// A pair too short to reach the floor from where the others hold the
    /// body -- a limb just budding -- is held up, not walked on: counted as
    /// standing, it hung in the air and the weight was over nothing
    /// (exploration 0034).
    fn hold_up_dangling(&mut self) {
        let standing = self.pose.stations.iter().filter(|s| s.grounded).count();
        let mut held = false;
        if standing > 1 || self.pose.bellied {
            for s in self.pose.stations.iter_mut() {
                if s.grounded && s.dangles && !s.wing_walks {
                    s.grounded = false;
                    s.extension = Fx::ZERO;
                    held = true;
                }
            }
        }
        // The weight was put over every pair: over the ones left standing
        // now (exploration 0035), or a biped whose forelegs came up stood
        // with its weight ahead of its feet.
        if held && !self.pose.bellied && self.grounded().count() > 0 {
            self.force();
            self.feet();
        }
    }

    /// **Nothing on the floor but its feet** (exploration 0035): the
    /// standing body built and measured, and whatever but a foot or a shin
    /// is under a tenth of the body's height -- a grazer's jaw, a haunch, a
    /// folded wing -- lifted clear: a head by its neck, anything else by
    /// standing taller, as far as the legs reach. Each rule above keeps a
    /// part clear by reckoning; this is the reckoning checked, for the
    /// bodies breeding makes that no rule foresaw.
    fn clear_the_floor(&mut self) -> bool {
        if self.g.stance == Stance::Limbless {
            return false;
        }
        let mut moved = false;
        const LEGS: [&str; 4] = ["fore.", "midfore.", "midhind.", "hind."];
        for _ in 0..24 {
            let body = super::build::body_in(self.g, &self.pose);
            let clear = self.pose.root.mul(fx(1, 10));
            let mut worst = Fx::ZERO;
            let mut head = false;
            let mut ahead = false;
            for (i, part) in body.parts().iter().enumerate() {
                let bone = body.bones[part.shape.bone].name;
                if part.shape.hollow
                    // A school's indicator weighs nothing and stands on
                    // nothing (`strike::decoration`).
                    || super::strike::decoration(part.name)
                    || bone.ends_with(".foot")
                    || bone.ends_with(".lower")
                    || part.name.starts_with("tail")
                {
                    continue;
                }
                let trunk = super::verdict::TRUNK
                    .iter()
                    .any(|t| part.name.starts_with(t));
                if (self.pose.bellied && trunk)
                    || (self.pose.drags && matches!(part.name, "rump" | "haunch" | "abdomen"))
                {
                    continue;
                }
                // A leg's upper part need only be off the floor.
                let leg = LEGS.iter().any(|l| bone.starts_with(l));
                let short = if leg { Fx::ZERO } else { clear }.sub(body.lowest(i));
                if short > worst {
                    worst = short;
                    // A head that is the front of the body is lifted as
                    // the trunk is.
                    head = self.g.head != HeadKind::Merged
                        && (matches!(
                            part.name,
                            "head" | "jaw" | "neck" | super::build::flesh::MUZZLE
                        ) || part.name.starts_with("horn"));
                    ahead = body.centre(i).x > body.at(0).x;
                }
            }
            if worst <= Fx::ZERO {
                return moved;
            }
            moved = true;
            if head && self.pose.neck_rise < fx(1, 8) {
                self.pose.neck_rise = self.pose.neck_rise.add(fx(1, 50));
                continue;
            }
            let room = if self.pose.bellied {
                Fx::ZERO
            } else {
                let (_, hi, _) = self.vertical_at(self.pose.pitch);
                hi.sub(self.pose.root)
            };
            if room > Fx::ZERO {
                self.pose.root = self.pose.root.add(worst.add(fx(1, 50)).min(room));
                self.feet();
                continue;
            }
            // Stood as tall as its legs go: tipped to lift the low end, as
            // a body resting on its belly raises its head, within the
            // stance's tilt and with every foot still down.
            let step = if ahead { fx(1, 200) } else { fx(-1, 200) };
            let pitch = self.pose.pitch.add(step);
            let cap = if self.g.stance == Stance::Level {
                level_pitch_most(self.g)
            } else {
                pitch_cap(self.g.stance)
            };
            if pitch.abs() <= cap {
                if self.pose.bellied {
                    self.pose.pitch = pitch;
                    self.feet();
                    continue;
                }
                let (lo, hi, _) = self.vertical_at(pitch);
                if lo <= hi {
                    self.pose.pitch = pitch;
                    self.pose.root = self.pose.root.clamp(lo, hi);
                    self.feet();
                    continue;
                }
            }
            // Neither taller nor tipped: a trunk its legs cannot hold clear
            // rests on its belly.
            // (One that leans on its wings has them to hold it up.)
            let wings = self.pose.stations.iter().any(|s| s.wing_walks);
            if !head && !self.pose.bellied && !wings {
                self.rest_on_belly();
                continue;
            }
            return moved;
        }
        moved
    }

    /// Whether the legs, standing as they now do, hold the trunk off the
    /// floor: a body whose legs cannot rests on its belly instead, a newt's
    /// carriage (exploration 0035).
    fn trunk_held(&self) -> bool {
        self.pose.root >= self.trunk_low(self.pose.pitch).mul(fx(9, 10))
    }

    /// Choose the root height and, if the limbs cannot all reach at this
    /// pitch, the pitch too.
    fn vertical(&mut self) {
        if self.g.stance == Stance::Limbless {
            self.pose.root = self.p.half_w;
            return;
        }
        // **Pitched to its legs** (exploration 0034): where the front pair
        // stands taller than the hind (or shorter), the body tips so each
        // stands near its own natural bend -- a hyena's back -- rather than
        // the long pair folding deep under a level one, its knee out
        // through the next pair's.
        let mut tall = [Fx::ZERO; STATIONS];
        let mut at = [Fx::ZERO; STATIONS];
        let mut ends: Option<(usize, usize)> = None;
        for (i, s) in self.grounded() {
            let pair = self.g.limbs[i].unwrap();
            let standing = standing_length(self.g.stance, pair.build, s.wing_walks, self.p.limb[i]);
            tall[i] = standing.mul(natural_extension(self.g.stance, pair.build, s.wing_walks));
            at[i] = s.attach;
            ends = Some(match ends {
                None => (i, i),
                Some((f, h)) => (f.min(i), h.max(i)),
            });
        }
        if let Some((f, h)) = ends
            && f != h
            && !self.pose.bellied
            && self.g.stance == Stance::Level
        {
            let run = at[f].sub(at[h]);
            if run > fx(1, 10) {
                // Small angles: a radian is a sixth of a turn.
                let want = tall[f].sub(tall[h]).div(run).mul(fx(159, 1000));
                let cap = pitch_cap(self.g.stance);
                let base = self.pose.pitch;
                self.pose.pitch = base.add(want.clamp(cap.neg(), cap));
            }
        }
        let base = self.pose.pitch;
        let (mut lo, mut hi, mut want) = self.vertical_at(base);
        if lo > hi {
            // Search nearby pitches for one where they all reach.
            let step = fx(1, 100);
            let mut best = (lo.sub(hi), base);
            let mut found = None;
            for k in 1..=12 {
                for dir in [1, -1] {
                    let p = base.add(step.mul(Fx::from_int(k * dir)));
                    let (l, h, _) = self.vertical_at(p);
                    if l <= h {
                        found = Some(p);
                        break;
                    }
                    if l.sub(h) < best.0 {
                        best = (l.sub(h), p);
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            let p = found.unwrap_or(best.1);
            self.pose.applied.pitch = self.pose.applied.pitch.add(p.sub(self.pose.pitch));
            self.pose.pitch = p;
            let v = self.vertical_at(p);
            lo = v.0;
            hi = v.1;
            want = v.2;
        }
        let root = if lo <= hi {
            want.clamp(lo, hi)
        } else {
            // Still impossible: as low as the shortest limb needs, the
            // long ones folding deeper than they like -- a foot on the
            // floor before a comfortable knee. Only a belly on the floor
            // leaves a limb hanging.
            hi.max(self.p.half_h)
        };
        self.pose.root = root;
        self.hold_up_the_short();
    }

    /// How straight the shortest-standing of the other pairs is at this
    /// root and pitch: hip height over standing length.
    fn least_extension(&self, skip: usize) -> Fx {
        let mut least = Fx::from_int(10);
        for (i, s) in self.grounded() {
            if i == skip {
                continue;
            }
            let pair = self.g.limbs[i].unwrap();
            let standing = standing_length(self.g.stance, pair.build, s.wing_walks, self.p.limb[i]);
            let hip = self
                .pose
                .root
                .add(s.attach.mul(sin_turns(self.pose.pitch)))
                .sub(self.p.half_h.mul(ATTACH_DOWN));
            least = least.min(hip.div(standing.max(fx(1, 100))));
        }
        least
    }

    /// **A pair that holds the body down is held up** (exploration
    /// 0034, 0035): a pair between two others, too short for the height they
    /// stand the body at, capped the root, and the long pairs either side
    /// folded under it so deep that a stride flipped their knees through
    /// it. A limb still growing in -- a crossbreed's budding middle pair --
    /// is carried, as the pair too short to reach the floor is; the pairs
    /// either side stand the body.
    fn hold_up_the_short(&mut self) {
        if self.grounded().count() < 3 || self.pose.bellied {
            return;
        }
        let (front, hind) = self
            .grounded()
            .fold((usize::MAX, 0), |(f, h), (i, _)| (f.min(i), h.max(i)));
        for j in front..=hind {
            let s = self.pose.stations[j];
            let before = self.least_extension(j);
            if !s.grounded || s.wing_walks || before >= fx(1, 2) {
                continue;
            }
            // An end pair too, where it is the one at full stretch holding
            // the body down and two pairs are left to stand on: a short
            // front pair crouched the long legs behind it until their
            // knees stepped out sideways (exploration 0035).
            let end = j == front || j == hind;
            if end {
                let pair = self.g.limbs[j].unwrap();
                let standing = standing_length(self.g.stance, pair.build, false, self.p.limb[j]);
                let own = self
                    .hip_height(j, self.pose.root, self.pose.pitch)
                    .div(standing.max(fx(1, 100)));
                if own < fx(9, 10) {
                    continue;
                }
            }
            let kept = (self.pose.root, self.pose.pitch, self.pose.applied.pitch, s);
            self.pose.stations[j].grounded = false;
            self.pose.stations[j].extension = Fx::ZERO;
            self.vertical();
            if self.least_extension(j) <= before {
                self.pose.root = kept.0;
                self.pose.pitch = kept.1;
                self.pose.applied.pitch = kept.2;
                self.pose.stations[j] = kept.3;
            }
            return;
        }
    }

    /// With the root and the pitch settled, each limb's bend and how far
    /// its foot may reach -- after everything that moves a hip.
    fn feet(&mut self) {
        let root = self.pose.root;
        let pitch = self.pose.pitch;
        // A walking wing's wrist lands clear ahead of the next pair's feet:
        // a wing is not a leg among the legs.
        for i in 0..STATIONS {
            if !self.pose.stations[i].wing_walks {
                continue;
            }
            let mut behind = Fx::from_int(-1_000);
            for j in 0..STATIONS {
                if j != i && self.pose.stations[j].grounded && !self.pose.stations[j].wing_walks {
                    let fl = self.p.limb[j].mul(fx(3, 20));
                    behind = behind.max(self.foot_x(j).add(fl));
                }
            }
            // The more it leans, the further ahead the wrist is planted.
            let lean = self.pose.stations[i].wing_lean;
            let more = super::unit(lean.sub(WING_PLANT).div(Fx::ONE.sub(WING_PLANT)));
            let gap = self
                .spacing(i, i)
                .add(self.p.limb[i].mul(fx(1, 20)))
                .add(self.p.limb[i].mul(fx(1, 10)).mul(more));
            let want = behind.add(gap);
            let here = self.foot_x(i);
            if here < want {
                self.pose.stations[i].reach = self.pose.stations[i].reach.add(want.sub(here));
            }
        }
        for i in 0..STATIONS {
            if !self.pose.stations[i].grounded {
                continue;
            }
            let pair = self.g.limbs[i].unwrap();
            let standing = standing_length(
                self.g.stance,
                pair.build,
                self.pose.stations[i].wing_walks,
                self.p.limb[i],
            );
            let hip = self.hip_height(i, root, pitch);
            let ext = if standing > Fx::ZERO {
                hip.div(standing)
            } else {
                Fx::ONE
            };
            let s = &mut self.pose.stations[i];
            s.dangles = ext > Fx::ONE;
            s.extension = ext.clamp(fx(1, 5), Fx::ONE);
            // The reach cannot take the foot further than the limb goes.
            let max_reach = standing
                .mul(standing)
                .sub(hip.mul(hip))
                .max(Fx::ZERO)
                .sqrt();
            s.reach = s.reach.clamp(max_reach.neg(), max_reach);
        }
    }

    /// **Feet apart** (exploration 0034): neighbouring pairs whose feet
    /// stand closer than a foot and a step apart -- an insect's legs from
    /// one short thorax, a long-legged body's from a short one -- fan
    /// them: the front pair's foot forward, the hind's back, each as far as
    /// its leg allows. An animal's hips may be close; its feet are not.
    fn spread(&mut self) {
        for _ in 0..3 {
            let mut changed = false;
            for i in 0..STATIONS {
                if !self.pose.stations[i].grounded {
                    continue;
                }
                let Some(j) = (i + 1..STATIONS).find(|&j| self.pose.stations[j].grounded) else {
                    continue;
                };
                let standing = |k: usize| {
                    let pair = self.g.limbs[k].unwrap();
                    standing_length(
                        self.g.stance,
                        pair.build,
                        self.pose.stations[k].wing_walks,
                        self.p.limb[k],
                    )
                };
                let (si, sj) = (standing(i), standing(j));
                // A foot each, and a step for each between them.
                let need = self.p.limb[i]
                    .add(self.p.limb[j])
                    .mul(fx(3, 20))
                    .add(si.add(sj).mul(fx(3, 20)));
                let gap = self.foot_x(i).sub(self.foot_x(j));
                if gap >= need {
                    continue;
                }
                let short = need.sub(gap).mul(fx(1, 2));
                let root = self.pose.root;
                let pitch = self.pose.pitch;
                let cap = |k: usize, st: Fx| {
                    let hip = self.hip_height(k, root, pitch);
                    st.mul(st)
                        .sub(hip.mul(hip))
                        .max(Fx::ZERO)
                        .sqrt()
                        .min(st.mul(fx(3, 5)))
                };
                let (ci, cj) = (cap(i, si), cap(j, sj));
                let ri = self.pose.stations[i].reach.add(short).min(ci);
                let rj = self.pose.stations[j].reach.sub(short).max(cj.neg());
                if ri != self.pose.stations[i].reach || rj != self.pose.stations[j].reach {
                    self.pose.stations[i].reach = ri;
                    self.pose.stations[j].reach = rj;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// A hopper: hind limbs longer than the fore on a level body.
    fn hop(&mut self) {
        let fore = self.p.limb[0].max(self.p.limb[1]);
        let hind = self.p.limb[2].max(self.p.limb[3]);
        let fore_grounded = self.pose.stations[0].grounded || self.pose.stations[1].grounded;
        let hind_grounded = self.pose.stations[2].grounded || self.pose.stations[3].grounded;
        if self.g.stance == Stance::Level && fore_grounded && hind_grounded && fore > Fx::ZERO {
            self.pose.hop = hind.sub(fore).div(fore).clamp(Fx::ZERO, Fx::ONE);
        }
    }

    /// Carry the head above the back: raise the neck until the head's
    /// centre clears the torso's top line, unless the head is a grazer's.
    fn head(&mut self) {
        let base = match self.g.head {
            HeadKind::Raised => fx(1, 10),
            HeadKind::Low => fx(-3, 25),
            HeadKind::Forward | HeadKind::Merged => Fx::ZERO,
        };
        let mut rise = base;
        if self.g.form.neck > 0 && self.g.head != HeadKind::Merged {
            // **A long neck holds its head high** (vocabulary round): the
            // neck stands at an angle of its own, whatever the back's
            // pitch -- 56, 68 or 79 degrees for the three steps -- and the
            // head is wherever that puts it. Never through the floor:
            // it is above the back.
            let stand = long_neck_angle(self.g);
            self.pose.neck_rise = stand.sub(self.pose.pitch);
            return;
        }
        if matches!(self.g.head, HeadKind::Forward | HeadKind::Raised) {
            // A little above the spine, not clear of the back: on a body as
            // deep as it is wide that drove every neck up to vertical
            // (exploration 0034). A horse's neck at most, a raised head's a
            // little more.
            let arm = self.p.neck_len.add(self.p.head_half);
            let most = if self.g.head == HeadKind::Raised {
                fx(1, 6)
            } else {
                fx(1, 8)
            };
            for _ in 0..25 {
                let lift = arm.mul(sin_turns(self.pose.pitch.add(rise)));
                let above = self.p.half_h.mul(fx(3, 10));
                if lift >= above || self.pose.pitch.add(rise) >= most {
                    break;
                }
                rise = rise.add(fx(1, 100));
            }
            // A raised head's own rise counts against the same limit: on a
            // body already tilted it stood the neck past vertical.
            rise = rise.min(most.sub(self.pose.pitch));
        }
        // And never through the floor: a grazer's head carried low on a
        // short body went into it standing (exploration 0035). The neck
        // leaves near the root's height; the head is held clear of the
        // floor by a tenth of that.
        if self.g.head != HeadKind::Merged {
            let arm = self.p.neck_len.add(self.p.head_half);
            let base = self
                .pose
                .root
                .add(self.p.front.mul(sin_turns(self.pose.pitch)));
            for _ in 0..50 {
                let bottom = base
                    .add(arm.mul(sin_turns(self.pose.pitch.add(rise))))
                    .sub(self.p.head_half);
                if bottom >= self.pose.root.mul(fx(1, 10)) || rise >= Fx::ZERO {
                    break;
                }
                rise = rise.add(fx(1, 100));
            }
        }
        self.pose.neck_rise = rise;
    }
}

/// How far a level body is pitched, in turns, as `(nose down, nose up)`: a
/// bird stands tilted on its two legs; on more, a hyena's back at most. A
/// pitch slider bred in from an upright body stood a four-legged one at
/// sixty degrees (exploration 0034). **A [`Lean`] releases the cap for the
/// body that asks** (vocabulary round): front high a tenth of a turn on
/// four legs and a sixth on two; rear high a fourteenth and an eighth. The
/// side it does not lean keeps the cast's, and with no lean every body is
/// exactly what it was.
pub fn level_pitch_range(g: &Genome) -> (Fx, Fx) {
    let standing = g.pairs().filter(|(_, p)| p.role.grounded()).count();
    let two = standing <= 1;
    let base = if two { fx(1, 9) } else { fx(1, 20) };
    match g.form.lean {
        Lean::Off => (base, base),
        Lean::Up => (base, if two { fx(1, 6) } else { fx(1, 10) }),
        Lean::Down => (if two { fx(1, 8) } else { fx(1, 14) }, base),
    }
}

/// The most a level body is pitched either way, in turns.
fn level_pitch_most(g: &Genome) -> Fx {
    let (down, up) = level_pitch_range(g);
    down.max(up)
}

/// **The torso's pitch before the balance moves it**, in turns, nose up
/// positive: the slider's quarter turn, held to the stance's cap -- and
/// signed by the lean. [`super::shape`] reads it too, so a lean is in the
/// shape distance without a body being solved.
pub fn start_pitch(g: &Genome) -> Fx {
    // The slider's pitch, a quarter turn at one -- but a low-slung
    // body lies flat whatever its slider says: its belly is on
    // the floor and its legs are short.
    let slid = g.sliders.pitch.mul(fx(1, 4));
    if g.stance == Stance::Lowslung {
        slid.min(fx(1, 50))
    } else if g.stance == Stance::Level {
        let (down, up) = level_pitch_range(g);
        match g.form.lean {
            Lean::Down => slid.min(down).neg(),
            _ => slid.min(up),
        }
    } else {
        slid
    }
}

/// How the genome stands. Deterministic: the same genome always gets the
/// same posture.
pub fn posture(g: &Genome) -> Posture {
    stood(g, false)
}

/// How its plan's tubes stand, before any flesh.
pub fn bare(g: &Genome) -> Posture {
    stood(g, true)
}

fn stood(g: &Genome, bare: bool) -> Posture {
    let p = proportions(g);
    let mut stations = [StationPose::default(); STATIONS];
    for st in Station::ALL {
        let i = st.index();
        if let Some(pair) = g.limbs[i] {
            stations[i] = StationPose {
                attach: p.attach[i],
                reach: Fx::ZERO,
                extension: Fx::ZERO,
                grounded: pair.role.grounded(),
                wing_walks: false,
                wing_lean: Fx::ZERO,
                dangles: false,
            };
        }
    }
    let masses = masses(g, &p);
    // Every pair a pair's room from the next, from the hindmost forward:
    // where two stations' natural places are closer than their legs are
    // thick (an upright body's), they stood in one another.
    // Each pair against the next pair ahead of it, over an empty station
    // between them too (exploration 0035).
    let mut behind: Option<usize> = None;
    for k in (0..STATIONS).rev() {
        if g.limbs[k].is_none() {
            continue;
        }
        if let Some(b) = behind {
            let gap = p.girth[b].add(p.girth[k]).mul(Fx::from_int(2));
            if stations[k].attach < stations[b].attach.add(gap) {
                stations[k].attach = stations[b].attach.add(gap);
            }
        }
        behind = Some(k);
    }
    let mut solver = Solver {
        g,
        p,
        masses,
        rng: Rng::new(g.frame_fingerprint()),
        pose: Posture {
            pitch: start_pitch(g),
            root: Fx::ZERO,
            stations,
            drags: false,
            drag_len: Fx::ZERO,
            hop: Fx::ZERO,
            neck_rise: Fx::ZERO,
            com: Fx::ZERO,
            support: (Fx::ZERO, Fx::ZERO),
            balanced: false,
            applied: Applied::default(),
            bellied: false,
            bare,
        },
    };
    if g.stance != Stance::Limbless && g.pair_count() > 0 {
        solver.balance();
    }
    solver.vertical();
    if g.stance == Stance::Level {
        // Either way: nose down on short forelegs too, a hyena's back
        // the other way round at most (exploration 0035).
        let (down, up) = level_pitch_range(g);
        solver.pose.pitch = solver.pose.pitch.clamp(down.neg(), up);
    }
    // The vertical may have pitched it to get every foot down; the feet
    // follow the weight once more.
    solver.feet();
    if g.stance != Stance::Limbless && g.pair_count() > 0 {
        // Clamping the reach, or clearing a wrist from the hind feet, can
        // move the feet off the weight again: the limbs take the
        // difference, the feet settle, and once more for the wrist.
        for _ in 0..2 {
            solver.force();
            solver.feet();
        }
    }
    // Legs too weak for the body, or too short to hold it clear.
    if g.stance != Stance::Limbless
        && (super::plan::leg_strength(g) < super::plan::WEAK_LEGS || !solver.trunk_held())
    {
        solver.rest_on_belly();
    }
    solver.hold_up_dangling();
    if g.stance != Stance::Limbless {
        solver.spread();
    }
    solver.hop();
    solver.head();
    if solver.clear_the_floor() {
        if g.pair_count() > 0 && !solver.pose.bellied {
            // Stood taller or the head raised, the feet follow the weight.
            solver.force();
            solver.feet();
        }
        solver.hold_up_dangling();
    }
    solver.pose.com = solver.masses.com(solver.pose.pitch);
    solver.pose.support = solver.support();
    solver.pose.balanced = g.stance == Stance::Limbless || solver.error() == Fx::ZERO;
    if solver.pose.bellied {
        // A belly on the floor is its own support, end to end.
        solver.pose.support = (solver.p.rear, solver.p.front);
        solver.pose.balanced = true;
    }
    solver.pose
}
