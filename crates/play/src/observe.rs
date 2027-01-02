//! What the fighter can see and hear, and what counts as an event.
//!
//! The screen is the simulation's own (`aim::in_view`: a cone round the look
//! from the camera's eye, then `sight_clear` from the chest, so nothing
//! behind the camera and nothing behind a rock is listed). What is heard is
//! the sound crate's cue table, read the way the game plays it.

use hunt::replay::contact::{self, Source};
use sim::aim;
use sim::critter::is as cs;
use sim::fixed::Fx;
use sim::math::{atan2_turns, wrap_turns};
use sim::monster::Doing;
use sim::state::{Action, ImpactRecovery, MAX_PLAYERS, Player};
use sim::{Input, V3, World};

use std::cell::RefCell;

use crate::{Ev, Kind, MEMORY, Session, bearing_text, flat_gap, m};

/// Something that can be pointed at, by the label an observation prints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ent {
    /// A creature (`m0`).
    Monster(usize),
    /// One of a pack (`c3`).
    Critter(usize),
    /// A fighter nobody plays: a hall's dummy (`d1`).
    Fighter(usize),
    /// A generated animal, awake or resting (`b3`), by kind.
    Bred(usize),
}

impl Ent {
    pub fn label(self) -> String {
        match self {
            Ent::Monster(i) => format!("m{i}"),
            Ent::Critter(i) => format!("c{i}"),
            Ent::Fighter(i) => format!("d{i}"),
            Ent::Bred(i) => format!("b{i}"),
        }
    }

    pub fn parse(s: &str) -> Option<Ent> {
        let n: usize = s.get(1..)?.parse().ok()?;
        match s.as_bytes().first()? {
            b'm' => Some(Ent::Monster(n)),
            b'c' => Some(Ent::Critter(n)),
            b'd' => Some(Ent::Fighter(n)),
            b'b' => Some(Ent::Bred(n)),
            _ => None,
        }
    }
}

/// One body, as the agent is told of it.
#[derive(Clone, Debug)]
pub struct View {
    pub ent: Ent,
    pub name: String,
    /// Its feet.
    pub pos: V3,
    /// Where the crosshair goes to be on it.
    pub point: V3,
    /// Metres along the floor.
    pub gap: f32,
    /// Degrees off the look, right positive.
    pub bearing: f32,
    pub hp: i32,
    pub doing: String,
    /// A damaging wind-up begun: frames left and frames in all.
    pub windup: Option<(u16, u16)>,
    pub leader: bool,
    /// On the screen and not behind anything.
    pub seen: bool,
    /// A record in the Meadow, not a body in the world: its hp is a whole percent.
    pub far: bool,
}

fn fallen_point(at: V3) -> V3 {
    at.add(V3::new(Fx::ZERO, Fx::ratio(3, 10), Fx::ZERO))
}

/// A bred creature as a first-time player names it, from its body alone: how
/// long it is and how many legs it has. Never its row, its genes or what
/// kind of animal the generator made of it.
pub fn bred_name(kind: usize, herd: bool) -> String {
    use sim::breed::{shape::Shape, world};
    let sh = Shape::of(world::genome_of(kind));
    let (len, _) = world::size_of(kind);
    let metres = m(len);
    let size = if metres >= 2.0 {
        format!("{metres:.0}")
    } else {
        format!("{metres:.1}")
    };
    let body = if sh.limbless {
        "legless crawler"
    } else {
        match sh.legs {
            2 => "two-legged creature",
            4 => "four-legged creature",
            6 => "six-legged creature",
            _ => "many-legged crawler",
        }
    };
    // Seen as many: the picture draws every member, and one name for the lot
    // ("a legless crawler") sent testers looking for a body among the dots.
    let count = world::genome_of(kind).mind.swarm.count;
    if herd {
        let long = m(sim::tuning::herd_long_each());
        return format!("a herd, two dozen {body}s, each about {long:.1} m");
    }
    if count > 0 {
        let size = m(world::member_half(kind).x) * 2.0;
        return format!("a swarm, dozens moving as one, each about {size:.1} m");
    }
    format!("a {body}, about {size} m")
}

/// How many times its own height off a resting creature may stand and still be
/// listed: a degree of the view, sixteen pixels of a full screen. Nearer than
/// that a player sees an animal; further, a speck.
const SPECK: f32 = 60.0;

/// A drop past an edge, metres, that is worth telling of: over what a fall
/// costs nothing from.
const EDGE_DROP: f32 = 8.0;

/// Whose small bodies the world holds, if it holds any.
fn w_critters_species(w: &sim::World) -> Option<sim::species::SpeciesId> {
    w.critters.any().then_some(w.critters.species)
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

/// **A large thing on the map a walker can see from far off** (the
/// `landmarks:` line): a name, its foot, and how high it stands over the
/// foot. The table is built from what `sim` exposes of the Underfall
/// ([`underfall_landmarks`]); nothing about any one of them is written here.
#[derive(Clone, Debug, PartialEq)]
pub struct Landmark {
    pub name: &'static str,
    /// Its foot on the map, metres: the middle of it along `x`, the floor's
    /// `y`, `z`.
    pub foot: [f32; 3],
    /// How far it reaches to either side of the foot along `x`, metres: a
    /// fall is seen by its edges as well as its middle.
    pub half: f32,
    /// How high it stands over its foot, metres.
    pub top: f32,
}

thread_local! {
    /// A table standing in for the Underfall's, for tests (`None`: the real one).
    static TEST_LANDMARKS: RefCell<Option<Vec<Landmark>>> = const { RefCell::new(None) };
}

/// Test hook: use `list` instead of [`underfall_landmarks`] on this thread
/// (`None` puts the real one back).
#[doc(hidden)]
pub fn set_test_landmarks(list: Option<Vec<Landmark>>) {
    TEST_LANDMARKS.with(|c| *c.borrow_mut() = list);
}

/// Most landmarks a reply names; the rest are counted.
const LANDMARK_LIMIT: usize = 4;
/// Further than this (metres, flat) a landmark is not asked about.
const LANDMARK_FAR: f32 = 1000.0;

/// Centimetres to metres, for the `sim` constants kept in map centimetres.
fn cm(v: i32) -> f32 {
    v as f32 / 100.0
}

/// Metres to a fixed-point coordinate.
fn fx_m(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// **The Underfall's large things**, from what `sim` says of them: the great
/// fall (its foot to the lid's hole it pours from), the builder's crag on the
/// crossing, the hole in the lid, and the trees that stand on the way down.
pub fn underfall_landmarks() -> Vec<Landmark> {
    use sim::underfall::{columns, course, layout, rent, seam, spray};
    let floor = cm(spray::FLOOR);
    // The great fall's water: its box's ends (`rent::FALLS`), from the foot to
    // the lid's hole it pours out of.
    let fall = rent::FALLS[0].x;
    let mut out = vec![Landmark {
        name: "waterfall",
        foot: [cm(spray::FOOT_AT.0), floor, cm(spray::FOOT_AT.1)],
        half: (fall[1] - fall[0]) as f32 / 2.0,
        top: layout::SHELF_UNDER as f32 - floor,
    }];
    // The crag: the builder's hill, on the neck's west bank since round 9
    // (`layout::hill`), named at the crag mound's middle, as wide as its
    // radius, as high as the land stands there over the hill's floor.
    let hill_floor = cm(spray::HILL_FLOOR);
    let crag = layout::hill()[1];
    let summit = layout::land()
        .height(
            sim::Fx::from_int(crag.x / 100),
            sim::Fx::from_int(crag.z / 100),
        )
        .to_f32_for_render();
    out.push(Landmark {
        name: "crag",
        foot: [cm(crag.x), hill_floor, cm(crag.z)],
        half: cm(crag.radius) / 2.0,
        top: summit - hill_floor,
    });
    // The climb reaches the lid, but its foot is the first boulder.
    // Under the first checkpoint is deep water, thirteen metres past it.
    let (at, base, half) = if seam::LAID {
        let first = seam::STONES[0];
        (first.at, cm(first.top), cm(first.half))
    } else {
        let c = course::course();
        (c.stands[c.lookout].at, floor, cm(course::FOOT_REACH) / 2.)
    };
    out.push(Landmark {
        name: "course",
        foot: [cm(at.0), base, cm(at.1)],
        half,
        top: cm(course::LID_TOP) - base,
    });
    // The new hole in the lid, at the middle of its back edge.
    let n = rent::NEW_HOLE_BACK.len() as f32;
    let (sx, sz) = rent::NEW_HOLE_BACK
        .iter()
        .fold((0.0, 0.0), |a, p| (a.0 + p.0 as f32, a.1 + p.1 as f32));
    out.push(Landmark {
        name: "lid hole",
        foot: [sx / n, layout::SHELF_UNDER as f32, sz / n],
        half: (rent::NEW_HOLE_X.1 - rent::NEW_HOLE_X.0) as f32 / 2.0,
        top: (layout::SHELF_TOP - layout::SHELF_UNDER) as f32,
    });
    // The mountain, 360 m west of the climb-out on the lid (`shelf::peak`,
    // the tall horn's foot course): named at the horn's middle, as wide as its
    // foot, as high as its top over the lid.
    let horn = sim::shelf::peak::PEAK[0];
    let top = sim::shelf::peak::PEAK[sim::shelf::peak::TALL - 1].top;
    out.push(Landmark {
        name: "mountain",
        foot: [cm(horn.x), cm(horn.foot), cm(horn.z)],
        half: cm(horn.low),
        top: cm(top - horn.foot),
    });
    let (x, z, radius, _) = layout::STEMS[0];
    out.push(Landmark {
        name: "great trunk",
        foot: [x as f32, 0., z as f32],
        half: radius as f32,
        top: layout::SHELF_UNDER as f32,
    });
    for c in columns::columns()
        .iter()
        .filter(|c| c.tree.kind == sim::underfall::growth::Kind::Tree)
    {
        out.push(Landmark {
            name: "tree",
            foot: [cm(c.tree.x), cm(c.tree.y), cm(c.tree.z)],
            half: cm(c.tree.r),
            top: cm(c.tree.h),
        });
    }
    out
}

impl Session {
    pub(crate) fn aim_turns(&self) -> Fx {
        Fx::from_raw(self.aim as i32)
    }

    pub(crate) fn off_look(&self, to: V3) -> f32 {
        let want = atan2_turns(to.z, to.x);
        m(wrap_turns(want.sub(self.aim_turns()))) * 360.0
    }

    /// **How low a creature carries its head, and how tall it stands**, off
    /// the parts the renderer draws at the pose it is in: the skull's middle
    /// and the highest crown, in metres over its feet. `None` for a body with
    /// no skull or head part.
    fn head_and_top(mon: &sim::monster::Monster) -> Option<(f32, f32)> {
        let sp = mon.sp();
        let rig = mon.rig();
        let (mut head, mut top) = (None, f32::MIN);
        for part in 0..sp.part_count() {
            let sh = sp.shape(part);
            if sh.hollow {
                continue;
            }
            let half = Fx::ratio(1, 2);
            let mid = V3::new(
                sh.min.x.add(sh.max.x).mul(half),
                sh.min.y.add(sh.max.y).mul(half),
                sh.min.z.add(sh.max.z).mul(half),
            );
            let y = m(rig.part_to_world(part, mid).y) - m(mon.pos.y);
            let name = lower(sp.parts[part].name);
            if name.contains("skull") || name.contains("head") {
                head = Some(y);
            }
            top = top.max(y + m(sh.max.y.sub(sh.min.y)) * 0.5);
        }
        head.map(|h| (h, top))
    }

    /// The body a creature is facing and could be going for: the nearest
    /// living small body within `reach` metres in front of it.
    fn facing_critter(&self, mon: &sim::monster::Monster, reach: f32) -> Option<usize> {
        let w = &self.w;
        let sp = w.critters.sp();
        let mut best: Option<(f32, usize)> = None;
        for (i, c) in w.critters.iter().enumerate() {
            if !c.alive() || c.state == cs::DEAD {
                continue;
            }
            let to = c.body(sp).middle().sub(mon.pos);
            let gap = m(to.flat_len());
            let off = m(wrap_turns(atan2_turns(to.z, to.x).sub(mon.yaw))) * 360.0;
            if gap <= reach && off.abs() <= 50.0 && best.is_none_or(|(g, _)| gap < g) {
                best = Some((gap, i));
            }
        }
        best.map(|(_, i)| i)
    }

    /// **What the screen shows of a stalk**, said from the body: where the head
    /// is, whether it moves, and what it faces. Nothing of what is behind it.
    fn stalk_text(&self, mon: &sim::monster::Monster) -> String {
        let moving = mon.speed.abs().raw() > Fx::ratio(1, 20).raw();
        let low = Self::head_and_top(mon).is_some_and(|(h, top)| h < 0.4 * top);
        let toward = self.facing_critter(mon, 120.0).map(|i| {
            if self.w.critters.sp().id == sim::species::SpeciesId::LAKESTILTS {
                "the herd".to_string()
            } else {
                format!("a {}", self.critter_name(i))
            }
        });
        let at = toward
            .as_ref()
            .map_or(String::new(), |t| format!(" at {t}"));
        let facing = toward.map_or(String::new(), |t| format!(", facing {t}"));
        match (low, moving) {
            (true, false) => format!("head down on the ground, standing still{facing}"),
            (true, true) => format!("creeping{at}, head carried at the ground"),
            (false, false) => format!("standing still, head up{facing}"),
            (false, true) => format!("walking{at}, head up"),
        }
    }

    /// A small body, as a sentence names it: `young lakestilt`.
    fn critter_name(&self, i: usize) -> String {
        if self.w.critters[i].has(sim::critter::flag::TARGET) {
            return "target".into();
        }
        let sp = self.w.critters.sp();
        let name = lower(sp.name).trim_end_matches('s').to_string();
        if sp.id == sim::species::SpeciesId::LAKESTILTS && self.w.critters[i].kind != 0 {
            format!("young {name}")
        } else {
            name
        }
    }

    /// Where a point is, as a sentence has it: `64 m ahead`, `30 m to the left`.
    fn where_text(&self, point: V3) -> String {
        let me = self.w.players[0].pos;
        let b = self.off_look(point.sub(me));
        let side = if b.abs() <= 20.0 {
            "ahead"
        } else if b.abs() > 110.0 {
            "behind you"
        } else if b > 0.0 {
            "to the right"
        } else {
            "to the left"
        };
        format!("{:.0} m {side}", flat_gap(point, me))
    }

    /// Every body in the fight that can be hurt, nearest first, with whether
    /// it is on the screen.
    /// **A bred creature in a move, as the screen shows it**: its windup
    /// counted down as every creature's is (`WINDUP ... left/startup`), the
    /// strike, the recovery; and for a stone attack, what is on the floor --
    /// the stamp's shivering ring, the crack's churning line, the hurl's slab
    /// at the chest and its mark -- and whether you stand on it. What the
    /// picture draws (`view::wild::stone_marks`), in words; never the intent.
    pub(crate) fn bred_move(
        &self,
        kind: usize,
        l: &sim::breed::world::Live,
    ) -> (String, Option<(u16, u16)>) {
        use sim::breed::stone::Attack;
        let w = &self.w;
        let (moves, n) = sim::breed::world::moves_of(kind);
        let Some(spec) = moves[..n].get(l.index as usize).copied().flatten() else {
            return ("in a move".to_string(), None);
        };
        let terrain = w.terrain();
        let cue = sim::breed::world::stone_cue(l, w.frame as i32, w.map_origin(), &terrain);
        // A charge borrows a crack's floor marker, not its attack.
        let name = match cue {
            Some(c) if spec.kind == sim::breed::build::MoveKind::Conjure => {
                c.attack.name().to_string()
            }
            _ => format!("{:?}", spec.kind).to_lowercase(),
        };
        let frame = i32::from(l.act_a).max(0);
        let (mut text, windup) = if frame < spec.startup {
            let left = (spec.startup - frame) as u16;
            let startup = spec.startup.max(1) as u16;
            (
                format!("WINDUP {name} {left}/{startup}f"),
                (spec.damage > 0).then_some((left, startup)),
            )
        } else if frame < spec.startup + spec.active {
            (format!("STRIKING {name}"), None)
        } else {
            (format!("recovering {name} (open)"), None)
        };
        let Some(c) = cue else {
            return (text, windup);
        };
        let me = w.players[0].pos;
        let m = |x: Fx| x.to_f32_for_render();
        let on_line = |line: &sim::breed::stone::Line| {
            let to = me.sub(line.from);
            let along = m(to.x) * m(line.dir.x) + m(to.z) * m(line.dir.z);
            let side = (m(to.x) * m(line.dir.z) - m(to.z) * m(line.dir.x)).abs();
            along >= 0.0 && along <= m(line.length) && side <= m(line.half)
        };
        let floor = match c.attack {
            Attack::Stamp => c.field.or(c.core).map(|(at, r)| {
                let on = flat_gap(at, me) <= m(r);
                format!(
                    "the floor shivers in a ring {:.0} m across, its middle {:.0} m from you{}",
                    m(r) * 2.0,
                    flat_gap(at, me),
                    if on { ", you are on it" } else { "" }
                )
            }),
            Attack::Crack => c.line.map(|line| {
                format!(
                    "a line churns along the floor from it, {:.0} m long{}",
                    m(line.length),
                    if on_line(&line) {
                        ", you are on the line"
                    } else {
                        ""
                    }
                )
            }),
            Attack::Hurl => c.field.map(|(at, r)| {
                let on = flat_gap(at, me) <= m(r);
                format!(
                    "{}; a mark on the floor {:.0} m from you{}",
                    if c.live {
                        "a slab flies from it"
                    } else {
                        "it holds a slab at its chest"
                    },
                    flat_gap(at, me),
                    if on { ", you are on the mark" } else { "" }
                )
            }),
        };
        if let Some(floor) = floor {
            text = format!("{text} -- {floor}");
        }
        (text, windup)
    }

    pub(crate) fn bodies(&self) -> Vec<View> {
        let w = &self.w;
        let me = &w.players[0];
        let chest = aim::origin(me.pos);
        let mut out = Vec::new();
        // Only the visible pips. Never disclose an unseen mark, its
        // expiry or how to spend it.
        let with_marks = |doing: String, count: u8| {
            if count > 0 {
                format!("{doing}, {count} marks")
            } else {
                doing
            }
        };
        let mut push = |ent: Ent,
                        name: String,
                        pos: V3,
                        point: V3,
                        hp: i32,
                        doing: String,
                        windup: Option<(u16, u16)>,
                        leader: bool,
                        far: bool| {
            let to = point.sub(me.pos);
            let gap = flat_gap(point, me.pos);
            out.push(View {
                ent,
                name,
                pos,
                point,
                gap,
                bearing: self.off_look(to),
                hp,
                doing,
                windup,
                leader,
                seen: false,
                far,
            });
        };
        for (i, mon) in w.monsters.iter().enumerate() {
            let Some(mon) = mon.filter(|x| x.alive()) else {
                continue;
            };
            let sp = mon.sp();
            // Veiled whole, it is nowhere on the screen and is not listed
            // (`World::shown`, which the game draws each part by).
            if (0..sp.part_count()).all(|part| w.shown(i, part) <= Fx::ZERO) {
                continue;
            }
            let (doing, windup) = match mon.doing {
                // What the screen shows it doing, where its life has words for
                // it (the Brackenmaw's stalk, rush and feed): the pose and the
                // pace, never the intent behind them.
                Doing::Prowl => (
                    match sim::species::brackenmaw::looks(&mon) {
                        Some("frozen flat" | "stalking low") => self.stalk_text(&mon),
                        Some(words) => words.to_string(),
                        None => "prowl".to_string(),
                    },
                    None,
                ),
                Doing::Startup { kind, left } => {
                    let a = sp.attack(kind);
                    (
                        format!("WINDUP {} {}/{}f", lower(a.name), left, a.startup),
                        (a.damage > 0).then_some((left, a.startup)),
                    )
                }
                Doing::Active { kind, .. } => {
                    (format!("STRIKING {}", lower(sp.attack(kind).name)), None)
                }
                Doing::Recovery { kind, left } => (
                    format!(
                        "recovering {} {}f (open)",
                        lower(sp.attack(kind).name),
                        left
                    ),
                    None,
                ),
                Doing::Flinch { .. } => ("flinch (open)".to_string(), None),
                Doing::Stumble { .. } => ("STUMBLED (open)".to_string(), None),
                Doing::Toppled { .. } => ("TOPPLED (open!)".to_string(), None),
                other => (format!("{other:?}").to_lowercase(), None),
            };
            // How worn down it looks, whatever it is doing.
            let doing = match (mon.species == sim::species::SpeciesId::BRACKENMAW)
                .then(|| sim::species::brackenmaw::wounds(&mon))
                .flatten()
            {
                Some(w) => format!("{doing}, {w}"),
                None => doing,
            };
            let point = mon.nearest_to(chest);
            push(
                Ent::Monster(i),
                lower(sp.name),
                mon.pos,
                point,
                mon.health,
                with_marks(doing, mon.marks),
                windup,
                false,
                false,
            );
        }
        let course = w.standing_course();
        let sp = w.critters.sp();
        for (i, c) in w.critters.iter().enumerate() {
            if !c.alive() {
                continue;
            }
            let (doing, windup) = match c.state {
                _ if c.has(sim::critter::flag::TARGET) => {
                    use sim::targets::{Click, Mark};
                    let mark = course
                        .and_then(|s| s.course.targets.get(c.role as usize))
                        .map_or(Mark::STRAW, |t| t.asks(c.health));
                    let face = match mark.click {
                        Some(Click::Left) => "left button lit",
                        Some(Click::Middle) => "middle button lit",
                        Some(Click::Right) => "right button lit",
                        None if mark == Mark::WRONG => "crossed",
                        None => "straw",
                    };
                    (face.into(), None)
                }
                cs::STARTUP => {
                    let a = sp.attack(c.act);
                    (
                        format!("WINDUP {} {}f", lower(a.name), c.timer),
                        (a.damage > 0).then_some((c.timer, a.startup)),
                    )
                }
                cs::ACTIVE => (format!("STRIKING {}", lower(sp.attack(c.act).name)), None),
                cs::RECOVERY => (format!("recovering {}f (open)", c.timer), None),
                cs::FLINCH => ("flinch".to_string(), None),
                // The Lakestilts' life is a head and a run: say only what the
                // screen shows (a head up or down, a herd running), never the
                // mood behind it. Printed only for bodies already seen.
                _ if sp.id == sim::species::SpeciesId::LAKESTILTS => {
                    let running = w.pack.is_some_and(|p| {
                        sim::species::lakestilts::mood(&p)
                            == sim::species::lakestilts::Mood::Bolting
                    });
                    // Back at a fallen one, a head down beside the body is
                    // low over it: the one thing the herd does that is not
                    // drinking.
                    let over = w
                        .pack
                        .and_then(|p| sim::species::lakestilts::mourning_at(&p))
                        .is_some_and(|at| {
                            sim::species::lakestilts::head_is_down(c)
                                && c.pos.sub(at).flat_len().raw() <= Fx::from_int(9).raw()
                        });
                    let text = if running {
                        "running"
                    } else if over {
                        "head-low-over-the-fallen"
                    } else if sim::species::lakestilts::head_is_down(c) {
                        "head-down"
                    } else {
                        "head-up"
                    };
                    (text.to_string(), None)
                }
                _ => ("prowl".to_string(), None),
            };
            let leader = c.has(sim::critter::flag::LEADER);
            let name = if leader {
                "LEADER".to_string()
            } else if c.has(sim::critter::flag::TARGET) {
                "target".into()
            } else {
                lower(sp.name).trim_end_matches('s').to_string()
            };
            push(
                Ent::Critter(eye::id_of_critter(w, self.meadow(), i)),
                name,
                c.pos,
                c.body(sp).middle(),
                c.health as i32,
                with_marks(doing, c.tally.marks()),
                windup,
                leader,
                false,
            );
        }
        // **The place's bred creatures**, awake or resting at their homes, as
        // the game draws them (`Pool::body_of`): one at rest is standing, and a
        // walker is not told it is anything else. One at rest too far off to be
        // more than a speck is left out ([`SPECK`]).
        if w.bred.on {
            let (origin, ground) = (w.map_origin(), w.terrain());
            let high = sim::breed::world::on_the_lid(w);
            let dead = self.bred_dead();
            for kind in w.bred.drawn(w.arena) {
                let Some(l) = w.bred.body_of(kind, w.frame as i32, origin, &ground, high) else {
                    continue;
                };
                if !l.alive() {
                    continue;
                }
                let (_, top) = sim::breed::world::size_of(kind);
                let at = sim::breed::world::stands(&l);
                if w.bred.slot_of(kind).is_none() && flat_gap(at, me.pos) > m(top) * SPECK {
                    continue;
                }
                let point = at.add(V3::new(Fx::ZERO, Fx::from_raw(top.raw() / 2), Fx::ZERO));
                let note = sim::breed::world::is_herd(&l)
                    .then(|| sim::breed::herd::Note::of(l.dist))
                    .filter(|n| n.him.is_some());
                let (doing, windup) = if l.act == 3 {
                    self.bred_move(kind, &l)
                } else if note.is_some_and(|n| n.clock > 0) {
                    ("scattering".to_string(), None)
                } else if note
                    .and_then(|n| n.him)
                    .is_some_and(|h| m(h.flat_len()) < 14.0)
                {
                    ("parting round you".to_string(), None)
                } else {
                    let over = sim::breed::world::genome_of(kind).mind.flocks_to_the_dead()
                        && dead
                            .iter()
                            .any(|(_, p)| flat_gap(*p, at) <= m(sim::tuning::breed_eat()));
                    let words = match l.act {
                        // The kinds that come to the dead, drawn in over one.
                        _ if over => "crowded over a dead body",
                        // `share` is half the raw bits of its share of its top
                        // speed: over half of it is no walk.
                        1 if l.share > 1 << 14 => "running",
                        1 => "walking",
                        2 => "under the ground",
                        _ => "standing",
                    };
                    (words.to_string(), None)
                };
                push(
                    Ent::Bred(kind),
                    bred_name(kind, sim::breed::world::is_herd(&l)),
                    at,
                    point,
                    i32::from(l.health),
                    with_marks(doing, l.tally.marks()),
                    windup,
                    false,
                    false,
                );
            }
        }
        // **The Meadow's herds**: the records the renderer draws (`eye::distant`
        // reads them as `game::sighted` does), listed under the id they keep
        // when they come into the world. What a record shows of what it is
        // doing is its step: walking or standing.
        for d in eye::distant(w, self.meadow()) {
            let sp = d.species.get();
            let c = &d.critter;
            let point = c.body(sp).middle();
            let name = lower(sp.name).trim_end_matches('s').to_string();
            let step = if d.moving { "walking" } else { "standing" };
            let mood = match d.mood {
                sim::meadow::mood::ALERT => ", alert",
                sim::meadow::mood::FLEEING => ", fleeing",
                _ => "",
            };
            let doing = format!("far ({step}{mood})");
            push(
                Ent::Critter(d.id as usize),
                name,
                c.pos,
                point,
                i32::from(d.hp),
                doing,
                None,
                false,
                true,
            );
        }
        for i in 1..MAX_PLAYERS {
            if w.is_dummy(i) && w.players[i].health > 0 {
                let p = &w.players[i];
                push(
                    Ent::Fighter(i),
                    "dummy".to_string(),
                    p.pos,
                    p.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)),
                    p.health,
                    with_marks(action_text(p), p.marks),
                    None,
                    false,
                    false,
                );
            }
        }
        out.sort_by(|a, b| a.gap.total_cmp(&b.gap));
        out
    }

    /// [`Session::bodies`], each asked whether the camera shows it.
    pub(crate) fn views(&self) -> Vec<View> {
        let mut v = self.bodies();
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: Default::default(),
            arena: &ground,
        };
        let look = Input::looking_at(0, self.aim, self.pitch);
        let seen = aim::in_view_all(0, look, sim::tuning::SCREEN_HALF_VIEW, &scene);
        for x in v.iter_mut() {
            x.seen = seen(x.point);
        }
        v
    }

    /// The captain stands beside the board, offset from the interaction
    /// centre. Match game/src/camp/guidance.rs for the arrival sight line.
    pub(crate) fn teacher(&self) -> V3 {
        let t = sim::harrow::TEACHER;
        let mut at = V3::new(
            sim::arena::cm(t.x - 120),
            Fx::from_int(12),
            sim::arena::cm(t.z),
        )
        .sub(self.w.map_origin());
        at.y = self.w.terrain().ground_under(at);
        at
    }

    /// Is this point on the screen now, and not behind anything?
    pub(crate) fn visible(&self, point: V3) -> bool {
        self.visible_at((self.aim, self.pitch), point)
    }

    /// [`Session::visible`], were the screen at this look.
    pub(crate) fn visible_at(&self, (yaw, pitch): (u16, i16), point: V3) -> bool {
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: Default::default(),
            arena: &ground,
        };
        let look = Input::looking_at(0, yaw, pitch);
        aim::in_view(0, look, point, sim::tuning::SCREEN_HALF_VIEW, &scene)
    }

    /// What the agent remembers of a body it has seen: where it was last
    /// seen, if that was within [`MEMORY`] frames. The view is the stale one:
    /// the place, not the body as it is now.
    fn remembered(&self, real: &View) -> Option<View> {
        let (_, at, point) = *self.last_seen.iter().find(|(e, _, _)| *e == real.ent)?;
        if self.w.frame.saturating_sub(at) > MEMORY {
            return None;
        }
        let me = self.w.players[0].pos;
        let to = point.sub(me);
        let gap = flat_gap(point, me);
        Some(View {
            ent: real.ent,
            name: real.name.clone(),
            pos: point,
            point,
            gap,
            bearing: self.off_look(to),
            hp: 0,
            doing: "(last seen)".to_string(),
            windup: None,
            leader: real.leader,
            seen: false,
            far: real.far,
        })
    }

    /// **A body the agent may point at**: on the screen now, or remembered
    /// from when it was (at the place it was last seen). `None` for the
    /// nearest body means the nearest of those. Never a body nobody saw.
    pub(crate) fn locate(&self, ent: Option<Ent>) -> Option<View> {
        let bodies = self.bodies();
        match ent {
            Some(e) => {
                let v = bodies.into_iter().find(|v| v.ent == e)?;
                if self.visible(v.point) {
                    Some(v)
                } else {
                    self.remembered(&v)
                }
            }
            None => {
                if let Some(v) = bodies.iter().find(|v| self.visible(v.point)) {
                    return Some(v.clone());
                }
                bodies
                    .iter()
                    .filter_map(|v| self.remembered(v))
                    .min_by(|a, b| a.gap.total_cmp(&b.gap))
            }
        }
    }

    /// [`Session::locate`] by what the agent typed: a label, or `near`.
    pub(crate) fn resolve(&self, name: &str) -> Option<View> {
        if name == "near" {
            return self.locate(None);
        }
        self.locate(Some(Ent::parse(name)?))
    }

    // ------------------------------------------------------------------
    // The observation
    // ------------------------------------------------------------------

    pub(crate) fn observe(&mut self) -> String {
        let w = &self.w;
        let me = w.players[0];
        let mut out = format!(
            "t={} {} hp{}/{} {} {} @{:.1},{:.1} y{:.1} look {:.0}/{:.0}",
            w.frame,
            lower(me.class.name()),
            me.health,
            me.full_health(),
            action_text(&me),
            if me.grounded {
                "ground"
            } else if me.glide > 0 {
                "gliding"
            } else if sim::water::afloat(&me, &w.terrain()) {
                "swimming"
            } else if me.ledge.is_some() {
                // Not falling and not told so, a tester hung 280 frames under
                // the top of the climb and took it for a fault (2026-12-23).
                "hanging-by-the-hands"
            } else {
                "air"
            },
            m(me.pos.x),
            m(me.pos.z),
            m(me.pos.y),
            deg(self.aim as f32),
            self.pitch as f32 * 360.0 / 65536.0,
        );
        if self.screen_on() {
            // The same place and look; a bar, and what the body is seen doing.
            out = out
                .replacen(
                    &format!("hp{}/{}", me.health, me.full_health()),
                    &format!("your bar {},", self.own_bar()),
                    1,
                )
                .replacen(&action_text(&me), self.screen_action(), 1);
        }
        if me.health > 0 {
            match me.impact_recovery() {
                ImpactRecovery::Airborne { can_recover: true } => {
                    out.push_str(if self.screen_on() {
                        " (a pale ring pulses round your body in the air)"
                    } else {
                        " (jump to right yourself)"
                    })
                }
                ImpactRecovery::Prone { can_recover: true } => out.push_str(if self.screen_on() {
                    " (a pale ring pulses round your body on the ground)"
                } else {
                    " (jump or dodge in a direction to get up)"
                }),
                _ => {}
            }
        }
        if let Some(line) = self.riding.line() {
            out.push('\n');
            out.push_str(&line);
        }
        if !self.is_recruit() {
            out.push_str(&format!(
                "\nmeters: {}",
                if self.screen_on() {
                    crate::screen::meters(&me)
                } else {
                    meters_text(&me)
                }
            ));
        }
        let teacher = self.at_teacher();
        if teacher {
            out.push_str("\nThe teacher offers a practice course. `take` or `use` to train.");
        }
        let views = self.views();
        let mut shown = 0;
        let mut hidden = 0;
        for v in &views {
            if !v.seen {
                hidden += 1;
                continue;
            }
            if shown >= if self.picture { 4 } else { 8 } {
                continue;
            }
            shown += 1;
            let max = match v.ent {
                Ent::Bred(kind) => Some(sim::breed::world::health_of(kind)),
                _ => self
                    .max_hp
                    .iter()
                    .find(|(e, _)| *e == v.ent)
                    .map(|(_, h)| *h),
            };
            if v.far && !self.screen_on() {
                out.push_str(&format!(
                    "\n{} {} d{:.1} {} hp{}% {}",
                    v.ent.label(),
                    v.name,
                    v.gap,
                    bearing_text(v.bearing),
                    v.hp,
                    v.doing
                ));
                continue;
            }
            if self.screen_on() {
                out.push_str(&format!(
                    "\n{} {} d{:.1} {} {}{}",
                    v.ent.label(),
                    v.name,
                    v.gap,
                    bearing_text(v.bearing),
                    self.screen_bar(v, max),
                    self.screen_doing(v)
                ));
                continue;
            }
            // The second bar under the game's health bar: how near it is to
            // going over. Said once there is any of it.
            let topple = match v.ent {
                Ent::Monster(i) => self.w.monsters[i].map_or(0, |m| {
                    (m.poise.max(0) * 100 / m.sp().poise_max().max(1)).min(100)
                }),
                _ => 0,
            };
            let topple = if topple > 0 {
                format!(" (topple bar {topple}% full)")
            } else {
                String::new()
            };
            out.push_str(&format!(
                "\n{} {} d{:.1} {} hp{}{} {}{topple}",
                v.ent.label(),
                v.name,
                v.gap,
                bearing_text(v.bearing),
                v.hp,
                max.map_or(String::new(), |h| format!("/{h}")),
                v.doing
            ));
        }
        // **A body that has fallen stays where it fell**, lying, for long enough
        // to be told from one that has gone: said for the Lakestilts, which are
        // what a walker comes to a lake to look at. It is not a thing that can
        // be pointed at, so it has a line and no label to aim by.
        let sp = w_critters_species(&self.w);
        let mut fallen = String::new();
        for (i, c) in self.w.critters.iter().enumerate() {
            if sp != Some(sim::species::SpeciesId::LAKESTILTS)
                || c.state != cs::DEAD
                || c.timer == 0
            {
                continue;
            }
            let at = c.body(self.w.critters.sp()).middle();
            if !self.visible(at) {
                continue;
            }
            let to = at.sub(self.w.players[0].pos);
            fallen.push_str(&format!(
                "\nc{i} {} d{:.1} {} LYING DEAD",
                if c.kind == 0 { "adult" } else { "young" },
                m(V3::new(to.x, Fx::ZERO, to.z).flat_len()),
                bearing_text(self.off_look(to)),
            ));
        }
        // ... and for the place's own creatures: two walkers could not tell a kill from a thing
        // that had left the picture (2026-12-24).
        for (kind, at) in self.bred_dead() {
            let point = fallen_point(at);
            if !self.visible(point) {
                continue;
            }
            let to = at.sub(self.w.players[0].pos);
            fallen.push_str(&format!(
                "\n{} d{:.1} {} LYING DEAD",
                bred_name(kind, false),
                m(V3::new(to.x, Fx::ZERO, to.z).flat_len()),
                bearing_text(self.off_look(to)),
            ));
        }
        if !teacher && shown == 0 && fallen.is_empty() {
            out.push_str("\nview: nothing");
        }
        out.push_str(&fallen);
        out.push_str(&self.landmarks_text());
        if eye::under_seed(&self.w, 0) {
            out.push_str("\nYou reach up toward the coral pod. ");
            out.push_str(eye::SEED_CATCH);
            out.push('.');
        } else if self.w.players[0].glide > 0 {
            out.push_str("\nThe pod spreads its petals above your hands.");
        }
        if hidden > 0 && shown > 0 {
            // No count: the agent only knows what it has seen or heard.
        }
        // Remember what was on screen, for "new".
        for v in views.iter().filter(|v| v.seen) {
            self.mark_seen(v.ent, v.point);
        }
        out.push_str(&self.sounds());
        out.push_str(&self.signs_text());
        out.push_str(&self.camp_text());
        if self.w.harrow_hunt_laid() && self.w.standing_course().is_none() {
            let teacher = self.teacher();
            let me = self.w.players[0].pos;
            let watch = self.w.harrow_witness();
            let lift = |p: V3, height: f32| {
                let far = (flat_gap(p, me) - 8.).clamp(0., 45.);
                p.add(V3::new(Fx::ZERO, fx_m(height + 0.1 * far), Fx::ZERO))
            };
            use sim::breed::world::FirstHunt;
            let phase = self.w.bred.first_hunt;
            // Every class with a course is led to the teacher, the Recruit's
            // `first_cuts` included (`sim/tests/first_cuts.rs`).
            if matches!(phase, FirstHunt::HarrowLaid | FirstHunt::HarrowNotched)
                && sim::targets::has_lesson(&self.w, 0)
                && me.x > watch.x
                && !sim::targets::near_teacher(&self.w, 0)
                && self.visible(lift(teacher, 2.65))
            {
                let t = sim::harrow::TEACHER;
                out.push_str(&format!(
                    "\nTraining teacher by a glowing marker @{:.1},{:.1}",
                    cm(t.x),
                    cm(t.z)
                ));
            }
            let near = flat_gap(watch, me);
            if phase == FirstHunt::HarrowLaid
                && near <= 4.
                && self.w.players[0].vel.flat_len() <= Fx::ONE
            {
                out.push_str("\nYour hunter points over the rise. “Over the rise, grazing by the stream. Bring me a plate from the big one.”");
            } else if phase == FirstHunt::HarrowLaid
                && (4.0..26.0).contains(&near)
                && me.x > watch.x
                && self.visible(lift(watch, 2.65))
            {
                let t = sim::harrow::proof::WATCH;
                out.push_str(&format!(
                    "\nYour hunter by a glowing marker @{:.1},{:.1}",
                    cm(t.x),
                    cm(t.z)
                ));
            }
        }
        out.push_str(&self.morph_text());
        if !self.picture {
            out.push_str(&self.ground_text());
        } else {
            out.push_str(&self.edge_text());
        }
        out.push_str(&self.hall_text());
        out.push_str(&self.scene_text());
        out
    }

    pub(crate) fn mark_seen(&mut self, ent: Ent, point: V3) {
        let now = self.w.frame;
        match self.last_seen.iter_mut().find(|(e, _, _)| *e == ent) {
            Some(s) => {
                s.1 = now;
                s.2 = point;
            }
            None => self.last_seen.push((ent, now, point)),
        }
    }

    /// **The thread a hurt hunter leaves** (`sim::underfall::trail`): the
    /// marks on the ground that are on the screen and within sight, nearest
    /// first, as `sign blood d12 R30 @-10.0,116.0` -- a kind, how far, which
    /// way from the look, and the place to `do goto`. Only what is seen, like
    /// everything else here; at most four, and how many more.
    fn signs_text(&self) -> String {
        let w = &self.w;
        let ground = w.terrain();
        let o = w.map_origin();
        let me = w.players[0].pos;
        let mut seen: Vec<(f32, f32, V3, &str)> = Vec::new();
        for mark in sim::underfall::trail::marks(w) {
            let (x, z) = (
                Fx::from_raw((mark.x as i64 * 65536 / 100) as i32).sub(o.x),
                Fx::from_raw((mark.z as i64 * 65536 / 100) as i32).sub(o.z),
            );
            let floor = ground.ground_under(V3::new(x, me.y.add(Fx::from_int(40)), z));
            let at = V3::new(x, floor, z);
            let gap = flat_gap(at, me);
            if gap > 60.0 || !self.visible(at.add(V3::new(Fx::ZERO, Fx::ratio(1, 4), Fx::ZERO))) {
                continue;
            }
            let name = match mark.kind {
                sim::underfall::trail::Kind::Blood => "blood",
                sim::underfall::trail::Kind::Drag => "drag",
            };
            seen.push((gap, self.off_look(at.sub(me)), at, name));
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out = String::new();
        for (gap, off, at, name) in seen.iter().take(4) {
            out.push_str(&format!(
                "\nsign {name} d{gap:.0} {} @{:.1},{:.1}",
                bearing_text(*off),
                m(at.x),
                m(at.z)
            ));
        }
        if seen.len() > 4 {
            out.push_str(&format!(" (+{} more)", seen.len() - 4));
        }
        out
    }

    /// **The large things on the screen** (`landmarks:`): a waterfall, a crag,
    /// a hole in the lid, the trees, each named if any of its points (its foot
    /// up to its top) is on the screen and not behind anything, as `aim::in_view`
    /// asks. Nearest and biggest first (gap over height), at most
    /// [`LANDMARK_LIMIT`], with the distance to the nearest ten metres and the
    /// bearing from the look in the words the other lines use. In picture replies
    /// too (`--sight both`): a person recognises a waterfall in the picture, and
    /// the line says in words what the picture shows.
    fn landmarks_text(&self) -> String {
        let (seen, fan) = self.landmarks_and_foot();
        if seen.is_empty() {
            return String::new();
        }
        let parts: Vec<String> = seen
            .iter()
            .take(LANDMARK_LIMIT)
            .map(|(gap, off, lm)| {
                if lm.name == "coral pod" {
                    let feet = self.w.players[0].pos.add(self.w.map_origin());
                    let up = lm.foot[1] + 0.85 - m(feet.y);
                    format!("coral pod d{gap:.1} {} {up:+.1}m high", bearing_text(*off))
                } else if lm.name == "course" && sim::underfall::seam::LAID && *gap < 60. {
                    let detail = if fan {
                        " (a low rock with a fan of blue crystal by the water)"
                    } else {
                        ""
                    };
                    format!("course d{gap:.1} {}{detail}", bearing_text(*off))
                } else {
                    format!(
                        "{} d{:.0} {}",
                        lm.name,
                        (gap / 10.0).round() * 10.0,
                        bearing_text(*off)
                    )
                }
            })
            .collect();
        let more = seen.len().saturating_sub(LANDMARK_LIMIT);
        let tail = if more > 0 {
            format!(" (+{more} more)")
        } else {
            String::new()
        };
        format!("\nlandmarks: {}{tail}", parts.join(" | "))
    }

    /// The landmark table in force: the Underfall's, or a test's.
    pub(crate) fn landmark_table(&self) -> Vec<Landmark> {
        match TEST_LANDMARKS.with(|c| c.borrow().clone()) {
            Some(t) => t,
            None if sim::underfall::is(self.w.arena) => {
                static TABLE: std::sync::OnceLock<Vec<Landmark>> = std::sync::OnceLock::new();
                let mut table = TABLE.get_or_init(underfall_landmarks).clone();
                // Fruit disappears the instant someone catches it. Only
                // name it within sight of its colour and shape.
                let here = self.w.players[0].pos;
                for (i, (x, y, z)) in sim::glide::PODS.into_iter().enumerate() {
                    let pod = sim::glide::at(i, self.w.map_origin());
                    if self.w.pods[i] == 0 && sim::math::wide_len(pod.sub(here)) <= Fx::from_int(75)
                    {
                        table.push(Landmark {
                            name: "coral pod",
                            foot: [cm(x), cm(y) - 0.85, cm(z)],
                            half: 0.85,
                            top: 2.05,
                        });
                    }
                }
                table
            }
            None => Vec::new(),
        }
    }

    /// **The large things on the screen now**: (gap, bearing off the look,
    /// the landmark), biggest and nearest first (the gap over the height).
    pub(crate) fn landmarks_on_screen(&self) -> Vec<(f32, f32, Landmark)> {
        self.landmarks_and_foot().0
    }

    /// Seeing the upper stones does not reveal the rock at the shore.
    fn landmarks_and_foot(&self) -> (Vec<(f32, f32, Landmark)>, bool) {
        use sim::underfall::seam;
        let mut fan = false;
        let w = &self.w;
        let table = self.landmark_table();
        let me = w.players[0].pos;
        let o = w.map_origin();
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: Default::default(),
            arena: &ground,
        };
        let look = Input::looking_at(0, self.aim, self.pitch);
        let on_view = aim::in_view_all(0, look, sim::tuning::SCREEN_HALF_VIEW, &scene);
        let mut seen: Vec<(f32, f32, Landmark)> = Vec::new();
        for lm in &table {
            let foot = V3::new(fx_m(lm.foot[0]), fx_m(lm.foot[1]), fx_m(lm.foot[2])).sub(o);
            let gap = flat_gap(foot, me);
            if gap > LANDMARK_FAR {
                continue;
            }
            // Its two ends and its middle, at its foot, its middle and its top.
            let lifts = [1.0, lm.top * 0.5, lm.top];
            let across = [-lm.half, 0.0, lm.half];
            let on = across.iter().any(|&dx| {
                lifts
                    .iter()
                    .any(|&lift| on_view(foot.add(V3::new(fx_m(dx), fx_m(lift), Fx::ZERO))))
            });
            if lm.name == "course" && seam::LAID && gap < 60. {
                fan = seam::lights().nth(seam::RESTS.len()).is_some_and(|c| {
                    [1, 2].into_iter().any(|lift| {
                        on_view(
                            c.at.sub(o)
                                .add(V3::new(Fx::ZERO, Fx::from_int(lift), Fx::ZERO)),
                        )
                    })
                });
            }
            if on || (fan && lm.name == "course") {
                seen.push((gap, self.off_look(foot.sub(me)), lm.clone()));
            }
        }
        seen.sort_by(|a, b| (a.0 / a.2.top.max(1.0)).total_cmp(&(b.0 / b.2.top.max(1.0))));
        (seen, fan)
    }

    /// What was heard since the last look, nearest and loudest first.
    fn sounds(&mut self) -> String {
        let me = self.w.players[0].pos;
        let (mx, mz) = (m(me.x), m(me.z));
        let mut lines: Vec<(String, f32, f32, u32)> = Vec::new();
        for h in &self.heard {
            let (dx, dz) = (h.at[0] - mx, h.at[2] - mz);
            let d = if h.own && self.screen_on() {
                0.0
            } else {
                (dx * dx + dz * dz).sqrt()
            };
            if d > 60.0 {
                continue;
            }
            let name: String = h.name.split(' ').take(2).collect::<Vec<_>>().join(" ");
            // Footfalls only when near.
            if name.starts_with("step") && d > 12.0 {
                continue;
            }
            let ang = (dz.atan2(dx) / std::f32::consts::TAU * 360.0)
                - (self.aim as f32 * 360.0 / 65536.0);
            let mut ang = ang % 360.0;
            if ang > 180.0 {
                ang -= 360.0;
            }
            if ang < -180.0 {
                ang += 360.0;
            }
            match lines.iter_mut().find(|l| l.0 == name) {
                Some(l) => {
                    l.3 += 1;
                    if d < l.1 {
                        l.1 = d;
                        l.2 = ang;
                    }
                }
                None => lines.push((name, d, ang, 1)),
            }
            let _ = h.frame;
        }
        self.heard.clear();
        if self.screen_on() {
            lines.sort_by(|a, b| a.1.total_cmp(&b.1));
            let mut said: Vec<String> = Vec::new();
            for (n, d, a, _) in &lines {
                let s = Session::screen_sound(n, *d, *a);
                if said.len() < 6 && !said.contains(&s) {
                    said.push(s);
                }
            }
            if said.is_empty() {
                return String::new();
            }
            return format!("\nsnd: {}", said.join(" | "));
        }
        if lines.is_empty() {
            return String::new();
        }
        lines.sort_by(|a, b| a.1.total_cmp(&b.1));
        let parts: Vec<String> = lines
            .iter()
            .take(6)
            .map(|(n, d, a, c)| {
                format!(
                    "{n} d{d:.0} {}{}",
                    bearing_text(*a),
                    if *c > 1 {
                        format!(" x{c}")
                    } else {
                        String::new()
                    }
                )
            })
            .collect();
        format!("\nsnd: {}", parts.join(" | "))
    }

    /// Solid ground round the fighter, relative to the look: what is solid
    /// (`f9`: nine metres to a wall), and where the ground ahead changes, in
    /// words a player reads off the screen: `ledge 9m` (a drop with nothing
    /// to stand on beyond it at this height), `gap 4m` (a drop with the same
    /// level on its far side, so a bridge is a bridge and a gap a gap),
    /// `climb 2m` (the ground steps up), each with how far off it begins.
    fn ground_text(&self) -> String {
        let w = &self.w;
        let me = &w.players[0];
        let ground = w.terrain();
        // Only the directions inside the screen's width (about 90 degrees):
        // ahead and the two diagonals. Sides and behind are not on it.
        let names = ["f", "fr", "r", "br", "b", "bl", "l", "fl"];
        let on_screen = |k: usize| matches!(k, 0 | 1 | 7);
        let reach = Fx::from_int(12);
        let from = aim::origin(me.pos);
        let mut walls = Vec::new();
        let mut edges = Vec::new();
        for (k, name) in names.iter().enumerate().filter(|(k, _)| on_screen(*k)) {
            let turn = Fx::from_raw((self.aim as i32).wrapping_add(k as i32 * 8192));
            let dir = V3::from_turns(turn);
            let room = aim::room_along(from, dir, reach, &ground);
            if room.raw() < reach.raw() {
                walls.push(format!("{name}{:.0}", m(room)));
            }
            if let Some(change) = self.ground_ahead(&ground, dir) {
                edges.push(format!("{name} {change}"));
            }
        }
        let mut parts = Vec::new();
        if !walls.is_empty() {
            parts.push(walls.join(" "));
        }
        if !edges.is_empty() {
            parts.push(edges.join(", "));
        }
        if parts.is_empty() {
            return String::new();
        }
        format!("\nwall: {}", parts.join(" | "))
    }

    /// **An edge in view with a hurtful drop past it**, for a tester who plays
    /// by the picture: the near ground ends, and how far down it goes on. The
    /// game shows it by colour and depth from a long way off; in the small
    /// flat picture it is a thin line, and three walkers of three went down
    /// the hole in the roof (2026-12-23). Only drops that hurt, and only where
    /// the edge itself is on the screen.
    pub(crate) fn edge_text(&self) -> String {
        let me = &self.w.players[0];
        if !me.grounded {
            return String::new();
        }
        let ground = self.w.terrain();
        let mut told: Vec<String> = Vec::new();
        for (turn, side) in [
            (0, "ahead"),
            (4096, "ahead to your right"),
            (-4096, "ahead to your left"),
        ] {
            let dir = V3::from_turns(Fx::from_raw((self.aim as i32).wrapping_add(turn)));
            let floor = |half_metres: i32| {
                let p = me.pos.add(dir.scale(Fx::ratio(half_metres, 2)));
                let y = ground.ground_under(V3::new(p.x, me.pos.y.add(Fx::ratio(1, 10)), p.z));
                V3::new(p.x, y, p.z)
            };
            let mut last = me.pos;
            for k in 1..=24 {
                let at = floor(k);
                let drop = m(last.y.sub(at.y));
                if drop > EDGE_DROP {
                    if self.sees(last.add(V3::new(Fx::ZERO, Fx::ratio(1, 10), Fx::ZERO))) {
                        told.push(format!(
                            "{:.0} m {side} the ground ends, {}",
                            (k as f32 * 0.5).max(1.0),
                            if drop > 40.0 {
                                "a very long way down".to_string()
                            } else {
                                format!("about {drop:.0} m down")
                            }
                        ));
                    }
                    break;
                }
                last = at;
            }
        }
        if told.is_empty() {
            return String::new();
        }
        format!("\nedge: {}", told.join("; "))
    }

    /// The first change of the ground along `dir` within sixteen metres, as
    /// words, or nothing if it stays level (a slope is not a change).
    fn ground_ahead(&self, ground: &sim::arena::Terrain, dir: V3) -> Option<String> {
        let me = &self.w.players[0];
        let y0 = me.pos.y;
        let probe = |d: f32| {
            let p = me.pos.add(dir.scale(Fx::ratio((d * 100.0) as i32, 100)));
            m(ground
                .ground_under(V3::new(p.x, y0.add(Fx::ratio(1, 10)), p.z))
                .sub(y0))
        };
        let mut last = 0.0f32;
        let mut d = 0.5f32;
        while d <= 16.0 {
            let h = probe(d);
            if h - last > 0.7 && h > 0.7 {
                return Some(format!("climb {:.0}m in {:.0}m", h.max(1.0).round(), d));
            }
            if h < -1.0 && last - h > 0.7 {
                // A drop. Is there the same level again within sixteen metres
                // of the edge? Then it is a gap, and its width is the void.
                let mut e = d + 0.5;
                while e <= d + 14.0 && e <= 30.0 {
                    if probe(e) >= -1.5 {
                        return Some(format!("gap {:.0}m in {:.0}m", e - d, d));
                    }
                    e += 0.5;
                }
                return Some(format!("ledge {:.0}m in {:.0}m", -probe(d + 0.5), d));
            }
            last = h;
            d += 0.5;
        }
        None
    }

    fn hall_text(&self) -> String {
        let w = &self.w;
        let Some(t) = sim::tutorial::of(w.arena) else {
            return String::new();
        };
        let local = w.players[0].pos;
        let room = sim::tutorial::room_at(t, local.x);
        let r = &t.rooms[room];
        let (_, hi) = sim::tutorial::span(room);
        let mut todo = Vec::new();
        let mut done = 0;
        for (k, task) in r.tasks.iter().enumerate() {
            if self.progress.times(t.class, room, k) > 0 {
                done += 1;
            } else {
                todo.push(format!("{} [{}]", task.what, task.keys));
            }
        }
        format!(
            "\nhall room {}/{} \"{}\"{} x{:.0} (next room at x{:.0}) tasks {}/{}{}",
            room + 1,
            t.rooms.len(),
            r.title,
            if r.advanced { " (adv)" } else { "" },
            m(local.x),
            m(hi),
            done,
            r.tasks.len(),
            if todo.is_empty() {
                String::new()
            } else {
                format!(" todo: {}", todo.join("; "))
            }
        )
    }

    pub(crate) fn tasks(&self) -> String {
        let w = &self.w;
        let Some(t) = sim::tutorial::of(w.arena) else {
            return "not in a hall".to_string();
        };
        let local = w.players[0].pos;
        let room = sim::tutorial::room_at(t, local.x);
        let r = &t.rooms[room];
        let mut out = format!(
            "room {}/{} {}\n{}\n",
            room + 1,
            t.rooms.len(),
            r.title,
            r.intro
        );
        if room == 0 {
            out.push_str(&format!("{}\n{}\n{}\n", t.what, t.plays, t.wins));
        }
        for (k, task) in r.tasks.iter().enumerate() {
            out.push_str(&format!(
                "[{}] {} -- {} (x{})\n",
                if self.progress.times(t.class, room, k) > 0 {
                    "x"
                } else {
                    " "
                },
                task.what,
                task.keys,
                self.progress.times(t.class, room, k)
            ));
        }
        let (d, of) = self.progress.rooms_done(t, false);
        out.push_str(&format!("basic rooms done {d}/{of}"));
        out
    }

    // ------------------------------------------------------------------
    // Events
    // ------------------------------------------------------------------

    /// Hitstun can replace Startup before we see it. For the Blood Mage,
    /// throw_move still arms that move's repeat lock. A clock already
    /// running, or more than one clock rising, cannot identify the cast.
    fn interrupted_cast(was: &Player, now: &Player) -> Option<u8> {
        if now.class != sim::Class::BloodMage || !matches!(now.action, Action::HitStun { .. }) {
            return None;
        }
        let mut armed =
            (0..now.repeat_lock.len()).filter(|&i| now.repeat_lock[i] > was.repeat_lock[i]);
        let i = armed.next()?;
        if armed.next().is_some() || !sim::moves::bound(now.class, i) {
            return None;
        }
        let kind = i as u8;
        let spell = sim::moves::get(now.class, kind);
        (spell.cost > 0 && now.repeat_lock[i] == spell.repeat_lock()).then_some(kind)
    }

    /// Read what the caster paid before looking for a source of damage.
    /// A hit can interrupt the move on the very frame it was paid for.
    fn magic_cost(was: &Player, now: &Player) -> Option<(i32, String)> {
        // As in view::hits::fighter::not_paid, take only the new payment.
        // This already accounts for any part of the price a pool covered.
        let paid = i32::from(now.paid.saturating_sub(was.paid));
        if paid > 0 {
            let spell = now
                .action
                .attack_kind()
                .or_else(|| Self::interrupted_cast(was, now))
                .map_or("your spell", |k| sim::moves::get(now.class, k).name);
            return Some((paid, format!("for {spell}")));
        }

        // A gap between the bars alone proves nothing. Require the burn
        // clock to have advanced and ask the mechanic what came due.
        let (sim::Mechanic::Meter { singe: old, .. }, sim::Mechanic::Meter { singe, .. }) =
            (was.mechanic, now.mechanic)
        else {
            return None;
        };
        if singe == old {
            return None;
        }
        let mut tick = *was;
        sim::dual::step(&mut tick);
        let paid = was.health - tick.health;
        if paid <= 0
            || !matches!(tick.mechanic, sim::Mechanic::Meter { singe: s, .. } if s == singe)
        {
            return None;
        }
        let (dark, light) = sim::dual::bars(was)?;
        let band = sim::tuning::meter_band();
        Some((
            paid,
            format!(
                "your own magic drains you -- dark {} and light {} are more than {band} apart; \
                 land hits with the low hand until they are level, and it stops (never below 1)",
                dark.to_int(),
                light.to_int(),
            ),
        ))
    }

    /// **What a blow taken sounded like**, as a player would know it: how
    /// much, from where (a bearing off the look, `underfoot` for the ground
    /// coming up), and the sound of it -- never a name or an id, because the
    /// screen may not show the thing. A fall is `underfoot`: the landing's own
    /// footfall is what the speakers play.
    fn hit_text(
        &self,
        lost: i32,
        landed: bool,
        cues: &sound::cue::Cues,
        bred: Option<usize>,
        striker: Option<String>,
        struck_at: Option<V3>,
    ) -> String {
        let now = &self.w.players[0];
        let (mx, mz) = (m(now.pos.x), m(now.pos.z));
        let at = |c: &sound::cue::Cue| (c.at[0] - mx).hypot(c.at[2] - mz);
        let bearing = |c: &sound::cue::Cue| {
            let ang = ((c.at[2] - mz).atan2(c.at[0] - mx) / std::f32::consts::TAU * 360.0)
                - (self.aim as f32 * 360.0 / 65536.0);
            bearing_text((ang + 540.0).rem_euclid(360.0) - 180.0)
        };
        let short = |c: &sound::cue::Cue| {
            c.patch
                .name()
                .split(' ')
                .take(2)
                .collect::<Vec<_>>()
                .join(" ")
        };
        // The thing's own sound, away from the fighter, if there is one.
        let away = cues
            .iter()
            .filter(|c| at(c) > 1.5 && at(c) < 40.0)
            .min_by(|a, b| at(a).total_cmp(&at(b)));
        // The sound at the fighter: a blow's strike, or a landing's step.
        let here = cues.iter().filter(|c| at(c) <= 1.5).find(|c| {
            let n = c.patch.name();
            n.starts_with("strike") || n.starts_with("step")
        });
        if self.screen_on() {
            let from = match (bred, struck_at) {
                (Some(kind), _) => self
                    .w
                    .bred
                    .slot_of(kind)
                    .map(|s| sim::breed::world::stands(&self.w.bred.live[s])),
                (None, Some(at)) => Some(at),
                _ => away.map(|c| {
                    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
                    V3::new(fx(c.at[0]), fx(c.at[1]), fx(c.at[2]))
                }),
            };
            return self.screen_hit(from, landed && from.is_none());
        }
        let hp = now.health;
        if landed && away.is_none() {
            let what = here.map_or("a landing".to_string(), short);
            return format!("-{lost} from underfoot, a hard landing ({what}) hp{hp}");
        }
        // A charge carries the animal past its recorded start. Use the
        // same moving body as the sound cues for the incoming bearing.
        if let Some(kind) = bred {
            let name = bred_name(kind, false);
            let to = self.w.bred.slot_of(kind).map_or(V3::ZERO, |s| {
                sim::breed::world::stands(&self.w.bred.live[s]).sub(now.pos)
            });
            return format!(
                "-{lost} from {name}, {} hp{hp}",
                bearing_text(self.off_look(to))
            );
        }
        // **A creature's or a critter's blow**: named by the body whose move
        // connected this frame, and where it stands. These make no `strike`
        // or `step` sound at the one they hit (a swing and a thud of flesh,
        // or nothing), so the sounds alone left every such blow "from
        // nowhere you can place" -- the Brackenmaw's haunch swing, the
        // Lakestilt's jab -- when the move was announced a windup earlier
        // and the body was beside you.
        if let Some(who) = striker {
            return format!("-{lost} from {who} hp{hp}");
        }
        match (away, here) {
            (Some(c), h) => format!(
                "-{lost} from {} {}{} hp{hp}",
                bearing(c),
                short(c),
                h.map_or(String::new(), |h| format!(", struck {}", short(h))),
            ),
            (None, Some(h)) => format!("-{lost} from nowhere you can place, {} hp{hp}", short(h)),
            (None, None) => format!("-{lost} from nowhere you can place, silently hp{hp}"),
        }
    }

    /// **Who struck, when the blow was a creature's or a critter's**: the body
    /// whose move connected this frame (its `hit_used` is new), the nearest
    /// if two did, said as the screen would -- what it is, which move, where
    /// it stands off the look and how far, and whether it is on the screen.
    /// Never an id. With it, where that body stands.
    fn striker_at(&self, before: &World) -> Option<(V3, String)> {
        let w = &self.w;
        let me = w.players[0].pos;
        let mut best: Option<(f32, V3, String)> = None;
        let mut consider = |pos: V3, what: String| {
            let d = flat_gap(pos, me);
            if best.as_ref().is_none_or(|(b, _, _)| d < *b) {
                best = Some((d, pos, what));
            }
        };
        for (b, a) in before.monsters.iter().zip(w.monsters.iter()) {
            let (Some(b), Some(a)) = (b, a) else {
                continue;
            };
            if b.hit_used || !a.hit_used {
                continue;
            }
            let (Doing::Active { kind, .. } | Doing::Startup { kind, .. }) =
                (if matches!(a.doing, Doing::Active { .. }) {
                    a.doing
                } else {
                    b.doing
                })
            else {
                continue;
            };
            consider(
                a.pos,
                format!(
                    "the {}'s {}",
                    lower(a.sp().name),
                    lower(a.sp().attack(kind).name)
                ),
            );
        }
        let sp = w.critters.sp();
        for (i, (b, a)) in before.critters.iter().zip(w.critters.iter()).enumerate() {
            let used = |c: &sim::critter::Critter| c.has(sim::critter::flag::HIT_USED);
            if !a.alive() || used(b) || !used(a) {
                continue;
            }
            consider(
                a.body(sp).middle(),
                format!(
                    "the {}'s {}",
                    self.critter_name(i),
                    lower(sp.attack(a.act).name)
                ),
            );
        }
        let (d, pos, what) = best?;
        let side = bearing_text(self.off_look(pos.sub(me)));
        let screen = if self.visible(pos) {
            ""
        } else {
            ", off the screen"
        };
        Some((pos, format!("{what}, {side}, {d:.1} m{screen}")))
    }

    /// Keep the kinds whose blow landed on the walker this frame.
    fn note_strikers(&mut self, before: &World, bred: Option<usize>) {
        let mut names: Vec<String> = bred.map(|k| bred_name(k, false)).into_iter().collect();
        for (b, a) in before.monsters.iter().zip(self.w.monsters.iter()) {
            if let (Some(b), Some(a)) = (b, a)
                && !b.hit_used
                && a.hit_used
            {
                names.push(lower(a.sp().name));
            }
        }
        let sp = self.w.critters.sp();
        for (b, a) in before.critters.iter().zip(self.w.critters.iter()) {
            let used = |c: &sim::critter::Critter| c.has(sim::critter::flag::HIT_USED);
            if a.alive() && !used(b) && used(a) {
                names.push(if a.has(sim::critter::flag::LEADER) {
                    "LEADER".to_string()
                } else {
                    lower(sp.name).trim_end_matches('s').to_string()
                });
            }
        }
        for n in names {
            self.note_hostile(n);
        }
    }

    fn note_hostile(&mut self, name: String) {
        if !self.hostile_kinds.contains(&name) {
            self.hostile_kinds.push(name);
        }
    }

    /// The place's creatures that lie dead: which kind, and where (the world's frame).
    fn bred_dead(&self) -> Vec<(usize, V3)> {
        let w = &self.w;
        if !w.bred.on {
            return Vec::new();
        }
        let fresh = w.bred.live.iter().filter(|l| l.here() && !l.alive());
        let old = w.bred.lying(w.map_origin());
        fresh
            .copied()
            .chain(old.into_iter().flatten())
            .map(|l| (l.kind as usize, l.pos()))
            .collect()
    }

    /// Has this body died (not merely gone out of sight)?
    pub(crate) fn has_fallen(&self, e: Ent) -> bool {
        let w = &self.w;
        match e {
            Ent::Monster(i) => w
                .monsters
                .get(i)
                .is_some_and(|m| m.is_none_or(|m| !m.alive())),
            Ent::Critter(id) => {
                w.critters.iter().enumerate().any(|(i, c)| {
                    eye::id_of_critter(w, self.meadow(), i) == id && c.state == cs::DEAD
                })
            }
            Ent::Bred(kind) => w.bred.is_slain(kind),
            _ => false,
        }
    }

    /// **The fight in one line**, for any reply that ran time and had one:
    /// your hp now and then, the blows taken and landed, who fell. The event
    /// lines above carry each blow with its source and the body's state after;
    /// this is the total, so a long stretch is not read blow by blow.
    pub(crate) fn fight_summary(&self, evs: &[Ev]) -> String {
        let me = &self.w.players[0];
        let mut parts: Vec<String> = Vec::new();
        if me.health != self.hp0 {
            parts.push(format!(
                "hp {}/{} (was {})",
                me.health,
                me.full_health(),
                self.hp0
            ));
        }
        // Both kinds start with the amount, as in "hit -25 from ...".
        let total = |kind| {
            evs.iter()
                .filter(|e| e.kind == kind)
                .filter_map(|e| {
                    e.text
                        .strip_prefix('-')?
                        .split(' ')
                        .next()?
                        .parse::<i32>()
                        .ok()
                })
                .sum::<i32>()
        };
        let spent = total(Kind::Cost);
        if spent > 0 {
            parts.push(format!("spent {spent} hp on magic"));
        }
        let taken = evs.iter().filter(|e| e.kind == Kind::Hit).count();
        if taken > 0 {
            parts.push(format!("took {taken} blow(s), -{}", total(Kind::Hit)));
        }
        let landed = evs.iter().filter(|e| e.kind == Kind::Dealt).count();
        let slain: Vec<&str> = evs
            .iter()
            .filter(|e| e.kind == Kind::Kill)
            .filter_map(|e| e.text.strip_prefix("you killed ")?.split(" (").next())
            .collect();
        if landed + slain.len() > 0 {
            parts.push(format!("landed {} blow(s)", landed + slain.len()));
        }
        if !slain.is_empty() {
            parts.push(format!("you killed {}", slain.join(", ")));
        }
        if evs.iter().any(|e| e.kind == Kind::Dead) {
            parts.push("you died".to_string());
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("\n  you: {}", parts.join("; "))
        }
    }

    /// **Your blow landing on a body**, said with what is left of it: the
    /// fighter's own swing has just connected (`hit_used` came up this frame)
    /// and a creature in reach lost hp. A body that fell is a kill, in one
    /// plain line, and its name goes back so the kill the world would say again
    /// ("c3 dead") is not said twice.
    fn dealt(&self, before: &World, at: u32, evs: &mut Vec<Ev>) -> Vec<Ent> {
        let w = &self.w;
        let me = w.players[0].pos;
        let near = |p: V3| flat_gap(p, me) <= 12.0;
        let mut killed = Vec::new();
        let mut say =
            |ent: Ent, name: String, lost: i32, left: i32, max: Option<i32>, evs: &mut Vec<Ev>| {
                let state = match max {
                    Some(max) => format!("{left}/{max}"),
                    None => format!("{left}"),
                };
                if left <= 0 {
                    killed.push(ent);
                    evs.push(Ev {
                        kind: Kind::Kill,
                        at,
                        text: format!(
                            "you killed {} {name} (it is dead; the last blow {lost})",
                            ent.label()
                        ),
                    });
                } else {
                    evs.push(Ev {
                        kind: Kind::Dealt,
                        at,
                        text: format!("you hit {} {name} for {lost}, hp {state}", ent.label()),
                    });
                }
            };
        for (i, (b, a)) in before.monsters.iter().zip(w.monsters.iter()).enumerate() {
            let (Some(b), Some(a)) = (b, a) else { continue };
            if a.health >= b.health || !near(a.pos) {
                continue;
            }
            if !a.alive() && sim::species::brackenmaw::said(b, a).is_some() {
                continue;
            }
            let max = self
                .max_hp
                .iter()
                .find(|(e, _)| *e == Ent::Monster(i))
                .map(|(_, h)| *h);
            say(
                Ent::Monster(i),
                lower(a.sp().name),
                b.health - a.health,
                a.health.max(0),
                max,
                evs,
            );
        }
        for (i, (b, a)) in before.critters.iter().zip(w.critters.iter()).enumerate() {
            if !b.alive() || a.health >= b.health || !near(a.pos) {
                continue;
            }
            let id = eye::id_of_critter(w, self.meadow(), i);
            say(
                Ent::Critter(id),
                self.critter_name(i),
                i32::from(b.health - a.health),
                i32::from(a.health).max(0),
                None,
                evs,
            );
        }
        killed
    }

    /// What happened between `before` and the world as it stands.
    pub(crate) fn detect(&mut self, before: &World, cues: &sound::cue::Cues) -> Vec<Ev> {
        let mut evs = Vec::new();
        let at = self.ran;
        let after = &self.w;
        let (was, now) = (before.players[0], after.players[0]);
        // Whose blows landed, noted at the end (`note_strikers`).
        let mut struck = None;
        // Another class is another full health, and no blow.
        let mut lost = 0;
        if now.class == was.class {
            lost = was.health - now.health;
            if let Some((paid, why)) = Self::magic_cost(&was, &now) {
                lost -= paid;
                evs.push(Ev {
                    kind: Kind::Cost,
                    at,
                    text: format!("-{paid} {why}"),
                });
            }
        }
        if lost > 0 {
            // The bred creature whose blow landed on the fighter this frame: its
            // `struck` bit is new, and no creature of its kind had it before.
            let bred = self
                .w
                .bred
                .live
                .iter()
                .find(|l| {
                    l.alive()
                        && l.struck & 1 != 0
                        && !before
                            .bred
                            .live
                            .iter()
                            .any(|b| b.kind == l.kind && b.struck & 1 != 0)
                })
                .map(|l| l.kind as usize)
                // A stone creature's stamp keeps the `struck` bit for its
                // stagger through the windup, so its slab's blow is not a new
                // bit: the stone creature whose attack is striking now is it.
                .or_else(|| {
                    let ground = self.w.terrain();
                    self.w
                        .bred
                        .live
                        .iter()
                        .find(|l| {
                            sim::breed::world::stone_cue(
                                l,
                                self.w.frame as i32,
                                self.w.map_origin(),
                                &ground,
                            )
                            .is_some_and(|c| c.live)
                        })
                        .map(|l| l.kind as usize)
                });
            let striker = if bred.is_some() {
                None
            } else {
                self.striker_at(before)
            };
            let (struck_at, striker) = striker.unzip();
            evs.push(Ev {
                kind: Kind::Hit,
                at,
                text: self.hit_text(
                    lost,
                    !was.grounded && now.grounded,
                    cues,
                    bred,
                    striker,
                    struck_at,
                ),
            });
            struck = Some(bred);
        }
        if now.class == was.class
            && now.health > 0
            && let Some(text) = impact_change(&was, &now, after)
        {
            evs.push(Ev {
                kind: Kind::Seen,
                at,
                text: text.into(),
            });
        }
        // **Your own blow landing**: what it struck and what is left of it.
        let slain = if !was.hit_used && now.hit_used {
            self.dealt(before, at, &mut evs)
        } else {
            Vec::new()
        };
        // **A fall the game undid**: dead on the ground, stood back up where
        // the fighter came in, in the same frame -- health back and a long
        // way off. Said as it is, since the screen only jumps.
        // **On the Underfall a death is a waking**: the game stands the fighter
        // back up on the last cairn (or the seam it came by), whole, after the
        // round-over pause. Told once, when it happens.
        let place = sim::underfall::is(after.arena) && before.valley.on;
        if place
            && now.health > 0
            && (was.health <= 0 || now.health > was.health && flat_gap(now.pos, was.pos) > 8.0)
        {
            // The death was told when it happened (`Session::frame`); this
            // is the waking.
            evs.push(Ev {
                kind: Kind::Fell,
                at,
                text: format!(
                    "-- you wake at {:.0},{:.0}, whole",
                    m(now.pos.x.add(after.map_origin().x)),
                    m(now.pos.z.add(after.map_origin().z))
                ),
            });
        } else if now.health > was.health && flat_gap(now.pos, was.pos) > 8.0 {
            evs.push(Ev {
                kind: Kind::Fell,
                at,
                text: format!("-- put back at {:.1},{:.1}", m(now.pos.x), m(now.pos.z)),
            });
        }
        if now.health <= 0 && was.health > 0 && !place {
            evs.push(Ev {
                kind: Kind::Dead,
                at,
                text: "you died".into(),
            });
        }
        let within = self.windup_within;
        let me = now.pos;
        // What is on the screen, asked once and only if something happens.
        let mut seen: Option<Vec<Ent>> = None;
        let mut on_screen = |s: &Session, e: Ent| {
            seen.get_or_insert_with(|| s.views().iter().filter(|v| v.seen).map(|v| v.ent).collect())
                .contains(&e)
        };
        // Off the screen a thing is only what a sound gives: the nearest cue
        // to where it is, with no id, name or move.
        let heard = |s: &Session, at: V3| -> Option<Ev> {
            let (ax, az) = (m(at.x), m(at.z));
            let c = cues
                .iter()
                .map(|c| (c, (c.at[0] - ax).hypot(c.at[2] - az)))
                .filter(|(_, d)| *d < 4.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))?
                .0;
            let (dx, dz) = (
                c.at[0] - m(s.w.players[0].pos.x),
                c.at[2] - m(s.w.players[0].pos.z),
            );
            let d = dx.hypot(dz);
            let ang =
                (dz.atan2(dx) / std::f32::consts::TAU * 360.0) - (s.aim as f32 * 360.0 / 65536.0);
            let ang = (ang + 540.0).rem_euclid(360.0) - 180.0;
            let name: String = c
                .patch
                .name()
                .split(' ')
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            Some(Ev {
                kind: Kind::Heard,
                at: s.ran,
                text: format!("{name} d{d:.0} {}", bearing_text(ang)),
            })
        };
        let flat = |p: V3| flat_gap(p, me);
        for (i, (b, a)) in before
            .monsters
            .iter()
            .zip(after.monsters.iter())
            .enumerate()
        {
            let (Some(b), Some(a)) = (b, a) else {
                continue;
            };
            // **The hunter's end, in plain words, wherever it happens**: it
            // fell, or it limped away to its den, on the screen or not
            // (`brackenmaw::said`, from the change alone, so once).
            if let Some(text) = sim::species::brackenmaw::said(b, a) {
                evs.push(Ev {
                    kind: if a.alive() { Kind::Seen } else { Kind::Kill },
                    at,
                    text: text.to_string(),
                });
            } else if b.alive()
                && !a.alive()
                && !slain.contains(&Ent::Monster(i))
                && on_screen(self, Ent::Monster(i))
            {
                evs.push(Ev {
                    kind: Kind::Kill,
                    at,
                    text: format!("m{i} {} is dead", lower(a.sp().name)),
                });
            }
            let name = lower(a.sp().name);
            // **A creature on the screen going for another body**: the
            // Brackenmaw's rush at what it has chosen, and any far wind-up
            // aimed at a small body in front of it (a near one is the
            // player's own windup, below).
            if a.alive()
                && sim::species::brackenmaw::looks(a) == Some("rushing")
                && sim::species::brackenmaw::looks(b) != Some("rushing")
                && on_screen(self, Ent::Monster(i))
            {
                let target = self.facing_critter(a, 60.0);
                let text = match target {
                    Some(t) => {
                        let c = &after.critters[t];
                        let at = c.body(after.critters.sp()).middle();
                        format!(
                            "the {name} lunges at a {} {}",
                            self.critter_name(t),
                            self.where_text(at)
                        )
                    }
                    None => format!("the {name} lunges forward, {}", self.where_text(a.pos)),
                };
                evs.push(Ev {
                    kind: Kind::Seen,
                    at,
                    text,
                });
            }
            if a.alive()
                && a.species != sim::species::SpeciesId::BRACKENMAW
                && flat(a.pos) > within + 6.0
                && let Doing::Startup { kind, .. } | Doing::Active { kind, .. } = a.doing
                && !matches!(b.doing, Doing::Startup { kind: k, .. } | Doing::Active { kind: k, .. } if k == kind)
                && a.sp().attack(kind).damage > 0
                && let Some(t) = self.facing_critter(a, 14.0)
                && on_screen(self, Ent::Monster(i))
            {
                let c = &after.critters[t];
                let target = c.body(after.critters.sp()).middle();
                evs.push(Ev {
                    kind: Kind::Seen,
                    at,
                    text: format!(
                        "the {name} goes for a {} {}",
                        self.critter_name(t),
                        self.where_text(target)
                    ),
                });
            }
            if let Doing::Startup { kind, left } = a.doing {
                let fresh = !matches!(b.doing, Doing::Startup { kind: k, .. } if k == kind);
                let atk = a.sp().attack(kind);
                let d = flat(a.pos);
                if fresh && atk.damage > 0 && d <= within + 6.0 && !on_screen(self, Ent::Monster(i))
                {
                    evs.extend(heard(self, a.pos));
                } else if fresh && atk.damage > 0 && d <= within + 6.0 {
                    evs.push(Ev {
                        kind: Kind::Windup,
                        at,
                        text: format!(
                            "m{i} {} {} {}f d{:.0}",
                            lower(a.sp().name),
                            lower(atk.name),
                            left,
                            d
                        ),
                    });
                }
            }
        }
        let sp = after.critters.sp();
        for (i, (b, a)) in before
            .critters
            .iter()
            .zip(after.critters.iter())
            .enumerate()
        {
            let id = eye::id_of_critter(after, self.meadow(), i);
            // A long command can outlast the entire motion. Report the
            // visible onset, even when no damage was dealt.
            if a.has(sim::critter::flag::TARGET)
                && sim::targets::shaking(a) > sim::targets::shaking(b)
                && on_screen(self, Ent::Critter(id))
            {
                evs.push(Ev {
                    kind: Kind::Seen,
                    at,
                    text: format!("c{id} target rocks on its pin"),
                });
            }
            if b.alive() && !a.alive() && a.state == cs::DEAD {
                // Dying under a creature, and not by the fighter's hand: said
                // as what the screen shows, if the body or its killer is on it.
                let killer = after
                    .monsters
                    .iter()
                    .enumerate()
                    .filter_map(|(k, x)| x.as_ref().map(|x| (k, x)))
                    .find(|(_, x)| {
                        x.alive()
                            && m(x.pos.sub(a.pos).flat_len()) <= 12.0
                            && !matches!(x.doing, Doing::Prowl)
                    });
                let victim = on_screen(self, Ent::Critter(id));
                match killer {
                    Some((k, x)) if flat(a.pos) > 12.0 => {
                        if victim || on_screen(self, Ent::Monster(k)) {
                            let at_it = a.body(sp).middle();
                            evs.push(Ev {
                                kind: Kind::Seen,
                                at,
                                text: format!(
                                    "a {} goes down under the {}, {}",
                                    self.critter_name(i),
                                    lower(x.sp().name),
                                    self.where_text(at_it)
                                ),
                            });
                        }
                    }
                    _ if victim && !slain.contains(&Ent::Critter(id)) => evs.push(Ev {
                        kind: Kind::Kill,
                        at,
                        text: format!("c{id} {} is dead", self.critter_name(i)),
                    }),
                    _ => {}
                }
            }
            if a.alive() && a.state == cs::STARTUP && b.state != cs::STARTUP {
                let atk = sp.attack(a.act);
                let d = flat(a.pos);
                if atk.damage > 0 && d <= within && !on_screen(self, Ent::Critter(id)) {
                    evs.extend(heard(self, a.pos));
                } else if atk.damage > 0 && d <= within {
                    evs.push(Ev {
                        kind: Kind::Windup,
                        at,
                        text: format!("c{id} {} {}f d{:.0}", lower(atk.name), a.timer, d),
                    });
                }
            }
        }
        // **A bred creature beginning a blow**, as every creature's windup is
        // told: the moment a damaging move starts near you, on the screen by
        // its id and move (a stone attack by its name, with the floor it
        // marks), off it by the sound alone. It wakes a command, as the others
        // do: a stone windup run past inside a long `do` is a warning nobody
        // was shown (magic/stone/walks.md, round 3).
        for kind in after.bred.drawn(after.arena) {
            let Some(s) = after.bred.slot_of(kind) else {
                continue;
            };
            let a = after.bred.live[s];
            if !a.alive() || a.act != 3 {
                continue;
            }
            let (moves, n) = sim::breed::world::moves_of(kind);
            let Some(spec) = moves[..n].get(a.index as usize).copied().flatten() else {
                continue;
            };
            let d = flat(a.pos());
            let range = within + 6.0;
            if spec.damage <= 0 || d > range || i32::from(a.act_a) >= spec.startup {
                continue;
            }
            // A long charge can begin outside the wake radius. Catch
            // the warning when we run into range while it is still up.
            if let Some(bs) = before.bred.slot_of(kind) {
                let b = before.bred.live[bs];
                if b.act == 3
                    && b.index == a.index
                    && b.act_a > 0
                    && b.act_a <= a.act_a
                    && flat_gap(b.pos(), was.pos) <= range
                {
                    continue;
                }
            }
            if a.act_a == 0 {
                continue;
            }
            if !on_screen(self, Ent::Bred(kind)) {
                evs.extend(heard(self, a.pos()));
                continue;
            }
            let (doing, _) = self.bred_move(kind, &a);
            evs.push(Ev {
                kind: Kind::Windup,
                at,
                text: format!("b{kind} {doing} d{d:.0}"),
            });
        }
        // Effects, echoes and spent marks can arrive well after the
        // hand has stopped swinging. Follow the body, once per frame.
        for (b, a) in contact::damage(before, after) {
            let kind = usize::from(a.kind);
            if !after.bred.drawn(after.arena).any(|k| k == kind) {
                continue;
            }
            let visible = if a.alive() {
                on_screen(self, Ent::Bred(kind))
            } else {
                self.visible(fallen_point(a.pos()))
            };
            if !visible {
                evs.extend(heard(self, a.pos()));
                continue;
            }
            let body = bred_name(kind, sim::breed::world::is_herd(b));
            let lost = b.health - a.health;
            let by = match contact::source(0, before, after, b, a) {
                Some(Source::Mark) => " (spent mark)".to_string(),
                Some(Source::Echo(k)) => {
                    format!(" (shadow's {})", sim::moves::get(now.class, k).name)
                }
                Some(Source::Swing(k) | Source::Effect(k)) => {
                    format!(" ({})", sim::moves::get(now.class, k).name)
                }
                // In solo play a lingering spell can hurt the creature
                // without recording which cast did it.
                None if after.seats == 1 && !after.cart.there => String::new(),
                None => {
                    if !a.alive() {
                        evs.push(Ev {
                            kind: Kind::Kill,
                            at,
                            text: format!("b{kind} {body} is dead"),
                        });
                    }
                    continue;
                }
            };
            if a.alive() {
                let full = sim::breed::world::health_of(kind);
                evs.push(Ev {
                    kind: Kind::Dealt,
                    at,
                    text: format!(
                        "you hit b{kind} {body} for {lost}, hp {}/{full}{by}",
                        a.health
                    ),
                });
            } else {
                evs.push(Ev {
                    kind: Kind::Kill,
                    at,
                    text: format!(
                        "you killed b{kind} {body} (it is dead; the last blow {lost}){by}"
                    ),
                });
            }
        }
        // **A herd on the screen bolting**: the pack's mood goes to running,
        // and some of its bodies are in view. Which way it runs, from the
        // screen: away from where the startler stood.
        if let (Some(pb), Some(pa)) = (before.pack, after.pack)
            && sp.id == sim::species::SpeciesId::LAKESTILTS
            && sim::species::lakestilts::mood(&pb) != sim::species::lakestilts::Mood::Bolting
            && sim::species::lakestilts::mood(&pa) == sim::species::lakestilts::Mood::Bolting
        {
            let mut centre = V3::new(Fx::ZERO, Fx::ZERO, Fx::ZERO);
            let (mut n, mut shown) = (0, 0);
            for (i, c) in after.critters.iter().enumerate() {
                if !c.alive() || c.state == cs::DEAD {
                    continue;
                }
                n += 1;
                centre = centre.add(c.pos);
                let id = eye::id_of_critter(after, self.meadow(), i);
                if on_screen(self, Ent::Critter(id)) {
                    shown += 1;
                }
            }
            if shown > 0 {
                let centre = centre.scale(Fx::ratio(1, n));
                let run = centre.sub(sim::species::lakestilts::startler(&pa));
                let rel = self.off_look(V3::new(run.x, Fx::ZERO, run.z));
                let way = if rel.abs() <= 30.0 {
                    "away from you".to_string()
                } else if rel.abs() >= 150.0 {
                    "toward you".to_string()
                } else {
                    let side = if rel > 0.0 { "right" } else { "left" };
                    if rel.abs() < 90.0 {
                        format!("away to the {side}")
                    } else {
                        format!("back to the {side}")
                    }
                };
                evs.push(Ev {
                    kind: Kind::Seen,
                    at,
                    text: format!("the herd bolts {way}, {}", self.where_text(centre)),
                });
            }
        }
        if let Some(word) = self.progress.observe(before, &self.w, 0) {
            let text = match word {
                sim::tutorial::Word::Done { room, task, times } => {
                    format!("done room{} task{} x{}", room + 1, task + 1, times)
                }
                sim::tutorial::Word::Missed { room, task } => {
                    format!("missed room{} task{} (did not land)", room + 1, task + 1)
                }
            };
            evs.push(Ev {
                kind: Kind::Task,
                at,
                text,
            });
        }
        // Something new on the screen: not seen for a second and a half.
        if self.w.frame % 3 == 0 {
            let frame = self.w.frame;
            let views = self.views();
            // Far herds (the Meadow's records) that are running: most of the
            // ones on the screen, newly.
            let far: Vec<&View> = views.iter().filter(|v| v.seen && v.far).collect();
            let running = far.iter().filter(|v| v.doing.contains("fleeing")).count();
            let bolted = running >= 2 && running * 2 >= far.len();
            if bolted && !self.bolted {
                let at_it = far
                    .iter()
                    .filter(|v| v.doing.contains("fleeing"))
                    .map(|v| v.point)
                    .fold(V3::new(Fx::ZERO, Fx::ZERO, Fx::ZERO), |a, p| a.add(p))
                    .scale(Fx::ratio(1, running as i32));
                evs.push(Ev {
                    kind: Kind::Seen,
                    at,
                    text: format!("a far herd bolts, {}", self.where_text(at_it)),
                });
            }
            self.bolted = bolted;
            // What the screen shows attacking is not harmless (`bot::quiet`).
            for v in views.iter().filter(|v| v.seen) {
                if v.windup.is_some()
                    || v.doing.starts_with("WINDUP")
                    || v.doing.starts_with("STRIKING")
                {
                    self.note_hostile(v.name.clone());
                }
            }
            let seen: Vec<(Ent, V3, bool)> = views
                .iter()
                .filter(|v| v.seen)
                .map(|v| (v.ent, v.point, v.far))
                .collect();
            for (ent, point, far) in seen {
                // One of the place's sleepers is on the list from as far off as
                // it is an animal, and is news when it wakes, so a walk is not
                // stopped by each of a basin's worth of them.
                if matches!(ent, Ent::Bred(k) if self.w.bred.slot_of(k).is_none()) {
                    continue;
                }
                // A far animal turning in and out of the screen as the look
                // swings is not news a second time: it wakes an intent once.
                let fresh = self
                    .last_seen
                    .iter()
                    .find(|(e, _, _)| *e == ent)
                    .is_none_or(|(_, f, _)| !far && frame.saturating_sub(*f) > 90);
                let first = !self.last_seen.iter().any(|(e, _, _)| *e == ent);
                if fresh && let Some(v) = self.bodies().into_iter().find(|v| v.ent == ent) {
                    self.newcomers.push((ent, first));
                    evs.push(Ev {
                        kind: Kind::New,
                        at,
                        text: format!(
                            "{} {} d{:.0} {}",
                            ent.label(),
                            v.name,
                            v.gap,
                            bearing_text(v.bearing)
                        ),
                    });
                }
                self.mark_seen(ent, point);
            }
        }
        if let Some(bred) = struck {
            self.note_strikers(before, bred);
        }
        evs
    }
}

/// A long command can span an entire fall. Tell each visible change once,
/// including the instant the fighter gets enough purchase to choose an exit.
fn impact_change(was: &Player, now: &Player, world: &World) -> Option<&'static str> {
    use ImpactRecovery::{Airborne, Prone, Rising};
    let old = was.impact_recovery();
    let new = now.impact_recovery();
    if old == new {
        return None;
    }
    Some(match (old, new) {
        (_, Airborne { can_recover: false }) => "the blow lifts you off your feet, arms trailing",
        (_, Airborne { can_recover: true }) => "you draw a knee in, still airborne",
        (_, Prone { can_recover: false }) => "you hit the ground and sprawl",
        (_, Prone { can_recover: true }) => "you brace your palms against the ground",
        (_, Rising) => "you push onto one knee",
        (Prone { .. }, ImpactRecovery::None) if matches!(now.action, Action::Dodge { .. }) => {
            "you roll out of the sprawl"
        }
        (Prone { .. }, ImpactRecovery::None)
            if now.action == Action::Free && now.vel.y > Fx::ZERO =>
        {
            "you spring up from the ground"
        }
        (Airborne { .. }, ImpactRecovery::None)
            if now.action == Action::Free
                && !now.grounded
                && !now.ledge.is_some()
                && !sim::water::afloat(now, &world.terrain()) =>
        {
            "your feet come back under you in the air"
        }
        (Rising, ImpactRecovery::None) if now.action == Action::Free && now.grounded => {
            "you are back on your feet"
        }
        _ => return None,
    })
}

/// What a fighter is doing, in a word or two.
pub(crate) fn action_text(p: &sim::state::Player) -> String {
    if p.health > 0 {
        let stance = match p.impact_recovery() {
            ImpactRecovery::Airborne { can_recover: false } => Some("thrown off balance"),
            ImpactRecovery::Airborne { can_recover: true } => {
                Some("drawing the knees up in the air")
            }
            ImpactRecovery::Prone { can_recover: false } => Some("sprawled on the ground"),
            ImpactRecovery::Prone { can_recover: true } => Some("hands braced on the ground"),
            ImpactRecovery::Rising => Some("pushing back to the feet"),
            ImpactRecovery::None => None,
        };
        if let Some(stance) = stance {
            return stance.into();
        }
    }
    let name = |kind: u8| sim::moves::get(p.class, kind).name.to_lowercase();
    match p.action {
        Action::Free => "free".into(),
        Action::Startup { kind, left } => format!("{} windup {left}f", name(kind)),
        Action::Active { kind, .. } => format!("{} active", name(kind)),
        Action::Recovery { kind, left } => format!("{} recovery {left}f", name(kind)),
        Action::Guard { .. } => "guarding".into(),
        Action::BlockStun { left } => format!("blockstun {left}f"),
        Action::HitStun { left } => format!("HITSTUN {left}f"),
        Action::Stagger { left } => format!("STAGGER {left}f"),
        Action::Dodge { left } if p.action.invulnerable() => {
            let recovery = sim::tuning::dodge_frames().saturating_sub(sim::tuning::dodge_iframes());
            format!("dodging (invulnerable {}f)", left - recovery)
        }
        Action::Dodge { left } => format!("dodge recovery {left}f (vulnerable)"),
        Action::Held { left } => format!("HELD {left}f"),
        Action::Channel { kind, held } => format!("{} charging {held}f", name(kind)),
    }
}

/// **What her own meters say**, as the game's screen has them under the health
/// bar (`game::hud`): the class's mechanic in a line, a Champion's momentum
/// and which hit is next, what a Blood mage has stored, and the soonest move
/// she may not throw yet. A tester was told none of it, and a Dual mage
/// learned of her two bars by losing health to them (2026-12-23).
pub(crate) fn meters_text(p: &sim::state::Player) -> String {
    use sim::class::alloc_free::Summary;
    let mut out = match p.mechanic.summary() {
        Summary::Text(t) => t.to_string(),
        Summary::Value(label, v) => format!("{label} {v}"),
        Summary::Bars {
            dark, light, tier, ..
        } => format!("dark {dark} / light {light} {tier}")
            .trim_end()
            .to_string(),
    };
    if let sim::class::Mechanic::Forms { fury, .. } = p.mechanic {
        let full = sim::tuning::momentum_max().max(1);
        out.push_str(&format!(
            ", momentum {}%",
            fury.momentum as i32 * 100 / full as i32
        ));
    }
    if p.vessel != sim::state::NO_VESSEL {
        let m = sim::moves::get(p.class, p.vessel);
        out.push_str(&format!(
            ", stored {} {}",
            m.name.to_lowercase(),
            ["I", "I", "II", "III"][(p.vessel_tier as usize).min(3)]
        ));
    }
    let locked = (0..sim::moves::table(p.class).len())
        .filter_map(|slot| {
            let left = p.repeat_lock.get(slot).copied().unwrap_or(0);
            (left > 0).then_some((left, slot))
        })
        .min();
    if let Some((left, slot)) = locked {
        let name = sim::moves::get(p.class, slot as u8).name.to_lowercase();
        if sim::moves::lingers(p.class, slot as u8) {
            out.push_str(&format!(", {name} still out"));
        } else {
            out.push_str(&format!(", {name} not ready for {left}f"));
        }
    }
    out
}

/// A yaw in wire units as whole degrees, 0 to 359.
pub(crate) fn deg(raw: f32) -> f32 {
    (raw * 360.0 / 65536.0).round() % 360.0
}

#[test]
fn an_interrupted_cast_needs_one_new_lock_to_name_the_spell() {
    use sim::moves::blood::{BLACK_SPIKE, RISING_SPIKE};
    let mut was = Player::new(sim::Class::BloodMage);
    let spike = BLACK_SPIKE as usize;
    let rising = RISING_SPIKE as usize;
    let full = sim::moves::get(was.class, BLACK_SPIKE).repeat_lock();
    was.repeat_lock[spike] = full;
    let mut now = was;
    now.action = Action::HitStun { left: 1 };
    now.paid = 50;
    now.repeat_lock[spike] -= 1;
    let unknown = Some((50, "for your spell".to_owned()));
    assert_eq!(Session::magic_cost(&was, &now), unknown);

    was.repeat_lock[spike] = 0;
    now.repeat_lock[spike] = full;
    now.repeat_lock[rising] = sim::moves::get(now.class, RISING_SPIKE).repeat_lock();
    assert_eq!(Session::magic_cost(&was, &now), unknown);
}

#[cfg(test)]
mod after_the_hunt {
    //! The hunter's end is told in plain words, wherever it happens -- on the
    //! screen or off it -- and once (`sim::species::brackenmaw::said`).
    use crate::Session;

    /// The Underfall from the Lip, turned to face away from the hunter, so
    /// that it is not on the screen.
    fn started() -> Session {
        let mut s = Session::new();
        s.run("start underfall bloodmage");
        s.run("look 270; step 30");
        assert!(
            !s.sees(s.w.monsters[0].unwrap().pos),
            "it is off the screen"
        );
        s
    }

    /// Every `ev` line of a reply that is the hunter's end.
    fn ends(r: &str) -> Vec<&str> {
        r.lines()
            .filter(|l| l.contains("the brackenmaw falls") || l.contains("limps away"))
            .collect()
    }

    #[test]
    fn it_falls_and_it_is_told_once_off_the_screen() {
        let mut s = started();
        // Bleeding out: the blow that kills it lands inside a frame, as it does.
        let m = s.w.monsters[0].as_mut().unwrap();
        m.health = 1;
        m.bleeding = 600;
        m.bled_by = 0;
        // Struck, it wakes and goes home hurt (told), and bleeds to death on
        // the way (told, once).
        let r = s.run("step 300");
        let fell: Vec<&str> = ends(&r)
            .into_iter()
            .filter(|l| l.contains("falls"))
            .collect();
        assert_eq!(fell.len(), 1, "told once: {r}");
        assert!(fell[0].contains("kill"), "a kill event: {r}");
        let r = s.run("step 60");
        assert!(ends(&r).is_empty(), "and not again: {r}");
    }

    #[test]
    fn it_goes_home_and_it_is_told_once_off_the_screen() {
        let mut s = started();
        // Awake and hurt, with nobody near: it goes home after a while.
        let max = s.w.monsters[0].unwrap().sp().health();
        let m = s.w.monsters[0].as_mut().unwrap();
        m.own[0] = 1;
        m.health = max / 2;
        let r = s.run("step 600");
        let told = ends(&r);
        assert_eq!(told.len(), 1, "told once: {r}");
        assert!(told[0].contains("limps away to its den"), "{r}");
        let r = s.run("step 120");
        assert!(ends(&r).is_empty(), "and not again: {r}");
    }
}

#[cfg(test)]
mod blows_have_a_source {
    //! A blow taken is named by the body that struck it, and where it stands
    //! -- the Brackenmaw's haunch swing and the Lakestilt's jab were told as
    //! "from nowhere you can place" because the tool named a striker only by
    //! the sound it made at the one struck.
    use crate::Session;
    use sim::monster::Doing;

    fn started() -> Session {
        let mut s = Session::new();
        s.run("start underfall bloodmage");
        s
    }

    #[test]
    fn a_haunch_swing_that_lands_names_the_brackenmaw_and_where_it_stands() {
        let mut s = started();
        let before = s.w.clone();
        let me = s.w.players[0].pos;
        let m = s.w.monsters[0].as_mut().unwrap();
        m.pos = me.add(sim::V3::new(
            sim::Fx::from_int(3),
            sim::Fx::ZERO,
            sim::Fx::ZERO,
        ));
        m.doing = Doing::Active {
            kind: sim::species::brackenmaw::HAUNCH_SWING,
            left: 3,
        };
        m.hit_used = true;
        s.w.players[0].health -= 105;
        let evs = s.detect(&before, &sound::cue::Cues::default());
        let hit = evs
            .iter()
            .find(|e| e.kind == crate::Kind::Hit)
            .expect("a hit");
        println!("{}", hit.text);
        assert!(
            hit.text.contains("the brackenmaw's haunch swing"),
            "{}",
            hit.text
        );
        assert!(!hit.text.contains("from nowhere"), "{}", hit.text);
        assert!(hit.text.contains(" m"), "a distance: {}", hit.text);
    }

    #[test]
    fn a_jab_that_lands_names_the_lakestilt() {
        let mut s = started();
        // The herd as a pack in the world, wherever the fighter is.
        s.w.meadow = sim::meadow::Link::OFF;
        sim::underfall::stock_whole(&mut s.w);
        let c = (0..sim::critter::MAX_CRITTERS)
            .find(|&c| s.w.critters[c].alive())
            .expect("the herd is in the world");
        let before = s.w.clone();
        let me = s.w.players[0].pos;
        let body = &mut s.w.critters[c];
        body.pos = me.add(sim::V3::new(
            sim::Fx::ZERO,
            sim::Fx::ZERO,
            sim::Fx::from_int(2),
        ));
        body.act = sim::species::lakestilts::JAB;
        body.state = sim::critter::is::ACTIVE;
        body.set(sim::critter::flag::HIT_USED, true);
        s.w.players[0].health -= 50;
        let evs = s.detect(&before, &sound::cue::Cues::default());
        let hit = evs
            .iter()
            .find(|e| e.kind == crate::Kind::Hit)
            .expect("a hit");
        println!("{}", hit.text);
        assert!(hit.text.contains("lakestilt's jab"), "{}", hit.text);
        assert!(!hit.text.contains("from nowhere"), "{}", hit.text);
    }
}
