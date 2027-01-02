//! **The bot: intents from the tester, the moment-to-moment from here.**
//!
//! A blind tester can say what it wants -- `go waterfall`, `climb course`,
//! `get away from m0`, `fight c3` -- and is poor at holding a stick for it. The
//! bot plays the stick: it routes over the ground (the planner's rehearsed
//! legs, `path.rs`, on the same hand governor every input goes through), hops
//! what a body of the class can hop (the class's own measured jump,
//! `jump.rs`), and **kicks out** to the tester when something happens, with a
//! picture (every reply that ends time has one) and the reason in plain words
//! with sizes.
//!
//! **It is as blind as the tester.** It targets only what has been on the
//! tester's screen and routes only over ground that has (`seen.rs`): a way
//! that would begin at, or pass through, ground nobody has looked at is not
//! quietly found -- it is told, with where it is, and the tester looks there
//! first. That is what the walks are *for*: can a player see the way? A bot
//! that found it would answer for the harness.
//!
//! Nothing here aims. The crosshair is only the direction of travel; a fight
//! is `do attack`'s own hands (`hunt::Hands`, `aim::look_onto_closely`).
//!
//! **A clumsier hand** is `skill <0-100>` (`hand.rs`): mistakes put into the inputs just
//! before the hand governor, so a person's mistimed hop is what is played; 100 is untouched.

use sim::fixed::Fx;
use sim::{Input, V3};

use crate::observe::{Ent, Landmark};
use crate::path::{Opts, Path, Stop};
use crate::seen::side_words;
use crate::{Kind, Session, err, flat_gap, frames_of, m};

/// A bot's walk stops this long without getting nearer (seconds).
const SLOW_S: u32 = 10;
/// A bot standing still this long (frames) while its leg wants to move.
const STALL: u32 = 300;
/// Frames a newcomer waits for the others that come in with it.
const CROWD: u32 = 30;
/// Beyond this (metres) a harmless, standing creature of a kind that has
/// already stopped a walk does not stop another.
const QUIET_FAR: f32 = 100.0;
/// Frames a newcomer is watched before it is called standing.
const QUIET_WATCH: u32 = 20;
/// Standing or grazing moves slower than this, metres a second.
const QUIET_SPEED: f32 = 0.5;

/// A newcomer waiting for the walk's verdict.
struct Newcomer {
    ent: Option<Ent>,
    text: String,
    /// Where it was when it came into view, and when.
    at: V3,
    frame: u32,
}

/// Do the words the screen has for it say it is going somewhere or at something?
fn busy(doing: &str) -> bool {
    [
        "WINDUP", "STRIKING", "walking", "running", "fleeing", "creeping", "rushing",
    ]
    .iter()
    .any(|w| doing.contains(w))
}
/// A drop this far, unplanned, is a fall (metres).
const FALL: f32 = 2.5;
/// How near a landmark counts as having gone to it, metres.
const LANDMARK_ARRIVE: f32 = 20.0;
/// How far above or below a landmark's foot a walker may be and have arrived there, metres.
pub(crate) const LANDMARK_LEVEL: f32 = 6.0;
/// Times in one run a way is sought again when a stretch of it fails.
const WAYS: u32 = 3;
/// Further than this, metres, a go that may swim has its whole way planned.
const FAR_SWIM: f32 = 30.0;
/// How far over the place gone down to still counts as down, metres.
const UNDER: f32 = 0.6;
/// How near a place or a body counts as there, metres.
const ARRIVE: f32 = 2.5;
/// Water this deep over the feet (metres, over the waist) is left before the walk goes on: a
/// body on a shelf in the lake has no landing round it that a walk makes.
const WAIST_DEEP: f32 = 0.9;
/// ... and the swim out is done when the feet are in less than this.
const WAIST_OUT: f32 = 0.5;
/// The longest a swim out of deep water is given (frames).
const SWIM_OUT_FRAMES: u32 = 900;
/// A swim out that has come no nearer for this long (frames) is given up.
const SWIM_STALL: u32 = 240;
/// A landmark is climbed to from within this, metres (flat); from further it is walked to first.
const CLIMB_FROM: f32 = 150.0;
/// A stone standing no more than this out of deep water is left by swimming, once a climb
/// has found nothing higher from it.
const AWASH: f32 = 1.0;
/// A run that ends this far (metres, flat) from where it began has walked.
const WALKED: f32 = 3.0;
/// Ground this near (metres) a spot a climb was given up from is that spot.
const SPENT: f32 = 4.0;
/// Frames between looks at what is on the screen for a landmark not seen before.
const LOOK_EVERY: u32 = 20;
/// A landmark this far over anything under it is up in the roof: not walked to.
const OVERHEAD: f32 = 20.0;
/// The height a climb past its landmark's top asks for, metres: over anything there is.
const NO_TOP: f32 = 1000.0;

/// Which verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Verb {
    Go,
    Climb,
    Away,
}

/// What an intent is about.
#[derive(Clone, Debug)]
pub(crate) struct Target {
    /// What the tester called it.
    label: String,
    /// Map coordinates, flat (the `y` is the ground's, when known).
    at: V3,
    /// How near is there, metres.
    arrive: f32,
    /// A creature, if it is one.
    ent: Option<Ent>,
    /// For a climb: how high it stands, metres in map coordinates.
    top: Option<f32>,
    /// A named place on the map the tester may say `x z` of: its ground must
    /// have been seen.
    plain: bool,
    /// Which one a landmark's name came to, and how far: said before the walk.
    said: Option<String>,
}

impl Target {
    /// What the tester would type for it (`strip.rs`, the intent in hand).
    pub(crate) fn words(&self) -> String {
        match self.ent {
            Some(e) => e.label(),
            // `down` is the one place with words of its own to say.
            None if self.plain && self.said.is_some() => "down".into(),
            None => self.label.clone(),
        }
    }

    pub(crate) fn forget_said(&mut self) {
        // `down` keeps its mark in `words` by an empty one.
        self.said = self
            .said
            .take()
            .filter(|_| self.plain)
            .map(|_| String::new());
    }
}

/// `x z`, `x,z` or `@x,z`: the numbers of a place.
pub(crate) fn place_of(spec: &str) -> Option<[f32; 2]> {
    let nums: Vec<f32> = spec
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .map(|t| t.trim_start_matches('@').parse::<f32>().ok())
        .collect::<Option<_>>()?;
    match nums[..] {
        [x, z] if x.is_finite() && z.is_finite() => Some([x, z]),
        _ => None,
    }
}

/// How a bot's run ended.
struct Out {
    /// The `woke:` reason.
    reason: &'static str,
    /// In plain words, with sizes.
    why: String,
}

/// Where a walk stops when the jumps are the tester's own.
pub(crate) const YOURS: &str =
    "a jump from here on is yours (`hop`); in this session `go` only walks";

impl Session {
    /// `go`, `climb`, `get away`: `args` are what follow the verb.
    pub(crate) fn bot_command(&mut self, verb: Verb, args: &[&str]) -> String {
        if let Err(e) = self.can_run() {
            return e;
        }
        let usage = match verb {
            Verb::Go => {
                "go <target> [swim] [30s]: a creature (c3), a landmark name, <x> <z>, or `down` (the last lower place you stood)"
            }
            Verb::Climb => "climb <target> [30s]: take the stones and steps up toward it",
            Verb::Away => "get away [from <creature>] [10s]",
        };
        let mut cap = match verb {
            Verb::Go => 90 * 60,
            Verb::Climb => 60 * 60,
            Verb::Away => 20 * 60,
        };
        let mut swim = false;
        let mut words: Vec<&str> = Vec::new();
        for a in args {
            if *a == "swim" && verb == Verb::Go {
                swim = true;
            } else if a.ends_with('s') && a[..a.len() - 1].parse::<f32>().is_ok() {
                match frames_of(a) {
                    Some(n) => cap = n,
                    None => return err("usage", format!("`{a}` is not a time"), usage),
                }
            } else {
                words.push(a);
            }
        }
        if verb == Verb::Away && words.first() == Some(&"from") {
            words.remove(0);
        }
        let spec = words.join(" ");
        let target = if verb == Verb::Away && spec.is_empty() {
            None
        } else if spec.is_empty() {
            return err("usage", "where to?", usage);
        } else {
            match self.resolve_target(&spec, verb == Verb::Climb) {
                Ok(t) => Some(t),
                Err(e) => return e,
            }
        };
        self.run_bot(verb, target, swim, cap)
    }

    /// What the tester named, if it has been on their screen.
    fn resolve_target(&self, spec: &str, climbing: bool) -> Result<Target, String> {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let seen_hint =
            "`obs` and `look` show what is on your screen; a thing must have been on it";
        // A creature.
        if let Some(ent) = Ent::parse(spec) {
            let Some(v) = self.locate(Some(ent)) else {
                return Err(err(
                    "no_target",
                    format!("{spec} is not on your screen and not remembered"),
                    seen_hint,
                ));
            };
            let at = v.pos.add(o);
            return Ok(Target {
                label: format!("{} ({})", ent.label(), v.name),
                at,
                arrive: ARRIVE.max(3.0),
                ent: Some(ent),
                top: climbing.then(|| m(at.y) + 4.0),
                plain: false,
                said: None,
            });
        }
        // A place: `x z`, `x,z` or `@x,z` (the numbers `obs` prints).
        if let Some(nums) = place_of(spec) {
            let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
            let ground = self.w.terrain().ground_under(V3::new(
                f(nums[0]).sub(o.x),
                me.y.add(Fx::from_int(3)),
                f(nums[1]).sub(o.z),
            ));
            let at = V3::new(f(nums[0]), ground.add(o.y), f(nums[1]));
            return Ok(Target {
                label: format!("{:.0},{:.0}", nums[0], nums[1]),
                at,
                // Generic coordinate tolerance can stop just outside an
                // interaction, especially with rounded screen coordinates.
                arrive: if sim::harrow::is(self.w.arena)
                    && self.w.standing_course().is_none()
                    && sim::harrow::camp::hunter_at(at).is_some()
                    || sim::harrow::is(self.w.arena) && {
                        let t = sim::harrow::TEACHER;
                        (nums[0] * 100. - t.x as f32).abs() <= t.radius as f32
                            && (nums[1] * 100. - t.z as f32).abs() <= t.radius as f32
                    } {
                    1.25
                } else {
                    ARRIVE
                },
                ent: None,
                top: climbing.then(|| m(ground.add(o.y))),
                plain: true,
                said: None,
            });
        }
        // The way back down: the last place stood on that is lower than here and can be
        // walked away from, so one asking comes right down; where none is, the last lower one.
        if matches!(spec, "down" | "back") {
            let open = |p: [f32; 3]| {
                crate::reach::open_ground(&self.w, V3::new(fx(p[0]), fx(p[1]), fx(p[2])).sub(o))
            };
            let here = m(me.y.add(o.y));
            let Some(p) = self
                .mem
                .lower_where(here, open)
                .or_else(|| self.mem.lower_than(here))
            else {
                return Err(err(
                    "no_target",
                    "there is no lower place you have stood on",
                    "`go <x> <z>`, or a name from the `landmarks:` line",
                ));
            };
            return Ok(Target {
                label: "the stone you came from".into(),
                at: V3::new(fx(p[0]), fx(p[1]), fx(p[2])),
                arrive: ARRIVE,
                ent: None,
                top: None,
                plain: true,
                said: Some(format!(
                    "the stone you came from: {}, {:.0} m down",
                    self.distance_words(p[0], p[2]),
                    m(me.y.add(o.y)) - p[1]
                )),
            });
        }
        // A landmark by name, the nearest one of that name that has been seen.
        let want = spec.to_lowercase();
        let table = self.landmark_table();
        let named: Vec<&Landmark> = table.iter().filter(|l| l.name == want).collect();
        let best = named
            .iter()
            .filter(|l| self.mem.landmark_seen(l))
            .min_by(|a, b| {
                let g = |l: &Landmark| {
                    (l.foot[0] - m(me.x.add(o.x))).hypot(l.foot[2] - m(me.z.add(o.z)))
                };
                g(a).total_cmp(&g(b))
            });
        // One answer for a name never seen and a name that is nothing.
        let Some(lm) = best else {
            return Err(err(
                "no_target",
                format!("`{spec}` is not a creature, a landmark you have seen, or a place"),
                "a creature id from `obs` (c3), a name from the `landmarks:` line, or <x> <z>",
            ));
        };
        // Which one: the name is shared, so the walker is told which it came to. Only
        // what the walker has seen is said of: never a count or a place of one unseen.
        let seen_count = named.iter().filter(|l| self.mem.landmark_seen(l)).count();
        let said = if seen_count > 1 {
            format!(
                "{}: the nearest you have seen, {}",
                lm.name,
                self.distance_words(lm.foot[0], lm.foot[2])
            )
        } else {
            format!(
                "{}: the one you saw {}",
                lm.name,
                self.distance_words(lm.foot[0], lm.foot[2])
            )
        };
        // The point of it nearest the walker along its width.
        let mx = m(me.x.add(o.x));
        let x = mx.clamp(lm.foot[0] - lm.half, lm.foot[0] + lm.half);
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        // The great fall is gone to at its water's face, not the middle of the
        // box it is named at: with the old foot's pillar gone, a swim from the
        // west shore stops 46 m short of that middle.
        let z = if lm.name == "waterfall" {
            lm.foot[2].min(sim::underfall::rent::FALLS[0].tip as f32)
        } else {
            lm.foot[2]
        };
        // The hole in the lid, to a walker on the lid, is a hole in the ground: gone to at
        // the height they stand, as far as its rim.
        let here = m(me.y.add(o.y));
        let lid = lm.foot[1] + lm.top;
        let y = if lm.name == "lid hole" && !climbing && (here - lid).abs() <= LANDMARK_LEVEL {
            here
        } else {
            lm.foot[1]
        };
        Ok(Target {
            label: lm.name.to_string(),
            at: V3::new(f(x), f(y), f(z)),
            arrive: if climbing {
                ARRIVE
            } else {
                LANDMARK_ARRIVE.max(lm.half + 25.0)
            },
            ent: None,
            top: climbing.then(|| lm.foot[1] + lm.top),
            plain: false,
            said: Some(said),
        })
    }

    /// **Where to swim to when the body is already in deep water**: the nearest dry ground
    /// that has been on the tester's screen and that a swimmer can climb out onto (no higher
    /// over the surface than `water_climb_out`), with nothing taller between. The world's frame.
    ///
    /// `off` is for a climb with nothing higher to take from water level (a stone at the
    /// surface in the lake, a boulder's foot): the body may be on its feet, and the ground
    /// swum to is one from which seen ground stands higher, within a held jump.
    fn swim_out_goal(&self, off: bool) -> Option<V3> {
        let me = self.w.players[0];
        let ground = self.w.terrain();
        let o = self.w.map_origin();
        let wet = sim::water::wet(&ground, me.pos)?;
        if off {
            if me.pos.y.raw() > wet.surface.add(fx(AWASH)).raw() || !self.deep_round(me.pos) {
                return None;
            }
        } else if !(sim::water::afloat(&me, &ground)
            || crate::path::feet_water(&ground, me.pos) >= WAIST_DEEP)
        {
            return None;
        }
        let reach = wet.surface.add(sim::tuning::water_climb_out());
        let top_at = |p: V3| ground.ground_under(V3::new(p.x, reach, p.z));
        // A round rock's flank stands in the way well outside its top: asked of the body's
        // own push, at the height a swimmer climbs out to.
        let shut = |q: V3| {
            let at = V3::new(q.x, reach.add(fx(0.05)), q.z);
            let pushed = ground.resolve(at, V3::ZERO, false).pos;
            flat_gap(pushed, at) > 0.05
        };
        // Nothing taller than a swimmer climbs out onto from `a` to `b`. The first stride
        // is not asked: the body may be against the face it is leaving.
        let open = |a: V3, b: V3| {
            let n = (flat_gap(a, b) * 2.0).ceil().max(1.0) as i32;
            (2..n).all(|i| {
                let q = a.add(b.sub(a).scale(Fx::ratio(i, n)));
                top_at(q).raw() <= reach.raw() && !shut(q)
            })
        };
        let seen = |p: V3| self.mem.ground(m(p.x.add(o.x)), m(p.z.add(o.z)));
        let jump = crate::jump::rise(me.class);
        // The dry ground at `p`, if it is what is swum for.
        let landing = |p: V3| {
            let y = top_at(p);
            let there = V3::new(p.x, y, p.z);
            (y.raw() <= reach.raw()
                && crate::path::feet_water(&ground, there) < crate::path::WADE
                && seen(p)
                && !self.spent(there.add(o))
                && (!off || self.higher_from(there, jump)))
            .then_some(there)
        };
        // The nearest landing, ring by ring, that `way` leads straight to.
        let nearest = |way: &dyn Fn(V3) -> bool| {
            let first = if off { 2 } else { 1 };
            (first..=30).find_map(|ring| {
                (0..24).find_map(|k| {
                    let dir = V3::from_turns(Fx::from_raw(65536 * k / 24));
                    landing(me.pos.add(dir.scale(fx(ring as f32 * 2.0))))
                        .filter(|there| way(*there))
                })
            })
        };
        if let Some(there) = nearest(&|there| open(me.pos, there)) {
            return Some(there);
        }
        // **No straight way**: round, over water and ground that have been seen, breadth
        // first on a coarse grid. What is swum for is the furthest point of the shortest
        // way that is straight from here; from there it is asked again.
        const CELL: f32 = 4.0;
        const HALF: i32 = 16;
        let at = |i: i32, j: i32| {
            me.pos
                .add(V3::new(fx(i as f32 * CELL), Fx::ZERO, fx(j as f32 * CELL)))
        };
        let mut from = std::collections::BTreeMap::from([((0, 0), (0, 0))]);
        let mut queue = std::collections::VecDeque::from([(0i32, 0i32)]);
        while let Some((i, j)) = queue.pop_front() {
            let here = at(i, j);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (i + di, j + dj);
                if next.0.abs() > HALF || next.1.abs() > HALF || from.contains_key(&next) {
                    continue;
                }
                let p = at(next.0, next.1);
                if !seen(p) || !open(here, p) || top_at(p).raw() > reach.raw() || shut(p) {
                    continue;
                }
                from.insert(next, (i, j));
                if landing(p).is_some() {
                    let mut c = next;
                    while c != (0, 0) {
                        let q = at(c.0, c.1);
                        if open(me.pos, q) && flat_gap(me.pos, q) > 2.0 {
                            return Some(V3::new(q.x, top_at(q), q.z));
                        }
                        c = from[&c];
                    }
                    queue.clear();
                    break;
                }
                queue.push_back(next);
            }
        }
        // **In a cleft every line brushes rock**: then the nearest with nothing over the
        // climb-out on the line, and the stall rule leaves it if the body cannot get there.
        nearest(&|there| {
            let n = flat_gap(me.pos, there) as i32;
            let step = there.sub(me.pos);
            (1..n).all(|i| {
                let q = me.pos.add(step.scale(Fx::ratio(i, n)));
                top_at(q).raw() <= reach.raw()
            })
        })
    }

    /// A way to `goal` (map coordinates) back along the places the body has stood on.
    fn walked_way(&self, goal: V3, near: f32) -> Option<crate::reach::Way> {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos.add(o);
        let at = |p: V3| [m(p.x), m(p.y), m(p.z)];
        let points = self
            .mem
            .walked_back(at(me), at(goal), near.max(crate::reach::STEP))?;
        Some(crate::reach::Way::through(
            points
                .into_iter()
                .map(|p| V3::new(fx(p[0]), fx(p[1]), fx(p[2])))
                .collect(),
        ))
    }

    /// A way to `goal` (map coordinates) over ground that has been on the screen.
    fn way_to(&self, goal: V3, near: f32, swim: bool) -> Option<crate::reach::Way> {
        let o = self.w.map_origin();
        crate::reach::way(&self.w, goal.sub(o), near, swim, &|x, z| {
            self.mem.ground(x, z)
        })
    }

    /// Is a swim's goal a turn of a way round, in the water, not the ground swum for?
    fn turn_of_a_swim(&self, g: V3) -> bool {
        crate::path::feet_water(&self.w.terrain(), g) >= crate::path::WADE
    }

    /// Is there water over a head within a few metres?
    fn deep_round(&self, p: V3) -> bool {
        let ground = self.w.terrain();
        let deep = m(sim::tuning::water_swim_from());
        (0..12).any(|k| {
            let dir = V3::from_turns(Fx::from_raw(65536 * k / 12));
            [2.0f32, 4.0].iter().any(|r| {
                let q = p.add(dir.scale(fx(*r)));
                let q = V3::new(q.x, ground.ground_under(q), q.z);
                crate::path::feet_water(&ground, q) >= deep
            })
        })
    }

    /// Does seen ground stand a step or a held jump over `at` (the world's frame)?
    fn higher_from(&self, at: V3, jump: f32) -> bool {
        let ground = self.w.terrain();
        let o = self.w.map_origin();
        (0..16).any(|k| {
            let dir = V3::from_turns(Fx::from_raw(65536 * k / 16));
            [1.5f32, 3.0, 4.5, 6.0].iter().any(|r| {
                let q = at.add(dir.scale(fx(*r)));
                let y = ground.ground_under(V3::new(q.x, at.y.add(fx(jump)), q.z));
                let up = m(y.sub(at.y));
                up > 0.6 && up <= jump && self.mem.ground(m(q.x.add(o.x)), m(q.z.add(o.z)))
            })
        })
    }

    /// Was a climb given up from here (map coordinates)?
    fn spent(&self, at: V3) -> bool {
        self.bot_spent
            .iter()
            .any(|s| flat_gap(*s, at) < SPENT && m(s.y.sub(at.y)).abs() < 1.5)
    }

    /// The creature a bot gets away from: the one named, else the nearest
    /// one of the kinds that hunt, on the screen or remembered.
    fn threat(&self, named: Option<Ent>) -> Option<crate::observe::View> {
        if let Some(e) = named {
            return self.locate(Some(e));
        }
        self.bodies()
            .into_iter()
            .filter(|v| matches!(v.ent, Ent::Monster(_) | Ent::Bred(_)))
            .filter_map(|v| self.locate(Some(v.ent)))
            .min_by(|a, b| a.gap.total_cmp(&b.gap))
    }

    pub(crate) fn run_bot(
        &mut self,
        mut verb: Verb,
        target: Option<Target>,
        mut swim: bool,
        cap: u32,
    ) -> String {
        if let Some(no) = self.hands_only() {
            return no;
        }
        let asked_verb = verb;
        if self.hands && verb == Verb::Climb {
            return self.refuse(
                "cannot",
                "in this session the jumps are your own: `hop` (see `help`)".into(),
            );
        }
        let o = self.w.map_origin();
        let mut note = String::new();
        // Where the walk is planned to, if not at the target itself: a dry place and how near is there.
        let mut via: Option<(V3, f32)> = None;
        // **In deep water already**: the first leg is a swim to the nearest seen dry ground it
        // can climb out onto, said, and then the walk goes on from there.
        let said = target
            .as_ref()
            .and_then(|t| t.said.as_deref())
            .filter(|s| !s.is_empty())
            .map(|s| format!("going to {s}\n"))
            .unwrap_or_default();
        // **A swim taken up is gone on with**: asked again for the place whose only way was
        // over deep water, from out in it, the body does not turn back for the shore first
        // (in one-second asks it went to and fro at the edge and got nowhere).
        let label = target.as_ref().map(|t| t.label.clone());
        if verb == Verb::Go && self.bot_across.is_some() && self.bot_across == label {
            swim = true;
        } else {
            self.bot_across = None;
        }
        let mut swim_out = if swim {
            None
        } else {
            self.swim_out_goal(false).map(|g| (g, false))
        };
        // Swum to the nearest dry ground, which may be a rock with water all round it.
        let from_water = swim_out.is_some();
        if let Some((g, _)) = swim_out {
            note.push_str(&format!(
                "note: you are in water too deep to walk; swimming {} to dry ground first ({})\n",
                if self.turn_of_a_swim(g) {
                    "round"
                } else {
                    "out"
                },
                self.where_from_me(m(g.x.add(o.x)), m(g.z.add(o.z)))
            ));
        }
        // **Up in the roof**: a landmark with nothing under it anywhere near its height (the
        // hole in the cave's lid) is not walked to, by `go` (swim or not) or by a climb from
        // below it. Without this the walk set off for the ground under it, went round for
        // ever, or called itself arrived far below it, and a climb led a tester 500 m to a
        // dead end. A climb already on its level keeps what it said before.
        if let (Some(t), Verb::Go | Verb::Climb) = (&target, verb)
            && t.ent.is_none()
            && !t.plain
        {
            let at = t.at.sub(o);
            let under = self.w.terrain().ground_under(at);
            let me = self.w.players[0].pos;
            let above = m(at.y.sub(me.y));
            // (The hole always: from some places a ledge of the roof stands under its nearest
            // point, and a walker was led 400 m to it and up a hill, 2026-12-24.)
            if (t.label == "lid hole" || m(at.y.sub(under)) > OVERHEAD)
                && above.abs() > LANDMARK_LEVEL
                && (verb == Verb::Go || above > LANDMARK_LEVEL)
            {
                return self.refuse(
                    "cannot",
                    format!(
                        "{} is up in the roof, about {:.0} m {} your feet; choose a place you can see on the ground or on a stone",
                        t.label,
                        (above.abs() / 5.0).round() * 5.0,
                        if above < 0.0 { "below" } else { "above" }
                    ),
                );
            }
        }
        // **A climb to a landmark far off is a walk first**: it took the stones nearest the
        // walker, whatever they led to, and two walkers who woke 560 m from the fall were
        // brought back up to the ledge they woke on, over and over (2026-12-24).
        if let (Verb::Climb, Some(t)) = (
            verb,
            target.as_ref().filter(|t| !t.plain && t.ent.is_none()),
        ) {
            let gap = flat_gap(self.w.players[0].pos.add(self.w.map_origin()), t.at);
            if gap > CLIMB_FROM {
                return self.refuse(
                    "cannot",
                    format!(
                        "{} is {:.0} m off: `go {}` first, then `climb {}`",
                        t.label,
                        (gap / 10.0).round() * 10.0,
                        t.label,
                        t.label
                    ),
                );
            }
        }
        // `down`: the one place with words of its own, which the body has stood on.
        let down = target.as_ref().is_some_and(|t| t.plain && t.said.is_some());
        // **Before a step**: where is the goal, and does anything stop walking there?
        if let (Some(t), Verb::Go | Verb::Climb) = (&target, verb) {
            if t.plain && !self.mem.ground(m(t.at.x), m(t.at.z)) {
                return self.refuse(
                    "unseen",
                    format!(
                        "{} has not been on your screen ({}); look at it first, or go to what you can see",
                        t.label,
                        self.where_from_me(m(t.at.x), m(t.at.z))
                    ),
                );
            }
            if verb == Verb::Go
                && !down
                && !swim
                && swim_out.is_none()
                && crate::path::footed(&self.w)
            {
                let (verdict, dry) = crate::reach::can_walk_to(
                    &self.w,
                    t.at.sub(o),
                    t.arrive.max(3.0),
                    t.plain || t.ent.is_some(),
                );
                match verdict {
                    crate::reach::Verdict::Shut(why) if why.contains("deep water") => {
                        // The only way is through water: said, and then swum.
                        swim = true;
                        self.bot_across = Some(t.label.clone());
                        note = format!(
                            "note: the only way to {} is through deep water, over a head; swimming it\n",
                            t.label
                        );
                    }
                    crate::reach::Verdict::Shut(why) => {
                        return self.refuse(
                            "cannot",
                            format!(
                                "{} -- {}",
                                t.label,
                                why.replace(", and goto does not swim", "")
                            ),
                        );
                    }
                    crate::reach::Verdict::Open => {
                        // A landmark, or a place in the water or on a stone, is gone to by
                        // the dry place walking reaches within its arrival, not at the
                        // straight distance to it (which a lake lies across).
                        if let (Some(p), None, false) = (dry, t.ent, t.plain) {
                            via = Some((p.add(o), crate::reach::STEP));
                        }
                    }
                }
            }
        }
        let mut path = Path::default();
        self.clumsy = crate::hand::Clumsy::for_run(self.skill, self.w.frame);
        let me0 = self.w.players[0];
        let hp0 = me0.health;
        let start_y = m(me0.pos.y);
        let class = me0.class;
        let rise = crate::jump::landing_rise(class);
        let mut ran = 0u32;
        let mut all: Vec<crate::Ev> = Vec::new();
        let mut out = Out {
            reason: "time",
            why: format!("{}s are up", cap / 60),
        };
        // State for the kick-outs.
        let mut mark = (self.w.frame, me0.pos);
        let mut was_grounded = crate::path::footed(&self.w);
        let mut up_from = m(me0.pos.y);
        let mut stood_y = m(me0.pos.y);
        let mut steps = 0u32;
        let mut highest = m(me0.pos.y);
        let (mut wet_frames, mut frames_walked) = (0u32, 0u32);
        let mut swim_noted = !note.is_empty();
        let mut swum_out = 0u32;
        let mut wade = crate::path::Wade::default();
        // **A climb toward a landmark does not stop at the landmark's height**: the steps may go
        // on. Once it is as high as that, it takes whatever higher step there is until there is
        // none. Holds the landmark's name and top, and where the body stood when it got there.
        let asked = target
            .as_ref()
            .filter(|t| verb == Verb::Climb && !t.plain && t.ent.is_none())
            .and_then(|t| t.top.map(|top| (t.label.clone(), top)));
        let mut onward: Option<f32> = None;
        // **Never arrived at without a step**: inside a landmark's arrival radius at the start,
        // but not on it, the walk goes at least half the way in before it says so.
        let tight = target
            .as_ref()
            .filter(|t| verb == Verb::Go && !t.plain && t.ent.is_none())
            .and_then(|t| {
                let flat0 = flat_gap(me0.pos.add(o), t.at);
                (flat0 <= t.arrive && flat0 > crate::path::ON_IT)
                    .then(|| (flat0 * 0.5).max(crate::path::ON_IT))
            });
        // **A far place, or the way down, is walked by a way over seen ground** where there
        // is one (`reach::Way`): sought once the feet are down, and again if a stretch fails.
        let mut way: Option<crate::reach::Way> = None;
        let mut ways_sought = 0;
        let mut stretch: Option<V3> = None;
        let mut away_goal: Option<(V3, u32)> = None;
        let mut crowd: Option<(u32, Vec<Newcomer>)> = None;
        // What came into view while `new` was off: listed, not stopped for.
        let mut passed_by: Vec<String> = Vec::new();
        // Begun in the air by a cap that caught the last run mid-jump: the landing is that leg's.
        let mut leaving = [0.0f32; 3];
        let mut last_to: Option<[f32; 3]> = None;
        let mut last_plan: Option<f32> = (!me0.grounded && self.bot_air).then_some(f32::MIN);
        self.ran = 0;
        // What is passed on the way (`passing.rs`): watched, never steered.
        let mut walk = self.passing.then(|| crate::passing::Walk::new(self));
        self.screen_walked(true);
        // **The Underfall's climb** is walked from its own table: its slabs
        // rise when stood on, which no step planner knows (`crate::seam`).
        let climbing = self.pilot
            && sim::underfall::seam::LAID
            && verb == Verb::Climb
            && target.as_ref().is_some_and(|t| t.label == "course");
        let mut climber: Option<crate::seam::Pilot> = None;
        loop {
            // **Never let go in the air**: the stick and the jump let go mid-leap drop the
            // body short, so a run out of time comes down first.
            if ran >= cap && (crate::path::footed(&self.w) || ran >= cap + crate::path::LAND_FRAMES)
            {
                break;
            }
            if let Some(w) = walk.as_mut() {
                w.watch(self, ran);
            }
            // ---- what the bot does this frame
            let me = self.w.players[0];
            // Taken up as soon as the body is on it, or by its foot.
            if climbing && climber.is_none() {
                climber = crate::seam::Pilot::new(&self.w);
            }
            let goal = match (&target, verb) {
                (Some(t), Verb::Go | Verb::Climb) => via.map_or(t.at, |(p, _)| p),
                (_, Verb::Away) => {
                    let named = target.as_ref().and_then(|t| t.ent);
                    let Some(th) = self.threat(named) else {
                        out = Out {
                            reason: "done",
                            why: "nothing in view or remembered to get away from".into(),
                        };
                        break;
                    };
                    let stale = away_goal.is_none_or(|(_, f)| self.w.frame.saturating_sub(f) > 90);
                    if stale {
                        match self.away_goal(&th) {
                            Some(g) => away_goal = Some((g, self.w.frame)),
                            None => {
                                out = Out {
                                    reason: "cannot",
                                    why: format!(
                                        "nowhere further from {} on ground you have seen: {}",
                                        th.ent.label(),
                                        self.hemmed_in()
                                    ),
                                };
                                break;
                            }
                        }
                    }
                    away_goal.map(|(g, _)| g.add(o)).unwrap_or(me.pos.add(o))
                }
                _ => unreachable!("a go or a climb has a target"),
            };
            if verb == Verb::Away {
                // Done: far enough, and out of its sight (or very far).
                if let Some(th) = self.threat(target.as_ref().and_then(|t| t.ent)) {
                    let blind = !self.in_sight_of(th.point);
                    if (th.gap >= 40.0 && blind) || th.gap >= 70.0 {
                        out = Out {
                            reason: "done",
                            why: format!(
                                "{:.0} m from {}{}",
                                th.gap,
                                th.ent.label(),
                                if blind { ", out of its sight" } else { "" }
                            ),
                        };
                        break;
                    }
                }
            }
            if let Some((g, off)) = swim_out {
                // **No nearer for four seconds**: something the line did not show is in the
                // way. That ground is left alone and another swum for. Kept between runs,
                // since a tester asks in short ones.
                let (goal, gap) = (g.add(o), flat_gap(me.pos, g));
                let (best, since) = match self.bot_swim {
                    Some((at, best, since))
                        if flat_gap(at, goal) < 1.0 && self.w.frame < since + STALL =>
                    {
                        (best, since)
                    }
                    _ => (f32::MAX, self.w.frame),
                };
                self.bot_swim = Some(if gap < best - 0.5 {
                    (goal, gap, self.w.frame)
                } else {
                    (goal, best, since)
                });
                if self.w.frame.saturating_sub(since) >= SWIM_STALL && gap >= best - 0.5 {
                    self.bot_spent.push(goal);
                    self.bot_swim = None;
                    swim_out = self.swim_out_goal(off).map(|g| (g, off));
                    continue;
                }
                // Swum off a stone at the surface: done on the ground swum to, not on the
                // one being left (which is as dry).
                // ... or, at a turn of a way round, afloat where it was swum to.
                let turn = self.turn_of_a_swim(g) && gap < 1.5;
                let in_water = !turn
                    && (!me.grounded
                        || crate::path::feet_water(&self.w.terrain(), me.pos) >= WAIST_OUT
                        || (off && gap > 1.5));
                swum_out += 1;
                if in_water && swum_out < SWIM_OUT_FRAMES {
                    let to = g.sub(me.pos);
                    let yaw = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
                    // Held by a low step on the way out: jumped, not walked into.
                    let hop = wade.hop(&self.w, yaw);
                    if hop && self.hands {
                        out = Out {
                            reason: "cannot",
                            why: YOURS.into(),
                        };
                        break;
                    }
                    let jump = if hop { Input::SPACE } else { 0 };
                    let input = self.novice_buttons(Input::looking_at(Input::W | jump, yaw, 0));
                    let evs = self.frame(input);
                    ran += 1;
                    frames_walked += 1;
                    wet_frames += 1;
                    let dead = evs
                        .iter()
                        .find(|e| matches!(e.kind, Kind::Dead | Kind::Won))
                        .cloned();
                    all.extend(evs);
                    if let Some(e) = dead {
                        out = Out {
                            reason: if e.kind == Kind::Dead { "dead" } else { "won" },
                            why: e.text.clone(),
                        };
                        break;
                    }
                    continue;
                }
                // Come to a turn of a way round: the next leg of it.
                if swum_out < SWIM_OUT_FRAMES
                    && self.turn_of_a_swim(g)
                    && let Some(next) = self.swim_out_goal(off)
                    && flat_gap(next, g) > 1.0
                {
                    swim_out = Some((next, off));
                    continue;
                }
                swim_out = None;
                mark = (self.w.frame, self.w.players[0].pos);
            }
            let arrive = via.map_or(target.as_ref().map_or(ARRIVE, |t| t.arrive), |(_, a)| a);
            let arrive = tight.map_or(arrive, |t| arrive.min(t));
            // **A long way that may be swum is planned whole too**: a hop at a time, a walk
            // to the far side of the lake went up and down the near shore until it was
            // called off (two walkers, six times, 2026-12-23).
            let over_water = swim && verb == Verb::Go && flat_gap(me.pos.add(o), goal) > FAR_SWIM;
            if ways_sought == 0
                && ((down && !swim && crate::path::footed(&self.w)) || (over_water && !down))
            {
                ways_sought = 1;
                way = if down {
                    self.walked_way(goal, arrive)
                        .or_else(|| self.way_to(goal, arrive, false))
                } else {
                    self.way_to(goal, arrive, true)
                };
                stretch = way.as_mut().and_then(|wy| wy.next(&self.w));
                path = Path::default();
            }
            let along = stretch.filter(|_| swim_out.is_none());
            let (goal, arrive) = along.map_or((goal, arrive), |p| (p, crate::reach::PASSED));
            if let Some((_, top)) = &asked
                && onward.is_none()
                && crate::path::footed(&self.w)
                && m(me.pos.y) + m(o.y) >= *top - 0.5
            {
                onward = Some(m(me.pos.y));
                path = Path::default();
            }
            let top_world = match (&target, verb) {
                (Some(t), Verb::Climb) => t
                    .top
                    .map(|y| if onward.is_some() { NO_TOP } else { y - m(o.y) }),
                _ => None,
            };
            let led = match climber.as_mut() {
                Some(c) => match c.step(&self.w) {
                    crate::seam::Step::Walk(input) => Some(input),
                    crate::seam::Step::Done => {
                        out = Out {
                            reason: "arrived",
                            why: format!(
                                "out on the lid at the top of the course, y {:.1} m, in {} steps",
                                m(me.pos.y.add(o.y)),
                                c.steps
                            ),
                        };
                        break;
                    }
                },
                None => None,
            };
            let step = if let Some(input) = led {
                // A slab on its way up is headway, though the feet are still.
                if climber.as_ref().is_some_and(crate::seam::Pilot::riding) {
                    mark = (self.w.frame, me.pos);
                }
                Ok(input)
            } else {
                let seen_fn = |p: V3| self.mem.ground(m(p.x), m(p.z));
                let opts = Opts {
                    swim,
                    rise,
                    wet: 3.0,
                    patience: SLOW_S * 60,
                    top: top_world,
                    goal_y: target.as_ref().map(|t| match top_world {
                        None if via.is_some() => m(via.map_or(t.at.y, |v| v.0.y)) - m(o.y),
                        // What stands at the place, up to the height wanted.
                        Some(top) => m(self.w.terrain().ground_under(V3::new(
                            t.at.x.sub(o.x),
                            fx(top),
                            t.at.z.sub(o.z),
                        ))),
                        None => m(t.at.y) - m(o.y),
                    }),
                    seen: Some(&seen_fn),
                    level: target
                        .as_ref()
                        .filter(|t| verb == Verb::Go && !t.plain && t.ent.is_none())
                        .map(|t| (m(t.at.y) - m(o.y), LANDMARK_LEVEL)),
                    under: target
                        .as_ref()
                        .filter(|_| down)
                        .map(|t| m(t.at.y) - m(o.y) + UNDER),
                    unhurt: way.as_ref().is_some_and(|wy| wy.unhurt),
                    walk_only: self.hands,
                    drops: down || way.is_some(),
                };
                let opts = match along {
                    Some(p) => Opts {
                        goal_y: Some(m(p.y) - m(o.y)),
                        level: Some((m(p.y) - m(o.y), LANDMARK_LEVEL)),
                        under: None,
                        ..opts
                    },
                    None => opts,
                };
                path.frame(&self.w, &self.gov[0], goal, arrive, &opts)
            };
            // **A stretch of the way passed, or not to be made**: the next, or the way is
            // sought again from here; given up, the goal is planned to as it always was.
            if along.is_some() {
                match &step {
                    Err(Stop::Jump) => {}
                    Err(Stop::Arrived(_)) => {
                        // Getting on: a stretch that fails later has its own tries.
                        ways_sought = 1;
                        stretch = way.as_mut().and_then(|wy| wy.next(&self.w));
                        path = Path::default();
                        continue;
                    }
                    Err(_) => {
                        ways_sought += 1;
                        way = (ways_sought <= WAYS)
                            .then(|| {
                                self.way_to(via.map_or(target.as_ref()?.at, |v| v.0), arrive, swim)
                            })
                            .flatten();
                        stretch = way.as_mut().and_then(|wy| wy.next(&self.w));
                        path = Path::default();
                        continue;
                    }
                    Ok(_) => {}
                }
            }
            // Short of the landmark's height by no more than a stride's worth, and nothing
            // left to do toward it: the climb goes on past it the same way.
            if let (Some((_, top)), None) = (&asked, onward)
                && matches!(step, Err(Stop::Arrived(_) | Stop::Top(_)))
                && *top - (m(me.pos.y) + m(o.y)) <= crate::path::TOP_NEAR
            {
                onward = Some(m(me.pos.y));
                path = Path::default();
                continue;
            }
            // **Past it, every end of the way up is told the same**, whether there is no
            // higher step or one over ground not looked at: which it is, is not the walker's
            // to know.
            if let (Some((label, top)), Some(_)) = (&asked, onward)
                && matches!(step, Err(Stop::Top(_) | Stop::Unseen | Stop::Stuck(_)))
            {
                out = Out {
                    reason: "done",
                    why: self.onward_words(label, *top, start_y, highest, steps),
                };
                break;
            }
            // **Nothing higher to take, and in the water**: not the end of the climb while
            // other seen ground with steps over it is a swim away.
            if (verb == Verb::Climb || (verb == Verb::Go && from_water))
                && onward.is_none()
                && !swim
                && matches!(step, Err(Stop::Top(_) | Stop::Stuck(_)))
                && crate::path::footed(&self.w)
                && let Some(g) = self.swim_out_goal(true)
            {
                self.bot_spent.push(me.pos.add(o));
                note.push_str(&format!(
                    "note: found no {} from here; swimming {}to other ground you have seen ({})\n",
                    if verb == Verb::Go {
                        "way on"
                    } else {
                        "step up"
                    },
                    if self.turn_of_a_swim(g) { "round " } else { "" },
                    self.where_from_me(m(g.x.add(o.x)), m(g.z.add(o.z)))
                ));
                swim_out = Some((g, true));
                swum_out = 0;
                path = Path::default();
                mark = (self.w.frame, me.pos);
                continue;
            }
            let input = match step {
                Ok(i) => i,
                Err(Stop::Arrived(d)) => {
                    // Said from the target, not from the dry place it was planned to.
                    let d = target
                        .as_ref()
                        .filter(|_| via.is_some())
                        .map_or(d, |t| flat_gap(self.w.players[0].pos.add(o), t.at));
                    // **Never arrived at without a step**: standing on the nearest dry ground to a
                    // place in the water is not having gone there. Asked again after a walk there
                    // that something coming into view cut short on its last step, it is.
                    let here = self.w.players[0].pos.add(o);
                    if let (Some(t), Verb::Go, 0, true) = (&target, verb, ran, via.is_some())
                        && d > crate::path::ON_IT
                        && !(self.held.as_ref()).is_some_and(|h| h.walked_here(t, here))
                    {
                        out = Out {
                            reason: "done",
                            why: format!(
                                "already on the nearest dry ground to {} ({d:.1} m off); the rest is water: `go {} swim`",
                                t.label, t.label
                            ),
                        };
                        break;
                    }
                    // **Nor from well over or under it**: the dry place walked to may be a ledge
                    // metres above a landmark's foot (a pillar's own, round 16's stone 5).
                    let over = target
                        .as_ref()
                        .filter(|t| {
                            verb == Verb::Go && via.is_some() && !t.plain && t.ent.is_none()
                        })
                        .map_or(0.0, |t| m(self.w.players[0].pos.y.add(o.y).sub(t.at.y)));
                    if let Some(t) = target.as_ref()
                        && over.abs() > LANDMARK_LEVEL
                        && d > crate::path::ON_IT
                    {
                        out = Out {
                            reason: "done",
                            why: format!(
                                "on the nearest dry ground to {} ({d:.1} m off, {:.0} m {} its foot); the rest is water: `go {} swim`",
                                t.label,
                                over.abs(),
                                if over > 0.0 { "above" } else { "below" },
                                t.label
                            ),
                        };
                        break;
                    }
                    out = Out {
                        reason: "arrived",
                        why: match &target {
                            // Come down to it is not "on top" (a walker who had dropped 16 m
                            // off a tower was told so, 2026-12-24).
                            Some(t)
                                if asked_verb == Verb::Climb
                                    && m(self.w.players[0].pos.y) < start_y - 0.5 =>
                            {
                                format!(
                                    "at {} ({d:.1} m off): y {:.1} m, {:.1} m lower than you began",
                                    t.label,
                                    m(self.w.players[0].pos.y.add(o.y)),
                                    start_y - m(self.w.players[0].pos.y),
                                )
                            }
                            Some(t) if verb == Verb::Climb => format!(
                                "on top, at {} ({d:.1} m off): y {:.1} m, {:.1} m up in {steps} step{}",
                                t.label,
                                m(self.w.players[0].pos.y.add(o.y)),
                                m(self.w.players[0].pos.y) - start_y,
                                if steps == 1 { "" } else { "s" },
                            ),
                            Some(t) => format!(
                                "at {} ({d:.1} m off){}",
                                t.label,
                                if wet_frames * 10 > frames_walked {
                                    format!(
                                        "; {}% of the way was in water",
                                        wet_frames * 100 / frames_walked.max(1)
                                    )
                                } else {
                                    String::new()
                                }
                            ),
                            None => "there".into(),
                        },
                    };
                    break;
                }
                Err(Stop::Top(y)) => {
                    // **A climb to a place on the ground, not to a landmark**, that has come to
                    // the end of its stones short of it: the highest stone near is not the way
                    // there, and a climb never comes down to go round. Walked to from here.
                    if verb == Verb::Climb
                        && let Some(t) = target.as_ref().filter(|t| t.plain && t.ent.is_none())
                        && t.top.is_some_and(|top| {
                            top - (m(self.w.players[0].pos.y) + m(o.y)) > crate::path::TOP_NEAR
                        })
                    {
                        verb = Verb::Go;
                        path = Path::default();
                        mark = (self.w.frame, self.w.players[0].pos);
                        continue;
                    }
                    let words = self.top_words(start_y, highest.max(y), steps);
                    // A target far over the stones is not "on top": how far short, in metres.
                    // ... and a target the stones went past is asked for no more: say what it was.
                    let asked = match (&target, verb) {
                        (Some(t), Verb::Climb) => t.top.map(|top| (t.label.clone(), top)),
                        _ => None,
                    };
                    let short = match &target {
                        Some(t) if verb == Verb::Climb => t
                            .top
                            .map(|top| top - (m(self.w.players[0].pos.y) + m(o.y)))
                            .filter(|s| *s > crate::path::TOP_NEAR)
                            .map(|s| (t.label.clone(), s)),
                        _ => None,
                    };
                    out = Out {
                        reason: "done",
                        why: match short {
                            Some((label, gap)) => format!(
                                "as high as the steps go toward {label}: y {:.1} m, the target is {gap:.0} m higher; {words}",
                                m(self.w.players[0].pos.y) + m(o.y)
                            ),
                            None => match asked {
                                Some((label, top))
                                    if top <= m(self.w.players[0].pos.y) + m(o.y) =>
                                {
                                    format!(
                                        // Passed, not ended: the ground round it is not
                                        // told, since a ring 9 m round the feet misses
                                        // the next stone (round 12, stone 65 -> 66).
                                        "as high as asked: {label} tops out at y {top:.0} m and this is y {:.1} m; this climb did not look for higher steps",
                                        m(self.w.players[0].pos.y) + m(o.y)
                                    )
                                }
                                _ => words,
                            },
                        },
                    };
                    break;
                }
                Err(Stop::Jump) => {
                    out = Out {
                        reason: "cannot",
                        why: YOURS.into(),
                    };
                    break;
                }
                Err(Stop::Unseen)
                    if verb == Verb::Go && {
                        // A walker sees as it goes: what is on the screen here counts too.
                        // Asked again only if that was new ground, so it ends.
                        let before = self.mem.cells();
                        self.remember_screen();
                        self.mem.cells() > before
                    } =>
                {
                    continue;
                }
                Err(Stop::Unseen) => {
                    // Never where the unseen ground is, nor how far: that would tell the
                    // tester a way is there, and where (the coordinator, 2026-12-22).
                    out = Out {
                        reason: "unseen",
                        why: "the way there is not all on ground you have seen; look round first"
                            .into(),
                    };
                    break;
                }
                // **Stalled a hop at a time**: the way sought whole, once, before giving up.
                Err(Stop::Stuck(_))
                    if verb == Verb::Go
                        && ways_sought == 0
                        && target.is_some()
                        && ran < cap
                        && {
                            ways_sought = 1;
                            way = self.way_to(goal, arrive, swim);
                            stretch = way.as_mut().and_then(|wy| wy.next(&self.w));
                            stretch.is_some()
                        } =>
                {
                    path = Path::default();
                    mark = (self.w.frame, me.pos);
                    continue;
                }
                Err(Stop::Stuck(why)) => {
                    out = self.out_of_options(&target, verb, &why, swim);
                    break;
                }
            };
            if swim && !swim_noted {
                swim_noted = true;
            }
            // ---- a stall the planner does not see: standing still on a leg
            if self.w.frame.saturating_sub(mark.0) >= STALL {
                if flat_gap(me.pos, mark.1) < 1.0 && crate::path::footed(&self.w) {
                    out = Out {
                        reason: "slow",
                        why: format!(
                            "made no headway for {} s (still within 1 m of {:.0},{:.0})",
                            STALL / 60,
                            m(me.pos.x.add(o.x)),
                            m(me.pos.z.add(o.z))
                        ),
                    };
                    break;
                }
                mark = (self.w.frame, me.pos);
            }
            let mut input = input;
            if input.bits & Input::W != 0 && wade.hop(&self.w, input.aim) {
                if self.hands {
                    out = Out {
                        reason: "cannot",
                        why: YOURS.into(),
                    };
                    break;
                }
                input.bits |= Input::SPACE;
            }
            let input = self.novice_buttons(input);
            let input = self.clumsy.apply(self.skill.level, input);
            if let Some(p) = path.planned_y(&self.w) {
                last_plan = Some(p);
            }
            if let Some(t) = path.planned_to() {
                last_to = Some(t);
            }
            let planned = last_plan;
            let evs = self.frame(input);
            ran += 1;
            let now = self.w.players[0];
            frames_walked += 1;
            if crate::path::wading(&self.w)
                || crate::path::feet_water(&self.w.terrain(), now.pos)
                    >= m(sim::tuning::water_swim_from())
            {
                wet_frames += 1;
            }
            // ---- kick-outs
            let hit = evs.iter().find(|e| e.kind == Kind::Hit).cloned();
            let dead = evs
                .iter()
                .find(|e| matches!(e.kind, Kind::Dead | Kind::Won))
                .cloned();
            let fell = evs.iter().find(|e| e.kind == Kind::Fell).cloned();
            let newcomer = self
                .newcomers
                .iter()
                .find(|(_, first)| *first)
                .and_then(|(e, _)| {
                    evs.iter().find(|ev| {
                        ev.kind == Kind::New && ev.text.starts_with(&format!("{} ", e.label()))
                    })
                })
                .cloned();
            // Standing: count the steps up; leaving the ground: where from.
            let footed = crate::path::footed(&self.w);
            if was_grounded && !footed {
                up_from = m(self.w.players[0].pos.y);
                let q = self.w.players[0].pos;
                leaving = [m(q.x.add(o.x)), m(q.y.add(o.y)), m(q.z.add(o.z))];
            }
            let mut landed_drop = None;
            if !was_grounded && footed {
                let y = m(now.pos.y);
                let drop = up_from.max(stood_y) - y;
                // A landing no lower than where the leg in hand was going is the plan's.
                let planned_there = planned.is_some_and(|p| y >= p - 1.5);
                // A way down is made of drops: one that cost nothing is the plan's.
                let meant = (down || way.is_some()) && now.health == hp0;
                if drop >= FALL && !planned_there && !meant {
                    landed_drop = Some(drop);
                }
                if y > stood_y + 0.4 {
                    steps += 1;
                }
                stood_y = y;
                highest = highest.max(y);
            }
            was_grounded = footed;
            all.extend(evs);
            if let Some(e) = dead {
                out = Out {
                    reason: if e.kind == Kind::Dead { "dead" } else { "won" },
                    why: e.text.clone(),
                };
                break;
            }
            if fell.is_some() || landed_drop.is_some() {
                self.fall_log.push(crate::Fall {
                    from: leaving,
                    aim: last_to,
                    landed: [
                        m(now.pos.x.add(o.x)),
                        m(now.pos.y.add(o.y)),
                        m(now.pos.z.add(o.z)),
                    ],
                });
            }
            if let Some(e) = fell {
                out = Out {
                    reason: "dropped",
                    why: format!("{} (the game put you back)", e.text),
                };
                break;
            }
            if let Some(drop) = landed_drop {
                // A fall that cost health is told as hurt, with the fall in it.
                out = Out {
                    reason: if now.health < hp0 { "hurt" } else { "dropped" },
                    why: if self.screen_on() {
                        format!("fell {drop:.1} m; your bar {}", self.own_bar())
                    } else {
                        format!(
                            "fell {drop:.1} m, to y {:.1} m; hp {}/{}{}",
                            m(now.pos.y.add(o.y)),
                            now.health,
                            now.full_health(),
                            if now.health < hp0 {
                                format!(" (lost {})", hp0 - now.health)
                            } else {
                                String::new()
                            }
                        )
                    },
                };
                break;
            }
            if let Some(e) = hit {
                out = Out {
                    reason: "hurt",
                    why: if self.screen_on() {
                        e.text
                    } else {
                        format!(
                            "lost {} hp, now {}/{}: {}",
                            hp0 - now.health,
                            now.health,
                            now.full_health(),
                            e.text
                        )
                    },
                };
                break;
            }
            // Newcomers that arrive together are told together: the herd coming
            // over a rise is one thing seen, not twelve kick-outs.
            // With `wake new=off` nothing that comes into view stops the walk;
            // the reply says what did.
            let news = self.wake & Kind::New.bit() != 0;
            if let Some(e) = newcomer {
                if news {
                    let body = self
                        .bodies()
                        .into_iter()
                        .find(|v| e.text.starts_with(&format!("{} ", v.ent.label())));
                    crowd
                        .get_or_insert((self.w.frame + CROWD, Vec::new()))
                        .1
                        .push(Newcomer {
                            ent: body.as_ref().map(|v| v.ent),
                            at: body.map_or(V3::ZERO, |v| v.pos.add(self.w.map_origin())),
                            frame: self.w.frame,
                            text: e.text,
                        });
                } else {
                    passed_by.push(e.text);
                }
            }
            // Told on landing, never mid-jump: a leg that stops in the air lets go of
            // the jump and the stick, and the body comes down short of the stone.
            if let Some((until, names)) = &crowd
                && self.w.frame >= *until
                && footed
                && let Some(quiet) = self.quiet_crowd(names)
            {
                if quiet {
                    passed_by.extend(names.iter().map(|n| n.text.clone()));
                    crowd = None;
                } else {
                    let more = names.len().saturating_sub(3);
                    self.note_stopped(names);
                    out = Out {
                        reason: "new",
                        why: format!(
                            "{}{} came into view",
                            names
                                .iter()
                                .take(3)
                                .map(|n| n.text.clone())
                                .collect::<Vec<_>>()
                                .join("; "),
                            if more > 0 {
                                format!("; and {more} more")
                            } else {
                                String::new()
                            }
                        ),
                    };
                    break;
                }
            }
            if ran % LOOK_EVERY == 0 && footed {
                let fresh = self
                    .landmarks_on_screen()
                    .into_iter()
                    .find(|(_, _, lm)| !self.mem.landmark_seen(lm));
                if let Some((gap, off, lm)) = fresh {
                    let at = format!("{} m {}", (gap / 10.0).round() * 10.0, side_words(off));
                    if news {
                        out = Out {
                            reason: "new",
                            why: format!("a {} came into view, {at}", lm.name),
                        };
                        break;
                    }
                    passed_by.push(format!("a {}, {at}", lm.name));
                    self.mem.note_landmark(&lm);
                }
            }
            if self.over.is_some() {
                out = Out {
                    reason: "over",
                    why: "the game is over".into(),
                };
                break;
            }
            if self.in_fight() {
                out = Out {
                    reason: "cannot",
                    why: crate::screen::FROM_HERE.into(),
                };
                break;
            }
        }
        self.screen_walked(false);
        if !self.views().iter().any(|v| v.seen && v.gap <= 15.0) {
            self.want.1 = 0;
        }
        let ev = all
            .iter()
            .find(|e| matches!(e.kind, Kind::Dead | Kind::Won))
            .cloned();
        self.bot_air = !crate::path::footed(&self.w);
        self.bot_wet = (self.bot_wet.0 + wet_frames, self.bot_wet.1 + frames_walked);
        if matches!(out.reason, "slow" | "done" | "cannot")
            && verb != Verb::Away
            && let Some(back) = self.way_back_words()
        {
            out.why = format!("{}; {back}", out.why);
        }
        self.settle(out.reason, ran, ev.as_ref(), Some(&out.why));
        let finished = matches!(
            out.reason,
            "arrived" | "done" | "cannot" | "dead" | "won" | "over"
        );
        // Where it has walked to: this time, or the last time it was asked and has stood since.
        let here = self.w.players[0].pos.add(self.w.map_origin());
        let stood = target.as_ref().is_some_and(|t| {
            (self.held.as_ref()).is_some_and(|h| h.walked_here(t, me0.pos.add(o)))
        });
        let walked = (stood || flat_gap(me0.pos.add(o), here) > WALKED).then_some(here);
        self.did = Some(
            (!finished)
                .then(|| crate::strip::Held::bot(asked_verb, target, swim, cap, ran, walked)),
        );
        let mut reply = format!("{note}{said}{}", self.timed(ran, &all));
        let held = self.did.clone().flatten();
        if let Some(passage) = walk.and_then(|w| w.finish(self, ran, held)) {
            // Not twice: what the passage names is not listed again.
            passed_by.retain(|t| {
                let label = t.split_whitespace().next().unwrap_or("");
                let named = passage.split(['(', ')', ' ']).any(|w| w == label);
                let lm = t.starts_with("a ")
                    && t.split(',')
                        .next()
                        .is_some_and(|n| passage.contains(n.trim_start_matches("a ")));
                !(Ent::parse(label).is_some() && named || lm)
            });
            reply.push_str(&passage);
        }
        if !passed_by.is_empty() {
            let more = passed_by.len().saturating_sub(6);
            passed_by.truncate(6);
            if more > 0 {
                passed_by.push(format!("and {more} more"));
            }
            reply.push_str(&format!(
                "\n  came into view on the way: {}",
                passed_by.join("; ")
            ));
        }
        reply
    }

    /// The kinds of these newcomers have stopped a walk.
    fn note_stopped(&mut self, names: &[Newcomer]) {
        let bodies = self.bodies();
        for n in names {
            if let Some(v) = bodies.iter().find(|v| Some(v.ent) == n.ent)
                && !self.stopped_kinds.contains(&v.name)
            {
                self.stopped_kinds.push(v.name.clone());
            }
        }
    }

    /// May these newcomers pass without stopping the walk: each far, standing,
    /// of a kind that has stopped one before and has not been shown attacking?
    /// `None` while one that may has not been watched long enough to tell.
    fn quiet_crowd(&self, names: &[Newcomer]) -> Option<bool> {
        let bodies = self.bodies();
        let o = self.w.map_origin();
        let mut wait = false;
        for n in names {
            let Some(v) = bodies.iter().find(|v| Some(v.ent) == n.ent) else {
                return Some(false);
            };
            if v.gap <= QUIET_FAR
                || !self.stopped_kinds.contains(&v.name)
                || self.hostile_kinds.contains(&v.name)
                || busy(&v.doing)
            {
                return Some(false);
            }
            let age = self.w.frame.saturating_sub(n.frame);
            if age < QUIET_WATCH {
                wait = true;
            } else if flat_gap(v.pos.add(o), n.at) > QUIET_SPEED * age as f32 / 60.0 {
                return Some(false);
            }
        }
        (!wait).then_some(true)
    }

    /// A refusal that costs no time: still the shape of a wake, with the
    /// reason, so the tester reads one thing.
    fn refuse(&mut self, reason: &'static str, why: String) -> String {
        self.ran = 0;
        self.settle(reason, 0, None, Some(&why));
        if self.screen_on() {
            return format!("  {why}");
        }
        format!("+0f\n  {why}")
    }

    /// Say why the planner has no more to try, with the sizes the ground has.
    fn out_of_options(&self, target: &Option<Target>, verb: Verb, why: &str, swim: bool) -> Out {
        if why.starts_with("no nearer") {
            return Out {
                reason: "slow",
                why: format!(
                    "{} -- {}",
                    why.replace("no nearer the goal", "no nearer"),
                    self.hemmed_in()
                ),
            };
        }
        let o = self.w.map_origin();
        let blocked = match target {
            Some(t) if verb == Verb::Go && !swim => {
                match crate::reach::can_walk_near(
                    &self.w,
                    t.at.sub(o),
                    t.arrive.max(3.0),
                    t.plain || t.ent.is_some(),
                ) {
                    crate::reach::Verdict::Shut(shut) => {
                        shut.replace(", and goto does not swim", "")
                    }
                    crate::reach::Verdict::Open => self.hemmed_in(),
                }
            }
            _ => self.hemmed_in(),
        };
        Out {
            reason: "cannot",
            why: format!("a jump from here lands nowhere nearer: {blocked}"),
        }
    }

    /// What is round the feet that a jump of this class does not make, in sizes.
    fn hemmed_in(&self) -> String {
        let me = self.w.players[0];
        let ground = self.w.terrain();
        let o = self.w.map_origin();
        let jump = crate::jump::rise(me.class);
        let up = |p: V3, h: f32| V3::new(p.x, me.pos.y.add(fx(h)), p.z);
        let (mut lowest_up, mut deepest, mut water) = (f32::MAX, 0.0f32, 0.0f32);
        // Higher ground a held jump does reach: told first, so a stop is never
        // read as the end of the steps when a step is in reach (round 12, stone 65).
        let mut in_reach = 0.0f32;
        // And the top of something solid over that, within the hands' catch.
        let mut caught = 0.0f32;
        let catch = crate::jump::catch_rise(me.class);
        for r in [2.5f32, 4.0, 5.5, 7.0, 9.0] {
            for k in 0..24 {
                let dir = V3::from_turns(Fx::from_raw(65536 * k / 24));
                let p = me.pos.add(dir.scale(fx(r)));
                // Only of ground that has been on the screen.
                if !self.mem.ground(m(p.x.add(o.x)), m(p.z.add(o.z))) {
                    continue;
                }
                let y = m(ground.ground_under(up(p, 30.0)));
                let dy = y - m(me.pos.y);
                // Land too steep to walk is a slope: no edge for the hands.
                let edge = y - m(ground.relief_at(p)) > 0.1;
                if dy > jump && dy <= catch && edge {
                    caught = caught.max(dy);
                } else if dy > jump && dy < 30.0 {
                    lowest_up = lowest_up.min(dy);
                } else if dy > 0.5 && dy <= jump {
                    in_reach = in_reach.max(dy);
                }
                deepest = deepest.max(-dy);
                if let Some(d) = ground.water_depth_at(p) {
                    water = water.max(m(d));
                }
            }
        }
        let mut parts = Vec::new();
        if in_reach > 0.0 {
            parts.push(format!(
                "seen ground {in_reach:.1} m up within 9 m is in a held jump's reach"
            ));
        }
        if caught > 0.0 {
            parts.push(format!(
                "seen ground {caught:.1} m up within 9 m is over a jump and no higher than the hands catch (a walk does not use the catch)"
            ));
        }
        if lowest_up < f32::MAX {
            // Land between the two heights is over a jump and no edge.
            let what = if lowest_up <= catch {
                "the nearest seen slope above a jump"
            } else if parts.is_empty() {
                "the nearest higher ground you have seen"
            } else {
                "the nearest seen ground higher than that"
            };
            parts.push(format!("{what} within 9 m is {lowest_up:.1} m up"));
        }
        if in_reach > 0.0 || caught > 0.0 || lowest_up < f32::MAX {
            parts.push(crate::jump::words(me.class));
        }
        if deepest > 13.0 {
            parts.push(format!("a drop of {deepest:.0} m beside it"));
        }
        if water > 0.0 {
            parts.push(format!("water up to {water:.1} m deep round it"));
        }
        if parts.is_empty() {
            "you have seen no ground within 9 m, higher or lower, that a jump lands on".into()
        } else {
            parts.join("; ")
        }
    }

    /// The end of a climb that went on past its landmark's height, in words.
    fn onward_words(&self, label: &str, top: f32, from_y: f32, y: f32, steps: u32) -> String {
        let o = self.w.map_origin();
        let now = m(self.w.players[0].pos.y);
        format!(
            "climbed {:.1} m in {steps} step{}, to y {:.1} m, past the top of {label} (y {top:.0} m); \
             no higher step to take from here over ground you have seen (look up and round, then `climb` again)",
            y.max(now) - from_y,
            if steps == 1 { "" } else { "s" },
            now + m(o.y),
        )
    }

    /// The end of a climb, in words: how high and how many steps, and what
    /// is above.
    fn top_words(&self, from_y: f32, y: f32, steps: u32) -> String {
        let o = self.w.map_origin();
        let hemmed = self.hemmed_in();
        format!(
            "climbed {:.1} m in {steps} step{}, to y {:.1} m; {}: {}",
            y - from_y,
            if steps == 1 { "" } else { "s" },
            y + m(o.y),
            if hemmed.starts_with("seen ground ") {
                "the climb stops here"
            } else {
                "the steps end here"
            },
            hemmed
        )
    }

    /// Can a thing at `point` see the walker? (`aim::sight_clear`, from its head.)
    fn in_sight_of(&self, point: V3) -> bool {
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = sim::aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: Default::default(),
            arena: &ground,
        };
        sim::aim::sight_clear(
            point.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)),
            sim::aim::origin(w.players[0].pos),
            &scene,
        )
    }

    /// Where to run: a place on ground the tester has seen, dry, a walk from
    /// here, further from the threat than here, with a rock between where
    /// there is one. The world's frame.
    fn away_goal(&self, th: &crate::observe::View) -> Option<V3> {
        let me = self.w.players[0].pos;
        let o = self.w.map_origin();
        let ground = self.w.terrain();
        let here = flat_gap(me, th.point);
        let mut best: Option<(f32, V3)> = None;
        for k in 0..24 {
            let dir = V3::from_turns(Fx::from_raw(65536 * k / 24));
            for d in [14.0f32, 24.0, 36.0] {
                let p = me.add(dir.scale(fx(d)));
                let y = ground.ground_under(V3::new(p.x, me.y.add(fx(3.0)), p.z));
                let there = V3::new(p.x, y, p.z);
                let dy = m(y.sub(me.y));
                if !(-6.0..=3.0).contains(&dy) {
                    continue;
                }
                // Water a body can wade (short of a swim) is ground to run over.
                if crate::path::feet_water(&ground, there) >= m(sim::tuning::water_swim_from()) {
                    continue;
                }
                if !self.mem.ground(m(p.x.add(o.x)), m(p.z.add(o.z))) {
                    continue;
                }
                // Not through the threat: the walk must not pass near it.
                let (ax, az) = (m(p.x.sub(me.x)), m(p.z.sub(me.z)));
                let (tx, tz) = (m(th.point.x.sub(me.x)), m(th.point.z.sub(me.z)));
                let len2 = (ax * ax + az * az).max(0.01);
                let along = ((tx * ax + tz * az) / len2).clamp(0.0, 1.0);
                let near = (tx - ax * along).hypot(tz - az * along);
                // Nearer than it is now, that is: with the creature on top of
                // her every way out starts within its reach, and all of them
                // were refused (seven blind walks of nine, 2026-12-23).
                if near < 8.0f32.min(here - 0.5) {
                    continue;
                }
                if !self.line_walkable(me, there) {
                    continue;
                }
                let gap = flat_gap(there, th.point);
                if gap < here + 6.0 {
                    continue;
                }
                let hidden = if self.in_sight_of_from(th.point, there) {
                    0.0
                } else {
                    20.0
                };
                let score = gap + hidden - d * 0.3;
                if best.is_none_or(|(s, _)| score > s) {
                    best = Some((score, there));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    fn in_sight_of_from(&self, from: V3, to: V3) -> bool {
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = sim::aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: Default::default(),
            arena: &ground,
        };
        sim::aim::sight_clear(
            from.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)),
            to.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)),
            &scene,
        )
    }

    /// Is the straight line from `a` to `b` level enough to run (no step over a
    /// stride's rise, no drop past the free fall)? Sampled every metre.
    fn line_walkable(&self, a: V3, b: V3) -> bool {
        let ground = self.w.terrain();
        let n = flat_gap(a, b).ceil().max(1.0) as i32;
        let mut last = a.y;
        for i in 1..=n {
            let p = a.add(b.sub(a).scale(Fx::ratio(i, n)));
            let y = ground.ground_under(V3::new(p.x, last.add(fx(0.7)), p.z));
            if m(y.sub(last)).abs() > 0.8 && m(last.sub(y)) > 3.0 || m(y.sub(last)) > 0.8 {
                return false;
            }
            last = y;
        }
        true
    }
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// Is this the start of a bot verb? (`get away` is two words.)
pub(crate) fn verb_of(cmd: &str, rest: &[&str]) -> Option<(Verb, usize)> {
    match cmd {
        "go" => Some((Verb::Go, 0)),
        "climb" => Some((Verb::Climb, 0)),
        "get" if rest.first() == Some(&"away") => Some((Verb::Away, 1)),
        "flee" => Some((Verb::Away, 0)),
        _ => None,
    }
}

/// `fight <target> [8s]`: `do attack`, with the words a fight has.
pub(crate) fn fight_args<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut v = vec!["attack"];
    let mut have_target = false;
    for a in args {
        if !have_target && (Ent::parse(a).is_some() || *a == "near") {
            have_target = true;
        }
        v.push(a);
    }
    if !have_target {
        v.insert(1, "near");
    }
    v
}

#[cfg(test)]
mod quiet {
    //! Which newcomers pass without stopping a walk.
    use super::*;

    /// The Underfall's far herd as a newcomer, watched for `age` frames.
    fn herd(s: &Session, age: u32) -> (String, Newcomer) {
        let o = s.w.map_origin();
        let v = s
            .bodies()
            .into_iter()
            .find(|v| v.gap > QUIET_FAR && !busy(&v.doing))
            .expect("a far standing body");
        let n = Newcomer {
            ent: Some(v.ent),
            text: String::new(),
            at: v.pos.add(o),
            frame: s.w.frame - age,
        };
        (v.name, n)
    }

    #[test]
    fn only_a_far_standing_harmless_kind_that_has_stopped_before_passes() {
        let mut s = Session::new();
        s.run("start underfall champion; step 60");
        let (kind, n) = herd(&s, 30);
        let mut crowd = vec![n];
        // A new kind stops.
        assert_eq!(s.quiet_crowd(&crowd), Some(false));
        s.note_stopped(&crowd);
        assert_eq!(s.stopped_kinds, std::slice::from_ref(&kind));
        assert_eq!(s.quiet_crowd(&crowd), Some(true));
        // Not watched long enough: no verdict yet.
        crowd[0].frame = s.w.frame;
        assert_eq!(s.quiet_crowd(&crowd), None);
        // It has moved since it came into view.
        crowd[0].frame = s.w.frame - 30;
        crowd[0].at.x = crowd[0].at.x.add(Fx::from_int(2));
        assert_eq!(s.quiet_crowd(&crowd), Some(false));
        // Shown attacking.
        let (_, n) = herd(&s, 30);
        s.hostile_kinds.push(kind);
        assert_eq!(s.quiet_crowd(&[n]), Some(false));
    }

    #[test]
    fn a_fork_has_the_kinds_that_have_stopped_a_walk() {
        let mut s = Session::new();
        s.run("start underfall champion");
        s.stopped_kinds.push("lakestilt".into());
        let r = s.run("step 5");
        let pic = r
            .rsplit_once("pic=")
            .expect("a picture")
            .1
            .trim()
            .to_string();
        // The walk goes on and more is stopped for; the fork is from before.
        s.stopped_kinds.push("gnawer".into());
        s.run("step 5");
        s.run(&format!("fork r1:{pic}"));
        assert_eq!(s.stopped_kinds, ["lakestilt"]);
    }
}
