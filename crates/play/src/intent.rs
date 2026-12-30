//! The reflex layer: an intent is played frame by frame until something
//! wakes the agent.
//!
//! Nothing here aims. Where the crosshair goes is [`Session::look_onto`]
//! (`aim::look_onto_closely`, which is the raycast run backwards), the class's
//! own way of throwing a blow is `hunt::Hands`, and the scripted hunter is
//! `hunt::Hunter` -- this module only chooses which of them to ask.

use hunt::Hands;
use sim::aim::Kind;
use sim::fixed::Fx;
use sim::moves::champion;
use sim::salvage::Weapon;
use sim::{Input, V3};

use crate::observe::{Ent, View};
use crate::path::{FALL_LIMIT, Opts, Path, Stop, walks_off};
use crate::{Session, err, m};

/// Who an intent is about.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Tgt {
    Near,
    Id(Ent),
}

/// What an attack's swings have done: the target's health as last seen, the
/// frames swung since it changed, and how many times it has stepped nearer
/// for want of a hit.
#[derive(Default)]
pub(crate) struct Swung {
    hp: i32,
    frames: u32,
    nearer: u32,
}

/// Swinging this long with no mark on the target, frames: two or more of the
/// slowest swings there are.
const SWUNG_AT_NOTHING: u32 = 150;

pub(crate) enum What {
    /// The creature's scripted hunter, plan and all (`Session::hunter`).
    Auto,
    /// Walk to the target; from far, along a path down and across the
    /// level's ledges and gaps (`crate::path`).
    /// The last place the target was seen is kept, for when it is not.
    Approach(Tgt, Box<Hands>, Path, Option<V3>),
    /// Go to a place on the floor (`goto <x> <z>`), by the same path. The
    /// goal is in the map's coordinates.
    Goto(V3, Path),
    Attack(Tgt, Box<Hands>, Path, Swung),
    Circle(bool, Tgt),
    /// Back off from the target; the frame it began on (`RETREAT_MIN`).
    Retreat(Tgt, u32),
    Wait(Tgt),
    /// A dodge toward a key, then until it is over.
    Dodge(u16, u32),
    /// Walk a hall's rooms: `+1` on, `-1` back, from this one.
    Rooms(i32, usize),
}

pub(crate) struct Intent {
    pub what: What,
    /// A frame and a place to judge "going nowhere" against.
    mark: (u32, V3),
    /// The pitch wanted before the intent began: what a melee fight is looked
    /// at with, held near level (`Session::close_look`), and what the look
    /// returns to when the intent ends, however it ends.
    pub(crate) rest: i16,
}

impl Intent {
    /// The body this intent is about, if one was named.
    pub(crate) fn target_ent(&self) -> Option<Ent> {
        match &self.what {
            What::Approach(Tgt::Id(e), ..)
            | What::Attack(Tgt::Id(e), ..)
            | What::Circle(_, Tgt::Id(e))
            | What::Retreat(Tgt::Id(e), _)
            | What::Wait(Tgt::Id(e)) => Some(*e),
            _ => None,
        }
    }

    /// What a woken `goto` keeps for the next one (`Session::parked`).
    pub(crate) fn park(self, frame: u32) -> Option<(u32, V3, Path)> {
        match self.what {
            What::Goto(goal, path) if path.active() => Some((frame, goal, path)),
            _ => None,
        }
    }

    pub(crate) fn make(
        s: &Session,
        name: &str,
        target: Option<&str>,
        extra: Option<&str>,
        goal: Option<(f32, f32)>,
    ) -> Result<Intent, String> {
        let tgt = match target {
            None | Some("near") => Tgt::Near,
            Some(t) => Tgt::Id(Ent::parse(t).ok_or_else(|| {
                err(
                    "no_target",
                    format!("no target `{t}`"),
                    "ids come from `obs`: c3, m0, d1",
                )
            })?),
        };
        let hands = || Box::new(Hands::new(0, 0x2545_F491));
        // An intent that points at something needs it in view, or remembered.
        let needs = |what: What| -> Result<What, String> {
            if s.target(tgt).is_none() {
                return Err(err(
                    "no_target",
                    "nothing in view or remembered to aim at",
                    "turn to find it (`look`, `step`); `obs` lists what is on screen",
                ));
            }
            Ok(what)
        };
        let what = match name {
            "auto" | "hunt" => {
                if s.hunter.is_none() {
                    return Err(err(
                        "no_plan",
                        "auto needs a creature with a hunter plan",
                        "a hall has none; `list` marks the species that do with *",
                    ));
                }
                What::Auto
            }
            "approach" | "go" => needs(What::Approach(tgt, hands(), Path::default(), None))?,
            "goto" => {
                let Some((x, z)) = goal else {
                    return Err(err(
                        "usage",
                        "goto wants a place",
                        "do goto <x> <z> [60s]: the numbers `obs` prints after @",
                    ));
                };
                let o = s.w.map_origin();
                let at = |v: f32| Fx::from_raw((v * 65536.0) as i32);
                let goal = V3::new(at(x), Fx::ZERO, at(z)).add(o);
                // Said before a step is taken: a place walking cannot reach.
                if let crate::reach::Verdict::Shut(why) = crate::reach::can_walk(&s.w, goal.sub(o))
                {
                    return Err(err(
                        "not_walkable",
                        format!("{x:.0},{z:.0} cannot be reached on foot: {why}"),
                        "`obs` and `look round` say what is round you; other places can still be gone to",
                    ));
                }
                // Cut short by a wake and asked again on the same frame: the
                // same walk, with its rehearsed way and the leg in hand.
                let path = match &s.parked {
                    Some((frame, at, path)) if *frame == s.w.frame && *at == goal => path.clone(),
                    _ => Path::default(),
                };
                What::Goto(goal, path)
            }
            "attack" | "hit" | "fight" => needs(What::Attack(
                tgt,
                hands(),
                Path::default(),
                Swung::default(),
            ))?,
            "circle-left" | "circle-l" => needs(What::Circle(true, tgt))?,
            "circle-right" | "circle-r" | "circle" => needs(What::Circle(false, tgt))?,
            "retreat" | "back" => needs(What::Retreat(tgt, s.w.frame))?,
            "wait" => What::Wait(tgt),
            "dodge" => What::Dodge(
                match extra {
                    Some("l") | Some("left") => Input::A,
                    Some("r") | Some("right") => Input::D,
                    Some("f") | Some("forward") => Input::W,
                    _ => Input::S,
                },
                0,
            ),
            "next" | "prev" => {
                let t = sim::tutorial::of(s.w.arena).ok_or_else(|| {
                    err(
                        "no_hall",
                        "next/prev walk a hall's rooms",
                        "`start hall champion`",
                    )
                })?;
                What::Rooms(
                    if name == "next" { 1 } else { -1 },
                    sim::tutorial::room_at(t, s.w.players[0].pos.x),
                )
            }
            other => {
                return Err(err(
                    "no_intent",
                    format!("no intent `{other}`"),
                    "`help` lists them",
                ));
            }
        };
        Ok(Intent {
            what,
            mark: (s.w.frame, s.w.players[0].pos),
            rest: s.want.1,
        })
    }
}

/// A ranged kit's short body this near (flat, metres) is looked at level.
const CLOSE: f32 = 4.0;
/// A body whose middle is lower than this above the feet is shorter than a
/// fighter; `aim::swing_stands` stoops a level swing to it.
const SHORT: f32 = 1.2;
/// A body whose middle is this far (metres) under the feet is below the
/// floor being fought on: the swing has to be looked down at it.
const UNDER: f32 = 1.0;
/// The furthest down a fighting look goes on its own, degrees. A standing
/// swing is level anywhere in the first 45 degrees below the horizon
/// (`aim::swing_path`), so nothing here changes the blow.
const LEVEL_DOWN: f32 = 15.0;
/// The step, degrees, by which the look is lowered to keep a body on screen.
const LOWER: f32 = 4.0;

/// Degrees as the wire's angle.
fn raw_deg(deg: f32) -> i16 {
    (deg * 65536.0 / 360.0) as i16
}

impl Session {
    /// Is the fighter on their feet with a swing on the left click?
    pub(crate) fn swings_standing(&self) -> bool {
        let me = &self.w.players[0];
        // The move the click throws: a Novice's is the weapon it holds
        // (`salvage::Carry::press` sends another button for it).
        let click = match me.kit.weapon() {
            Some(Weapon::Spear) => champion::SPEAR_GROUND,
            Some(Weapon::Maul) => champion::HAMMER_GROUND,
            None => sim::state::SLOT_POKE,
        };
        let swings = sim::moves::get(me.class, click).aim() == Kind::Swing;
        swings && me.grounded
    }

    /// Where to look at a target during an intent. The yaw is always onto it.
    ///
    /// **A standing fighter whose left click is a swing looks near level**:
    /// the pitch the player had, held within [`LEVEL_DOWN`] of the horizon.
    /// Putting the crosshair on a body a few metres off means looking at the
    /// floor (the camera is high behind the shoulder), which changes nothing
    /// about a standing swing and leaves only grass on the screen. The pitch
    /// is `aim::look_onto`'s where the blow needs it -- the body above the
    /// eye or under the floor stood on, or the fighter in the air -- and it
    /// is lowered toward that, a step at a time, only as far as keeps the
    /// body on screen.
    ///
    /// Anything else -- a kit that throws what it aims, a swing in the air --
    /// takes `look_onto`'s answer, except a short body close by, which keeps
    /// the pitch the player had.
    pub(crate) fn close_look(&self, v: &View, rest: i16) -> (u16, i16) {
        let (a, p) = self.look_onto(v.point);
        let me = &self.w.players[0];
        let dy = m(v.point.y.sub(me.pos.y));
        if !self.swings_standing() {
            let low = v.gap <= CLOSE && dy < SHORT;
            return (a, if low { rest } else { p });
        }
        if p > 0 || dy < -UNDER {
            return (a, p);
        }
        let level = rest.clamp(-raw_deg(LEVEL_DOWN), 0);
        let mut pitch = level;
        while pitch > p {
            if self.visible_at((a, pitch), v.point) {
                return (a, pitch);
            }
            pitch = pitch.saturating_sub(raw_deg(LOWER)).max(p);
        }
        // Not on screen even looked straight at (behind something): level.
        (
            a,
            if self.visible_at((a, p), v.point) {
                p
            } else {
                level
            },
        )
    }

    /// Why a walk at a target is going nowhere, from where the body stands.
    fn why_not(&self, v: Option<&View>) -> String {
        let Some(v) = v else {
            return "lost sight of it".into();
        };
        let dy = m(v.point.y.sub(self.w.players[0].pos.y));
        if dy > 4.0 {
            format!("target out of reach above ({dy:.0} m up)")
        } else if dy < -FALL_LIMIT {
            format!("no way down within reach (target {:.0} m below)", -dy)
        } else {
            "no way on from here".into()
        }
    }

    /// Why a target is not there to be fought: it died (the intent is done,
    /// not stuck), or it is out of sight.
    fn gone_why(&self, t: Tgt) -> String {
        match t {
            Tgt::Id(e) if self.has_fallen(e) => format!("{} is dead", e.label()),
            _ => "stuck: target gone: lost sight of it".into(),
        }
    }

    fn target(&self, t: Tgt) -> Option<View> {
        match t {
            Tgt::Near => self.locate(None),
            Tgt::Id(e) => self.locate(Some(e)),
        }
    }

    /// The next frame of the running intent: the buttons and the look, or why
    /// it is finished.
    pub(crate) fn intent_frame(&mut self, left: u32) -> (Input, Option<String>) {
        let Some(mut intent) = self.intent.take() else {
            return (Input::default(), Some("no intent".into()));
        };
        let (input, why) = self.step_intent(&mut intent, left);
        self.intent = Some(intent);
        (self.novice_buttons(input), why)
    }

    /// A Novice has the stick, jump, crouch, dodge and the left
    /// click. The class plans behind `attack`
    /// and `auto` press the whole Champion kit; a press of a button the Novice
    /// has not got is a press of the left click instead, never a dead button.
    pub(crate) fn novice_buttons(&self, mut input: Input) -> Input {
        if !self.is_recruit() {
            return input;
        }
        let gone = Input::RIGHT | Input::MIDDLE | Input::SPECIAL | Input::MECHANIC;
        let side = Input::SIDE_A | Input::SIDE_B | Input::KEY_F | Input::KEY_R;
        if input.bits & gone != 0 {
            input.bits |= Input::LEFT;
        }
        input.bits &= !(gone | side);
        input
    }

    fn step_intent(&mut self, intent: &mut Intent, left: u32) -> (Input, Option<String>) {
        let me = self.w.players[0];
        let idle = Input::looking_at(0, self.want.0, self.want.1);
        // Going nowhere for a second and a half while trying to.
        let moving_intent = match &intent.what {
            // On a path it is the path that knows whether it is getting on.
            What::Approach(_, _, path, _) => !path.active(),
            What::Auto => true,
            What::Retreat(..) | What::Rooms(..) => true,
            _ => false,
        };
        if self.w.frame.saturating_sub(intent.mark.0) >= 90 {
            let moved = crate::flat_gap(me.pos, intent.mark.1);
            if moving_intent && moved < 0.5 {
                // Auto stands still in a fight on purpose: only from afar is
                // standing still going nowhere.
                let tgt = match &intent.what {
                    What::Approach(t, ..) => Some(*t),
                    What::Auto => Some(Tgt::Near),
                    _ => None,
                };
                let v = tgt.and_then(|t| self.target(t));
                let far =
                    !matches!(intent.what, What::Auto) || v.as_ref().is_none_or(|v| v.gap > 12.0);
                if far {
                    return (
                        idle,
                        Some(format!(
                            "stuck: not getting anywhere: {}",
                            self.why_not(v.as_ref())
                        )),
                    );
                }
            }
            intent.mark = (self.w.frame, me.pos);
        }
        let rest = intent.rest;
        let facing = |s: &Session, v: &View, bits: u16| {
            let (a, p) = s.close_look(v, rest);
            Input::looking_at(bits, a, p)
        };
        match &mut intent.what {
            What::Auto => {
                let Some(hunter) = self.hunter.as_mut() else {
                    return (idle, Some("no hunter".into()));
                };
                let input = hunter.act(&self.w);
                // Never off a drop the planner would not take.
                if walks_off(&self.w, &self.gov[0], input) {
                    let held = input.bits & !(Input::W | Input::A | Input::S | Input::D);
                    return (
                        Input {
                            bits: held,
                            ..input
                        },
                        None,
                    );
                }
                (input, None)
            }
            What::Approach(t, hands, path, last) => {
                let Some(v) = self.target(*t) else {
                    // Out of view and out of memory: where it was last seen.
                    let Some(at) = *last else {
                        return (
                            idle,
                            Some("stuck: lost sight of it, and never saw where".into()),
                        );
                    };
                    let o = self.w.map_origin();
                    let place = format!("{:.1},{:.1}", m(at.x.add(o.x)), m(at.z.add(o.z)));
                    return match path.frame(
                        &self.w,
                        &self.gov[0],
                        at,
                        ARRIVE,
                        &Opts {
                            walk_only: self.hands,
                            ..Opts::walk(&self.w, at)
                        },
                    ) {
                        Ok(input) => (input, None),
                        Err(Stop::Arrived(_)) => (
                            idle,
                            Some(format!(
                                "stuck: lost sight -- went to where it was last seen, {place}, and it is not there"
                            )),
                        ),
                        Err(Stop::Stuck(why)) => (
                            idle,
                            Some(format!(
                                "stuck: lost sight -- going to last seen at {place}: {why}"
                            )),
                        ),
                        Err(Stop::Unseen | Stop::Top(_)) => (idle, Some("done".into())),
                        Err(Stop::Jump) => (idle, Some(format!("stuck: {}", crate::bot::YOURS))),
                    };
                };
                *last = Some(v.point);
                let reach = m(hands.reach(&me));
                if v.gap <= reach * 0.8 {
                    return (
                        facing(self, &v, 0),
                        Some(format!("in reach of {}", v.ent.label())),
                    );
                }
                // From far, the way there is a path; near, a walk at it, unless
                // the walk goes off a drop the planner would not take.
                let straight = level_or_onto(self, &v, Input::W, reach, rest);
                if v.gap > 25.0
                    || (path.active() && v.gap > 20.0)
                    || walks_off(&self.w, &self.gov[0], straight)
                {
                    let arrive = reach * 0.8;
                    return match path.frame(
                        &self.w,
                        &self.gov[0],
                        v.point,
                        arrive,
                        &Opts {
                            walk_only: self.hands,
                            ..Opts::walk(&self.w, v.point)
                        },
                    ) {
                        Ok(input) => (input, None),
                        Err(Stop::Arrived(_)) => (
                            facing(self, &v, 0),
                            Some(format!("in reach of {}", v.ent.label())),
                        ),
                        Err(Stop::Stuck(why)) => (idle, Some(format!("stuck: {why}"))),
                        Err(Stop::Unseen | Stop::Top(_)) => (idle, Some("done".into())),
                        Err(Stop::Jump) => (idle, Some(format!("stuck: {}", crate::bot::YOURS))),
                    };
                }
                *path = Path::default();
                (straight, None)
            }
            What::Goto(goal, path) => {
                match path.frame(
                    &self.w,
                    &self.gov[0],
                    *goal,
                    ARRIVE,
                    &Opts {
                        walk_only: self.hands,
                        ..Opts::walk(&self.w, *goal)
                    },
                ) {
                    Ok(input) => (input, None),
                    Err(Stop::Arrived(d)) => {
                        let at = *goal;
                        let o = self.w.map_origin();
                        (
                            idle,
                            Some(format!(
                                "arrived at {:.1},{:.1} ({d:.1} m off)",
                                m(at.x.sub(o.x)),
                                m(at.z.sub(o.z))
                            )),
                        )
                    }
                    Err(Stop::Stuck(why)) => {
                        // Asked again from where the walk ended: a goal that looked
                        // open from far away can be plainly shut from here.
                        let o = self.w.map_origin();
                        let from_here = match crate::reach::can_walk(&self.w, goal.sub(o)) {
                            crate::reach::Verdict::Shut(shut) => format!(" -- from here {shut}"),
                            crate::reach::Verdict::Open => String::new(),
                        };
                        (idle, Some(format!("stuck: {why}{from_here}")))
                    }
                    Err(Stop::Unseen | Stop::Top(_)) => (idle, Some("done".into())),
                    Err(Stop::Jump) => (idle, Some(format!("stuck: {}", crate::bot::YOURS))),
                }
            }
            What::Attack(t, hands, path, swung) => {
                let Some(v) = self.target(*t) else {
                    return (idle, Some(self.gone_why(*t)));
                };
                let reach = m(hands.reach(&me));
                // **Nothing landing is seen**: the reach is to its nearest
                // part as measured flat, and a body lying down can be under
                // the swing there. After a while without a mark on it, nearer;
                // and with no nearer to go, said, not swung at the air until
                // the time is up (a blind walk swung 57 times, 2026-12-23).
                if v.hp != swung.hp {
                    *swung = Swung {
                        hp: v.hp,
                        nearer: swung.nearer,
                        ..Swung::default()
                    };
                }
                if swung.frames >= SWUNG_AT_NOTHING {
                    swung.frames = 0;
                    swung.nearer += 1;
                    if swung.nearer > 2 {
                        return (
                            idle,
                            Some(format!(
                                "stuck: no damage to {}, {:.1} m off: move or look yourself",
                                v.ent.label(),
                                v.gap
                            )),
                        );
                    }
                }
                let share = [0.85, 0.5, 0.2][swung.nearer.min(2) as usize];
                let bits = if v.gap > (reach * share).max(0.6) {
                    Input::W
                } else {
                    swung.frames += 1;
                    Input::LEFT
                };
                let plan = facing(self, &v, bits);
                // The walk to it goes the planner's way where the straight
                // one is off a drop.
                if bits == Input::W && walks_off(&self.w, &self.gov[0], plan) {
                    return match path.frame(
                        &self.w,
                        &self.gov[0],
                        v.point,
                        reach * 0.8,
                        &Opts {
                            walk_only: self.hands,
                            ..Opts::walk(&self.w, v.point)
                        },
                    ) {
                        Ok(input) => (input, None),
                        Err(Stop::Arrived(_)) => (idle, None),
                        Err(Stop::Stuck(why)) => (idle, Some(format!("stuck: {why}"))),
                        Err(Stop::Unseen | Stop::Top(_)) => (idle, Some("done".into())),
                        Err(Stop::Jump) => (idle, Some(format!("stuck: {}", crate::bot::YOURS))),
                    };
                }
                // Without time to commit, the Elementalist's hands only
                // push. A push through empty air cannot hurt anything.
                // Budget a cast from the time requested and the windup
                // the player sees. A new attack can still interrupt it.
                let window = (me.class == sim::Class::Elementalist).then(|| {
                    let budget = v.windup.map_or(left, |(t, _)| left.min(u32::from(t)));
                    budget.min(i32::MAX as u32) as i32
                });
                let mut out = hands.hit(&self.w, &me, v.point, plan, window);
                // A tap places the pillar on the press. If the player's
                // hand is still turning from the body to the floor, send
                // the look alone. Test a copy so the hand advances once.
                let fire = sim::moves::elementalist::keys::FIRE;
                if me.class == sim::Class::Elementalist && out.has(fire) {
                    let mut hand = self.gov[0];
                    let sent = hand.step(&me, out);
                    if (sent.aim, sent.pitch) != (out.aim, out.pitch) {
                        out.bits &= !fire;
                    }
                }
                (hands.finish(&self.w, &me, out), None)
            }
            What::Circle(left, t) => {
                let Some(v) = self.target(*t) else {
                    return (idle, Some("no target".into()));
                };
                let side = if *left { Input::A } else { Input::D };
                let near = if v.gap > 7.0 { Input::W } else { 0 };
                (facing(self, &v, side | near), None)
            }
            What::Retreat(t, from) => {
                let Some(v) = self.target(*t) else {
                    return (idle, Some(self.gone_why(*t)));
                };
                // Clear at 14 m -- but only after it has backed for a second.
                // Checked on the first frame it ended at once, having moved
                // nothing, for any target already that far off.
                let backed = self.w.frame.saturating_sub(*from);
                if v.gap >= 14.0 && backed >= RETREAT_MIN {
                    return (facing(self, &v, 0), Some("14m clear".into()));
                }
                (facing(self, &v, Input::S), None)
            }
            What::Wait(t) => match self.target(*t) {
                Some(v) => (facing(self, &v, 0), None),
                None => (idle, None),
            },
            What::Dodge(key, age) => {
                *age += 1;
                if *age == 1 {
                    return (
                        Input::looking_at(Input::SHIFT | *key, self.want.0, self.want.1),
                        None,
                    );
                }
                if *age >= 3 && me.action.actionable() {
                    return (idle, Some("dodge over".into()));
                }
                (idle, None)
            }
            What::Rooms(dir, from) => {
                let Some(t) = sim::tutorial::of(self.w.arena) else {
                    return (idle, Some("not in a hall".into()));
                };
                let room = sim::tutorial::room_at(t, me.pos.x);
                if room != *from {
                    return (idle, Some(format!("in room {}", room + 1)));
                }
                // Along the hall (+x) or back; a jump now and then for a bay's
                // shelf or wall.
                // Toward the hall's axis (z = 0) as it goes.
                let ahead = Fx::from_int(8 * *dir);
                let yaw = (sim::math::atan2_turns(me.pos.z.neg(), ahead).raw() & 0xFFFF) as u16;
                let jump = if !self.hands && self.w.frame % 50 < 3 {
                    Input::SPACE
                } else {
                    0
                };
                (Input::looking_at(Input::W | jump, yaw, 0), None)
            }
        }
    }
}

/// How near a `goto` counts as there, metres.
const ARRIVE: f32 = 2.5;

/// A retreat backs away at least this many frames before its 14 m stop can end it.
const RETREAT_MIN: u32 = 60;

/// Walking at something: the crosshair on it if it is in reach, otherwise
/// along the way there with the look level (a target far below is not looked
/// down at: the tester's -31 degrees).
fn level_or_onto(s: &Session, v: &View, bits: u16, reach: f32, rest: i16) -> Input {
    if v.gap <= reach * 1.5 {
        let (a, p) = s.close_look(v, rest);
        return Input::looking_at(bits, a, p);
    }
    let to = v.point.sub(s.w.players[0].pos);
    let yaw = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    Input::looking_at(bits, yaw, 0)
}
