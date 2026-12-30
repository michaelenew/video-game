//! **Where a morph stands, and how it feels about where you are** (2026-12-22,
//! from play: "the morph stands quite far away from me almost always. I want
//! it to feel more like an alive thing, coming close when no danger is around,
//! going and hiding when there is").
//!
//! The one rule for both walkers: the game's morph at heel (`game::heel`) and
//! the morph out of the wreck's cage ([`crate::Kept`], the rig and `--morph`).
//!
//! **Presentation only.** Nothing here is in the `World` and nothing in a
//! fight reads it: a [`Walker`] is kept by whoever draws it and stepped off
//! the world as it is now. A rollback does not rewind it: frames re-simulated
//! are not walked again (it counts `World::frame` forward, never back), and if
//! the re-simulation puts you somewhere else it walks there. Two machines may
//! draw the same morph a step apart, and nothing turns on it.
//!
//! Fixed point, and nothing here allocates (`tests/walk.rs`); only
//! [`Word::say`] does, when the rig wants a change in words.
//!
//! # The moods
//!
//! | Mood | When | What it does |
//! | --- | --- | --- |
//! | [`Mood::Safe`] | nothing that could hurt you is near | stays close, looks at you, now and then goes to sniff something near and comes back |
//! | [`Mood::Wary`] | a creature is near and not after you | tucks in behind you, on the side away from it |
//! | [`Mood::Hiding`] | something is after you | runs behind cover (else well back), low, and stays put |
//! | [`Mood::Caution`] | it has passed | stays where it hid a beat, then comes out |
//!
//! Going into hiding is at once. Every other change waits until the mood has
//! been held `HeelHold` frames, and an easing one until the world has been
//! that quiet for as long.
//!
//! **What is a threat is read off what the creature is doing**: who a monster
//! or a small body is after and whether its pack is hunting, whether a bred
//! creature has a chase on or a move in hand -- never that it merely exists,
//! which in the Underfall (the Brackenmaw somewhere, always) is every frame.

use sim::World;
use sim::arena::{Material, Terrain};
use sim::fixed::{Fx, cos_turns, sin_turns};
use sim::math::{V3, atan2_turns, wide_flat_dist, wide_normalized};
use sim::species::SpeciesId;
use sim::tuning as t;

/// How a morph feels about where you are.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    #[default]
    Safe,
    Wary,
    Hiding,
    Caution,
}

/// The body being walked.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// How far it reaches from where it stands, on the flat (m).
    pub radius: Fx,
    /// Its walk (m/s).
    pub pace: Fx,
}

/// Which way something lies, off the way you face.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Ahead,
    Behind,
    Left,
    Right,
}

/// A change of mood, for whoever tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Word {
    Nuzzles,
    TucksIn,
    Relaxes,
    /// Behind cover (of this stuff), or with none, well back: how far from you.
    Hides {
        cover: Option<Material>,
        covered: bool,
        away: Fx,
        side: Side,
    },
    ComesOut,
}

impl Word {
    pub fn say(&self) -> String {
        match *self {
            Word::Nuzzles => "the little creature nestles against your palm".to_string(),
            Word::TucksIn => "the morph tucks in close behind you".to_string(),
            Word::Relaxes => "the morph relaxes".to_string(),
            Word::ComesOut => "the morph comes out".to_string(),
            Word::Hides {
                cover,
                covered,
                away,
                side,
            } => {
                let how = match (covered, cover) {
                    (false, _) => "the morph backs well off, low".to_string(),
                    (true, Some(Material::Rock)) => "the morph hides behind the rock".to_string(),
                    (true, Some(Material::Stone)) => "the morph hides behind the stone".to_string(),
                    (true, _) => "the morph hides behind cover".to_string(),
                };
                let side = match side {
                    Side::Ahead => "ahead",
                    Side::Behind => "behind you",
                    Side::Left => "left",
                    Side::Right => "right",
                };
                let m = (away.raw() + (1 << 15)) >> 16;
                format!("{how}, {m} m {side}")
            }
        }
    }
}

/// How alarming the world is, and where from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Threat {
    /// 0 nothing, 1 near, 2 after you.
    pub level: u8,
    /// Where the worst of it stands (its feet).
    pub at: V3,
}

/// One seat's morph, on the floor.
#[derive(Clone, Copy, Debug, Default)]
pub struct Walker {
    /// Where it stands, in the world's coordinates.
    pub at: V3,
    /// Turns from `+x` toward `+z`.
    pub facing: Fx,
    pub mood: Mood,
    /// Moving this step.
    pub going: bool,
    /// Its pace this step, as a share of its walk: nought standing.
    pub urge: Fx,
    /// Put beside its player yet.
    pub placed: bool,
    /// Where it hides, while it does.
    pub spot: V3,
    /// Something is between the spot and what it hides from.
    pub covered: bool,
    /// The frame the mood began.
    since: u32,
    /// The last frame anything was near, and after you.
    near_at: u32,
    after_at: u32,
    /// The frame it last looked for a better place to hide.
    looked: u32,
    /// The frame it was last stepped.
    last: u32,
    /// What the world's coordinates were then.
    origin: V3,
    /// Gone to sniff something: where, and until when.
    wander: Option<(V3, u32)>,
    wandered: u32,
    /// Frame of the offer and the original waiting place.
    greeting: Option<(u32, V3)>,
    /// Which way round it last went, so that it keeps to it rather than
    /// dither in front of a rock: `-1` or `1` (nought, not yet).
    round: i32,
}

/// Where a morph is put beside its player: a step back and to the side.
pub fn beside(pos: V3) -> V3 {
    V3::new(pos.x.sub(Fx::ONE), pos.y, pos.z.sub(Fx::ONE))
}

fn flat(v: V3) -> V3 {
    V3::new(v.x, Fx::ZERO, v.z)
}

/// The flat unit vector from `a` to `b`, or `or` when they are on top of one
/// another.
fn toward(a: V3, b: V3, or: V3) -> V3 {
    let d = flat(b.sub(a));
    if d.flat_len().raw() < 64 {
        or
    } else {
        wide_normalized(d)
    }
}

fn turn(d: V3, turns: Fx) -> V3 {
    let (c, s) = (cos_turns(turns), sin_turns(turns));
    V3::new(
        d.x.mul(c).sub(d.z.mul(s)),
        Fx::ZERO,
        d.x.mul(s).add(d.z.mul(c)),
    )
}

/// **Is anything after `seat`, or near it?** `held` is how alarmed the morph
/// already is: what it is alarmed by must get `HeelRelease` further off
/// before it lets go.
pub fn threat(w: &World, seat: usize, held: u8) -> Threat {
    let me = w.players[seat].pos;
    let slack = |level: u8| {
        if held >= level {
            t::heel_release()
        } else {
            Fx::ZERO
        }
    };
    let after = t::heel_danger_reach().add(slack(2));
    let near = t::heel_wary_reach().add(slack(1));
    let mut worst = Threat { level: 0, at: me };
    let mut best = Fx::MAX;
    let mut see = |at: V3, hunting: bool| {
        let d = wide_flat_dist(at, me);
        let level = if hunting && d.raw() <= after.raw() {
            2
        } else if d.raw() <= near.raw() {
            1
        } else {
            return;
        };
        if level > worst.level || level == worst.level && d.raw() < best.raw() {
            worst = Threat { level, at };
            best = d;
        }
    };
    for m in w.monsters.iter().flatten().filter(|m| m.alive()) {
        // The Brackenmaw working its loop is after nobody here; any other
        // creature is after you once it has noticed you.
        let awake = if m.species == SpeciesId::BRACKENMAW {
            !sim::species::brackenmaw::at_its_loop(m)
        } else {
            m.brain.grace == 0
        };
        see(m.pos, awake);
    }
    let pack = w.pack.as_ref().map(|p| p.mood);
    for c in w.critters.iter().filter(|c| c.alive()) {
        let striking = matches!(
            c.state,
            sim::critter::is::STARTUP | sim::critter::is::ACTIVE
        );
        let hunting = pack == Some(sim::pack::mood::HUNTING) || striking && c.target == seat as u8;
        see(c.pos, hunting);
    }
    for l in w.bred.live.iter().filter(|l| l.alive()) {
        // A chase on, or a move in hand (`Live::act` 3).
        see(l.pos(), l.brain.pursuit.chasing() || l.act == 3);
    }
    worst
}

/// Is `p` inside a box too tall to step onto, from a floor at `y`?
fn blocked(terrain: &Terrain, p: V3, y: Fx, radius: Fx) -> bool {
    let pad = radius.min(Fx::ONE).mul(Fx::ratio(1, 2));
    let step = y.add(Fx::ratio(3, 5));
    terrain.around(p, pad.add(Fx::ONE)).any(|s| {
        p.x.raw() > s.min.x.sub(pad).raw()
            && p.x.raw() < s.max.x.add(pad).raw()
            && p.z.raw() > s.min.z.sub(pad).raw()
            && p.z.raw() < s.max.z.add(pad).raw()
            && s.max.y.raw() > step.raw()
            && s.min.y.raw() < y.add(Fx::ONE).raw()
    })
}

fn floor_at(terrain: &Terrain, p: V3, y: Fx) -> V3 {
    let under = terrain.ground_under(V3::new(p.x, y.add(Fx::ratio(6, 5)), p.z));
    V3::new(p.x, under, p.z)
}

/// The heights a hiding body is looked for at.
fn heights(radius: Fx) -> [Fx; 2] {
    let top = radius.add(radius).max(Fx::ratio(3, 5)).min(Fx::ratio(8, 5));
    [Fx::ratio(3, 10), top]
}

/// Can something at `threat` see a body standing at `spot`?
pub fn seen_from(w: &World, terrain: &Terrain, threat: V3, spot: V3, radius: Fx) -> bool {
    let stones = sim::stones::gather(&w.players);
    let scene = sim::aim::Scene {
        stones: &stones,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: terrain,
    };
    let eye = V3::new(threat.x, threat.y.add(t::heel_threat_eye()), threat.z);
    heights(radius)
        .iter()
        .any(|h| sim::aim::line_clear(eye, V3::new(spot.x, spot.y.add(*h), spot.z), &scene))
}

/// What the nearest cover to `spot` is made of.
fn cover_stuff(terrain: &Terrain, spot: V3, radius: Fx) -> Option<Material> {
    let reach = radius.add(Fx::from_int(3));
    terrain
        .around(spot, reach)
        .filter(|s| s.max.y.raw() > spot.y.add(Fx::ratio(1, 2)).raw())
        .map(|s| {
            let near = V3::new(
                spot.x.max(s.min.x).min(s.max.x),
                spot.y,
                spot.z.max(s.min.z).min(s.max.z),
            );
            (wide_flat_dist(near, spot), s.material)
        })
        .filter(|(d, _)| d.raw() <= reach.raw())
        .min_by_key(|(d, _)| d.raw())
        .map(|(_, m)| m)
}

impl Walker {
    /// Put beside its player, at peace.
    pub fn place(&mut self, w: &World, at: V3, facing: V3) {
        *self = Walker {
            at,
            facing: atan2_turns(facing.z, facing.x),
            placed: true,
            since: w.frame,
            looked: w.frame,
            last: w.frame,
            wandered: w.frame,
            near_at: w.frame,
            after_at: w.frame,
            origin: w.map_origin(),
            spot: at,
            ..Walker::default()
        };
    }

    /// The world moved into the next place's coordinates: move with it. A
    /// step does this; a caller that writes `at` without one does it first.
    pub fn follow_origin(&mut self, w: &World) {
        let o = w.map_origin();
        if o != self.origin {
            let by = self.origin.sub(o);
            self.at = self.at.add(by);
            self.spot = self.spot.add(by);
            if let Some((_, at)) = self.greeting.as_mut() {
                *at = at.add(by);
            }
            if let Some((p, _)) = self.wander.as_mut() {
                *p = p.add(by);
            }
            self.origin = o;
        }
    }

    pub(crate) fn greet(&mut self) {
        self.greeting = Some((self.last, self.at));
    }

    /// Seconds from the hand offer, shared by the drawn arm and floating body.
    pub fn greeting(&self) -> Option<f32> {
        self.greeting
            .map(|(start, _)| (self.last - start) as f32 / sim::TICK_HZ as f32)
    }

    /// Find somewhere to hide from `from`, and go there.
    fn find_cover(&mut self, w: &World, terrain: &Terrain, me: V3, from: V3, body: Body) {
        let reach = t::heel_cover();
        let clear = body.radius.add(Fx::ONE);
        let my_gap = wide_flat_dist(me, from);
        let mut best: Option<(Fx, V3)> = None;
        for ring in 1..=3 {
            let r = reach.mul(Fx::ratio(ring, 3)).add(body.radius);
            for k in 0..16 {
                let dir = turn(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), Fx::ratio(k, 16));
                let p = floor_at(terrain, me.add(dir.scale(r)), me.y);
                // Not up or down a cliff, not inside a box, not up against
                // what it hides from, not over a pit.
                if p.y.sub(me.y).abs().raw() > Fx::from_int(3).raw()
                    || blocked(terrain, p, p.y, body.radius)
                    || wide_flat_dist(p, from).raw() < clear.add(Fx::from_int(3)).raw()
                    || !sim::aim::standable(p, terrain)
                    || seen_from(w, terrain, from, p, body.radius)
                {
                    continue;
                }
                let mut cost =
                    wide_flat_dist(self.at, p).add(Fx::from_raw(wide_flat_dist(me, p).raw() / 2));
                // Rather not between you and it.
                if wide_flat_dist(p, from).raw() < my_gap.raw() {
                    cost = cost.add(Fx::from_int(6));
                }
                if best.is_none_or(|(c, _)| cost.raw() < c.raw()) {
                    best = Some((cost, p));
                }
            }
        }
        match best {
            Some((_, p)) => {
                self.spot = p;
                self.covered = true;
            }
            None => {
                // Nothing to get behind: well back, and stay there.
                let away = toward(from, me, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
                let far = t::morph_follow_fight().add(body.radius);
                let mut spot = floor_at(terrain, me.add(away.scale(far)), me.y);
                // Round to one side if that is into a wall or over a drop.
                for k in [1, -1, 2, -2, 3, -3] {
                    if !blocked(terrain, spot, spot.y, body.radius)
                        && spot.y.sub(me.y).abs().raw() <= Fx::from_int(4).raw()
                        && sim::aim::standable(spot, terrain)
                    {
                        break;
                    }
                    let dir = turn(away, Fx::ratio(k, 12));
                    spot = floor_at(terrain, me.add(dir.scale(far)), me.y);
                }
                self.spot = spot;
                self.covered = false;
            }
        }
    }

    fn hides_word(&self, w: &World, terrain: &Terrain, seat: usize, body: Body) -> Word {
        let p = &w.players[seat];
        let ahead = toward(V3::ZERO, p.facing, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
        let right = V3::new(ahead.z.neg(), Fx::ZERO, ahead.x);
        let d = flat(self.spot.sub(p.pos));
        let (f, r) = (d.dot(ahead), d.dot(right));
        let side = if f.abs().raw() >= r.abs().raw() {
            if f.raw() >= 0 {
                Side::Ahead
            } else {
                Side::Behind
            }
        } else if r.raw() >= 0 {
            Side::Right
        } else {
            Side::Left
        };
        Word::Hides {
            cover: self
                .covered
                .then(|| cover_stuff(terrain, self.spot, body.radius))
                .flatten(),
            covered: self.covered,
            away: wide_flat_dist(p.pos, self.spot),
            side,
        }
    }

    /// The mood, for this frame's threat.
    fn feel(
        &mut self,
        w: &World,
        terrain: &Terrain,
        seat: usize,
        body: Body,
        threat: Threat,
    ) -> Option<Word> {
        let now = w.frame;
        let me = w.players[seat].pos;
        let hold = t::heel_hold() as u32;
        let held = now.wrapping_sub(self.since);
        if threat.level >= 1 {
            self.near_at = now;
        }
        if threat.level >= 2 {
            self.after_at = now;
        }
        let change = |me: &mut Walker, mood: Mood| {
            me.mood = mood;
            me.since = now;
            me.wander = None;
            me.wandered = now;
        };
        if threat.level >= 2 {
            match self.mood {
                Mood::Hiding => {}
                // It never came out: back to it, without a word.
                Mood::Caution => change(self, Mood::Hiding),
                Mood::Safe | Mood::Wary => {
                    change(self, Mood::Hiding);
                    self.looked = now;
                    self.find_cover(w, terrain, me, threat.at, body);
                    return Some(self.hides_word(w, terrain, seat, body));
                }
            }
            return None;
        }
        match self.mood {
            Mood::Hiding => {
                if held >= hold && now.wrapping_sub(self.after_at) >= hold {
                    change(self, Mood::Caution);
                }
            }
            Mood::Caution => {
                if held >= t::heel_caution().max(t::heel_hold()) as u32 {
                    let next = if threat.level >= 1 {
                        Mood::Wary
                    } else {
                        Mood::Safe
                    };
                    change(self, next);
                    return Some(Word::ComesOut);
                }
            }
            Mood::Safe => {
                if threat.level >= 1 && held >= hold {
                    change(self, Mood::Wary);
                    return Some(Word::TucksIn);
                }
            }
            Mood::Wary => {
                if held >= hold && now.wrapping_sub(self.near_at) >= hold {
                    change(self, Mood::Safe);
                    return Some(Word::Relaxes);
                }
            }
        }
        None
    }

    /// **The frames since it was last stepped**, walked: its mood, then its
    /// feet. `things` is what lies about for it to sniff at.
    ///
    /// Returns a change of mood, the frame it happens.
    pub fn step(
        &mut self,
        w: &World,
        seat: usize,
        body: Body,
        things: impl Iterator<Item = V3> + Clone,
    ) -> Option<Word> {
        let p = &w.players[seat];
        if !self.placed {
            self.place(w, beside(p.pos), p.facing);
        }
        self.follow_origin(w);
        // A restart, or a rewind: start its clocks over where it stands.
        if w.frame < self.last {
            self.place(w, self.at, p.facing);
        }
        let frames = (w.frame - self.last).min(8) as i32;
        self.last = w.frame;
        if frames == 0 {
            return None;
        }
        let terrain = w.terrain();
        let me = p.pos;
        let held = match self.mood {
            Mood::Safe => 0,
            Mood::Wary => 1,
            Mood::Hiding | Mood::Caution => 2,
        };
        let threat = threat(w, seat, held);

        // Left a long way behind (a jump, a fall, a seam): it catches up.
        let gap = wide_flat_dist(self.at, me);
        let lost = gap.raw() > t::morph_catch_up().add(body.radius).raw();
        if lost {
            self.at = floor_at(&terrain, beside(me), me.y);
            self.wander = None;
        }
        let word = self.feel(w, &terrain, seat, body, threat);
        let gap = wide_flat_dist(self.at, me);

        // Hiding, it looks again only now and then: if it can be seen, if the
        // thing has come to it, or if you have gone.
        if self.mood == Mood::Hiding
            && word.is_none()
            && (lost || w.frame.wrapping_sub(self.looked) >= t::heel_hold() as u32)
        {
            let gone = wide_flat_dist(self.spot, me).raw() > t::heel_leash().add(body.radius).raw();
            let found = threat.level >= 2
                && (wide_flat_dist(self.spot, threat.at).raw()
                    < body.radius.add(Fx::from_int(4)).raw()
                    || self.covered && seen_from(w, &terrain, threat.at, self.spot, body.radius));
            let bare = !self.covered && threat.level >= 2;
            if lost || gone || found || bare {
                self.looked = w.frame;
                let was = (self.spot, self.covered);
                self.find_cover(w, &terrain, me, threat.at, body);
                // Still nothing to get behind: no reason to shuffle about.
                if bare && !lost && !gone && !found && !self.covered {
                    (self.spot, self.covered) = was;
                }
            }
        }

        let near = t::morph_follow().add(body.radius);
        let ahead = toward(V3::ZERO, p.facing, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
        let right = V3::new(ahead.z.neg(), Fx::ZERO, ahead.x);
        // From the wagon to the open left hand, then out to that side
        // where the hunter can see it follow. A hunt always takes priority.
        if let Some((start, from)) = self.greeting {
            let age = w.frame - start;
            let touch = sim::TICK_HZ * 3 / 4;
            let release = sim::TICK_HZ * 3 / 2;
            if age < release + sim::TICK_HZ
                && !lost
                && self.mood != Mood::Hiding
                && p.health > 0
                && matches!(p.action, sim::state::Action::Free)
                && w.morphs[seat].meals == 0
                && p.class == sim::Class::Recruit
            {
                let ease = |n: u32, length: u32| {
                    let t = Fx::ratio(n.min(length) as i32, length as i32);
                    t.mul(t).mul(Fx::from_int(3).sub(t.add(t)))
                };
                let palm = me
                    .sub(right.scale(Fx::ratio(8, 10)))
                    .add(ahead.scale(Fx::ratio(4, 10)));
                let side = me.sub(right.scale(near));
                self.at = from.add(palm.sub(from).scale(ease(age, touch))).add(
                    side.sub(palm)
                        .scale(ease(age.saturating_sub(release), sim::TICK_HZ)),
                );
                let to = me.sub(self.at);
                self.facing = atan2_turns(to.z, to.x);
                self.going = age < touch || age > release;
                self.urge = if self.going { Fx::ONE } else { Fx::ZERO };
                return if age >= touch && age - touch < frames as u32 {
                    Some(Word::Nuzzles)
                } else {
                    word
                };
            }
            self.greeting = None;
        }
        // **Its side of you is the one it is on**: the camera is behind you,
        // so behind is the one place a big body hides you.
        let side = if flat(self.at.sub(me)).dot(right).raw() < 0 {
            V3::ZERO.sub(right)
        } else {
            right
        };

        if self.mood == Mood::Safe {
            self.wander_about(w, &terrain, me, near, body, things);
        }

        // Where it is going, and how close to it counts as there.
        let settled = Fx::ratio(3, 10);
        let (goal, start) = match self.mood {
            Mood::Safe => match self.wander {
                Some((at, _)) => (at, settled),
                None => {
                    let goal = me.add(side.scale(near));
                    // Near enough is near enough: it stands until you have
                    // gone, or walk into it.
                    let off = gap.raw() > near.add(Fx::ratio(1, 2)).raw()
                        || gap.raw() < body.radius.add(Fx::ratio(1, 2)).raw();
                    let start = if off { settled } else { Fx::MAX };
                    (goal, start)
                }
            },
            Mood::Wary => {
                let mut dir = toward(threat.at, me, V3::ZERO.sub(ahead));
                if threat.level == 0 {
                    dir = toward(me, self.at, side);
                } else if body.radius.raw() > Fx::ONE.raw() && dir.dot(ahead).raw() < 0 {
                    // A big one straight behind you would fill the camera.
                    dir = toward(V3::ZERO, dir.add(side), side);
                }
                let goal = me.add(dir.scale(t::heel_tuck().add(body.radius)));
                (goal, Fx::ratio(3, 5))
            }
            Mood::Hiding | Mood::Caution => {
                // **On a leash** (2026-12-28): the cover it ran to stays where it
                // is, but the spot it holds is drawn in to `HeelCover` of you
                // when you walk on, so it is never left behind its cover far
                // out of sight (and a feeding reaches it wherever it is:
                // `Kept::feed_at`).
                let leash = t::heel_cover();
                let off = wide_flat_dist(self.spot, me);
                if off.raw() > leash.raw() {
                    let dir = toward(me, self.spot, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
                    self.spot = floor_at(&terrain, me.add(dir.scale(leash)), me.y);
                }
                (self.spot, settled)
            }
        };
        let off = wide_flat_dist(self.at, goal);
        let start = if self.going {
            settled.min(start)
        } else {
            start
        };
        self.going = off.raw() > start.raw();
        if !self.going {
            self.urge = Fx::ZERO;
            // Standing, it watches you.
            let to = flat(me.sub(self.at));
            self.facing = atan2_turns(to.z, to.x);
            self.at = floor_at(&terrain, self.at, self.at.y);
            return word;
        }
        let dt = Fx::ratio(frames, sim::TICK_HZ as i32);
        // Faster the further off it is, up to its hurry; running when it
        // hides or has been left behind.
        let urge = Fx::ONE
            .add(off.div(t::morph_follow().max(Fx::ratio(1, 10))))
            .min(t::morph_hurry());
        let mut speed = body.pace.mul(urge);
        let running = self.mood == Mood::Hiding || gap.raw() > near.add(near).raw();
        if running {
            speed = speed.max(t::heel_run());
        } else if self.wander.is_some() {
            speed = body.pace.mul(Fx::ratio(3, 5));
        }
        let step = speed.mul(dt).min(off);
        let want = toward(self.at, goal, ahead);
        // Round what it cannot step onto, unless it is going up to it.
        let mut dir = want;
        if goal.y.raw() <= self.at.y.add(Fx::ratio(3, 5)).raw() {
            let look = step.max(Fx::ratio(4, 5));
            let way = if self.round < 0 { -1 } else { 1 };
            for k in [0, 1, 2, 3, -1, -2, -3] {
                let d = turn(want, Fx::ratio(k * way, 8));
                if !blocked(&terrain, self.at.add(d.scale(look)), self.at.y, body.radius) {
                    dir = d;
                    if k != 0 {
                        self.round = way * k.signum();
                    }
                    break;
                }
            }
        }
        self.facing = atan2_turns(dir.z, dir.x);
        self.urge = speed.div(body.pace.max(Fx::ratio(1, 10)));
        self.at = floor_at(&terrain, self.at.add(dir.scale(step)), self.at.y);
        word
    }

    /// At peace and settled, now and then: a few steps to something near, a
    /// while there, and back.
    fn wander_about(
        &mut self,
        w: &World,
        terrain: &Terrain,
        me: V3,
        near: Fx,
        body: Body,
        things: impl Iterator<Item = V3> + Clone,
    ) {
        let now = w.frame;
        let reach = t::heel_wander_reach().add(body.radius);
        if let Some((at, until)) = self.wander {
            // You have gone, or it has had its sniff.
            if wide_flat_dist(at, me).raw() > reach.add(Fx::ONE).raw() || now >= until {
                self.wander = None;
                self.wandered = now;
            } else if wide_flat_dist(self.at, at).raw() <= Fx::ratio(3, 10).raw() {
                let stay = now + t::heel_wander_stay() as u32;
                if until > stay {
                    self.wander = Some((at, stay));
                }
            }
            return;
        }
        if now.wrapping_sub(self.wandered) < t::heel_wander_every() as u32
            || wide_flat_dist(self.at, me).raw() > near.add(Fx::ONE).raw()
        {
            return;
        }
        self.wandered = now;
        let gap = |p: V3| wide_flat_dist(p, me);
        let thing = things
            .filter(|p| gap(*p).raw() <= reach.raw())
            .min_by_key(|p| gap(*p).raw());
        // Nothing lying near: a few steps somewhere, another way each time.
        let at = thing.unwrap_or_else(|| {
            let roll = (now / 7).wrapping_mul(40503) >> 4;
            let dir = turn(
                V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                Fx::from_raw((roll & 0xFFFF) as i32),
            );
            me.add(dir.scale(near.add(Fx::ONE).min(reach)))
        });
        let at = floor_at(terrain, at, me.y);
        if at.y.sub(me.y).abs().raw() <= Fx::ONE.raw()
            && !blocked(terrain, at, at.y, body.radius)
            && sim::aim::standable(at, terrain)
        {
            self.wander = Some((at, now + t::heel_wander_every() as u32));
        }
    }

    /// Gone off to sniff at something.
    pub fn wandering(&self) -> bool {
        self.wander.is_some()
    }

    /// Low: hiding, or waiting to come out.
    pub fn low(&self) -> bool {
        matches!(self.mood, Mood::Hiding | Mood::Caution)
    }
}
