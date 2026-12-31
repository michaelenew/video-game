//! A generated animal's contact with the world, sampled on **simulation**
//! ticks. The game can draw several ticks late without losing a one-frame
//! slam. No changes to terrain collision, timing, the replay or the actor.
//! The age of a mark is in ticks, never time spent drawing a frame.

use sim::arena::{ArenaId, Material, Terrain};
use sim::beast::MAX_PARTS;
use sim::breed::build::MoveKind;
use sim::breed::world::{self, Live, PartBox};
use sim::{Fx, V3, World};

const BLANK: PartBox = PartBox {
    centre: V3::ZERO,
    axes: [V3::ZERO; 3],
    half: V3::ZERO,
    name: "",
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sign {
    /// A planted foot, dust kicked back. The animal may be on either side
    /// of a map seam by the time a player looks back at the print.
    Step,
    /// A physical shock along the floor. Only the pressure wave's own
    /// radius, never the attack's reach or the size of the warning.
    Break,
    /// A single segment of a thrown strike, clipped by walls and water
    /// by the same calculation used to hit a hunter.
    Flight,
    /// A rack of lifted quills, attached to the animated back or tail.
    Bristle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trace {
    pub sign: Sign,
    pub kind: MoveKind,
    pub tick: u32,
    pub seed: u32,
    pub at: V3,
    /// Flight end for a shot. Forward unit axis for ground impacts.
    pub to: V3,
    pub radius: f32,
    pub force: f32,
    pub surface: Material,
    /// Local ground slope along map x,z.
    pub grade: [f32; 2],
}

impl Trace {
    pub fn duration(&self) -> u32 {
        match (self.sign, self.surface) {
            (Sign::Flight, _) => 4,
            (Sign::Bristle, _) => 1,
            (_, Material::Water) => 25,
            (Sign::Step, _) => 66,
            (Sign::Break, _) => 235,
        }
    }
}

const LIMIT: usize = 80;

pub struct Tracks {
    arena: Option<ArenaId>,
    marks: Vec<Trace>,
}

impl Default for Tracks {
    fn default() -> Self {
        Self {
            arena: None,
            marks: Vec::with_capacity(LIMIT),
        }
    }
}

impl Tracks {
    /// A reload at the same frame can be a different hunter.
    pub fn clear(&mut self) {
        self.marks.clear();
        self.arena = None;
    }

    pub fn shown(&self, w: &World) -> impl Iterator<Item = (&Trace, u32)> {
        self.marks.iter().filter_map(move |t| {
            let age = w.frame.checked_sub(t.tick)?;
            (self.arena == Some(w.arena) && age < t.duration()).then_some((t, age))
        })
    }

    fn add(&mut self, mark: Trace) {
        if self.marks.len() == LIMIT {
            self.marks.remove(0);
        }
        self.marks.push(mark);
    }

    /// Once per advanced world. Never draw anything from a future frame
    /// after rewinding a replay or from the previous arena.
    pub fn record(&mut self, w: &World) {
        if !w.bred.on || self.arena != Some(w.arena) {
            self.clear();
        }
        if !w.bred.on {
            return;
        }
        self.arena = Some(w.arena);
        // As with the tape, a repeated simulation tick replaces the old
        // prediction. Leave marks from earlier, untouched frames intact.
        self.marks
            .retain(|t| t.tick < w.frame && w.frame - t.tick < t.duration());
        for l in &w.bred.live {
            if !l.alive() || l.act != 3 || sim::breed::quarry::is(l) {
                continue;
            }
            let Some(m) = world::moves_of(l.kind as usize).0[l.index as usize] else {
                continue;
            };
            let f = i32::from(l.act_a);
            let last = m.startup + m.active - 1;
            if f > last {
                continue;
            }
            use MoveKind::*;
            let seed = w.frame.wrapping_mul(0x451d_7407) ^ u32::from(l.kind);
            let origin = w.map_origin();
            let tag = Trace {
                sign: Sign::Step,
                kind: m.kind,
                tick: w.frame,
                seed,
                at: V3::ZERO,
                to: V3::ZERO,
                radius: 0.,
                force: 0.,
                surface: Material::Ground,
                grade: [0.; 2],
            };
            if matches!(m.kind, SpikeSpray | QuillFling) && f < m.startup {
                let mut parts = [BLANK; MAX_PARTS];
                let count = world::boxes(l, w.frame as i32, origin, &mut parts);
                let rise = (f as f32 * 1.7 / m.startup as f32).min(1.);
                for part in &parts[..count] {
                    if part.name != "ridge" && !(part.name == "tail tip" && m.kind == SpikeSpray) {
                        continue;
                    }
                    let root = part.centre.add(origin);
                    self.add(Trace {
                        sign: Sign::Bristle,
                        at: root,
                        to: heading(l),
                        radius: (0.23 * metres(world::size_of(l.kind as usize).1))
                            .clamp(0.15, 0.95),
                        force: rise,
                        ..tag
                    });
                }
            }
            let shock = sim::breed::strike::shockwave(m.kind) && f == last;
            let flying = matches!(
                m.kind,
                SpikeSpray | FeatherVolley | QuillFling | WebShot | Spit | Spew
            );
            if (shock || flying) && f >= m.startup {
                let floor = w.terrain();
                let hit = world::blow_out(l, w.frame as i32, origin, &floor);
                let Some(first) = hit.iter().next() else {
                    continue;
                };
                if hit.thrown.is_some() {
                    self.add(Trace {
                        sign: Sign::Flight,
                        at: first.at.add(origin),
                        to: hit.spheres[hit.count - 1].at.add(origin),
                        radius: metres(first.radius),
                        ..tag
                    });
                } else if shock && first.height > Fx::ZERO {
                    let radius = metres(first.radius);
                    // Mass, size of the contact patch and timing all matter:
                    // the same animal stamping a single foot has a shorter
                    // impulse than its whole chest falling through the air.
                    let mass = metres(world::genome_of(l.kind as usize).sliders.mass);
                    let force = (m.damage as f32 / 230. * radius / 1.65 * (0.4 + mass))
                        .sqrt()
                        .clamp(0.22, 1.4);
                    self.plant(
                        &floor,
                        origin,
                        first.at,
                        Trace {
                            sign: Sign::Break,
                            radius,
                            force,
                            to: heading(l),
                            ..tag
                        },
                    );
                }
            }
            // The ground beneath the claws, including the rake *before*
            // the run. A stunned animal or a missed attack gets no fake hit.
            if matches!(m.kind, Charge | Rush | Pounce | Shoulder | BackKick | Lunge)
                && f > 0
                && l.surface & 3 == 0
            {
                self.feet(w, l, m.damage, f == last, tag);
            }
        }
    }

    fn plant(&mut self, floor: &Terrain, origin: V3, mut at: V3, mut mark: Trace) {
        let ground = |p: V3| floor.floor_below(p.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)));
        let y = ground(at);
        if metres(y.sub(at.y)).abs() > 0.8 {
            return;
        }
        at.y = y;
        mark.surface = floor.material_under(at);
        if let Some(water) = floor.water_surface_at(at).filter(|s| *s > y) {
            mark.surface = Material::Water;
            at.y = water;
        } else {
            let r = Fx::ratio(1, 3);
            let slope =
                |d| (1.5 * metres(ground(at.add(d)).sub(ground(at.sub(d))))).clamp(-0.7, 0.7);
            mark.grade = [
                slope(V3::new(r, Fx::ZERO, Fx::ZERO)),
                slope(V3::new(Fx::ZERO, Fx::ZERO, r)),
            ];
        }
        mark.at = at.add(origin);
        self.add(mark);
    }

    fn feet(&mut self, w: &World, l: &Live, damage: i32, braking: bool, tag: Trace) {
        let mut before = [BLANK; MAX_PARTS];
        let mut now = [BLANK; MAX_PARTS];
        let origin = w.map_origin();
        let old = Live {
            act_a: l.act_a - 1,
            ..*l
        };
        let n = world::boxes(&old, w.frame as i32 - 1, origin, &mut before);
        let count = world::boxes(l, w.frame as i32, origin, &mut now);
        let clear = |b: &PartBox| {
            let ext = b.axes[0]
                .y
                .abs()
                .mul(b.half.x)
                .add(b.axes[1].y.abs().mul(b.half.y))
                .add(b.axes[2].y.abs().mul(b.half.z));
            metres(b.centre.y.sub(ext).sub(l.pos().y))
        };
        for (i, (was, foot)) in before[..n].iter().zip(&now[..count]).enumerate() {
            if !foot.name.ends_with(".foot") || foot.name != was.name {
                continue;
            }
            // The last part of the swing is short. Don't keep kicking up
            // dust for every frame the same foot is carrying the body.
            let skid = braking
                && tag.kind == MoveKind::Charge
                && foot.name.starts_with("fore.")
                && foot.centre.sub(was.centre).flat_len() > Fx::ratio(1, 6);
            let touchdown = clear(was) > 0.045 && clear(was) - clear(foot) > 0.01;
            if clear(foot) > 0.045 || !(touchdown || skid) {
                continue;
            }
            let radius = metres(foot.half.x.max(foot.half.y)).clamp(0.08, 0.85);
            let mass = metres(world::genome_of(l.kind as usize).sliders.mass);
            // One tick of travel in the shared strike pose. A slow rake
            // throws a little dirt; a fast braking slide turns the turf.
            let speed = metres(foot.centre.sub(was.centre).len()) * sim::TICK_HZ as f32;
            let impulse = (speed / 11.).sqrt().clamp(0.35, 1.5);
            let force =
                ((radius * damage as f32 / 115. * (0.5 + mass)).sqrt() * impulse).clamp(0.2, 1.25);
            self.plant(
                &w.terrain(),
                origin,
                foot.centre,
                Trace {
                    radius,
                    force,
                    seed: tag.seed.wrapping_add(12345 * i as u32),
                    to: heading(l),
                    ..tag
                },
            );
        }
    }
}

fn metres(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn heading(l: &Live) -> V3 {
    let face = l.facing().add(Fx::from_raw(i32::from(l.act_b)));
    V3::new(
        sim::fixed::cos_turns(face),
        Fx::ZERO,
        sim::fixed::sin_turns(face),
    )
}
