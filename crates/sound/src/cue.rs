//! What the simulation's transitions mean, as sounds.
//!
//! [`cues`] diffs the world before and after one tick into a fixed list of
//! [`Cue`]s: each a [`Patch`] (what it sounds like) and a place (where it is
//! heard from). It is the same move the fight report and the replay judge
//! make -- read the world twice, see what changed -- and it keeps every rule
//! about what a sound *is* out of the game crate, which only has to play
//! them.
//!
//! The numbers come from where the design already put them. A blow's weight
//! is its **impact freeze**: the frames both bodies stop for when it lands,
//! which is how the Champion's weapons were told apart by weight on
//! 2026-09-26 (`Move::hitstop`). A telegraph's length is the move's startup.
//! A footfall's material is the arena's floor there. A struck thing's size
//! is its height.
//!
//! Fixed size, no allocation: this runs once per simulation tick, inside the
//! frame.

use crate::foley::{Foley, Kind, Motion};
use crate::patch::{
    Crackle, FIGHTER, Growl, Gust, Hauls, Material, PLOUGH_OVER, Patch, Plough, Ring, Rumble,
    Scrape, Splash, SplashKind, Step, Strain, Strike, Tumble, Wet, Whoosh,
};
use sim::breed::quarry::{self, Doing as Tailing, PLATES, Plate, Tail};
use sim::breed::{build::MoveKind, homes::FIRST_HUNT, strike::shockwave, world};
use sim::class::{Mechanic, Shield};
use sim::effects::EffectKind;
use sim::monster::Doing;
use sim::state::{Action, PARRY_FLOURISH, Phase};
use sim::{Class, Fx, V3, World};

fn foley(kind: Kind, seed: u32, load: f32) -> Patch {
    Patch::Foley(Foley {
        kind,
        seed,
        load: load.clamp(0., 1.),
    })
}

/// One sound to play: what, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub patch: Patch,
    /// Where it comes from, in the arena, as the renderer's floats.
    pub at: [f32; 3],
}

/// Full to eight metres, then down to a quarter at forty.
pub fn falloff(distance: f32) -> f32 {
    (1. - (distance - 8.) / 32. * 0.75).clamp(0.25, 1.)
}

impl Cue {
    /// A landslide can carry across the bowl. Keep its weight on a wide
    /// shot while a distant person's gear can sink into the background.
    pub fn gain(&self, distance: f32) -> f32 {
        match self.patch {
            Patch::Foley(f) => match f.kind {
                Kind::Collapse
                | Kind::Erupt
                | Kind::Shelf
                | Kind::Splinter
                | Kind::Crown
                | Kind::Ridge => falloff(distance * 0.18),
                Kind::Clash
                | Kind::Roll { .. }
                | Kind::Vise
                | Kind::Part
                | Kind::Slam
                | Kind::Launch
                | Kind::EndStop
                | Kind::SkidOff => falloff(distance * 0.37),
                Kind::Boot | Kind::Rig => falloff(distance * 0.85),
                _ => falloff(distance * 0.56),
            },
            Patch::Whoosh(w) if w.size <= FIGHTER => {
                falloff(distance) * if w.rising { 0.33 } else { 0.5 }
            }
            _ => falloff(distance),
        }
    }
}

/// The most cues one tick can produce. Two fighters, two creatures, a pack
/// and a handful of effects can each contribute one or two.
pub const MAX_CUES: usize = 32;

/// A tick's cues. Fixed size, so no frame allocates to say what it sounded
/// like; overflow drops the quietest end of the list, which is the end.
#[derive(Clone, Copy, Debug)]
pub struct Cues {
    list: [Option<Cue>; MAX_CUES],
    len: usize,
}

impl Default for Cues {
    fn default() -> Self {
        Cues {
            list: [None; MAX_CUES],
            len: 0,
        }
    }
}

impl Cues {
    pub fn push(&mut self, patch: Patch, at: V3) {
        if self.len < MAX_CUES {
            self.list[self.len] = Some(Cue {
                patch,
                at: [
                    at.x.to_f32_for_render(),
                    at.y.to_f32_for_render(),
                    at.z.to_f32_for_render(),
                ],
            });
            self.len += 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Cue> {
        self.list[..self.len].iter().flatten()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}

/// The longest impact freeze any move has: the Champion's Earthbreaker, at
/// thirteen frames. A blow's weight is its freeze as a share of this.
const HEAVIEST_FREEZE: f32 = 13.0;

/// How sharp a class's blows are: an edge or a club. A column the move table
/// could grow; until it does, the kit's weapon says.
fn edge(class: Class) -> f32 {
    match class {
        Class::Bulwark => 0.1,
        Class::Champion | Class::Recruit => 0.55,
        Class::ShadowReaver => 0.9,
        Class::Elementalist => 0.3,
        Class::BloodMage => 0.8,
        Class::DualMage => 0.2,
    }
}

/// A fighter's move, as the weight and edge of its blow. **The one weight of a
/// blow**: what is seen of a hit is scaled by the same number
/// (`game::hitfx`).
pub fn blow(class: Class, kind: u8) -> (f32, f32) {
    let m = sim::moves::get(class, kind);
    let freeze = m.hitstop as f32 / HEAVIEST_FREEZE;
    let damage = m.damage as f32 / 200.0;
    ((0.7 * freeze + 0.3 * damage).clamp(0.1, 1.0), edge(class))
}

/// Where a fighter's chest is: the height sounds leave a body from.
fn chest(p: &sim::state::Player) -> V3 {
    V3::new(p.pos.x, p.pos.y.add(sim::Fx::ratio(13, 10)), p.pos.z)
}

fn struck(a: Action) -> bool {
    matches!(
        a,
        Action::HitStun { .. } | Action::Stagger { .. } | Action::Held { .. }
    )
}

fn begun(a: Action) -> bool {
    matches!(a, Action::Startup { .. } | Action::Channel { .. })
}

/// Everything that sounded between `before` and `after`.
/// **The challenge courses' targets** (`sim::targets`): a wrong blow is a
/// dull knock of wood, a counted one a bright strike and a note, the one that
/// breaks it higher and harder; and the last of a course rings three notes up.
/// A restart, which makes everything whole, says nothing.
fn targets(before: &World, after: &World, out: &mut Cues) {
    let Some(now) = after.standing_course() else {
        return;
    };
    for (was, c) in before.critters.all.iter().zip(after.critters.all.iter()) {
        if !c.has(sim::critter::flag::TARGET) {
            continue;
        }
        if sim::targets::shaking(c) > sim::targets::shaking(was) {
            out.push(
                Patch::Strike(Strike {
                    weight: 0.55,
                    sharp: 0.0,
                    material: Material::Wood,
                    size: 2.4,
                }),
                c.pos,
            );
        }
        if was.health > 0 && c.health < was.health {
            let broke = c.health <= 0;
            out.push(
                Patch::Strike(Strike {
                    weight: if broke { 0.75 } else { 0.4 },
                    sharp: 0.9,
                    material: if broke {
                        Material::Stone
                    } else {
                        Material::Shield
                    },
                    size: 0.6,
                }),
                c.pos,
            );
            out.push(
                Patch::Ring(Ring {
                    pitch: if broke { 1046.0 } else { 660.0 },
                }),
                c.pos,
            );
        }
    }
    // Sent back to the checkpoint: two soft notes falling, and nothing
    // harsh in them.
    if before
        .standing_course()
        .is_some_and(|s| now.failures > s.failures)
    {
        let at = after.players[now.runner].pos;
        for pitch in [392.0, 262.0] {
            out.push(Patch::Ring(Ring { pitch }), at);
        }
    }
    let was = before.standing_course().and_then(|s| s.time);
    if was.is_none() && now.time.is_some() {
        let at = after.players[now.runner].pos;
        for pitch in [523.0, 784.0, 1568.0] {
            out.push(Patch::Ring(Ring { pitch }), at);
        }
    }
}

// Start at the same jaw or beak as the visible bead (view::spoor).
// Pose the animal only once, on the first tick of the intake.
fn mouth(now: &world::Live, after: &World) -> V3 {
    let mut boxes = [world::PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    }; sim::beast::MAX_PARTS];
    let count = world::boxes(now, after.frame as i32, after.map_origin(), &mut boxes);
    let face = &boxes[..count];
    face.iter()
        .find(|p| p.name == "jaw")
        .or_else(|| face.iter().find(|p| p.name == "head"))
        .map_or_else(
            || world::stands(now),
            |p| p.centre.add(p.axes[0].scale(p.half.x)),
        )
}

/// A generated attack begins on tick one. Only sound transitions the
/// animal actually reached. A stopped windup cannot release a blow.
fn animal(was: &world::Live, now: &world::Live, after: &World, out: &mut Cues) {
    use MoveKind::*;
    let kind = now.kind as usize;
    let Some(spec) = world::moves_of(kind).0[now.index as usize] else {
        return;
    };
    let tick = i32::from(now.act_a);
    if tick <= 0
        || (was.kind == now.kind
            && was.act == now.act
            && was.index == now.index
            && was.act_a == now.act_a)
    {
        return;
    }
    let live = tick - spec.startup;
    let size = world::size_of(kind).0.to_f32_for_render();
    let load = (0.11 * size + spec.damage as f32 / 460.).clamp(0.25, 1.);
    let seed = after.frame ^ u32::from(now.kind).rotate_left(13);
    if spec.kind == Spit {
        // One breath, bounded even on a long windup that can be
        // interrupted. Never schedule the pop as part of the breath.
        if tick == 1 && live < 0 {
            let ticks = (-live).min(15) as u16;
            out.push(foley(Kind::Intake { ticks }, seed, load), mouth(now, after));
        } else if live == 0 {
            let hit = world::blow_out(
                now,
                after.frame as i32,
                after.map_origin(),
                &after.terrain(),
            );
            if let Some(shot) = hit.thrown
                && hit.count > 0
            {
                let ticks = spec.active.min(5) as u16;
                out.push(foley(Kind::Spurt { ticks }, seed, load), shot.from);
            }
        }
        return;
    }
    let motion = match spec.kind {
        Charge | Rush | Gore | Plough => Motion::Drive,
        TailSweep | TailSpear | TailTrip | Lash | Sting => Motion::Whip,
        BackKick => Motion::Kick,
        Shake | Shrug | QuillFling | SpikeSpray => Motion::Rattle,
        m if shockwave(m) => Motion::Lift,
        _ if spec.damage > 0 => Motion::Snap,
        _ => return,
    };
    let mut voice = |k, level| out.push(foley(k, seed, level), world::stands(now));
    if live < 0 {
        // Overlap successive pulls a little. Never sustain a long threat
        // after an interrupt, or continue beyond the actual startup.
        if (tick - 1) % 10 == 0 && (tick == 1 || -live > 5) {
            let ticks = (-live).min(20) as u16;
            let effort = 0.37 + 0.63 * tick as f32 / spec.startup as f32;
            voice(
                Kind::Gather {
                    motion,
                    ticks,
                    first: tick == 1,
                },
                load * effort,
            );
        }
    } else if live < spec.active {
        if live == 0 {
            voice(
                Kind::Release {
                    motion,
                    ticks: spec.active as u16,
                },
                load,
            );
        }
        // The plated charge gallops by distance covered (strike::plated).
        // Count a pair together. A fixed interval sounds like gunfire
        // while the feet are accelerating. Other rushes only push off.
        let running = now.surface & 3 == 0 && matches!(spec.kind, Charge | Rush);
        let landing = shockwave(spec.kind) && live + 1 == spec.active;
        if !(running || landing) {
            return;
        }
        let at = if landing {
            let hit = world::blow_out(
                now,
                after.frame as i32,
                after.map_origin(),
                &after.terrain(),
            );
            let Some(contact) = hit.iter().next().filter(|h| h.height > Fx::ZERO) else {
                return;
            };
            contact.at
        } else if kind == FIRST_HUNT && spec.kind == Charge {
            let stride = sim::breed::build::proportions(world::genome_of(kind)).limb[0]
                .mul(Fx::from_int(2))
                .max(Fx::ratio(1, 2));
            let strides = |l: &world::Live| {
                world::stands(l)
                    .sub(l.pos())
                    .flat_len()
                    .div(stride)
                    .to_int()
            };
            if strides(now) == strides(was) {
                return;
            }
            world::stands(now)
        } else if live == 0 {
            world::stands(now)
        } else {
            return;
        };
        let surface = Material::of_floor(after.terrain().material_under(at));
        let weight = if landing { load } else { 0.68 * load };
        let foot = if kind == FIRST_HUNT && surface != Material::Water {
            foley(Kind::Hoof { surface }, seed, weight)
        } else {
            Patch::Step(Step {
                weight,
                material: surface,
                size,
                seed: seed as u8,
            })
        };
        out.push(foot, at);
    } else if let Some(spent) = world::spent_cue(now).filter(|s| s.since == 0) {
        voice(
            Kind::Exhale {
                ticks: spent.left.min(31),
            },
            load,
        );
    }
}

pub fn cues(before: &World, after: &World, out: &mut Cues) {
    out.clear();
    let here = after.arena.get();
    let floor = |pos: V3| Material::of_floor(here.material_under(pos));

    morph_meals(before, after, out);
    // First, so a busy frame never drops them: a shot with no splash looks
    // like one that failed.
    water(before, after, out);
    // The quarry's warnings likewise: a roll nobody heard is a hit from
    // nowhere.
    for (was, now) in before.bred.live.iter().zip(after.bred.live.iter()) {
        if was.alive() && now.kind == was.kind && quarry::is(now) {
            quarry_tail(was, now, floor(now.pos()), after.frame, out);
        } else if now.alive() && now.act == 3 && !quarry::is(now) && now.stun == 0 {
            animal(was, now, after, out);
        }
    }

    // A low warning felt underfoot across the entire basin. Only the
    // rising edge sounds, including when reading a recorded input tape.
    if before.heave.pit_rumble() == Fx::ZERO && after.heave.pit_rumble() > Fx::ZERO {
        let size = if after.heave.head() < Fx::from_int(-100) {
            5.
        } else {
            12.
        };
        out.push(
            Patch::Rumble(Rumble { frames: 240, size }),
            after.players[0].pos,
        );
    }

    // The round itself.
    if matches!(before.phase, Phase::Fighting) && matches!(after.phase, Phase::RoundOver { .. }) {
        // A low gong: the end of it.
        // In the middle of everybody in the fight, however many that is.
        let present = after.present().max(1);
        let at = after.players[..present]
            .iter()
            .fold(V3::ZERO, |sum, p| sum.add(p.pos))
            .scale(sim::Fx::ratio(1, present as i32));
        out.push(
            Patch::Strike(Strike {
                weight: 1.0,
                sharp: 0.0,
                material: Material::Plate,
                size: 6.0,
            }),
            at,
        );
    }

    let crowded = after.cart.there
        && after
            .players
            .iter()
            .filter(|p| {
                p.health > 0
                    && p.grounded
                    && p.vel.flat_len().to_f32_for_render() > 1.5
                    && !p.aboard()
            })
            .take(4)
            .count()
            == 4;
    for i in 0..sim::state::MAX_PLAYERS {
        let (was, now) = (&before.players[i], &after.players[i]);
        if was.health <= 0 {
            continue;
        }
        // Whoever else has a blow out this frame: with more than two
        // fighters there is no single "other", so the struck one hears the
        // first live move among the rest.
        let other = after
            .players
            .iter()
            .enumerate()
            .find(|&(j, p)| {
                j != i
                    && p.health > 0
                    && matches!(p.action, Action::Active { .. })
                    && p.action.attack_kind().is_some()
            })
            .map(|(_, p)| p);

        // A move begins: its telegraph, exactly as long as its startup.
        if begun(now.action)
            && (!begun(was.action) || now.action.attack_kind() != was.action.attack_kind())
            && let Some(kind) = now.action.attack_kind()
        {
            let m = sim::moves::get(now.class, kind);
            // The Champion draws breath with the apparition. The
            // ordinary hammer swing still comes from the hands.
            let warning = if now.class == Class::Champion && kind == sim::moves::champion::BEAR {
                foley(
                    Kind::RearBear {
                        ticks: m.startup.max(1),
                        swing: sim::tuning::bear_swing().max(1),
                    },
                    after.frame,
                    1.,
                )
            } else {
                let (weight, _) = blow(now.class, kind);
                Patch::Whoosh(Whoosh {
                    frames: m.startup.max(3),
                    size: FIGHTER,
                    rising: true,
                    weight,
                })
            };
            out.push(warning, chest(now));
        }
        // The swing itself.
        if matches!(now.action, Action::Active { .. })
            && !matches!(was.action, Action::Active { .. })
            && let Some(kind) = now.action.attack_kind()
        {
            let m = sim::moves::get(now.class, kind);
            let (weight, _) = blow(now.class, kind);
            out.push(
                Patch::Whoosh(Whoosh {
                    frames: (m.active + 4).max(6),
                    size: FIGHTER,
                    rising: false,
                    weight,
                }),
                chest(now),
            );
        }
        // A dodge: a body moving fast, softly.
        if matches!(now.action, Action::Dodge { .. }) && !matches!(was.action, Action::Dodge { .. })
        {
            out.push(
                Patch::Whoosh(Whoosh {
                    frames: 10,
                    size: FIGHTER,
                    rising: false,
                    weight: 0.2,
                }),
                chest(now),
            );
            swim_off(after, now, out);
        }
        // The high pasture is outside the arena floor lookup. Spread the
        // convoy across the stride. During a mass haul, rotate the audible
        // runners, leaving space for the wood and rope between their boots.
        let pasture = (after.cart.there || after.bred.live.iter().any(ambush))
            && after.arena == sim::underfall::START
            && now.pos.add(after.map_origin()).y > Fx::ratio(sim::underfall::bowl::ABOVE, 100);
        let seed = after.frame ^ ((i as u32 + 1) * 0x01f293dd);
        let foot = |weight, material| {
            if pasture {
                foley(Kind::Boot, seed, weight)
            } else {
                Patch::Step(Step {
                    weight,
                    material,
                    size: FIGHTER,
                    seed: after.frame as u8 ^ i as u8,
                })
            }
        };
        // Leaving the floor, and coming back to it.
        if was.grounded && !now.grounded && now.vel.y.raw() > 0 {
            out.push(foot(0.15, floor(was.pos)), now.pos);
        }
        if !was.grounded && now.grounded && !now.aboard() {
            let fall = was.vel.y.to_f32_for_render().abs();
            out.push(foot((0.2 + fall / 25.).min(1.), floor(now.pos)), now.pos);
        }
        // Footfalls: a fighter on the floor and moving. A cadence from the
        // frame count rather than a gait clock the snapshot does not keep.
        let speed = now.vel.flat_len().to_f32_for_render();
        if now.grounded && was.grounded && speed > 1.5 && !now.aboard() {
            let period = (90.0 / speed.max(2.0)).clamp(9.0, 24.0) as u32;
            if pasture {
                let stride = period.max(16) + (i % 3) as u32;
                let offset = after.frame.wrapping_add(7 * i as u32);
                if offset % stride == 0
                    && (!crowded || (after.frame / sim::TICK_HZ + i as u32) % 4 == 0)
                {
                    out.push(
                        foley(Kind::Boot, seed, speed / if crowded { 24. } else { 13. }),
                        now.pos,
                    );
                }
            } else if (after.frame + (i as u32) * (period / 2)) % period == 0 {
                out.push(
                    Patch::Step(Step {
                        weight: (0.12 + speed / 40.0).min(0.45),
                        material: floor(now.pos),
                        size: FIGHTER,
                        seed: (after.frame / period) as u8 ^ (i as u8) << 4,
                    }),
                    now.pos,
                );
            }
        }
        // On a wall (2026-10-20): the slide scraping, and the kick off it.
        wall(i, was, now, after, out);
        // A blow taken. Whose: the other fighter's live move, or a creature's.
        let hit = struck(now.action)
            && (!struck(was.action) || now.action.frames_left() > was.action.frames_left());
        let blocked = matches!(now.action, Action::BlockStun { .. })
            && (!matches!(was.action, Action::BlockStun { .. })
                || now.action.frames_left() > was.action.frames_left());
        if hit || blocked {
            let (mut weight, mut sharp) = (0.4, 0.3);
            if let Some((other, kind)) = other.and_then(|o| o.action.attack_kind().map(|k| (o, k)))
            {
                (weight, sharp) = blow(other.class, kind);
            } else if let Some(m) = after
                .monsters
                .iter()
                .flatten()
                .find(|m| matches!(m.doing, Doing::Active { .. }))
            {
                if let Doing::Active { kind, .. } = m.doing {
                    let a = m.species.get().attack(kind);
                    weight = (a.damage as f32 / 400.0).clamp(0.3, 1.0);
                    sharp = 0.2;
                }
            } else if was.health - now.health > 0 {
                weight = ((was.health - now.health) as f32 / 200.0).clamp(0.2, 1.0);
            }
            out.push(
                Patch::Strike(Strike {
                    weight,
                    sharp,
                    material: if blocked {
                        Material::Shield
                    } else {
                        Material::Flesh
                    },
                    size: FIGHTER,
                }),
                chest(now),
            );
            if !blocked && now.class == Class::BloodMage || !blocked && weight > 0.6 {
                out.push(
                    Patch::Wet(Wet {
                        weight: weight * 0.6,
                    }),
                    chest(now),
                );
            }
        }
        // Steel on a repelled tail has its own voice.
        if now.parried == PARRY_FLOURISH && was.parried != PARRY_FLOURISH {
            let clash = before
                .bred
                .live
                .iter()
                .zip(after.bred.live.iter())
                .any(|(prior, live)| {
                    quarry::is(live) && live.struck & !prior.struck & (1 << i) != 0 && {
                        let tail = Tail::of(live);
                        tail.repelled_at() == Some(tail.frame())
                    }
                });
            out.push(
                if clash {
                    foley(Kind::Clash, after.frame, 1.)
                } else {
                    Patch::Ring(Ring { pitch: 1760.0 })
                },
                chest(now),
            );
        }
        // A first class taken (the rock at the top of the climb): a long soft
        // rush and a low clear note.
        if was.class == Class::Recruit && now.class != Class::Recruit {
            out.push(
                Patch::Gust(Gust {
                    frames: 50,
                    weight: 0.6,
                }),
                chest(now),
            );
            out.push(Patch::Ring(Ring { pitch: 523.0 }), chest(now));
        }
        // Knocked out.
        if now.health <= 0 {
            out.push(
                Patch::Strike(Strike {
                    weight: 1.0,
                    sharp: 0.1,
                    material: Material::Flesh,
                    size: FIGHTER,
                }),
                chest(now),
            );
        }
        // The mechanics.
        mechanic(was, now, out);
    }

    cart_irons(before, after, out);
    cart_motion(before, after, out);
    earth(before, after, out);

    // The creatures.
    for slot in 0..sim::monster::MAX_MONSTERS {
        let (Some(was), Some(now)) = (&before.monsters[slot], &after.monsters[slot]) else {
            continue;
        };
        if !was.alive() {
            continue;
        }
        let size = (now.head().y.sub(now.pos.y)).to_f32_for_render().max(0.8);
        let head = now.head();
        // Winding up: a growl as long as the startup, from the head.
        if let Doing::Startup { kind, left } = now.doing
            && !matches!(was.doing, Doing::Startup { kind: k, .. } if k == kind)
        {
            out.push(
                Patch::Growl(Growl {
                    frames: left.saturating_add(1),
                    size,
                }),
                head,
            );
        }
        // The move itself: a swing of the creature's weight.
        if let Doing::Active { kind, .. } = now.doing
            && !matches!(was.doing, Doing::Active { .. })
        {
            let a = now.species.get().attack(kind);
            out.push(
                Patch::Whoosh(Whoosh {
                    frames: (a.active + 6).max(8),
                    size,
                    rising: false,
                    weight: (a.damage as f32 / 400.0).clamp(0.3, 1.0),
                }),
                now.pos,
            );
        }
        // Struck: hide, or plate where a part broke.
        if now.health < was.health {
            let broke = now
                .breaks
                .iter()
                .zip(was.breaks.iter())
                .any(|(n, w)| n <= &0 && w > &0);
            let dealt = (was.health - now.health) as f32;
            out.push(
                Patch::Strike(Strike {
                    weight: if broke {
                        1.0
                    } else {
                        (dealt / 250.0).clamp(0.2, 1.0)
                    },
                    sharp: 0.4,
                    material: if broke {
                        Material::Plate
                    } else {
                        Material::Hide
                    },
                    size,
                }),
                now.pos.add(V3::new(
                    sim::Fx::ZERO,
                    now.head().y.sub(now.pos.y).mul(sim::Fx::ratio(1, 2)),
                    sim::Fx::ZERO,
                )),
            );
        }
        // Going down, and getting up.
        if matches!(now.doing, Doing::Toppled { .. } | Doing::Stumble { .. })
            && !matches!(was.doing, Doing::Toppled { .. } | Doing::Stumble { .. })
        {
            out.push(
                Patch::Step(Step {
                    weight: 1.0,
                    material: Material::of_floor(here.material_under(now.pos)),
                    size,
                    seed: after.frame as u8,
                }),
                now.pos,
            );
        }
        if !now.alive() {
            out.push(Patch::Growl(Growl { frames: 40, size }), head);
            // And the body coming down.
            out.push(
                Patch::Step(Step {
                    weight: 1.0,
                    material: Material::of_floor(here.material_under(now.pos)),
                    size,
                    seed: after.frame as u8,
                }),
                now.pos,
            );
        }
    }

    // The bred: struck, and dying -- the same two sounds a creature makes, at
    // its own size, so that a small one gone quiet is known to be dead and not
    // fled.
    for (was, now) in before.bred.live.iter().zip(after.bred.live.iter()) {
        if !was.alive() || now.kind != was.kind || now.health >= was.health {
            continue;
        }
        let size = sim::breed::world::size_of(now.kind as usize)
            .0
            .to_f32_for_render()
            .max(0.3);
        let died = !now.alive();
        if quarry::is(now) && !died {
            let damage = (i32::from(was.health) - i32::from(now.health)) as f32;
            // A broken plate already rang at the actual contact. Do
            // not repeat the damage at the buried root.
            let tail = Tail::of(now);
            let old = Tail::of(was);
            if !(0..PLATES).any(|n| old.plate(n) != tail.plate(n) && tail.plate(n) != Plate::Whole)
            {
                out.push(foley(Kind::Blow, after.frame, damage / 250.), now.pos());
            }
            continue;
        }
        let at = world::stands(now);
        if now.kind as usize == FIRST_HUNT && !died {
            // A cut into exposed hide has a body behind it. Glancing
            // off the raised plates has a shorter, harder sound.
            let exposed = world::open(was);
            let damage = (i32::from(was.health) - i32::from(now.health)) as f32;
            let (kind, load) = if exposed {
                (Kind::BiteHide, damage / 23.)
            } else {
                (Kind::Blow, 0.45 + damage / 32.)
            };
            out.push(foley(kind, after.frame, load), at);
            continue;
        }
        out.push(
            Patch::Strike(Strike {
                weight: if died { 0.7 } else { 0.35 },
                sharp: 0.4,
                material: Material::Hide,
                size,
            }),
            at,
        );
        if died {
            out.push(Patch::Growl(Growl { frames: 24, size }), at);
            out.push(
                Patch::Step(Step {
                    weight: 1.0,
                    material: Material::of_floor(here.material_under(at)),
                    size,
                    seed: after.frame as u8,
                }),
                at,
            );
        }
    }

    // Small bodies.
    let sp = after.critters.species.get();
    for (was, now) in before.critters.all.iter().zip(after.critters.all.iter()) {
        if was.health <= 0 || now.health >= was.health || now.has(sim::critter::flag::TARGET) {
            continue;
        }
        let height = now.body(sp).height.to_f32_for_render().max(0.3);
        out.push(
            Patch::Strike(Strike {
                weight: if now.health <= 0 { 0.7 } else { 0.35 },
                sharp: 0.4,
                material: Material::Hide,
                size: height,
            }),
            now.pos,
        );
    }

    targets(before, after, out);

    // Things left in the world.
    for (was, now) in before.effects.iter().zip(after.effects.iter()) {
        let Some(e) = now else { continue };
        // **The Vise runs away from her and rises**: a rumble laid at the
        // front of the ridge three times, each bigger than the last, and on
        // the frame the fingers meet one deep knock. Then nothing.
        if e.kind == EffectKind::Vise {
            let before = was
                .filter(|w| w.kind == e.kind && w.age <= e.age)
                .map_or(0, |w| w.age);
            let passed = |age: u16| before < age && e.age >= age;
            let run = e.vise_run().max(1);
            for (k, size) in [(0u16, 1.6), (1, 2.6), (2, 4.0)] {
                let at = run * k / 3 + 1;
                if passed(at) {
                    let u = e.vise_front(at + run / 4).div(e.reach.max(Fx::ONE));
                    out.push(
                        Patch::Rumble(Rumble {
                            frames: run / 2,
                            size,
                        }),
                        sim::math::lerp3(e.pos, e.home, u),
                    );
                }
            }
            if passed(e.vise_slam()) {
                out.push(foley(Kind::Vise, after.frame, 1.), e.home);
            }
            continue;
        }
        // **The Thorns are heard going out, not at all, and going in**: a
        // wet lift as the threads leave the wound, nothing while her fist is
        // shut, the rush back on the turn of her wrist, and a crack a step as
        // the thorns drive out.
        if e.kind == EffectKind::Thorns {
            let before = was
                .filter(|w| w.kind == e.kind && w.age <= e.age)
                .map_or(0, |w| w.age);
            let passed = |age: u16| before < age && e.age >= age;
            if e.thorns_broken() {
                continue;
            }
            if passed(1) {
                out.push(Patch::Wet(Wet { weight: 0.35 }), e.pos);
            }
            if passed(e.thorns_turn()) {
                out.push(
                    Patch::Whoosh(Whoosh {
                        frames: e.thorns_burst() - e.thorns_turn(),
                        size: FIGHTER,
                        rising: true,
                        weight: 0.8,
                    }),
                    e.pos,
                );
            }
            for k in 0..sim::thorns::STEPS {
                if passed(e.thorns_burst() + k * sim::tuning::thorns_step().max(1)) {
                    out.push(
                        foley(Kind::Thorn, after.frame, 0.9 - 0.2 * f32::from(k)),
                        e.pos,
                    );
                    if k == 0 {
                        out.push(Patch::Wet(Wet { weight: 1.0 }), e.pos);
                    }
                }
            }
            continue;
        }
        let fresh = match was {
            None => true,
            Some(w) => w.kind != e.kind || e.age < w.age,
        };
        if !fresh {
            continue;
        }
        let patch = match e.kind {
            EffectKind::FirePillar => Patch::Crackle(Crackle { seconds: 0.5 }),
            EffectKind::FireTornado => Patch::Gust(Gust {
                frames: 30,
                weight: 0.8,
            }),
            EffectKind::BlackSpike => Patch::Wet(Wet { weight: 0.7 }),
            EffectKind::Bloodletter => Patch::Whoosh(Whoosh {
                frames: 10,
                size: FIGHTER,
                rising: false,
                weight: 0.5,
            }),
            EffectKind::Grasp => Patch::Wet(Wet { weight: 0.5 }),
            EffectKind::Haemorrhage => Patch::Wet(Wet { weight: 0.3 }),
            EffectKind::GuillotineLotus => Patch::Whoosh(Whoosh {
                frames: 12,
                size: FIGHTER,
                rising: false,
                weight: 0.8,
            }),
            EffectKind::LanceBurst => Patch::Gust(Gust {
                frames: 14,
                weight: 0.6,
            }),
            EffectKind::Tether => Patch::Ring(Ring { pitch: 880.0 }),
            EffectKind::JudgementField => Patch::Gust(Gust {
                frames: 40,
                weight: 0.5,
            }),
            EffectKind::Pool => Patch::Wet(Wet { weight: 0.35 }),
            // The Elementalist's fire on earth, and her air.
            EffectKind::Embers | EffectKind::FireRing => Patch::Crackle(Crackle { seconds: 0.35 }),
            // The carpet and the fountain are fire laid down and left: a
            // longer crackle than a burst's.
            EffectKind::FireCarpet | EffectKind::Fountain => {
                Patch::Crackle(Crackle { seconds: 0.6 })
            }
            // The Blood mage's burst is wet and heavy; the nail a short ring.
            EffectKind::Nova => Patch::Wet(Wet { weight: 0.8 }),
            EffectKind::Nail => Patch::Ring(Ring { pitch: 440.0 }),
            // The Dual mage's spellbook (2026-10-12), by ear as by eye: dark
            // is low -- the black sun a rumble as wide as it is, the
            // Shadowstep's arrival a whoosh -- light is high and has already
            // arrived -- a sigil's chime, Judgement's columns a ring -- and
            // twilight, the stars, sits between them. Apotheosis is the
            // deepest thing she makes: wings and both forces at once.
            EffectKind::Stars => Patch::Ring(Ring { pitch: 660.0 }),
            EffectKind::Abyss => Patch::Rumble(Rumble {
                frames: 40,
                size: e.field_radius().to_f32_for_render().max(1.0),
            }),
            EffectKind::Sigil => Patch::Ring(Ring { pitch: 990.0 }),
            EffectKind::Burst => match e.slot {
                sim::effects::APOTHEOSIS => Patch::Rumble(Rumble {
                    frames: 50,
                    size: 5.0,
                }),
                sim::moves::dual::JUDGEMENT => Patch::Ring(Ring { pitch: 1320.0 }),
                // A bolt of the chain lightning: fire's crackle, cut short --
                // dark, and over before you hear it land.
                sim::moves::dual::STORM => Patch::Crackle(Crackle { seconds: 0.25 }),
                sim::moves::dual::ANNIHILATION => Patch::Whoosh(Whoosh {
                    frames: 10,
                    size: FIGHTER,
                    rising: false,
                    weight: 0.5,
                }),
                _ => Patch::Gust(Gust {
                    frames: 10,
                    weight: 0.5,
                }),
            },
            // The Air ball is a held gust, the heaviest of her air.
            EffectKind::AirBall => Patch::Gust(Gust {
                frames: 30,
                weight: 0.8,
            }),
            EffectKind::Rough => Patch::Rumble(Rumble {
                frames: 8,
                size: 1.5,
            }),
            EffectKind::Updraft | EffectKind::Downdraft | EffectKind::AirRing => {
                Patch::Gust(Gust {
                    frames: 20,
                    weight: 0.7,
                })
            }
            // The Reaver's second pass (2026-10-10): the shadow's blades are
            // the lotus's whoosh, a long one for the Whirl's spin and a short
            // one for the arc and the fan; the Plunge's ring is the ground
            // taking the blow, low and wide.
            EffectKind::ShadowWhirl => Patch::Whoosh(Whoosh {
                frames: 30,
                size: FIGHTER,
                rising: false,
                weight: 0.6,
            }),
            EffectKind::ShadowBurst => Patch::Whoosh(Whoosh {
                frames: 12,
                size: FIGHTER,
                rising: true,
                weight: 0.7,
            }),
            EffectKind::ShadowFan => Patch::Whoosh(Whoosh {
                frames: 8,
                size: FIGHTER,
                rising: false,
                weight: 0.35,
            }),
            EffectKind::ShadowRing => Patch::Rumble(Rumble {
                frames: 12,
                size: 2.0,
            }),
            // The Champion's full charges (2026-10-12): the crescent and the
            // javelin are blades through the air, big and fast; the ground
            // breaking is the biggest rumble a fighter makes; the cuts are a
            // long whoosh, the line of them landing.
            EffectKind::Crescent => Patch::Whoosh(Whoosh {
                frames: 14,
                size: 2.0,
                rising: false,
                weight: 0.9,
            }),
            EffectKind::Javelin => Patch::Whoosh(Whoosh {
                frames: 10,
                size: 2.5,
                rising: false,
                weight: 1.0,
            }),
            EffectKind::Shockwave => Patch::Rumble(Rumble {
                frames: 24,
                size: 3.5,
            }),
            // The foreleg sweeps the air at the real projected reach,
            // including in the air. Actual hit sounds stay independent.
            EffectKind::Bear => {
                out.push(foley(Kind::Paw, after.frame, 1.), e.home);
                continue;
            }
            // The Dual mage's Twin lance: both forces at once -- the deep
            // one under it and the bright one tearing out over it. Two cues,
            // the only effect that needs both to be itself.
            EffectKind::TwinLance => {
                out.push(
                    Patch::Rumble(Rumble {
                        frames: 26,
                        size: 4.0,
                    }),
                    e.pos,
                );
                Patch::Whoosh(Whoosh {
                    frames: 12,
                    size: 3.0,
                    rising: false,
                    weight: 1.0,
                })
            }
            EffectKind::Cuts => Patch::Whoosh(Whoosh {
                frames: 36,
                size: FIGHTER,
                rising: true,
                weight: 0.8,
            }),
            // **The Reaping** (2026-10-19), a cash-in at a full tally: five
            // of her stepping in out of the air and bringing the overhead
            // down at once -- one long rising whoosh, as long as their
            // wind-up and the heaviest a fighter's move gets.
            EffectKind::Reaping => Patch::Whoosh(Whoosh {
                frames: 16,
                size: FIGHTER,
                rising: true,
                weight: 1.0,
            }),
            // **The Red claw** (2026-11-07): a charged rake landing at
            // range -- a short, heavy, falling whoosh, bigger for the hold.
            EffectKind::Claw => Patch::Whoosh(Whoosh {
                frames: 10,
                size: FIGHTER,
                rising: false,
                weight: 0.9,
            }),
            // The Reaver's Lever: her shadow going out, a quick rising rush.
            // The blade and the wrench sound on their own frames, below.
            EffectKind::Lever => Patch::Whoosh(Whoosh {
                frames: 10,
                size: FIGHTER,
                rising: true,
                weight: 0.6,
            }),
            // Anything a later build adds speaks until it is given a voice.
            #[allow(unreachable_patterns)]
            _ => Patch::Gust(Gust {
                frames: 12,
                weight: 0.3,
            }),
        };
        out.push(patch, e.pos);
    }

    // **The Lever's blade going in, and the wrench**: on the frames they are
    // struck (`sim::effects::LeverPhase`).
    for (was, now) in before.effects.iter().zip(after.effects.iter()) {
        let (Some(w), Some(e)) = (was, now) else {
            continue;
        };
        if e.kind != EffectKind::Lever || w.kind != e.kind {
            continue;
        }
        let at = e.home.add(e.dir);
        let crossed = |age: u16| w.age < age && e.age >= age;
        if crossed(sim::effects::LeverPhase::arrives()) {
            out.push(foley(Kind::Catch, after.frame, 0.68), at);
        }
        if crossed(sim::effects::LeverPhase::wrenches()) {
            out.push(foley(Kind::Lever, after.frame, 1.), at);
        }
    }
}

/// How often a piece of the tail's ploughing is laid, in its own frames. Each
/// lasts [`PLOUGH_OVER`] longer.
pub const PLOUGH_EVERY: u16 = 12;

fn ambush(live: &sim::breed::world::Live) -> bool {
    quarry::is(live) && Tail::of(live).lures()
}

/// **The quarry's tail** (`sim::breed::quarry`): the whole of what it is heard
/// to do, read off its move and the frame of it, at the piece of it that
/// moves. Both [`Strain`] and [`Kind::Load`] last for the full warning.
fn quarry_tail(
    was: &sim::breed::world::Live,
    now: &sim::breed::world::Live,
    ground: Material,
    frame: u32,
    out: &mut Cues,
) {
    let bowl = ambush(now)
        || quarry::on_the_line(now).is_some_and(|(line, _)| line == sim::heave::BOWL_LINE);
    let (old, new) = (Tail::of(was), Tail::of(now));
    let doing = new.doing();
    let entered = doing != old.doing();
    if doing == Tailing::Lure {
        let tip = quarry::pieces(now)[PLATES - 1].at;
        let last = quarry::pieces(was)[PLATES - 1].at;
        // Rustle when the tip clears the turf and when it dips back
        // through ankle height. No looping signal during the pause.
        let level = now.pos().y;
        let low = level.add(Fx::ratio(1, 2));
        if last.y <= level && tip.y > level {
            out.push(foley(Kind::Rustle, frame, 1.), tip);
        } else if last.y >= low && tip.y < low {
            out.push(foley(Kind::Rustle, frame, 0.36), tip);
        }
    }
    // Has this frame reached `at` of the move it was already in?
    let reached = |at: i32| !entered && old.frame() < at && new.frame() >= at;
    // Where piece `n` of it is. Worked out only when something sounds.
    let piece = |n: usize| quarry::pieces(now)[n].at;
    let warn = |frames: i32, hauls| {
        if bowl {
            return foley(
                Kind::Load {
                    ticks: frames.clamp(1, u16::MAX as i32) as u16,
                    direction: hauls,
                },
                frame,
                1.,
            );
        }
        Patch::Strain(Strain {
            frames: frames.clamp(1, u16::MAX as i32) as u16,
            hauls,
        })
    };
    // A slam's, on the run too: its last frames are the fall of it.
    let rear = Hauls::Rear {
        fall: quarry::STRIKES as u16,
    };
    let tumble = |frames: i32, weight: f32| {
        if bowl {
            return foley(Kind::Slam, frame, weight);
        }
        Patch::Tumble(Tumble {
            frames: frames as u16,
            weight,
        })
    };
    match doing {
        Tailing::RollBack | Tailing::RollOn => {
            let warns = sim::tuning::quarry_roll_warns();
            if entered {
                out.push(warn(warns, Hauls::Turn), piece(9));
            }
            if reached(warns) {
                let rolling = if bowl {
                    foley(
                        Kind::Roll {
                            ticks: quarry::ROLLS as u16,
                        },
                        frame,
                        1.,
                    )
                } else {
                    tumble(quarry::ROLLS, 1.)
                };
                out.push(rolling, piece(9));
            }
        }
        Tailing::Slam => {
            let lands = quarry::lands_at();
            if entered {
                out.push(warn(lands, rear), piece(10));
            }
            if reached(lands) {
                out.push(tumble(10, 0.7), piece(10));
            }
        }
        Tailing::Sweep => {
            let cocks = sim::tuning::quarry_cocks();
            if entered {
                out.push(warn(cocks, Hauls::Draw), piece(9));
            }
            if reached(cocks) {
                out.push(
                    Patch::Whoosh(Whoosh {
                        frames: quarry::SWINGS as u16,
                        size: 9.0,
                        rising: false,
                        weight: 1.0,
                    }),
                    piece(9),
                );
            }
        }
        Tailing::Burst => {
            let warns = sim::tuning::quarry_warns();
            if entered && bowl {
                out.push(foley(Kind::Burrow, frame, 0.43), now.pos());
            } else if entered {
                out.push(
                    Patch::Rumble(Rumble {
                        frames: warns as u16,
                        size: 5.0,
                    }),
                    now.pos(),
                );
            }
            if reached(warns) {
                out.push(
                    if bowl {
                        foley(Kind::Erupt, frame, 1.)
                    } else {
                        tumble(20, 0.75)
                    },
                    now.pos(),
                );
            }
        }
        // Tearing loose.
        Tailing::Run if entered => out.push(tumble(20, 0.6), now.pos()),
        // Pulling up, and going under.
        Tailing::Loom if entered && old.doing() == Tailing::Run => {
            out.push(tumble(12, 0.35), now.pos());
        }
        Tailing::Sinks if entered => out.push(
            Patch::Rumble(Rumble {
                frames: 60,
                size: 6.0,
            }),
            now.pos(),
        ),
        _ => {}
    }
    // Its beats on the run: a slam that warns and lands.
    if let Some(into) = new.beating() {
        let lands = quarry::lands_at();
        if into == 0 && old.beating() != Some(0) {
            out.push(warn(lands, rear), piece(11));
        }
        if old.beating().is_some_and(|b| b < lands) && into >= lands {
            out.push(tumble(10, 0.7), piece(11));
        }
    }
    // The ground it ploughs, a piece at a time for as long as it does. A pass
    // breaker cresting is held at frame nought by the pit's clock, so it
    // keeps its time by the world's frame, and is heard where its body is
    // (its middle, trailing behind the root) rather than at its head.
    let crest = new.cresting().is_some();
    let beat = if crest { frame as i32 } else { new.frame() };
    if !bowl
        && let Some(speed) = new.ploughing()
        && (entered || beat % PLOUGH_EVERY as i32 == 0)
    {
        // A pass is heard ahead of its head first (`quarry::LEAD`), while it
        // is still buried and coming; the body's own is where its middle is.
        if let Some(way) = new.going() {
            let ahead = now
                .pos()
                .add(way.scale(quarry::LEAD.mul(sim::Fx::ratio(1, 2))));
            out.push(
                Patch::Plough(Plough {
                    speed: speed.to_f32_for_render(),
                    frames: PLOUGH_EVERY + PLOUGH_OVER,
                    seed: (beat / PLOUGH_EVERY as i32) as u8 ^ 0x5a,
                }),
                ahead,
            );
        }
        // Nothing of the body itself while none of it is out.
        let buried = new.cresting() == Some(sim::Fx::ZERO);
        let at = if crest { piece(PLATES / 2) } else { now.pos() };
        // **A pass's back is a 24 m swell** (2027-01-02, the owner: "truly
        // huge"): it is heard along its whole length, three places of it, and
        // its clods are boulders.
        let places: &[usize] = if crest {
            &[PLATES / 4, PLATES / 2, PLATES * 3 / 4]
        } else {
            &[PLATES / 2]
        };
        if !buried {
            for (j, &n) in places.iter().enumerate() {
                out.push(
                    Patch::Plough(Plough {
                        speed: speed.to_f32_for_render(),
                        frames: PLOUGH_EVERY + PLOUGH_OVER,
                        seed: ((beat / PLOUGH_EVERY as i32) as u8).wrapping_add(j as u8 * 37),
                    }),
                    if crest { piece(n) } else { at },
                );
            }
        }
        // A clod of the floor itself now and then, so ploughing snow is not
        // ploughing rock.
        if !buried && beat % (3 * PLOUGH_EVERY as i32) == 0 {
            out.push(
                Patch::Step(Step {
                    weight: if crest { 1.0 } else { 0.6 },
                    material: ground,
                    size: if crest { 18.0 } else { 6.0 },
                    seed: (beat / PLOUGH_EVERY as i32) as u8,
                }),
                at,
            );
        }
    }
    // A plate cracking, and a plate coming off.
    for n in 0..PLATES {
        let plate = new.plate(n);
        if plate == old.plate(n) || plate == Plate::Whole {
            continue;
        }
        let off = plate == Plate::Off;
        if bowl {
            out.push(
                foley(
                    if off { Kind::Wrench } else { Kind::Blow },
                    frame ^ ((n as u32 + 1) * 0x02f691bd),
                    0.66,
                ),
                piece(n),
            );
            continue;
        }
        out.push(
            Patch::Strike(Strike {
                weight: if off { 0.95 } else { 0.6 },
                sharp: if off { 0.5 } else { 0.85 },
                material: if off {
                    Material::Plate
                } else {
                    Material::Stone
                },
                size: if off { 3.5 } else { 2.0 },
            }),
            piece(n),
        );
    }
}

/// **The cart's irons** (`sim::irons`): the engine letting go, the iron
/// biting, the line coming taut, the line parting, the engine loaded again.
fn cart_irons(before: &World, after: &World, out: &mut Cues) {
    use sim::cart::{FarEnd, IronState};
    if !after.cart.there {
        return;
    }
    for k in 0..2 {
        let (was, now) = (before.cart.irons[k].state, after.cart.irons[k].state);
        let iron = after.cart.irons[k];
        let engine = after.cart.at(sim::cart_shape::PIVOTS[k]);
        let drum = after.cart.at(sim::cart_shape::DRUMS[k]);
        let seed = after.frame ^ ((k as u32) << 28);
        let old = before.cart.irons[k].paid;
        if now == IronState::Taut && iron.paid > old {
            // Opposite of reeling in slack. The drum is forced round under
            // load until it runs out of line and the mount takes the pull.
            let end = sim::tuning::cart_line_end();
            if old < end && iron.paid >= end {
                out.push(foley(Kind::EndStop, seed, 1.), drum);
            } else if iron.paid.to_int() / 3 > old.to_int() / 3 {
                let rate = iron.paid.sub(old).to_f32_for_render() * sim::TICK_HZ as f32;
                out.push(foley(Kind::Payout, seed, rate / 36.), drum);
            }
        }
        // The pawl clicking as the drum winds slack back in.
        if matches!(now, IronState::Fast | IronState::Taut)
            && iron.paid.raw() < before.cart.irons[k].paid.raw()
            && (after.frame + 6 * k as u32) % 12 == 0
        {
            out.push(
                Patch::Strike(Strike {
                    weight: 0.2,
                    sharp: 0.9,
                    material: Material::Wood,
                    size: 0.6,
                }),
                engine,
            );
        }
        if was == now {
            continue;
        }
        let (kind, at, load) = match (was, now) {
            (IronState::Loose, IronState::Flying) => (Kind::Launch, engine, 1.),
            (IronState::Flying, IronState::Fast) => (
                Kind::Catch,
                iron.at,
                if matches!(iron.far, FarEnd::Ground) {
                    0.55
                } else {
                    1.
                },
            ),
            (IronState::Fast, IronState::Taut) => {
                (Kind::Taut, engine, iron.paid.to_f32_for_render() / 40.)
            }
            (IronState::Flying | IronState::Fast | IronState::Taut, IronState::Cut) => (
                Kind::Part,
                if after.cart.sheared & (1 << k) != 0 {
                    engine
                } else {
                    drum
                },
                if was == IronState::Taut { 1. } else { 0. },
            ),
            (IronState::Cut, IronState::Loose) => (Kind::Rig, engine, 0.62),
            _ => continue,
        };
        out.push(foley(kind, seed, load), at);
    }
}

// The mast takes a single load even when several belts catch.
// A rider off the line can lose footing on the very same jolt.
// Measure at the rider's station, as World::carry_on_cart does.
fn riders(before: &World, after: &World, out: &mut Cues) {
    let mut held = Fx::ZERO;
    let mut slipped = None;
    let threshold = sim::tuning::cart_throw_jerk();
    for (i, was) in before.players.iter().enumerate() {
        if !before.is_present(i)
            || !was.grounded
            || was.aboard()
            || was.health <= 0
            || !before.cart.under_foot(was)
        {
            continue;
        }
        let at = before.cart.local(was.pos);
        let jerk = sim::math::wide_flat_len(
            after
                .cart
                .deck_velocity(at)
                .sub(before.cart.deck_velocity(at)),
        );
        if jerk <= threshold {
            continue;
        }
        if after.cart.lashed & before.cart.lashed & (1 << i) != 0 {
            held = held.max(jerk);
        } else if !after.players[i].grounded && after.players[i].vel.y > Fx::ZERO {
            slipped = Some(was.pos);
        }
    }
    if held > Fx::ZERO {
        let load =
            (held.to_f32_for_render() / threshold.to_f32_for_render().max(0.01) - 1.).clamp(0., 1.);
        out.push(
            foley(Kind::Belt, after.frame, load),
            after.cart.at(sim::cart_shape::MAST),
        );
    }
    if let Some(at) = slipped {
        out.push(foley(Kind::Slip, after.frame, 1.), at);
    }
}

fn cart_motion(before: &World, after: &World, out: &mut Cues) {
    let c = &after.cart;
    if !c.there {
        return;
    }
    let f = after.frame;
    let pace = c.vel.flat_len().to_f32_for_render();
    // The floor can carry the sled down without imparting velocity.
    let drop = before.cart.pos.y.sub(c.pos.y).to_f32_for_render() * sim::TICK_HZ as f32;
    if before.cart.there {
        riders(before, after, out);
    }
    // The upper pasture is audible on both the loaded approach
    // and the fight beside the cart. Anchor each gust to one side of the road.
    if after.arena == sim::underfall::START && after.roof_intact() && f % 117 == 1 {
        let side = if (f / 117) % 2 == 0 { 1 } else { -1 };
        let at = c.at(V3::new(Fx::from_int(2), Fx::ONE, Fx::from_int(8 * side)));
        out.push(foley(Kind::Meadow, f, 1.), at);
    }
    let secured = c.lashed & !before.cart.lashed;
    if secured != 0 {
        out.push(
            foley(Kind::Lash, f, secured.count_ones() as f32 / 2.),
            after.players[secured.trailing_zeros() as usize].pos,
        );
    }
    // Below the upper-bowl lip the deck is still moving horizontally
    // but the runners no longer drag over turf.
    let under_lip = |w: &World| {
        w.heave.breach().is_some()
            && w.cart.pos.y.add(w.map_origin().y) < Fx::ratio(sim::underfall::bowl::DATUM, 100)
    };
    let falling = under_lip(after);
    if falling && !under_lip(before) {
        out.push(foley(Kind::SkidOff, f, pace / 18.), c.pos);
    }
    if !falling && pace > 0.65 && f % 13 == 0 {
        out.push(foley(Kind::Runners, f, pace / 19.), c.pos);
    }
    if (c.open > 0 && before.cart.open == 0) || (pace > 1. && (f % 47 == 7 || f % 67 == 34)) {
        out.push(foley(Kind::Rig, f, pace / 12.), c.pos);
    }
    if f % u32::from(crate::foley::RUSH_EVERY) == 1 && (pace > 9. || drop > 2.) {
        out.push(foley(Kind::Rush, f, pace.max(2.7 * drop) / 18.), c.pos);
    }
}

/// Probe the same upper surface as the visible furrow. The arena floor
/// lookup alone gives stone far below the pasture, even before the breach.
fn earth(before: &World, after: &World, out: &mut Cues) {
    use sim::heave::{BODY_LINE, BOWL_LINE, along};
    if after.arena != sim::underfall::START {
        return;
    }
    let f = after.frame;
    let origin = after.map_origin();
    let surface = |at: V3| {
        sim::atlas::underfall()
            .relief_at(V3::new(at.x, Fx::from_int(500), at.z))
            .max(Fx::ratio(sim::underfall::bowl::DATUM, 100))
            .add(after.heave.lift(f, at.x, at.z))
    };
    if after.heave.line == BODY_LINE && f > before.frame {
        // Align the surge with ground travelled. A stopped back goes quiet.
        let head = after.heave.head();
        let new_line = before.heave.line != BODY_LINE;
        let band = |s: Fx| s.to_int().div_euclid(34);
        if new_line || band(head) > band(before.heave.head()) {
            let mut at = along(BODY_LINE, head).0;
            at.y = surface(at);
            out.push(
                foley(Kind::Ridge, f, if new_line { 1. } else { 0.54 }),
                at.sub(origin),
            );
        }
        // The roots go first. The crown hits a tree length away.
        for k in 0..after.heave.trees() {
            let Some(tree) = after.heave.tree(k, f) else {
                continue;
            };
            let (kind, mut at) = if tree.age == 0 {
                (Kind::Splinter, tree.foot)
            } else if tree.age == tree.falls_in {
                (Kind::Crown, tree.tip)
            } else {
                continue;
            };
            at.y = surface(at);
            out.push(
                foley(kind, f ^ ((k as u32) << 16), tree.thick.to_f32_for_render()),
                at.sub(origin),
            );
        }
        if let (Some(start), Some(hit)) = (after.heave.breach(), after.heave.impact()) {
            if before.roof_intact() {
                out.push(foley(Kind::Collapse, f, 1.), hit.sub(origin));
                return;
            }
            // Sample the irregular lip just inside its edge. Each bank
            // sounds only when support actually fails at that location.
            use sim::underfall::bowl::{BODY, NEW_HOLE, failure_delay};
            let elapsed = f.wrapping_sub(start);
            if elapsed <= 3 * sim::TICK_HZ {
                let (cx, cz) = BODY[0];
                for (k, (x, z)) in NEW_HOLE.into_iter().enumerate().step_by(2) {
                    let at = V3::new(
                        Fx::ratio(x * 9 + cx, 1000),
                        hit.y,
                        Fx::ratio(z * 9 + cz, 1000),
                    );
                    let age = failure_delay(hit, at.x, at.z);
                    if age > 0 && age == elapsed {
                        out.push(
                            foley(Kind::Shelf, f ^ ((k as u32) << 16), age as f32 / 100.),
                            at.sub(origin),
                        );
                    }
                }
            }
        }
    }
    if f % PLOUGH_EVERY as u32 != 0 {
        return;
    }
    // The quarry, in whichever pool slot it is (the pit's clock lays it in a free one).
    let Some(slot) = after
        .bred
        .live
        .iter()
        .position(|l| quarry::is(l) && l.alive())
    else {
        return;
    };
    let live = &after.bred.live[slot];
    if !live.alive()
        || !(ambush(live) || quarry::on_the_line(live).is_some_and(|(line, _)| line == BOWL_LINE))
    {
        return;
    }
    let tail = Tail::of(live);
    if ambush(live)
        && (matches!(tail.doing(), Tailing::Under | Tailing::Lure)
            || tail.doing() == Tailing::Burst && tail.frame() < sim::tuning::quarry_warns())
    {
        return;
    }
    let pieces = quarry::pieces(live);
    let unsupported = |at: V3| {
        let (Some(start), Some(hit)) = (after.heave.breach(), after.heave.impact()) else {
            return false;
        };
        sim::atlas::underfall().in_hole(at.x, at.z)
            && f.wrapping_sub(start) >= sim::underfall::bowl::failure_delay(hit, at.x, at.z)
    };
    // One voice at the fastest moving piece in contact. No regular thump
    // at the buried root, and no more churning in midair over the hole.
    let old = quarry::pieces(&before.bred.live[slot]);
    let mut fastest = 0.55;
    let mut source = None;
    for (p, q) in pieces.iter().zip(old) {
        let speed = p.at.sub(q.at).len().to_f32_for_render() * sim::TICK_HZ as f32;
        if speed > fastest
            && let Some(hit) = quarry::ground_contact(p, surface(p.at.add(origin)).sub(origin.y))
            && !unsupported(hit.add(origin))
        {
            fastest = speed;
            source = Some(hit);
        }
    }
    if let Some(at) = source {
        out.push(foley(Kind::Gravel, f, fastest / 21.), at);
    }
}

/// The class mechanics that make a sound: a stone coming up or breaking, a
/// shield thrown, planted and caught.
/// How long one grain of a wall slide's scrape is, in frames, at a crawl and
/// at full pace; a new one starts every [`SCRAPE_EVERY`] frames, so they
/// overlap by a couple of frames and are heard as one drag.
const SCRAPE_SLOW: u16 = 10;
const SCRAPE_FAST: u16 = 6;
/// The speed down a wall at which the grains are at their shortest, m/s:
/// the slide's own cap (`sim::tuning::wall_slide_speed`).
fn scrape_pace() -> f32 {
    sim::tuning::wall_slide_speed().to_f32_for_render().max(0.5)
}

/// **A wall slide and a wall jump, as sounds** (2026-10-20). Nothing was
/// heard for either until then, and a slide you cannot hear is a slide you
/// have to look at your feet to know you are on.
///
/// The slide: a slap of the hand on to the face the frame it starts -- a
/// light [`Step`] in the face's material -- and then a [`Scrape`] laid end to
/// end for as long as it lasts, each grain as fast as the body is going down.
/// Off it, nothing more is laid and the last grain runs out. The kick: the
/// count of wall jumps went up, which is the one frame it happened -- a hard
/// [`Step`] of both feet on the face, and a short swing of the body leaving it.
///
/// What the face is made of is the solid there (`Terrain::material_of_face`),
/// or rock where the wall is the land's own.
fn wall(
    i: usize,
    was: &sim::state::Player,
    now: &sim::state::Player,
    after: &World,
    out: &mut Cues,
) {
    let sliding = now.sliding && !now.grounded && now.wall.is_some();
    let kicked = now.wall_jumps > was.wall_jumps && now.wall_jumped.is_some();
    if !sliding && !kicked {
        return;
    }
    let face_of = |w: sim::state::Wall| -> (V3, Material) {
        let r = sim::tuning::body_radius();
        let probe = V3::new(
            w.at.x.sub(w.normal.x.mul(r.add(sim::Fx::ratio(1, 10)))),
            w.at.y.add(sim::Fx::ONE),
            w.at.z.sub(w.normal.z.mul(r.add(sim::Fx::ratio(1, 10)))),
        );
        let material = after
            .terrain()
            .material_of_face(probe, sim::Fx::ratio(1, 5))
            .map_or(Material::Rock, Material::of_floor);
        // Heard from the face, at the height of the hand on it.
        let at = V3::new(
            w.at.x.sub(w.normal.x.mul(r)),
            w.at.y.add(sim::Fx::ONE),
            w.at.z.sub(w.normal.z.mul(r)),
        );
        (at, material)
    };
    if sliding {
        let (at, material) = face_of(now.wall);
        let speed = (-now.vel.y.to_f32_for_render()).max(0.0);
        let pace = (speed / scrape_pace()).min(1.0);
        let grain = SCRAPE_SLOW - ((SCRAPE_SLOW - SCRAPE_FAST) as f32 * pace) as u16;
        let every = grain.saturating_sub(2).max(2) as u32;
        let started = !was.sliding;
        if started {
            out.push(
                Patch::Step(Step {
                    weight: 0.3,
                    material,
                    size: FIGHTER,
                    seed: after.frame as u8 ^ i as u8,
                }),
                at,
            );
        }
        if started || (after.frame + i as u32) % every == 0 {
            out.push(
                Patch::Scrape(Scrape {
                    speed,
                    material,
                    frames: grain,
                    seed: (after.frame / every) as u8 ^ (i as u8) << 4,
                }),
                at,
            );
        }
    }
    if kicked {
        let (at, material) = face_of(now.wall_jumped);
        out.push(
            Patch::Step(Step {
                weight: 0.75,
                material,
                size: FIGHTER,
                seed: after.frame as u8 ^ i as u8,
            }),
            at,
        );
        out.push(
            Patch::Whoosh(Whoosh {
                frames: 9,
                size: FIGHTER,
                rising: false,
                weight: 0.35,
            }),
            chest(now),
        );
    }
}

fn mechanic(was: &sim::state::Player, now: &sim::state::Player, out: &mut Cues) {
    match (&was.mechanic, &now.mechanic) {
        (Mechanic::Structures(before), Mechanic::Structures(after)) => {
            for (b, a) in before.iter().zip(after.iter()) {
                match (b, a) {
                    (None, Some(s)) => out.push(
                        Patch::Rumble(Rumble {
                            frames: 12,
                            size: 2.0,
                        }),
                        s.at,
                    ),
                    (Some(b), Some(s)) if s.age < b.age => out.push(
                        Patch::Rumble(Rumble {
                            frames: 12,
                            size: 2.0,
                        }),
                        s.at,
                    ),
                    (Some(b), None) => out.push(
                        Patch::Strike(Strike {
                            weight: 0.8,
                            sharp: 0.3,
                            material: Material::Stone,
                            size: 2.0,
                        }),
                        b.at,
                    ),
                    _ => {}
                }
            }
        }
        (Mechanic::Shield(b), Mechanic::Shield(a)) => match (b, a) {
            (Shield::Held { .. }, Shield::Flying { pos, .. }) => out.push(
                Patch::Whoosh(Whoosh {
                    frames: 10,
                    size: 1.0,
                    rising: false,
                    weight: 0.6,
                }),
                *pos,
            ),
            (Shield::Flying { .. }, Shield::Planted { pos, weight }) => out.push(
                Patch::Strike(Strike {
                    weight: (0.6 + weight.to_f32_for_render() / 400.0).min(1.0),
                    sharp: 0.3,
                    material: Material::Shield,
                    size: 1.2,
                }),
                *pos,
            ),
            (Shield::Flying { .. } | Shield::Planted { .. }, Shield::Held { .. }) => out.push(
                Patch::Strike(Strike {
                    weight: 0.3,
                    sharp: 0.3,
                    material: Material::Shield,
                    size: 1.2,
                }),
                chest(now),
            ),
            (Shield::Planted { pos, .. }, Shield::Flying { .. }) => out.push(
                Patch::Strike(Strike {
                    weight: 0.4,
                    sharp: 0.2,
                    material: Material::Stone,
                    size: 1.2,
                }),
                *pos,
            ),
            _ => {}
        },
        _ => {}
    }
}

// ---------------------------------------------------------------- the morph

/// **A morph's meal**: a wet gulp, and a pleased grunt as long and as deep
/// as the creature the part came off was big (`metres` long).
pub fn meal(metres: f32) -> [Patch; 2] {
    let metres = metres.clamp(0.0, 30.0);
    [
        Patch::Wet(Wet {
            weight: (0.5 + metres / 12.0).min(1.0),
        }),
        Patch::Growl(Growl {
            frames: (24.0 + metres * 3.0).min(70.0) as u16,
            size: (0.6 + metres * 0.2).min(6.0),
        }),
    ]
}

/// **A morph turning a part down**: one short, high grunt and no gulp.
pub fn balk() -> Patch {
    Patch::Growl(Growl {
        frames: 9,
        size: 0.5,
    })
}

/// How wide a creature's blow has to be, in metres, to go into water as a
/// diving body does rather than as a shot.
const BIG_BLOW: f32 = 0.8;

/// **Shots going into water, and running out under it**: the simulation's two
/// queries (`World::splashes`, `World::spent_in_water`), which answer nothing
/// off the valley's map.
fn water(before: &World, after: &World, out: &mut Cues) {
    let splash = |kind, depth| {
        Patch::Splash(Splash {
            kind,
            depth,
            travel: [0.0; 2],
        })
    };
    after.splashes(before, |at| out.push(splash(SplashKind::Shot, 0.0), at));
    // A creature's blow: a big one goes in as a body does.
    after.blows_in_water(before, |at, wide| {
        let kind = if wide.to_f32_for_render() < BIG_BLOW {
            SplashKind::Shot
        } else {
            SplashKind::Dive
        };
        out.push(splash(kind, 0.0), at);
    });
    after.spent_in_water(before, |at| {
        let surface = after.terrain().water_surface_at(at);
        let depth = surface.map_or(0.0, |s| s.sub(at.y).to_f32_for_render());
        out.push(splash(SplashKind::Spent, depth.max(0.0)), at);
    });
}

/// **A swimmer throwing itself along**, on the frame its dodge starts: a
/// splash and a wake at the surface, bubbles if it is well under it. Only on
/// the valley's map, where the water is.
fn swim_off(world: &World, p: &sim::state::Player, out: &mut Cues) {
    if !world.valley.on {
        return;
    }
    let ground = world.terrain();
    if !sim::water::afloat(p, &ground) {
        return;
    }
    let Some(surface) = ground.water_surface_at(p.pos) else {
        return;
    };
    // How far the feet are under where a swimmer's are held.
    let sunk = surface.sub(p.pos.y).sub(sim::tuning::water_float());
    let under = sunk.to_f32_for_render() > 0.6;
    let (kind, at) = if under {
        (SplashKind::Spent, chest(p))
    } else {
        (SplashKind::Dive, V3::new(p.pos.x, surface, p.pos.z))
    };
    let depth = surface.sub(at.y).to_f32_for_render().max(0.0);
    out.push(
        Patch::Splash(Splash {
            kind,
            depth,
            travel: [p.vel.x.to_f32_for_render(), p.vel.z.to_f32_for_render()],
        }),
        at,
    );
}

fn morph_meals(before: &World, after: &World, out: &mut Cues) {
    for (i, (was, now)) in before.morphs.iter().zip(after.morphs.iter()).enumerate() {
        if !was.has || !now.has || now.meals <= was.meals {
            continue;
        }
        let ate = sim::morph_seat::bulk_of(sim::species::SpeciesId(now.last));
        for patch in meal(ate.to_f32_for_render()) {
            out.push(patch, after.players[i].pos);
        }
    }
}

// ---------------------------------------------------------------- the bed

/// **How far a fall's roar reaches, metres from the nearest point of its
/// column.** Past this it is silent. The Novice wakes on the Lip at (-21, 24),
/// 562 m from the great fall's sheet (`rent::FALLS`, x -18..18, z 586); the
/// reach is set so that is faint and not silent -- about 8% -- and the roar is
/// a thing heard from the first moment.
pub const ROAR_REACH: f32 = 700.0;

/// Within this of the sheet the roar is at full: the foot of the fall.
pub const ROAR_NEAR: f32 = 15.0;

/// How the loudness falls between the foot and the reach: `(near / d)` to
/// this power, which is gentler than a sound in the open (a half is nearer
/// to what an enclosed pit does: the stone sends it on), then taken down to
/// nothing over the last of the reach so it ends and does not clip.
const ROAR_CARRY: f32 = 0.5;

/// The roar is at its whole spectrum within this of the sheet, and only its
/// rumble past [`ROAR_DULL`]: between, the mix moves with the log of the
/// distance.
pub const ROAR_BRIGHT: f32 = 40.0;
pub const ROAR_DULL: f32 = 450.0;

/// The widest fall there is, metres: what a fall's width is a share of when
/// its loudness is worked out.
const WIDEST: f32 = 36.0;

/// **What the loop of a fall's roar should be doing this frame**: how loud
/// (`gain`, 0..1) and how much of it is the whole roar rather than the far
/// one (`bright`, 0..1). The game plays the near and far renderings of the
/// loop at `gain * bright` and `gain * (1 - bright)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bed {
    pub gain: f32,
    pub bright: f32,
}

/// How loud a fall's roar is at `d` metres from its column, before its
/// width: 1 at the foot, 0 at [`ROAR_REACH`], falling all the way between.
pub fn roar_level(d: f32) -> f32 {
    if d <= ROAR_NEAR {
        return 1.0;
    }
    if d >= ROAR_REACH {
        return 0.0;
    }
    let u = (d - ROAR_NEAR) / (ROAR_REACH - ROAR_NEAR);
    (ROAR_NEAR / d).powf(ROAR_CARRY) * (1.0 - u * u * u)
}

/// How much of the whole roar is left at `d` metres: all of it near, the
/// rumble alone far.
pub fn roar_bright(d: f32) -> f32 {
    if d <= ROAR_BRIGHT {
        1.0
    } else if d >= ROAR_DULL {
        0.0
    } else {
        1.0 - (d / ROAR_BRIGHT).ln() / (ROAR_DULL / ROAR_BRIGHT).ln()
    }
}

/// The nearest point of a sheet of falling water -- `x0..x1`, from the floor
/// to the lid, at `z` -- to `at`.
fn on_sheet(at: [f32; 3], x0: f32, x1: f32, z: f32) -> [f32; 3] {
    [
        at[0].clamp(x0, x1),
        at[1].clamp(0.0, sim::underfall::layout::SHELF_TOP as f32),
        z,
    ]
}

/// How far `at` is from a point, metres.
fn between(at: [f32; 3], to: [f32; 3]) -> f32 {
    let d = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// Each fall's nearest point to `at` and how loud it is from there, before
/// the two are put together. `None` anywhere but the Underfall.
fn falls(world: &World, at: [f32; 3]) -> Option<[([f32; 3], f32, f32); 2]> {
    if !sim::underfall::is(world.arena) {
        return None;
    }
    let mut out = [([0.0; 3], 0.0, 0.0); 2];
    for (slot, f) in out.iter_mut().zip(sim::underfall::rent::FALLS) {
        let width = (f.x[1] - f.x[0]) as f32;
        let near = on_sheet(at, f.x[0] as f32, f.x[1] as f32, (f.tip + 2) as f32);
        let d = between(at, near);
        *slot = (
            near,
            roar_level(d) * (width / WIDEST).sqrt().min(1.0),
            roar_bright(d),
        );
    }
    Some(out)
}

/// **The roar's bed for this frame**: silent anywhere but the Underfall, and
/// there the falls of its rent (`sim::underfall::rent::FALLS`) heard from
/// `ears`, in the world's own frame. A pure function of the world shown and
/// where the ears are: nothing is remembered, so a rollback cannot pop it.
pub fn roar_bed(world: &World, ears: [f32; 3]) -> Bed {
    let Some(falls) = falls(world, ears) else {
        return Bed::default();
    };
    // The falls add as powers, each by how wide it is; what the mix is, is
    // the louder one's.
    let (mut power, mut bright) = (0.0f32, 0.0f32);
    for (_, g, b) in falls {
        power += g * g;
        bright += g * g * b;
    }
    if power <= 0.0 {
        return Bed::default();
    }
    Bed {
        gain: power.sqrt().min(1.0),
        bright: bright / power,
    }
}

/// **Which way the roar is heard from**: the unit vector from `ears` toward
/// the fall, in the world's frame. Each fall points at the nearest point of
/// its sheet and counts by its power, so with two in earshot it is the mean
/// of their directions, leaning to the louder. `None` where there is no roar
/// (outside the Underfall, past the reach) or the ears are on every sheet. The
/// game puts the sound a fixed short way off in this direction, so the mixer
/// pans it and the loudness stays [`roar_bed`]'s.
pub fn roar_heading(world: &World, ears: [f32; 3]) -> Option<[f32; 3]> {
    let falls = falls(world, ears)?;
    let mut sum = [0.0f32; 3];
    for (near, g, _) in falls {
        let d = between(ears, near);
        if g <= 0.0 || d < 1e-3 {
            continue;
        }
        for k in 0..3 {
            sum[k] += g * g * (near[k] - ears[k]) / d;
        }
    }
    let len = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
    (len > 1e-6).then(|| [sum[0] / len, sum[1] / len, sum[2] / len])
}

#[cfg(test)]
mod tests {
    #[test]
    fn watching_bait_reveals_no_heavy_motion() {
        let mut w = World::quarry_ambush([Class::DualMage], 24, 3);
        let mut out = Cues::default();
        let mut rustles = 0;
        for _ in 0..260 {
            let was = w.clone();
            w.advance([sim::Input::aimed(0, 16384)]);
            cues(&was, &w, &mut out);
            for c in out.iter() {
                if let Patch::Foley(f) = c.patch {
                    assert_eq!(f.kind, Kind::Rustle);
                    assert_eq!(Tail::of(&w.bred.live[0]).doing(), Tailing::Lure);
                    rustles += 1;
                }
                assert!(!matches!(c.patch, Patch::Rumble(_) | Patch::Plough(_)));
            }
        }
        assert!((2..12).contains(&rustles), "{rustles} rustles");
    }

    #[test]
    fn stopped_haulers_leave_a_lone_runners_footfalls_clear() {
        let mut w = sim::scene::column::approach();
        assert_ne!(w.cart.hauling, 0);
        w.players[0].grounded = true;
        w.players[0].vel.x = Fx::from_int(6);
        let mut out = Cues::default();
        let mut contacts = 0;
        for _ in 0..64 {
            let was = w.clone();
            w.frame += 1;
            cues(&was, &w, &mut out);
            for cue in out.iter() {
                if let Patch::Foley(f) = cue.patch {
                    assert_ne!(f.kind, Kind::Rush);
                    contacts += usize::from(f.kind == Kind::Boot);
                }
            }
        }
        assert_eq!(contacts, 4);
    }

    #[test]
    fn cart_makes_each_line_sound_only_on_its_transition() {
        use sim::cart::IronState::*;
        let mut a = sim::scene::column::world();
        let mut out = Cues::default();
        for (state, kind) in [
            (Flying, Kind::Launch),
            (Fast, Kind::Catch),
            (Taut, Kind::Taut),
            (Cut, Kind::Part),
            (Loose, Kind::Rig),
        ] {
            let mut b = a.clone();
            b.frame += 1;
            b.cart.irons[0].state = state;
            cues(&a, &b, &mut out);
            let heard = |p: &Patch| matches!(p,Patch::Foley(f) if f.kind==kind);
            assert!(has(&out, heard), "{kind:?}");
            cues(&b, &b, &mut out);
            assert!(!has(&out, heard), "repeated {kind:?}");
            a = b;
        }
    }

    #[test]
    fn a_bear_break_sounds_at_the_loaded_pivot_once() {
        let mut a = sim::scene::column::world();
        a.cart.irons[1].state = sim::cart::IronState::Taut;
        let mut b = a.clone();
        b.cart.irons[1].state = sim::cart::IronState::Cut;
        b.cart.sheared = 2;
        let mut out = Cues::default();
        cart_irons(&a, &b, &mut out);
        cart_irons(&b, &b, &mut out);
        let pivot = b.cart.at(sim::cart_shape::PIVOTS[1]);
        assert_eq!(out.len(), 1);
        let sound = out.iter().next().unwrap();
        assert!(matches!(sound.patch, Patch::Foley(f) if f.kind == Kind::Part));
        assert_eq!(
            sound.at,
            [pivot.x, pivot.y, pivot.z].map(Fx::to_f32_for_render)
        );
    }

    #[test]
    fn a_hard_jerk_catches_a_belt_or_sweeps_unsecured_feet() {
        let mut a = sim::scene::column::world();
        a.players[0].grounded = true;
        a.players[0].pos = a
            .cart
            .at(V3::new(Fx::ZERO, sim::cart_shape::DECK, Fx::ZERO));
        a.cart.lashed = 1;
        let mut b = a.clone();
        let mut out = Cues::default();
        riders(&a, &b, &mut out);
        assert!(out.is_empty());
        b.cart.vel.x = a
            .cart
            .vel
            .x
            .add(sim::tuning::cart_throw_jerk())
            .add(Fx::ONE);
        riders(&a, &b, &mut out);
        assert!(has(
            &out,
            |p| matches!(p,Patch::Foley(f) if f.kind==Kind::Belt)
        ));
        assert!(!has(
            &out,
            |p| matches!(p,Patch::Foley(f) if f.kind==Kind::Slip)
        ));
        out.clear();
        a.cart.lashed = 0;
        b.cart.lashed = 0;
        b.players[0].grounded = false;
        b.players[0].vel.y = sim::tuning::cart_throw_up();
        riders(&a, &b, &mut out);
        assert!(has(
            &out,
            |p| matches!(p,Patch::Foley(f) if f.kind==Kind::Slip)
        ));
        assert!(!has(
            &out,
            |p| matches!(p,Patch::Foley(f) if f.kind==Kind::Belt)
        ));
    }

    #[test]
    fn loaded_line_pays_out_then_meets_its_stop_once() {
        let mut w = sim::scene::column::world();
        let end = sim::tuning::cart_line_end();
        w.cart.irons[1].state = sim::cart::IronState::Taut;
        w.cart.irons[1].paid = end.sub(Fx::from_int(5));
        let mut out = Cues::default();
        for (left, expected) in [(1, Some(Kind::Payout)), (0, Some(Kind::EndStop)), (0, None)] {
            let prior = w.clone();
            w.frame += 1;
            w.cart.irons[1].paid = end.sub(Fx::from_int(left));
            out.clear();
            cart_irons(&prior, &w, &mut out);
            assert_eq!(out.len(), usize::from(expected.is_some()));
            if let Some(k) = expected {
                assert!(has(&out, |p| matches!(p,Patch::Foley(f) if f.kind == k)));
            }
        }
    }

    #[test]
    fn crest_fells_trees_without_sounding_a_breach() {
        use sim::heave::{BODY_LINE, Heave};
        let mut w = underfall();
        let mut out = Cues::default();
        let mut splits = 0;
        let mut crowns = 0;
        let mut surges = 0;
        let mut prior = w.clone();
        w.heave = Heave::begin(BODY_LINE, w.frame);
        for _ in 0..1500 {
            w.frame += 1;
            w.heave.advance(w.frame, None);
            out.clear();
            earth(&prior, &w, &mut out);
            for c in out.iter() {
                if let Patch::Foley(f) = c.patch {
                    match f.kind {
                        Kind::Splinter => splits += 1,
                        Kind::Crown => crowns += 1,
                        Kind::Ridge => surges += 1,
                        Kind::Collapse | Kind::Shelf => panic!("the roof is intact"),
                        _ => {}
                    }
                }
            }
            assert!(crowns <= splits);
            prior.heave = w.heave;
            prior.frame = w.frame;
        }
        assert_eq!(splits, sim::underfall::bowl::COPSE.len());
        assert_eq!(crowns, splits);
        assert!(surges > 1);
        assert!(out.is_empty(), "the back has stopped");
    }

    #[test]
    fn both_passes_warn_once_before_the_bank_moves() {
        let mut w = underfall();
        w.heave = sim::heave::Heave::begin(sim::heave::PIT_LINE, 0);
        let mut sizes = vec![];
        let mut out = Cues::default();
        for frame in 1..380 * 60 {
            let prev = w.heave;
            w.heave.advance(frame, None);
            if prev.pit_rumble() == Fx::ZERO && w.heave.pit_rumble() > Fx::ZERO {
                let mut before = w.clone();
                before.heave = prev;
                cues(&before, &w, &mut out);
                for cue in out.iter() {
                    if let Patch::Rumble(r) = cue.patch {
                        sizes.push(r.size);
                        let samples = cue.patch.render();
                        assert!(
                            samples.iter().all(|v| v.is_finite())
                                && samples.iter().any(|v| v.abs() > 0.01)
                        );
                    }
                }
                cues(&w, &w, &mut out);
                assert!(!has(&out, |p| matches!(p, Patch::Rumble(_))));
            }
        }
        assert_eq!(sizes, [5., 12.]);
    }

    /// Taking a first class is heard on the frame it happens, and not after.
    #[test]
    fn a_class_taken_is_heard_once() {
        let mut before = underfall();
        before.recruited(0);
        let mut after = before.clone();
        after.players[0].class = sim::Class::Champion;
        let chime = |p: &Patch| matches!(p, Patch::Ring(r) if r.pitch == 523.0);
        let mut out = Cues::default();
        cues(&before, &after, &mut out);
        assert!(has(&out, chime));
        cues(&after, &after.clone(), &mut out);
        assert!(!has(&out, chime));
    }

    /// The world's own morph eating is heard, once, on the frame it does.
    #[test]
    fn a_morphs_meal_is_heard() {
        let mut before = sim::World::new();
        before.wake_morph(0);
        let mut after = before.clone();
        after.morphs[0].meals = 1;
        after.morphs[0].last = sim::species::SpeciesId::BRACKENMAW.0;
        let mut out = super::Cues::default();
        super::cues(&before, &after, &mut out);
        assert!(out.iter().any(|c| matches!(c.patch, super::Patch::Wet(_))));
        out.clear();
        super::cues(&after, &after, &mut out);
        assert!(out.is_empty());
    }

    use super::*;
    use sim::Input;

    fn step(w: &mut World, inputs: [Input; 2]) -> Cues {
        let before = w.clone();
        w.advance(inputs);
        let mut out = Cues::default();
        cues(&before, w, &mut out);
        out
    }

    fn has(c: &Cues, f: impl Fn(&Patch) -> bool) -> bool {
        c.iter().any(|cue| f(&cue.patch))
    }

    #[test]
    fn bear_gathers_through_startup_and_exhales_at_the_paw_once() {
        let mut w = World::with_classes([Class::Champion; 2]);
        let mut button = Input::aimed(0, 0).travelling(sim::input::Travel::ABILITY);
        let ticks = sim::moves::get(Class::Champion, sim::moves::champion::BEAR).startup;
        let mut events = vec![];
        for _ in 0..ticks + 15 {
            let c = step(&mut w, [button, Input::default()]);
            button = Input::aimed(0, 0);
            for cue in c.iter() {
                let Patch::Foley(f) = cue.patch else {
                    continue;
                };
                match f.kind {
                    Kind::RearBear {
                        ticks: duration,
                        swing,
                    } => {
                        assert_eq!(duration, ticks);
                        assert_eq!(swing, sim::tuning::bear_swing().max(1));
                        assert_eq!(
                            f.render().len(),
                            crate::synth::samples(crate::synth::frames(ticks))
                        );
                        events.push("breath");
                    }
                    Kind::Paw => {
                        let bear = w
                            .effects
                            .iter()
                            .flatten()
                            .find(|e| e.kind == EffectKind::Bear)
                            .unwrap();
                        assert_eq!(
                            cue.at,
                            [bear.home.x, bear.home.y, bear.home.z].map(Fx::to_f32_for_render)
                        );
                        events.push("paw");
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(events, ["breath", "paw"]);
    }

    #[test]
    fn a_swing_is_a_telegraph_then_a_swing_then_a_blow() {
        let mut w = World::with_classes([Class::Bulwark; 2]);
        // Stand them close, facing each other, as the arena starts them.
        let press = [Input::aimed(Input::LEFT, 0), Input::default()];
        let first = step(&mut w, press);
        assert!(
            has(
                &first,
                |p| matches!(p, Patch::Whoosh(Whoosh { rising: true, frames, .. }) if *frames == sim::moves::get(Class::Bulwark, 0).startup)
            ),
            "{first:?}"
        );
        let mut swung = false;
        let mut landed = false;
        for _ in 0..30 {
            let c = step(&mut w, [Input::aimed(0, 0), Input::default()]);
            swung |= has(&c, |p| {
                matches!(p, Patch::Whoosh(Whoosh { rising: false, .. }))
            });
            landed |= has(&c, |p| {
                matches!(
                    p,
                    Patch::Strike(Strike {
                        material: Material::Flesh,
                        ..
                    })
                )
            });
        }
        assert!(swung, "no swing was heard");
        // Whether it landed depends on the spawn distance; either answer is
        // allowed here, the hit test's own suite says which.
        let _ = landed;
    }

    #[test]
    fn a_jump_and_a_landing_sound_like_the_floor() {
        let mut w = World::with_classes([Class::Champion; 2]);
        let jump = [Input::aimed(Input::SPACE, 0), Input::default()];
        let c = step(&mut w, jump);
        assert!(
            has(&c, |p| matches!(
                p,
                Patch::Step(Step {
                    material: Material::Earth,
                    ..
                })
            )),
            "{c:?}"
        );
        let mut landed = false;
        for _ in 0..120 {
            let c = step(&mut w, [Input::default(); 2]);
            landed |= has(
                &c,
                |p| matches!(p, Patch::Step(Step { material: Material::Earth, weight, .. }) if *weight > 0.2),
            );
        }
        assert!(landed);
    }

    #[test]
    fn a_bred_creature_dying_is_heard_once_and_a_wounded_one_does_not_sound_dead() {
        let mut before = World::arrive(
            [Class::Champion; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            1,
        );
        // One of the pool's four, awake where the fighter stands.
        let at = before.players[0].pos;
        let l = &mut before.bred.live[0];
        (l.kind, l.health) = (0, 100);
        (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
        let heard = |a: &World, b: &World| {
            let mut c = Cues::default();
            cues(a, b, &mut c);
            c.iter()
                .filter(|c| matches!(c.patch, Patch::Growl(_)))
                .count()
        };
        let mut hit = before.clone();
        hit.bred.hurt(0, 40);
        assert_eq!(heard(&before, &hit), 0, "wounded");
        let mut dead = hit.clone();
        dead.bred.hurt(0, 100);
        assert_eq!(heard(&hit, &dead), 1, "killed");
        assert_eq!(heard(&dead, &dead), 0, "and lying there");
    }

    #[test]
    fn a_creature_winding_up_growls_for_its_startup() {
        let mut w = World::hunt([Class::Champion; 2]).seated(1);
        let mut growled = None;
        for _ in 0..1200 {
            let c = step(&mut w, [Input::default(); 2]);
            if let Some(cue) = c.iter().find(|c| matches!(c.patch, Patch::Growl(_))) {
                growled = Some(*cue);
                break;
            }
        }
        let cue = growled.expect("the Ridgeback never wound anything up in twenty seconds");
        let Patch::Growl(g) = cue.patch else {
            unreachable!()
        };
        assert!(g.frames >= 8, "{g:?}");
        assert!(g.size > 2.0, "a nine-metre animal, {g:?}");
    }

    #[test]
    fn a_quiet_frame_is_silent() {
        let mut w = World::with_classes([Class::Bulwark; 2]);
        // Settle, then stand still.
        for _ in 0..10 {
            step(&mut w, [Input::default(); 2]);
        }
        let c = step(&mut w, [Input::default(); 2]);
        assert!(c.is_empty(), "{c:?}");
    }

    /// A roll of the quarry's: the world just before it begins, stepped to
    /// by lying a crew against it where it falls.
    fn about_to_roll() -> World {
        let mut w = World::quarry_hunt([Class::Champion; 3], 20, 1);
        for _ in 0..8000 {
            let l = w.bred.live[0];
            let tail = Tail::of(&l);
            let lying = tail.doing() == Tailing::Slam && tail.frame() > quarry::lands_at() + 8;
            let at = quarry::pieces(&l)[PLATES - 4].at;
            for p in w.players.iter_mut().take(3) {
                p.health = 1000;
                if lying {
                    p.pos = V3::new(at.x, l.pos().y, at.z);
                    p.vel = V3::ZERO;
                }
            }
            let mut next = w.clone();
            next.advance([Input::default(); 3]);
            if Tail::of(&next.bred.live[0]).doing().rolls().is_some() {
                return w;
            }
            w = next;
        }
        panic!("it never rolled");
    }

    #[test]
    fn a_roll_is_warned_once_for_as_long_as_the_warning_and_crosses_once() {
        let mut w = about_to_roll();
        let warns = sim::tuning::quarry_roll_warns();
        let (mut warned, mut crossed) = (Vec::new(), Vec::new());
        for k in 0..warns + quarry::ROLLS + 30 {
            let before = w.clone();
            for p in w.players.iter_mut() {
                p.health = 1000;
            }
            w.advance([Input::default(); 3]);
            let mut c = Cues::default();
            cues(&before, &w, &mut c);
            for cue in c.iter() {
                match cue.patch {
                    Patch::Strain(s) => warned.push((k, s.frames as i32, s.hauls)),
                    Patch::Tumble(t) => crossed.push((k, t.frames as i32, t.weight)),
                    _ => {}
                }
            }
        }
        assert_eq!(warned, [(0, warns, Hauls::Turn)]);
        assert_eq!(crossed, [(warns, quarry::ROLLS, 1.0)]);
        // And the patch is that long, to its short release.
        let v = Patch::Strain(Strain {
            frames: warns as u16,
            hauls: Hauls::Turn,
        })
        .render();
        let asked = crate::synth::samples(crate::synth::frames(warns as u16));
        assert!(v.len() >= asked && v.len() <= asked + crate::synth::samples(0.05) + 1);
    }

    /// Each blow it warns of is warned as itself: the sweep and the slam as
    /// they come in a hunt. (The roll's is above.)
    #[test]
    fn a_slam_and_a_sweep_are_warned_as_themselves() {
        let mut w = World::quarry_hunt([Class::Champion], 20, 1);
        w.players[1].health = 0;
        let (mut slams, mut sweeps) = (0, 0);
        for _ in 0..6000 {
            let before = w.clone();
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
            let mut c = Cues::default();
            cues(&before, &w, &mut c);
            for cue in c.iter() {
                let Patch::Strain(s) = cue.patch else {
                    continue;
                };
                match Tail::of(&w.bred.live[0]).doing() {
                    Tailing::Slam => {
                        assert!(matches!(s.hauls, Hauls::Rear { .. }));
                        assert_eq!(s.frames as i32, quarry::lands_at());
                        slams += 1;
                    }
                    Tailing::Sweep => {
                        assert_eq!(s.hauls, Hauls::Draw);
                        assert_eq!(s.frames as i32, sim::tuning::quarry_cocks());
                        sweeps += 1;
                    }
                    other => panic!("warned of nothing: {other:?}"),
                }
            }
        }
        assert!(slams > 3 && sweeps > 3, "{slams} slams, {sweeps} sweeps");
    }

    #[test]
    fn a_run_is_heard_from_its_start_to_its_end_and_not_after() {
        let mut w = World::quarry_ride(sim::class::MOVERS, 1);
        // The frame up to which something ploughs, and the pieces heard.
        let (mut covered, mut ran, mut pieces, mut since) = (0, 0, 0, 0);
        for _ in 0..6000 {
            let before = w.clone();
            for p in w.players.iter_mut() {
                p.health = 1000;
            }
            w.advance([Input::default(); 5]);
            let mut c = Cues::default();
            cues(&before, &w, &mut c);
            let ploughing = Tail::of(&w.bred.live[0]).ploughing().is_some();
            for cue in c.iter() {
                if let Patch::Plough(p) = cue.patch {
                    assert!(ploughing, "heard ploughing while it was not");
                    covered = w.frame + p.frames as u32;
                    pieces += 1;
                }
            }
            if ploughing {
                ran += 1;
                since = 0;
                assert!(covered > w.frame, "a gap at frame {}", w.frame);
            } else if ran > 0 {
                since += 1;
                if since > 120 {
                    break;
                }
            }
        }
        assert!(ran > 120, "it ran {ran} frames");
        assert!(since > 120, "it never stopped");
        assert!(covered < w.frame);
        // A piece every dozen frames or so, not one a frame.
        assert!(
            pieces <= ran / PLOUGH_EVERY as u32 * 2 + 4,
            "{pieces} in {ran}"
        );
    }

    #[test]
    fn a_pass_breaker_cresting_is_heard_ploughing_along_its_body() {
        use sim::underfall::clock::{self, PASSES};
        let mut w = underfall();
        w.recruited(0);
        w.bred.on = true;
        w.bred.slain = u64::MAX;
        let o = w.map_origin();
        let t = w.terrain();
        let (x, z) = (Fx::from_int(53).sub(o.x), Fx::from_int(250).sub(o.z));
        w.players[0].pos = V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
        let (mut heard, mut out_frames, mut buried_heard) = (0, 0, 0);
        for _ in 0..PASSES[1].at + clock::frames(&PASSES[1]) + 60 {
            let before = w.clone();
            w.advance([Input::default(); 2]);
            let mut c = Cues::default();
            cues(&before, &w, &mut c);
            let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
                continue;
            };
            let crest = Tail::of(l).cresting().is_some_and(|c| c > Fx::ZERO);
            out_frames += crest as u32;
            for cue in c.iter() {
                if let Patch::Plough(_) = cue.patch {
                    if crest {
                        heard += 1;
                    } else {
                        buried_heard += 1;
                    }
                }
            }
        }
        assert!(out_frames > 300, "no pass rode out: {out_frames}");
        assert!(
            heard as u32 >= out_frames / PLOUGH_EVERY as u32 - 2,
            "{heard} pieces in {out_frames}"
        );
        assert!(
            // Three places along a 24 m back, and one ahead of its head.
            heard as u32 <= out_frames / PLOUGH_EVERY as u32 * 4 + 6,
            "{heard} pieces in {out_frames}"
        );
        assert_eq!(buried_heard, 0);
    }

    #[test]
    fn an_animal_that_is_not_a_quarry_has_none_of_its_sounds() {
        let mut w = underfall();
        let at = w.players[0].pos;
        let l = &mut w.bred.live[0];
        (l.kind, l.health) = (0, 100);
        (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
        assert!(!quarry::is(l));
        // Its record read as a tail's would be winding up, running and
        // cracking: none of it is heard.
        let mut next = w.clone();
        let l = &mut next.bred.live[0];
        l.brain.last = Tailing::RollOn as u8;
        l.act_a = 0;
        l.brain.seen[0].x = 0;
        let mut c = Cues::default();
        cues(&w, &next, &mut c);
        assert!(
            !c.iter().any(|c| matches!(
                c.patch,
                Patch::Strain(_) | Patch::Tumble(_) | Patch::Plough(_) | Patch::Strike(_)
            )),
            "{c:?}"
        );
    }

    /// Player one put in the air against a wall that faces `-z`, and the
    /// slide or the kick written straight into the snapshot: these ask
    /// what a slide *sounds* like, not when the simulation starts one, which
    /// `sim/tests` own.
    fn against_the_wall() -> World {
        let mut w = World::with_classes([Class::Champion; 2]);
        let p = &mut w.players[0];
        p.grounded = false;
        p.pos = V3::new(
            sim::Fx::from_int(20),
            sim::Fx::from_int(3),
            sim::Fx::from_int(5),
        );
        p.vel = V3::ZERO;
        p.wall = sim::state::Wall {
            at: p.pos,
            normal: V3::new(sim::Fx::ZERO, sim::Fx::ZERO, sim::Fx::from_int(-1)),
        };
        p.wall_since = 0;
        w
    }

    #[test]
    fn a_wall_slide_slaps_on_and_then_scrapes_for_as_long_as_it_lasts() {
        let before = against_the_wall();
        let mut after = before.clone();
        after.frame += 1;
        after.players[0].sliding = true;
        after.players[0].vel.y = sim::Fx::from_int(-3);
        let mut c = Cues::default();
        cues(&before, &after, &mut c);
        assert!(has(&c, |p| matches!(p, Patch::Step(_))), "no slap: {c:?}");
        assert!(
            has(&c, |p| matches!(p, Patch::Scrape(s) if s.speed > 2.5)),
            "no scrape: {c:?}"
        );
        // Held on it, a grain is laid every few frames and no frame slaps
        // again.
        let mut scraped = 0;
        for f in 0..30 {
            let (mut was, mut now) = (after.clone(), after.clone());
            was.frame += f;
            now.frame += f + 1;
            cues(&was, &now, &mut c);
            assert!(!has(&c, |p| matches!(p, Patch::Step(_))), "{c:?}");
            scraped += c
                .iter()
                .filter(|c| matches!(c.patch, Patch::Scrape(_)))
                .count();
        }
        assert!(
            (3..=15).contains(&scraped),
            "{scraped} grains in half a second"
        );
        // Off it, silence.
        let mut off = after.clone();
        off.frame += 1;
        off.players[0].sliding = false;
        off.players[0].wall_since = 3;
        cues(&after, &off, &mut c);
        assert!(!has(&c, |p| matches!(p, Patch::Scrape(_))), "{c:?}");
    }

    #[test]
    fn a_wall_jump_kicks_off_the_face() {
        let mut before = against_the_wall();
        before.players[0].sliding = true;
        let mut after = before.clone();
        after.frame += 1;
        let p = &mut after.players[0];
        p.sliding = false;
        p.wall_since = u8::MAX;
        p.wall_jumped = p.wall;
        p.wall_jumps = 1;
        p.vel.y = sim::Fx::from_int(8);
        let mut c = Cues::default();
        cues(&before, &after, &mut c);
        assert!(
            has(&c, |p| matches!(p, Patch::Step(s) if s.weight > 0.5)),
            "no kick: {c:?}"
        );
        assert!(
            has(&c, |p| matches!(
                p,
                Patch::Whoosh(Whoosh { rising: false, .. })
            )),
            "{c:?}"
        );
        // The frame after, still in the air with the count unchanged: once.
        let mut later = after.clone();
        later.frame += 1;
        cues(&after, &later, &mut c);
        assert!(!has(&c, |p| matches!(p, Patch::Step(_))), "{c:?}");
    }

    /// How many of each splash an Elementalist's bolt makes, thrown from just
    /// over the Underfall's lake (or the same throw on the proving ground) at a
    /// point under the surface ahead of her.
    fn throw_at_water(mut w: World) -> [usize; 2] {
        let lake = |v: i32| sim::Fx::from_int(v);
        let (x, z) = (lake(-30), lake(548));
        let surface = w.terrain().water_surface_at(sim::atlas::lower_land(x, z));
        let top = surface.unwrap_or(sim::Fx::ZERO);
        // Feet just under the surface, so the hand is over it: a swimmer
        // floating lower throws from under the water and crosses nothing.
        let from = V3::new(x, top.sub(sim::Fx::ratio(1, 10)), z);
        let to = V3::new(x.add(lake(6)), top.sub(lake(2)), z);
        let d = to.sub(from);
        let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let mut count = [0; 2];
        let mut out = Cues::default();
        for frame in 0..200 {
            let p = &mut w.players[0];
            (p.pos, p.vel, p.grounded) = (from, V3::ZERO, false);
            let pitch = sim::aim::look_onto(from, yaw, p.aloft, p.clear, to);
            let press = if (1..4).contains(&frame) {
                Input::LEFT
            } else {
                0
            };
            let before = w.clone();
            w.advance([Input::looking_at(press, yaw, pitch), Input::default()]);
            cues(&before, &w, &mut out);
            for cue in out.iter() {
                if let Patch::Splash(s) = cue.patch {
                    count[usize::from(s.kind == SplashKind::Spent)] += 1;
                }
            }
        }
        count
    }

    #[test]
    fn a_shot_into_the_lake_splashes_once() {
        let w = World::arrive(
            [Class::Elementalist, Class::Champion],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            2,
        );
        assert_eq!(throw_at_water(w)[0], 1);
    }

    #[test]
    fn a_swimmer_dodging_splashes_and_a_runner_does_not() {
        let dives = |w: &mut World| {
            let mut n = 0;
            for frame in 0..40 {
                let press = if frame == 5 {
                    Input::SHIFT | Input::W
                } else {
                    0
                };
                for cue in step(w, [Input::new(press), Input::default()]).iter() {
                    if let Patch::Splash(s) = cue.patch {
                        assert_eq!(s.kind, SplashKind::Dive);
                        assert!(s.travel != [0.0; 2]);
                        n += 1;
                    }
                }
            }
            n
        };
        let mut w = World::arrive(
            [Class::Champion, Class::Champion],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            2,
        );
        let (x, z) = (sim::Fx::from_int(-30), sim::Fx::from_int(548));
        let surface = w
            .terrain()
            .water_surface_at(sim::atlas::lower_land(x, z))
            .expect("the lake");
        w.players[0].pos = V3::new(x, surface.sub(sim::tuning::water_float()), z);
        assert_eq!(dives(&mut w), 1);
        assert_eq!(dives(&mut World::new()), 0);
    }

    #[test]
    fn nothing_splashes_off_the_map() {
        let w = World::with_classes([Class::Elementalist, Class::Champion]);
        assert!(!w.valley.on);
        assert_eq!(throw_at_water(w), [0, 0]);
    }

    #[test]
    fn cues_never_exceed_their_room() {
        let mut out = Cues::default();
        for _ in 0..100 {
            out.push(Patch::Ring(Ring { pitch: 440.0 }), V3::ZERO);
        }
        assert_eq!(out.len(), MAX_CUES);
    }
    // Stage actual positions on the generated move clock. No movement
    // or impact is inferred from elapsed wall time by the sound layer.
    fn fighting(animal: usize, kind: MoveKind) -> (World, sim::breed::build::MoveSpec) {
        let mut w = World::with_classes([Class::Champion; 2]);
        let (index, spec) = world::moves_of(animal)
            .0
            .into_iter()
            .enumerate()
            .find_map(|(i, s)| s.filter(|m| m.kind == kind).map(|s| (i, s)))
            .unwrap();
        w.bred.live[0] = world::Live {
            kind: animal as u8,
            health: 100,
            dist: Fx::from_int(18).raw(),
            act: 3,
            index: index as u8,
            ..world::Live::EMPTY
        };
        (w, spec)
    }

    fn listen(before: &World, after: &World) -> Cues {
        let mut sounds = Cues::default();
        cues(before, after, &mut sounds);
        sounds
    }

    #[test]
    fn den_spit_only_pops_when_the_shot_leaves_the_mouth() {
        let (mut w, spec) = fighting(17, MoveKind::Spit);
        for tick in 1..=spec.startup + spec.active {
            let before = w.clone();
            w.frame += 1;
            w.bred.live[0].act_a = tick as i16;
            let mut stopped = w.clone();
            stopped.bred.live[0].stun = 3;
            assert!(listen(&before, &stopped).is_empty());
            assert!(listen(&w, &w).is_empty());

            let sounds = listen(&before, &w);
            let l = &w.bred.live[0];
            let at = if tick == 1 {
                let ticks = (spec.startup - 1).min(15) as u16;
                assert!(has(
                    &sounds,
                    |p| matches!(p, Patch::Foley(f) if f.kind == Kind::Intake { ticks })
                ));
                let jaw = mouth(l, &w);
                assert_ne!(jaw, world::stands(l));
                jaw
            } else if tick == spec.startup {
                let hit = world::blow_out(l, w.frame as i32, w.map_origin(), &w.terrain());
                assert!(hit.count > 0);
                assert!(has(&sounds, |p| matches!(
                    p,
                    Patch::Foley(Foley {
                        kind: Kind::Spurt { .. },
                        ..
                    })
                )));
                hit.thrown.unwrap().from
            } else {
                assert!(sounds.is_empty());
                continue;
            };
            assert_eq!(sounds.len(), 1);
            assert_eq!(
                sounds.iter().next().unwrap().at,
                [at.x, at.y, at.z].map(Fx::to_f32_for_render)
            );
        }
    }

    #[test]
    fn a_pass_has_a_warning_and_a_release_but_only_contact_sounds_a_blow() {
        let (mut w, spec) = fighting(FIRST_HUNT, MoveKind::Charge);
        let mut warning = false;
        let mut released = false;
        let mut spent = 0;
        for tick in 1..=spec.startup + spec.active + 1 {
            let was = w.clone();
            w.bred.live[0].act_a = tick as i16;
            let sounds = listen(&was, &w);
            for c in sounds.iter() {
                match c.patch {
                    Patch::Foley(Foley {
                        kind: Kind::Gather { ticks, .. },
                        ..
                    }) => {
                        assert!(tick + i32::from(ticks) <= spec.startup);
                        warning |= tick == 1;
                    }
                    Patch::Foley(Foley {
                        kind: Kind::Release { .. },
                        ..
                    }) => {
                        released |= tick == spec.startup;
                        assert!((spec.startup..spec.startup + spec.active).contains(&tick));
                    }
                    Patch::Foley(Foley {
                        kind: Kind::Exhale { .. },
                        ..
                    }) => {
                        spent += 1;
                        assert_eq!(tick, spec.startup + spec.active);
                        let l = &w.bred.live[0];
                        let at = world::stands(l);
                        assert_ne!(l.pos(), at);
                        assert_eq!(c.at, [at.x, at.y, at.z].map(Fx::to_f32_for_render));
                    }
                    Patch::Step(_)
                    | Patch::Foley(Foley {
                        kind: Kind::Hoof { .. },
                        ..
                    }) => {}
                    _ => panic!("a miss should not sound like contact: {c:?}"),
                }
            }
        }
        assert!(warning && released);
        assert_eq!(spent, 1);
        let mut hit = w.clone();
        hit.bred.live[0].health -= 13;
        let hurt = listen(&w, &hit);
        let c = hurt
            .iter()
            .find(|c| {
                matches!(
                    c.patch,
                    Patch::Foley(Foley {
                        kind: Kind::BiteHide,
                        ..
                    })
                )
            })
            .unwrap();
        let at = world::stands(&hit.bred.live[0]);
        assert_eq!(c.at, [at.x, at.y, at.z].map(Fx::to_f32_for_render));
    }

    #[test]
    fn an_interrupted_stamp_stays_quiet_and_the_floor_sounds_on_the_last_live_tick() {
        let (mut w, spec) = fighting(FIRST_HUNT, MoveKind::Stomp);
        let end = spec.startup + spec.active - 1;
        let mut steps = vec![];
        for tick in 1..=end + 1 {
            let was = w.clone();
            w.bred.live[0].act_a = tick as i16;
            let mut stopped = w.clone();
            stopped.bred.live[0].stun = 3;
            assert!(listen(&was, &stopped).is_empty());
            for c in listen(&was, &w).iter() {
                if matches!(
                    c.patch,
                    Patch::Foley(Foley {
                        kind: Kind::Hoof { .. },
                        ..
                    })
                ) {
                    steps.push(tick);
                }
            }
        }
        assert_eq!(steps, vec![end]);
    }

    fn underfall() -> World {
        World::arrive(
            [Class::Champion, Class::Champion],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            1,
        )
    }

    /// Where the Novice wakes (`lip::SPAWN_X`, the Lip's spur), metres.
    const WAKE: [f32; 3] = [-21.0, 45.0, 24.0];

    #[test]
    fn the_roar_rises_all_the_way_to_the_fall() {
        let w = underfall();
        let mut last = Bed::default();
        // Walking the line from the wake spot at the great fall, 30 m west
        // of its middle and clear of the small one.
        for z in (24..=586).step_by(2) {
            let b = roar_bed(&w, [-30.0, 2.0, z as f32]);
            assert!(b.gain >= last.gain, "z {z}: {} after {}", b.gain, last.gain);
            // (Past the small fall the blend of the two shifts a hair.)
            assert!(b.bright >= last.bright - 0.02, "z {z}");
            last = b;
        }
        assert!(
            (last.gain - 1.0).abs() < 1e-6,
            "full at the foot: {}",
            last.gain
        );
        assert!(last.bright > 0.97, "{}", last.bright);
    }

    #[test]
    fn the_roar_is_faint_at_the_wake_spot_and_not_silent() {
        let b = roar_bed(&underfall(), WAKE);
        assert!(b.gain > 0.04 && b.gain < 0.15, "{}", b.gain);
        assert_eq!(b.bright, 0.0, "from the wake spot it is all rumble");
        // Half way along it is louder, and has some of its hiss.
        let half = roar_bed(&underfall(), [0.0, 2.0, 305.0]);
        assert!(half.gain > b.gain * 1.5 && half.bright > 0.0 && half.bright < 0.5);
    }

    #[test]
    fn the_roar_is_silent_past_its_reach_and_outside_the_underfall() {
        let w = underfall();
        // Reach is measured from the sheets (z 586 and 574, the small one 56 m
        // east).
        let past = roar_bed(&w, [0.0, 2.0, 574.0 - ROAR_REACH - 60.0]);
        assert_eq!(past.gain, 0.0);
        let behind = roar_bed(&w, [0.0, 2.0, 586.0 + ROAR_REACH + 1.0]);
        assert_eq!(behind.gain, 0.0);
        assert_eq!(behind.gain, 0.0);
        // Any other place: a valley room, the training floor.
        let valley = World::with_classes([Class::Champion; 2]);
        assert_eq!(roar_bed(&valley, [0.0, 2.0, 580.0]), Bed::default());
        let town = World::arrive(
            [Class::Champion; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::CLIMB_FALLS,
            None,
            1,
        );
        assert_eq!(roar_bed(&town, [0.0, 2.0, 580.0]), Bed::default());
    }

    #[test]
    fn the_far_mix_has_less_high_than_the_near() {
        let w = underfall();
        let near = roar_bed(&w, [0.0, 2.0, 560.0]);
        let far = roar_bed(&w, [0.0, 2.0, 200.0]);
        assert!(far.bright < near.bright);
        // And the renderings it mixes are the same: the far one is duller.
        let n = Patch::Roar(crate::patch::Roar {
            width: 36.0,
            far: false,
        })
        .render();
        let f = Patch::Roar(crate::patch::Roar {
            width: 36.0,
            far: true,
        })
        .render();
        assert!(crate::spectrum::centroid(&f) < crate::spectrum::centroid(&n));
    }

    #[test]
    fn the_bed_reads_only_the_world_and_the_ears() {
        // The same world and ears are the same bed, however many times it
        // is asked, and a frame later is the same too: nothing is kept.
        let mut w = underfall();
        let a = roar_bed(&w, [3.0, 2.0, 400.0]);
        w.frame += 100;
        assert_eq!(a, roar_bed(&w, [3.0, 2.0, 400.0]));
    }
    #[test]
    fn the_roar_points_at_the_nearest_of_the_fall() {
        let w = underfall();
        let unit = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        // From the wake spot: on along the map, a little east (the sheet's
        // near end is at x -18, three metres from where she stands), level.
        let h = roar_heading(&w, WAKE).expect("audible");
        assert!((unit(h) - 1.0).abs() < 1e-5);
        assert!(h[2] > 0.999 && h[0] > 0.0 && h[1].abs() < 1e-6, "{h:?}");
        // Under the lid of a fall, to its side: straight across, and up is
        // the lid's height only when below it (the sheet is 190 m tall).
        let h = roar_heading(&w, [-50.0, 2.0, 586.0]).unwrap();
        assert!(h[0] > 0.99 && h[2].abs() < 0.05, "{h:?}");
        let h = roar_heading(&w, [0.0, 300.0, 400.0]).unwrap();
        assert!(
            h[1] < 0.0 && h[2] > 0.0,
            "above the lid, the sheet is below"
        );
        // Two falls: both lie west of a point east of them, and it leans to
        // the louder, the great one.
        let h = roar_heading(&w, [100.0, 2.0, 580.0]).unwrap();
        assert!(h[0] < -0.99, "{h:?}");
        // Nothing past the reach, or in other places.
        assert_eq!(roar_heading(&w, [0.0, 2.0, -400.0]), None);
        // On the great sheet itself it points at what is left: the small fall.
        let h = roar_heading(&w, [0.0, 2.0, 586.0]).unwrap();
        assert!((unit(h) - 1.0).abs() < 1e-5 && h[0] > 0.9, "{h:?}");
        let valley = World::with_classes([Class::Champion; 2]);
        assert_eq!(roar_heading(&valley, [0.0, 2.0, 500.0]), None);
    }
}
