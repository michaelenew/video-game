//! **Where each morph stands** (2026-10-19): the bag and the morphs moved
//! out of the shared world, and where they walk is this game's, worked out
//! every frame from the world and drawn (`keep`).
//!
//! The rule -- close at peace, tucked in when wary, hidden from what is after
//! you (2026-12-22) -- is `tend::walk`, the same one the rig's morph follows.
//! This file gives it each morph's body and gait, turns its fixed point into
//! what is drawn, and gets it up and down ledges (`sim::breed::climb`).

use bevy::prelude::*;
use sim::breed::{locomotion, posture};
use sim::state::MAX_PLAYERS;
use tend::walk::{Body, Walker};

/// One seat's morph, in the world's coordinates.
#[derive(Clone, Copy, Default, Debug)]
pub struct Heel {
    /// On the floor.
    pub at: Vec3,
    /// Turns from `+x` toward `+z`.
    pub facing: f32,
    /// Where in its stride, nought to one.
    pub phase: f32,
    /// Moving this frame.
    pub going: bool,
    /// Put beside its player yet: false outside the valley.
    pub placed: bool,
    /// Hiding: held low.
    pub low: bool,
    /// **Getting up a ledge or down off one** (2026-10-21,
    /// `sim::breed::climb`): drawn from where it started, and moved on to
    /// the top when it is done.
    pub climb: Option<Climb>,
}

/// A morph getting up or down: how far (below nothing, down), how long it
/// has been at it and how long it takes, in seconds, and how far forward it
/// goes.
#[derive(Clone, Copy, Default, Debug)]
pub struct Climb {
    pub rise: f32,
    pub t: f32,
    pub total: f32,
    pub advance: f32,
}

impl Climb {
    /// How far through it is, nought to one, as the drive takes it.
    pub fn progress(&self) -> sim::Fx {
        fx((self.t / self.total.max(1e-3)).clamp(0.0, 1.0))
    }
}

/// A walk and the body it was worked out for, once there is one.
type Walked = Option<((u64, i32, u8), Walk)>;

#[derive(Resource, Default)]
pub struct Heels {
    pub seat: [Heel; MAX_PLAYERS],
    /// Each seat's walker: its mood and where it is going.
    walker: [Walker; MAX_PLAYERS],
    /// Each seat's walk and size, and the body they were worked out for.
    walk: [Walked; MAX_PLAYERS],
    /// Where the world's coordinates were last frame.
    origin: Option<Vec3>,
}

fn v3(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

pub fn fx(v: f32) -> sim::Fx {
    sim::Fx::from_raw((v * 65536.0).round() as i32)
}

fn fx3(v: Vec3) -> sim::V3 {
    sim::V3::new(fx(v.x), fx(v.y), fx(v.z))
}

impl Heels {
    /// **Hiding, out of a feeding's reach of `from`**: how far off, metres.
    pub fn hiding_from(&self, seat: usize, from: Vec3) -> Option<f32> {
        let h = self.seat[seat];
        let radius = self.walk[seat].map_or(0.0, |(_, w)| w.radius);
        let gap = Vec2::new(h.at.x - from.x, h.at.z - from.z).length();
        let reach = sim::tuning::morph_reach().to_f32_for_render() + radius;
        (h.placed && h.low && gap > reach).then_some(gap)
    }
}

/// Neither the recorded crew nor the solo ambush hunter borrows a valley pet.
fn underfall_hunters(w: &sim::World, scene: Option<sim::replay::Scene>) -> bool {
    use sim::replay::Scene;
    if matches!(scene, Some(Scene::Ambush { .. })) {
        return true;
    }
    w.arena == sim::underfall::START
        && w.cart.there
        && matches!(
            scene,
            Some(Scene::Column | Scene::Approach | Scene::Opening(_))
        )
}

/// Each seat's morph moved on a frame.
pub fn follow(
    sim: Res<crate::Sim>,
    keeping: Res<crate::bag::Keeping>,
    time: Res<Time>,
    mut heels: ResMut<Heels>,
    mut opened: Local<u32>,
) {
    // Another game was opened (`crate::open`): its morph starts beside its
    // own player, not wherever the last one stood.
    if std::mem::replace(&mut *opened, sim.opened) != sim.opened {
        *heels = Heels::default();
    }
    let w = &sim.cur;
    let scene = sim
        .playing
        .as_ref()
        .map_or(sim.tape.start.scene, |p| p.tape.start.scene);
    let hunters = underfall_hunters(w, scene);
    let Heels {
        seat,
        walker,
        walk,
        origin,
    } = &mut *heels;
    // The world moved into the next place's coordinates: what is drawn
    // moves with it (a walker does so for itself).
    let o = v3(w.map_origin());
    if let Some(last) = origin.replace(o)
        && last != o
    {
        for h in seat.iter_mut() {
            h.at += last - o;
        }
    }
    let seats = (w.seats as usize).clamp(1, MAX_PLAYERS);
    let dt = time.delta_secs().min(0.1);
    for (i, h) in seat.iter_mut().enumerate() {
        if !w.valley.on || i >= seats || (hunters && !w.morphs[i].has) {
            h.placed = false;
            walker[i].placed = false;
            continue;
        }
        // Never borrow a valley pet for a solo Story hunter. Until the
        // Recruit reaches out, the same unformed body waits at the wagon.
        if !w.morphs[i].has && (sim.camp.is_some() || w.harrow_hunt_laid()) {
            walker[i].placed = false;
            *h = Heel::default();
            if i == 0
                && sim.morph.is_some()
                && let Some(at) = w.waiting_morph(i)
            {
                h.placed = true;
                h.at = v3(at);
                let to = v3(w.players[i].pos) - h.at;
                h.facing = -to.x.atan2(to.z) / std::f32::consts::TAU;
            }
            continue;
        }
        // **A seat whose morph is in the world** (`--morph`, and PLAY) is
        // walked by `tend::Kept`, the same walker the rig reads: this only
        // takes where it stands and how it goes, and draws the real body
        // (2026-12-28: it was a ball), so there is one morph a seat, not two.
        if w.morphs[i].has {
            walker[i].placed = false;
            let Some(k) = sim
                .morph
                .as_ref()
                .filter(|k| k.seat == i && k.walker.placed)
            else {
                h.placed = false;
                continue;
            };
            let m = &w.morphs[i].morph;
            let key = (m.genome.fingerprint(), m.growth.raw(), m.heft);
            let gait = match walk[i] {
                Some((kk, gait)) if kk == key => gait,
                _ => {
                    let gait = Walk::of(m);
                    walk[i] = Some((key, gait));
                    gait
                }
            };
            h.placed = true;
            h.climb = None;
            h.at = v3(k.at);
            h.going = k.walker.going;
            h.low = k.walker.low();
            h.facing = k.walker.facing.to_f32_for_render();
            if h.going {
                let urge = k.walker.urge.to_f32_for_render().clamp(0.0, 3.0);
                h.phase = (h.phase + dt / gait.stride * urge).fract();
            }
            continue;
        }
        // Its walk, worked out once each time its body changes.
        let m = &keeping.held().morphs[i];
        let key = (m.genome.fingerprint(), m.growth.raw(), m.heft);
        let gait = match walk[i] {
            Some((k, gait)) if k == key => gait,
            _ => {
                let gait = Walk::of(m);
                walk[i] = Some((key, gait));
                gait
            }
        };
        let r = &mut walker[i];
        // Getting up or down: it finishes that before it follows again.
        if let Some(c) = h.climb.as_mut() {
            c.t += dt;
            if c.t >= c.total {
                let turned = h.facing * std::f32::consts::TAU;
                let dir = Vec3::new(turned.cos(), 0.0, turned.sin());
                h.at += dir * c.advance;
                h.at.y += c.rise;
                h.climb = None;
                r.follow_origin(w);
                r.at = fx3(h.at);
            }
            continue;
        }
        let was = r.placed.then_some(h.at);
        let loose = w.loose.iter().flatten().map(|l| l.at);
        let body = Body {
            radius: fx(gait.radius),
            pace: fx(gait.speed),
        };
        // The words are the rig's; here the picture tells it.
        let _ = r.step(w, i, body, loose);
        let at = v3(r.at);
        h.placed = true;
        h.going = r.going;
        h.low = r.low();
        h.facing = r.facing.to_f32_for_render();
        if r.going {
            let urge = r.urge.to_f32_for_render().clamp(0.0, 3.0);
            h.phase = (h.phase + dt / gait.stride * urge).fract();
        }
        // A ledge, or a drop, is got up or down
        // (`sim::breed::climb::meets`) rather than popped onto.
        let rise = at.y - was.map_or(at.y, |w| w.y);
        let rates = sim::breed::climb::Rates::tuned();
        match was.zip(sim::breed::climb::meets(&gait.build, &rates, fx(rise))) {
            Some((was, true)) if h.going => {
                h.at = was;
                h.going = false;
                h.climb = Some(Climb {
                    rise,
                    t: 0.0,
                    total: sim::breed::climb::frames(&rates, fx(rise)) as f32 / sim::TICK_HZ as f32,
                    advance: sim::breed::climb::advance(&gait.build).to_f32_for_render(),
                });
                r.at = fx3(was);
            }
            _ => h.at = at,
        }
    }
}

/// How a morph walks, and how much room it takes.
#[derive(Clone, Copy, Debug)]
pub struct Walk {
    /// Metres a second.
    speed: f32,
    /// Seconds a stride.
    stride: f32,
    /// How far its body reaches from where it stands, on the flat, metres.
    radius: f32,
    /// What getting up and down needs of it (`sim::breed::climb::build`).
    build: sim::climb::Build,
}

impl Walk {
    fn of(m: &sim::breed::morph::Morph) -> Walk {
        let g = m.shown();
        let q = posture::posture(&g);
        let gait = locomotion::at(&g, &q, sim::Fx::ratio(1, 2));
        let body = sim::breed::build::body_in(&g, &q);
        let radius = (0..body.part_count)
            .map(|i| {
                let c = body.centre(i);
                let d = body.parts[i].shape.max.sub(body.parts[i].shape.min);
                let half = d.x.max(d.y).max(d.z).to_f32_for_render() / 2.0;
                Vec2::new(c.x.to_f32_for_render(), c.z.to_f32_for_render()).length() + half
            })
            .fold(0.0, f32::max);
        Walk {
            speed: gait.speed.to_f32_for_render().max(1.0),
            stride: gait.cycle.clamp(8, 240) as f32 / locomotion::FPS as f32,
            radius,
            build: sim::breed::climb::build(&g, &q),
        }
    }
}

/// Its stride, as the builder takes it.
pub fn phase(h: &Heel) -> sim::Fx {
    fx(h.phase)
}

#[cfg(test)]
mod tests {
    use super::underfall_hunters;
    use sim::{
        Class, World,
        replay::Start,
        scene::{SHOWN, column},
    };

    #[test]
    fn no_borrowed_followers_for_the_recorded_crew() {
        for start in [column::world, column::approach, || World::bowl_intro(SHOWN)] {
            let w = start();
            assert!(w.valley.on);
            assert!(underfall_hunters(&w, Start::of(&w).scene));
            assert!(!underfall_hunters(&w, None));
        }
        let hunt = World::quarry_ambush([Class::Champion], 24, 1);
        assert!(underfall_hunters(&hunt, Start::of(&hunt).scene));
        let pit = World::arrive(
            [Class::Recruit; 2],
            sim::valley::Journey::default(),
            sim::underfall::START,
            None,
            1,
        );
        assert!(!underfall_hunters(&pit, Start::of(&pit).scene));
        assert!(pit.waiting_morph(0).is_some());
    }
}
