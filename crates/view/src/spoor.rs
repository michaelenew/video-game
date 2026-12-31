//! A generated animal's contact with the world, sampled on **simulation**
//! ticks. The game can draw several ticks late without losing a one-frame
//! slam. No changes to terrain collision, timing, the replay or the actor.
//! The age of a mark is in ticks, never time spent drawing a frame.

use sim::arena::{ArenaId, Material, Terrain};
use sim::beast::MAX_PARTS;
use sim::breed::build::{MoveKind, MoveSpec};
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
    /// A forefoot pulling back into the bank before a rush. Spray fans outward.
    Rake,
    /// A physical shock along the floor. Only the pressure wave's own
    /// radius, never the attack's reach or the size of the warning.
    Break,
    /// A single segment of a thrown strike, clipped by walls and water
    /// by the same calculation used to hit a hunter.
    Flight,
    /// A bead gathering at the open jaw. Only present during the windup.
    Saliva,
    /// The point on a hunter at which the live fluid reached them.
    Spatter,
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
    /// Flight end for a shot. Outward spray axis for a rake. Forward for other impacts.
    pub to: V3,
    pub radius: f32,
    pub force: f32,
    pub surface: Material,
    /// Metres swept by a planted, braking claw along `to`.
    pub skid: f32,
    /// Rise per metre on either side of the impact along map x,z. A
    /// fracture can run uphill on one side and along the flat on the other.
    grade: [[f32; 2]; 2],
    /// Keep consecutive segments of one spit together across a map seam.
    source: u8,
    /// Start of the first interval only. A lost trail is not a new shot.
    pub leaves_mouth: bool,
    struck: u8,
}

impl Trace {
    pub fn rise(&self, x: f32, z: f32) -> f32 {
        x * self.grade[0][usize::from(x > 0.)] + z * self.grade[1][usize::from(z > 0.)]
    }

    /// Torn ground reaches the live edge immediately. Only loose debris
    /// lingers. Never draw a later outward pulse suggesting a second hit.
    pub fn heave(&self, age: f32) -> f32 {
        if self.sign != Sign::Break {
            return 0.;
        }
        let h = sim::breed::strike::SHOCK_HEIGHT.to_f32_for_render();
        let peak = h * (0.66 + 0.32 * self.force).min(1.);
        let settle = ((age - 2.) / (8. + 5. * self.force)).clamp(0., 1.);
        peak * (1. - settle * settle)
    }

    pub fn duration(&self) -> u32 {
        match (self.sign, self.surface) {
            // Keep the thin strand back to the mouth through the first
            // recoil, even if the game draws only every third tick.
            (Sign::Flight, _) if self.kind == MoveKind::Spit => 13,
            (Sign::Flight, _) => 4,
            (Sign::Saliva, _) => 1,
            (Sign::Spatter, _) => 9,
            (Sign::Bristle, _) => 1,
            (_, Material::Water) => 25,
            (Sign::Step | Sign::Rake, _) => 66,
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
                skid: 0.,
                grade: [[0.; 2]; 2],
                source: l.kind,
                leaves_mouth: false,
                struck: l.struck,
            };
            if m.kind == Spit && f < m.startup {
                let mut parts = [BLANK; MAX_PARTS];
                let count = world::boxes(l, w.frame as i32, origin, &mut parts);
                // Follow the opening jaw during the head toss. Short or
                // beaked faces may have only a head to hold the drop.
                let face = &parts[..count];
                if let Some(jaw) = face
                    .iter()
                    .find(|p| p.name == "jaw")
                    .or_else(|| face.iter().find(|p| p.name == "head"))
                {
                    let tip = jaw.centre.add(jaw.axes[0].scale(jaw.half.x));
                    // Even the smallest jaw needs a visible intake in grass.
                    // Hold the full bead for the last third of the warning.
                    let force = f as f32 / m.startup as f32;
                    let full = (metres(jaw.half.x) * 1.5).clamp(0.21, 0.34);
                    self.add(Trace {
                        sign: Sign::Saliva,
                        at: tip.add(origin),
                        radius: full * (0.6 + 0.4 * (force * 1.5).min(1.)),
                        force,
                        ..tag
                    });
                }
            }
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
                    let mut shot = Trace {
                        sign: Sign::Flight,
                        at: first.at.add(origin),
                        to: hit.spheres[hit.count - 1].at.add(origin),
                        radius: metres(first.radius),
                        leaves_mouth: m.kind == Spit && f == m.startup,
                        ..tag
                    };
                    if m.kind == Spit {
                        // As the jaw snaps down, each tick's flight
                        // starts a little away from the previous tip.
                        // Join only overlapping droplets of the same shot.
                        let previous = self.marks.iter().rev().find(|e| {
                            e.source == l.kind
                                && e.kind == Spit
                                && e.sign == Sign::Flight
                                && e.tick + 1 == w.frame
                                && f > m.startup
                        });
                        let struck = previous.map_or(0, |e| e.struck);
                        if let Some(tip) = previous
                            && sim::math::wide_len(tip.to.sub(shot.at)) < first.radius
                        {
                            shot.at = tip.to;
                        }
                        self.spatter(w, &hit, l.struck & !struck, shot);
                    }
                    self.add(shot);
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
                        l,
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
                self.feet(w, l, &m, tag);
            }
        }
    }

    // Show contact on the near edge of the player's column. A glancing
    // hit can land well before the shot passes the column's centre.
    fn spatter(&mut self, w: &World, hit: &sim::breed::strike::Hit, fresh: u8, shot: Trace) {
        let wide = sim::tuning::body_radius();
        for (i, player) in w.players.iter().enumerate() {
            if fresh & (1 << i) == 0 {
                continue;
            }
            let feet = player.pos;
            let tall = player.hurt_height();
            if let Some(s) = hit.iter().find(|s| world::reaches(s, feet, tall, wide)) {
                let offset = V3::new(s.at.x.sub(feet.x), Fx::ZERO, s.at.z.sub(feet.z));
                let shoulder = feet.add(offset.normalized().scale(wide.min(offset.flat_len())));
                self.add(Trace {
                    sign: Sign::Spatter,
                    leaves_mouth: false,
                    at: V3::new(
                        shoulder.x,
                        s.at.y.clamp(feet.y, feet.y.add(tall)),
                        shoulder.z,
                    )
                    .add(w.map_origin()),
                    to: shot.to.sub(shot.at).normalized(),
                    ..shot
                });
            }
        }
    }

    fn plant(&mut self, floor: &Terrain, origin: V3, l: &Live, mut at: V3, mut mark: Trace) {
        let ground = |p: V3| floor.floor_below(p.add(V3::Y));
        let y = ground(at);
        // A wave's centre has the animal's support height, even when
        // the forefoot lands downhill. Follow the bank from the body
        // only for a genuine ground wave. Never extend a gait or a fall.
        let gap = metres(y.sub(at.y)).abs();
        if gap > 0.8
            && (mark.sign != Sign::Break
                || l.surface & 3 != 0
                || gap > mark.radius
                || !continuous_bank(world::stands(l), at, ground))
        {
            return;
        }
        at.y = y;
        mark.surface = floor.material_under(at);
        if let Some(water) = floor.water_surface_at(at).filter(|s| *s > y) {
            mark.surface = Material::Water;
            at.y = water;
        } else {
            let radius = mark.radius.max(mark.skid).max(1. / 3.);
            let r = Fx::from_raw((radius * 65536.) as i32);
            let limit = metres(sim::tuning::terrain_steepest());
            let slope = |d| {
                let rise = |p| (metres(ground(p).sub(y)) / radius).clamp(-limit, limit);
                [-rise(at.sub(d)), rise(at.add(d))]
            };
            mark.grade = [
                slope(V3::new(r, Fx::ZERO, Fx::ZERO)),
                slope(V3::new(Fx::ZERO, Fx::ZERO, r)),
            ];
        }
        mark.at = at.add(origin);
        self.add(mark);
    }

    fn feet(&mut self, w: &World, l: &Live, m: &MoveSpec, tag: Trace) {
        let tick = i32::from(l.act_a);
        let braking = tick == m.startup + m.active - 1;
        let loading = m.kind == MoveKind::Rush && tick < m.startup;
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
            let delta = foot.centre.sub(was.centre);
            let skid = braking
                && tag.kind == MoveKind::Charge
                && foot.name.starts_with("fore.")
                && delta.flat_len() > Fx::ratio(1, 6);
            let touchdown = clear(was) > 0.045 && clear(was) - clear(foot) > 0.01;
            if clear(foot) > 0.045 || !(touchdown || skid) {
                continue;
            }
            let radius = metres(foot.half.x.max(foot.half.y)).clamp(0.08, 0.85);
            let mass = metres(world::genome_of(l.kind as usize).sliders.mass);
            // One tick of travel in the shared strike pose. A slow rake
            // throws a little dirt; a fast braking slide turns the turf.
            let speed = metres(delta.len()) * sim::TICK_HZ as f32;
            let impulse = (speed / 11.).sqrt().clamp(0.35, 1.5);
            let force = ((radius * m.damage as f32 / 115. * (0.5 + mass)).sqrt() * impulse)
                .clamp(0.2, 1.25);
            // On the way into a rush the front claws dig in on opposite
            // sides. A narrow spray straight behind the foot disappears
            // behind the animal when the hunter is in its path.
            let rake = loading && foot.name.starts_with("fore.");
            let face = heading(l);
            let to = if rake {
                let side = V3::new(face.z.neg(), Fx::ZERO, face.x);
                let out = if side.dot(foot.centre.sub(world::stands(l))) < Fx::ZERO {
                    side.scale(Fx::ONE.neg())
                } else {
                    side
                };
                out.sub(face.scale(Fx::ratio(1, 3))).normalized()
            } else if skid {
                V3::new(delta.x, Fx::ZERO, delta.z).normalized()
            } else {
                face
            };
            self.plant(
                &w.terrain(),
                origin,
                l,
                foot.centre,
                Trace {
                    radius,
                    sign: if rake { Sign::Rake } else { Sign::Step },
                    force: if rake { (force * 2.7).min(1.2) } else { force },
                    seed: tag.seed.wrapping_add(12345 * i as u32),
                    skid: if skid { metres(delta.flat_len()) } else { 0. },
                    to,
                    ..tag
                },
            );
        }
    }
}

/// A projected wave must start on supported ground and meet a slope,
/// not a shelf edge with a second floor underneath it.
fn continuous_bank(root: V3, at: V3, ground: impl Fn(V3) -> Fx) -> bool {
    let step = at.sub(root).scale(Fx::ratio(1, 4));
    let limit = step
        .flat_len()
        .mul(sim::tuning::terrain_steepest())
        .add(Fx::ratio(1, 10));
    let mut y = ground(root);
    if y.sub(root.y).abs() > sim::tuning::step_over() {
        return false;
    }
    for i in 1..=4 {
        let next = ground(root.add(step.scale(Fx::from_int(i))));
        if next.sub(y).abs() > limit {
            return false;
        }
        y = next;
    }
    true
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

/// Samples of the two edges of the first hunt's charge and the soil
/// between. The length shrinks from the animal's end as it runs. Never
/// extrapolate from the takeoff position or paint a flat sheet over a hill.
pub fn lane_rows(
    line: sim::breed::stone::Line,
    floor: &Terrain,
) -> impl Iterator<Item = (f32, [V3; 5])> + '_ {
    let side = V3::new(line.dir.z.neg(), Fx::ZERO, line.dir.x);
    // Half-metre sections and rounded tips. Widths are shares of the
    // actual lane, with a narrow strip inside each edge to carry the cue.
    let steps = line.length.mul(Fx::from_int(2)).to_int().clamp(1, 72);
    (-4..=steps + 4).map(move |i| {
        let fraction = Fx::ratio(i.clamp(0, steps), steps);
        let tip = Fx::ratio(i - i.clamp(0, steps), 4);
        let width = line.half.mul(Fx::ONE.sub(tip.mul(tip)).sqrt());
        let distance = line.length.mul(fraction).add(tip.mul(line.half));
        let row = line.from.add(line.dir.scale(distance));
        let points = [-10, -9, 0, 9, 10].map(|s| {
            let mut p = row.add(side.scale(width.mul(Fx::ratio(s, 10))));
            p.y = floor.floor_below(p);
            p
        });
        (fraction.to_f32_for_render(), points)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wave_can_run_down_a_bank_but_not_off_a_ledge() {
        // A downhill stamp in Harrowgate. The contact is 1.2 metres
        // below the body. An abrupt drop has the very same endpoints.
        let root = V3::Y.scale(Fx::ratio(6, 5));
        let impact = root.add(V3::new(Fx::ZERO, Fx::ZERO, Fx::ratio(8, 5)));
        let bank = |p: V3| root.y.sub(p.z.mul(Fx::ratio(3, 4)));
        assert!(continuous_bank(root, impact, bank));
        assert!(!continuous_bank(root, impact, |p| {
            if p.z < Fx::ONE { root.y } else { Fx::ZERO }
        }));
        assert!(!continuous_bank(root.add(V3::Y), impact, bank));
    }

    #[test]
    fn charge_edges_follow_the_turf_and_finish_at_the_announced_tip() {
        let floor = World::versus_in([sim::Class::Champion], ArenaId::YARD).terrain();
        let line = sim::breed::stone::Line {
            from: V3::ZERO,
            dir: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            length: Fx::from_int(16),
            half: Fx::ratio(5, 4),
        };
        let rows: Vec<_> = lane_rows(line, &floor).collect();
        assert_eq!(rows[4].1[0].z, line.half.neg());
        assert_eq!(rows[4].1[4].z, line.half);
        let end = rows.last().unwrap().1;
        assert_eq!(end[0], end[4]);
        assert_eq!(end[2].x, line.length.add(line.half));
        for (_, row) in rows {
            for p in row {
                assert_eq!(p.y, floor.floor_below(p));
            }
        }
    }
}
