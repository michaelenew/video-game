//! The reflex layer: an intent is played frame by frame until something
//! wakes the agent.
//!
//! Nothing here aims. Where the crosshair goes is [`Session::look_onto`]
//! (`aim::look_onto_closely`, which is the raycast run backwards), the class's
//! own way of throwing a blow is `hunt::Hands`, and the scripted hunter is
//! `hunt::Hunter` -- this module only chooses which of them to ask.

use hunt::Hands;
use sim::fixed::Fx;
use sim::{Input, V3};

use crate::observe::{Ent, View};
use crate::path::{Path, Stop};
use crate::{Session, err, m};

/// Who an intent is about.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Tgt {
    Near,
    Id(Ent),
}

pub(crate) enum What {
    /// The creature's scripted hunter, plan and all (`Session::hunter`).
    Auto,
    /// Walk to the target; from far, along a path down and across the
    /// level's ledges and gaps (`crate::path`).
    Approach(Tgt, Box<Hands>, Path),
    /// Go to a place on the floor (`goto <x> <z>`), by the same path. The
    /// goal is in the map's coordinates.
    Goto(V3, Path),
    Attack(Tgt, Box<Hands>),
    Circle(bool, Tgt),
    Retreat(Tgt),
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
}

impl Intent {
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
            "approach" | "go" => needs(What::Approach(tgt, hands(), Path::default()))?,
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
                // Cut short by a wake and asked again on the same frame: the
                // same walk, with its rehearsed way and the leg in hand.
                let path = match &s.parked {
                    Some((frame, at, path)) if *frame == s.w.frame && *at == goal => path.clone(),
                    _ => Path::default(),
                };
                What::Goto(goal, path)
            }
            "attack" | "hit" | "fight" => needs(What::Attack(tgt, hands()))?,
            "circle-left" | "circle-l" => needs(What::Circle(true, tgt))?,
            "circle-right" | "circle-r" | "circle" => needs(What::Circle(false, tgt))?,
            "retreat" | "back" => needs(What::Retreat(tgt))?,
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
        })
    }
}

impl Session {
    fn target(&self, t: Tgt) -> Option<View> {
        match t {
            Tgt::Near => self.locate(None),
            Tgt::Id(e) => self.locate(Some(e)),
        }
    }

    /// The next frame of the running intent: the buttons and the look, or why
    /// it is finished.
    pub(crate) fn intent_frame(&mut self) -> (Input, Option<String>) {
        let Some(mut intent) = self.intent.take() else {
            return (Input::default(), Some("no intent".into()));
        };
        let out = self.step_intent(&mut intent);
        self.intent = Some(intent);
        out
    }

    fn step_intent(&mut self, intent: &mut Intent) -> (Input, Option<String>) {
        let me = self.w.players[0];
        let idle = Input::looking_at(0, self.want.0, self.want.1);
        // Going nowhere for a second and a half while trying to.
        let moving_intent = match &intent.what {
            // On a path it is the path that knows whether it is getting on.
            What::Approach(_, _, path) => !path.active(),
            What::Retreat(..) | What::Rooms(..) => true,
            _ => false,
        };
        if self.w.frame.saturating_sub(intent.mark.0) >= 90 {
            let moved = crate::flat_gap(me.pos, intent.mark.1);
            if moving_intent && moved < 0.5 {
                return (idle, Some("stuck: not getting anywhere".into()));
            }
            intent.mark = (self.w.frame, me.pos);
        }
        let facing = |s: &Session, v: &View, bits: u16| {
            let (a, p) = s.look_onto(v.point);
            Input::looking_at(bits, a, p)
        };
        match &mut intent.what {
            What::Auto => {
                let Some(hunter) = self.hunter.as_mut() else {
                    return (idle, Some("no hunter".into()));
                };
                (hunter.act(&self.w), None)
            }
            What::Approach(t, hands, path) => {
                let Some(v) = self.target(*t) else {
                    return (idle, Some("no target".into()));
                };
                let reach = m(hands.reach(&me));
                if v.gap <= reach * 0.8 {
                    return (
                        facing(self, &v, 0),
                        Some(format!("in reach of {}", v.ent.label())),
                    );
                }
                // From far, the way there is a path; near, a walk at it.
                if v.gap > 25.0 || (path.active() && v.gap > 20.0) {
                    let arrive = reach * 0.8;
                    return match path.frame(&self.w, &self.gov[0], v.point, arrive) {
                        Ok(input) => (input, None),
                        Err(Stop::Arrived(_)) => (
                            facing(self, &v, 0),
                            Some(format!("in reach of {}", v.ent.label())),
                        ),
                        Err(Stop::Stuck(why)) => (idle, Some(format!("stuck: {why}"))),
                    };
                }
                *path = Path::default();
                (level_or_onto(self, &v, Input::W, reach), None)
            }
            What::Goto(goal, path) => match path.frame(&self.w, &self.gov[0], *goal, ARRIVE) {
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
                Err(Stop::Stuck(why)) => (idle, Some(format!("stuck: {why}"))),
            },
            What::Attack(t, hands) => {
                let Some(v) = self.target(*t) else {
                    return (idle, Some("target gone".into()));
                };
                let reach = m(hands.reach(&me));
                let bits = if v.gap > reach * 0.85 {
                    Input::W
                } else {
                    Input::LEFT
                };
                let plan = facing(self, &v, bits);
                let out = hands.hit(&self.w, &me, v.point, plan, None);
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
            What::Retreat(t) => {
                let Some(v) = self.target(*t) else {
                    return (idle, Some("no target".into()));
                };
                if v.gap >= 14.0 {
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
                let jump = if self.w.frame % 50 < 3 {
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

/// Walking at something: the crosshair on it if it is in reach, otherwise
/// along the way there with the look level (a target far below is not looked
/// down at: the tester's -31 degrees).
fn level_or_onto(s: &Session, v: &View, bits: u16, reach: f32) -> Input {
    if v.gap <= reach * 1.5 {
        let (a, p) = s.look_onto(v.point);
        return Input::looking_at(bits, a, p);
    }
    let to = v.point.sub(s.w.players[0].pos);
    let yaw = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    Input::looking_at(bits, yaw, 0)
}
