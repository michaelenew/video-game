//! Debug overlay.
//!
//! Tuning happens where you play, so the things the browser frame-data tool
//! shows have to exist here too: hitboxes, guard arcs, the shield, and where
//! each fighter is facing.
//!
//! Toggle with F1.

use bevy::prelude::*;
use sim::class::Mechanic;
use sim::effects::EffectKind;
use sim::state::Action;
use view::Frame;

#[derive(Resource)]
pub struct ShowDebug(pub bool);

impl Default for ShowDebug {
    fn default() -> Self {
        // On by default under DEMO so headless screenshots show the overlay,
        // and always under `--dev`.
        ShowDebug(
            crate::dev_mode() || crate::platform::env("DEBUG_OVERLAY").as_deref() == Some("1"),
        )
    }
}

const HITBOX: Color = Color::srgb(1.0, 0.23, 0.31);
/// An overhead: it passes over anyone crouching.
const OVERHEAD: Color = Color::srgb(1.0, 0.62, 0.20);
const HURTBOX: Color = Color::srgb(0.45, 0.72, 1.0);
/// Crouching, so overheads miss.
const DUCKED: Color = Color::srgb(0.30, 0.50, 0.78);
const GUARD: Color = Color::srgb(0.21, 0.82, 0.63);
const PARRY: Color = Color::srgb(0.48, 1.0, 0.81);
const FACING: Color = Color::srgb(0.85, 0.88, 0.95);
const SHIELD: Color = Color::srgb(0.98, 0.78, 0.35);
/// The last frame of the Dual mage's wing, which hits harder. Its own colour
/// because landing it is a timing decision, and a decision you cannot see the
/// result of is not one you can learn.
const SWEET: Color = Color::srgb(1.0, 0.94, 0.42);
/// Persistent effects. A fire pillar and a drain field are hitboxes that
/// outlive their move, so they are drawn in the hitbox family of colours.
const PILLAR: Color = Color::srgb(1.0, 0.55, 0.15);
const FIELD: Color = Color::srgb(0.85, 0.20, 0.35);
/// The Reaver's marks on a body.
const MARK: Color = Color::srgb(0.62, 0.40, 0.95);

pub fn draw(show: Res<ShowDebug>, sim: Res<crate::Sim>, mut gizmos: Gizmos) {
    if !show.0 {
        return;
    }
    let frame: Frame = view::interpolate(&sim.prev, &sim.cur, sim.clock.alpha());
    let ground = sim.cur.terrain();

    for (i, p) in frame.players.iter().enumerate() {
        let pos = Vec3::from_array(p.pos);
        let facing = Vec3::from_array(p.facing);
        let centre = pos + Vec3::Y * 0.9;

        // Hurtbox. Drawn always, and drawn because the hit test adds the
        // defender's body radius to the attack radius -- so "do these two
        // cylinders touch" is precisely "does this connect". Showing only the
        // attack circle would make every hitbox look smaller than it acts.
        let ducked = sim.cur.players[i].crouching;
        cylinder(
            &mut gizmos,
            pos,
            body_radius(),
            body_height(),
            if ducked { DUCKED } else { HURTBOX },
        );
        gizmos.line(centre, centre + facing * 1.2, FACING);

        // The Reaver's marks on this body, one ring each over the head: the
        // count the cash-in will spend, read from the same field it reads.
        let marks = sim.cur.players[i].marks;
        for k in 0..marks {
            let top = pos + Vec3::Y * (body_height() + 0.35 + 0.12 * k as f32);
            gizmos.circle(
                Isometry3d::new(top, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                0.2,
                MARK,
            );
        }

        // The live attack volume, straight from the simulation rather than
        // rebuilt here. Only during active frames: if you can see it, it is out.
        if let Some(hb) = sim::state::hitbox(&sim.cur.players[i]) {
            // The sweet spot -- the last frame of the Dual mage's auto, which
            // hits harder -- gets its own colour wherever it is drawn, because
            // "did that connect on the sweet spot" is exactly the question this
            // overlay exists to answer.
            let colour = if hb.sweet {
                SWEET
            } else {
                hitbox_colour(hb.hits_crouching, hb.spent)
            };
            let radius = hb.radius.to_f32_for_render();
            if hb.flat {
                // A cylinder, not a sphere, for the moves that still use the
                // flat rule. Their test compares *flat* distance and says
                // nothing about height -- you cannot duck under one of these
                // or jump over it, only out-range it, and whether an overhead
                // beats a crouch is a property of the move rather than of its
                // geometry. A sphere would imply a vertical extent the rules
                // do not have.
                // A strip (the Reave's, reaching back to her body) is drawn
                // as its two ends and its middle, which is what it is tested
                // as: the floor distance to the line between them.
                for end in [hb.from, hb.centre(), hb.to] {
                    let at = Vec3::new(v3(end).x, pos.y, v3(end).z);
                    cylinder(&mut gizmos, at, radius, body_height(), colour);
                    if hb.from == hb.to {
                        break;
                    }
                }
            } else if hb.is_a_beam() && hb.radius.to_f32_for_render() < 0.35 {
                // A line, drawn as the line it is: from where the shot leaves
                // her to wherever it stopped, at whatever angle it was fired.
                // Drawing this as an upright cylinder sitting at a point --
                // which is what it used to be -- said the shot went a fixed
                // distance along the ground no matter where you aimed, which
                // was both what it looked like and what it did.
                beam(&mut gizmos, v3(hb.from), v3(hb.to), radius, colour);
            } else {
                // A capsule, drawn in three dimensions because it is tested in
                // three: the Champion's swings have a top and a bottom, which
                // is the whole reason an aerial can miss someone standing
                // underneath it.
                capsule(&mut gizmos, v3(hb.from), v3(hb.to), radius, colour);
            }
        }

        // Guard arc: 120 degrees, and brighter during the parry window.
        if let Action::Guard { held } = p.action {
            let parrying = held < sim::state::parry_window();
            let colour = if parrying { PARRY } else { GUARD };
            let base = facing.z.atan2(facing.x);
            let steps = 14;
            let mut prev = None;
            for s in 0..=steps {
                let a = base - std::f32::consts::FRAC_PI_3
                    + (s as f32 / steps as f32) * (2.0 * std::f32::consts::FRAC_PI_3);
                let point = centre + Vec3::new(a.cos(), 0.0, a.sin()) * 1.5;
                if let Some(q) = prev {
                    gizmos.line(q, point, colour);
                }
                prev = Some(point);
            }
            gizmos.line(centre, centre + facing * 1.5, colour);
        }

        // The thrown shield's own volume, from the simulation: the stretch
        // it flew this frame, as thick as the shield -- what a creature and a
        // critter are struck by.
        if let Some(hb) = sim::state::shield_hitbox(&sim.cur.players[i]) {
            let colour = hitbox_colour(hb.hits_crouching, hb.spent);
            let radius = hb.radius.to_f32_for_render();
            capsule(&mut gizmos, v3(hb.from), v3(hb.to), radius, colour);
        }

        // The class mechanic, wherever it lives in the world.
        for spot in mechanic_markers(&sim.cur.players[i].mechanic) {
            gizmos.sphere(Isometry3d::from_translation(spot), 0.45, SHIELD);
        }
    }

    // Fire bolts in flight. Small on purpose: the thing you have to read about
    // one is where it is and which way it is going, not how big it is.
    for shot in sim.cur.bolts.iter().flatten() {
        let at = v3(shot.pos);
        let radius = sim::tuning::fire_bolt_radius().to_f32_for_render();
        gizmos.sphere(Isometry3d::from_translation(at), radius, PILLAR);
        gizmos.line(at, at + v3(shot.dir) * (radius * 4.0), PILLAR);
    }

    // Debris in flight, the same treatment. Each piece is its own hit test
    // and the overlay says so, rather than drawing the blast as a single
    // shape the way the old instant cone did.
    for shard in sim.cur.debris.iter().flatten() {
        let at = v3(shard.pos);
        let radius = sim::tuning::debris_radius().to_f32_for_render();
        gizmos.sphere(Isometry3d::from_translation(at), radius, PILLAR);
        gizmos.line(at, at + v3(shard.dir) * (radius * 4.0), PILLAR);
    }

    // Persistent effects, drawn as the volumes the simulation tests against --
    // the fire pillar's two slabs separately, because they are two threats.
    for effect in sim.cur.effects.iter().flatten() {
        let at = v3(effect.pos);
        match effect.kind {
            EffectKind::FirePillar => {
                let (base, column) = effect.pillar_volumes();
                for slab in [base, column] {
                    let bottom = slab.bottom.to_f32_for_render();
                    let top = slab.top.to_f32_for_render();
                    cylinder(
                        &mut gizmos,
                        at + Vec3::Y * bottom,
                        slab.radius.to_f32_for_render(),
                        (top - bottom).max(0.01),
                        PILLAR,
                    );
                }
            }
            // The same two volumes, at the tornado's own live centre rather
            // than `effect.pos` -- see `Effect::tornado_pos`.
            EffectKind::FireTornado => {
                let at = v3(effect.tornado_pos());
                let (base, column) = effect.pillar_volumes();
                for slab in [base, column] {
                    let bottom = slab.bottom.to_f32_for_render();
                    let top = slab.top.to_f32_for_render();
                    cylinder(
                        &mut gizmos,
                        at + Vec3::Y * bottom,
                        slab.radius.to_f32_for_render(),
                        (top - bottom).max(0.01),
                        PILLAR,
                    );
                }
            }
            // The Quake's patch: the disc the shake and the eruption read.
            EffectKind::Quake => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.field_radius().to_f32_for_render(),
                    0.05,
                    PILLAR,
                );
            }
            // The drafts: the column a body is tested in.
            EffectKind::Updraft | EffectKind::Downdraft => {
                let slab = effect.draft_volume();
                cylinder(
                    &mut gizmos,
                    at,
                    slab.radius.to_f32_for_render(),
                    slab.top.to_f32_for_render().max(0.01),
                    PILLAR,
                );
            }
            // The two rings: the radius the shove reached, and the radius the
            // fire is at this frame.
            EffectKind::AirRing => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.field_radius().to_f32_for_render(),
                    0.05,
                    PILLAR,
                );
            }
            EffectKind::FireRing | EffectKind::ShadowRing | EffectKind::Shockwave => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.ring_radius().to_f32_for_render(),
                    0.05,
                    PILLAR,
                );
            }
            // Rough terrain: the line the slow reads, as its two edges.
            EffectKind::Rough => {
                let end = v3(effect.pos.add(effect.dir.scale(effect.reach)));
                let side = Vec3::Y.cross(end - at).normalize_or_zero()
                    * sim::tuning::rough_width().to_f32_for_render();
                gizmos.line(at + side, end + side, PILLAR);
                gizmos.line(at - side, end - side, PILLAR);
            }
            // A cloud of embers: the slab the shot test traces and the body
            // test reads, about its centre -- see `Effect::ember_volume`.
            // The Hemoplague: the column it hurts in.
            EffectKind::Plague => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.field_radius().to_f32_for_render(),
                    sim::tuning::plague_height().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The Black vines: the disc they hurt in.
            EffectKind::Vines => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.reach.to_f32_for_render(),
                    sim::tuning::body_height().to_f32_for_render(),
                    PILLAR,
                );
            }
            // A heart: the ground it holds.
            EffectKind::Heart => {
                cylinder(
                    &mut gizmos,
                    at,
                    sim::tuning::heart_ground().to_f32_for_render(),
                    sim::tuning::body_height().to_f32_for_render(),
                    PILLAR,
                );
            }
            // A thrall: the column a blow has to touch.
            EffectKind::Thrall => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.thrall_radius().to_f32_for_render(),
                    effect.thrall_height().to_f32_for_render(),
                    PILLAR,
                );
            }
            // Fissure's surge: the column its front reaches, where it is now.
            EffectKind::Surge => {
                cylinder(
                    &mut gizmos,
                    crate::fx3(effect.surge_front()),
                    effect
                        .field_radius()
                        .add(sim::tuning::body_radius())
                        .to_f32_for_render(),
                    sim::tuning::structure_height().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The cascade and the reap: a line out along `dir`, as far as `reach`.
            EffectKind::Cascade => {
                gizmos.line(
                    at,
                    v3(effect.pos.add(effect.dir.scale(effect.reach))),
                    PILLAR,
                );
            }
            // The Reaping hits nothing, so there is no volume to draw.
            EffectKind::Reaping => {}
            // The Red claw's marks hit nothing: the claw struck as it landed.
            EffectKind::Claw => {}
            // The Blood nova and the Nail: the spheres they hit with.
            EffectKind::Nova => {
                gizmos.sphere(
                    Isometry3d::from_translation(
                        at + Vec3::Y * sim::tuning::body_height().to_f32_for_render() * 0.5,
                    ),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            EffectKind::Nail => {
                gizmos.sphere(
                    Isometry3d::from_translation(crate::fx3(effect.bolt_at())),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The Cast's head: the ball it bites with, and its chain.
            EffectKind::ScytheHead => {
                let head = crate::fx3(effect.home);
                gizmos.sphere(
                    Isometry3d::from_translation(head),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
                gizmos.line(crate::fx3(effect.pos), head, PILLAR);
            }
            // The Reaver's Whirl and arc: the ball round the shadow's middle
            // they cut in. The Tumble's fan: each blade's ball.
            EffectKind::ShadowWhirl => {
                gizmos.sphere(
                    Isometry3d::from_translation(
                        at + Vec3::Y * sim::tuning::body_height().to_f32_for_render() * 0.5,
                    ),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The burst: the disc round her waist it cuts in.
            EffectKind::ShadowBurst => {
                gizmos.circle(
                    Isometry3d::new(
                        at + Vec3::Y * sim::tuning::body_height().to_f32_for_render() * 0.5,
                        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                    ),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            EffectKind::ShadowFan => {
                for blade in 0..sim::moves::reaver::blades(effect.slot) {
                    gizmos.sphere(
                        Isometry3d::from_translation(crate::fx3(
                            effect.fan_blade_at(blade, &ground),
                        )),
                        effect.field_radius().to_f32_for_render(),
                        PILLAR,
                    );
                }
            }
            // The Champion's thrown ones: the ball they test, at the head.
            EffectKind::Crescent | EffectKind::Javelin => {
                gizmos.sphere(
                    Isometry3d::from_translation(crate::fx3(effect.head(&ground))),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The Twin lance: the capsule it tests, on the frames it does.
            EffectKind::TwinLance => {
                if let Some((from, to, thick)) = effect.twin_lance() {
                    let (from, to) = (crate::fx3(from), crate::fx3(to));
                    let r = thick.to_f32_for_render();
                    for end in [from, to] {
                        gizmos.sphere(Isometry3d::from_translation(end), r, PILLAR);
                    }
                    let along = (to - from).normalize_or_zero();
                    let side = along.any_orthonormal_vector();
                    for off in [side, -side, along.cross(side), -along.cross(side)] {
                        gizmos.line(from + off * r, to + off * r, PILLAR);
                    }
                }
            }
            // The Vise: the stretch of ridge it strikes this frame, and the
            // ground the fingers close on, up to as high as it catches.
            // The Thorns: the body the wound is in. Nothing else is struck.
            EffectKind::Thorns => {
                let r = effect.reach.to_f32_for_render();
                gizmos.sphere(Isometry3d::from_translation(at), r, PILLAR);
            }
            EffectKind::Vise => {
                if let Some((from, to, half)) = effect.vise_ridge(&ground) {
                    let (from, to) = (crate::fx3(from), crate::fx3(to));
                    let r = half.to_f32_for_render();
                    for end in [from, to] {
                        gizmos.sphere(Isometry3d::from_translation(end), r, PILLAR);
                    }
                    gizmos.line(from, to, PILLAR);
                }
                if effect.age >= effect.vise_run() && effect.age <= effect.vise_slam() {
                    let foot = crate::fx3(effect.home);
                    let r = effect.field_radius().to_f32_for_render();
                    let tall = sim::tuning::vise_tall().to_f32_for_render();
                    let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
                    for y in [0.0, tall] {
                        gizmos.circle(Isometry3d::new(foot + Vec3::Y * y, flat), r, PILLAR);
                    }
                    for k in 0..8 {
                        let a = k as f32 * std::f32::consts::FRAC_PI_4;
                        let at = foot + Vec3::new(a.cos(), 0.0, a.sin()) * r;
                        gizmos.line(at, at + Vec3::Y * tall, PILLAR);
                    }
                }
            }
            // The Bear's blow: the capsules it tested on its first frame, the
            // arc its foreleg came down (`Effect::bear_arm_at`).
            EffectKind::Bear => {
                if effect.age <= 4 {
                    for k in 0..=sim::tuning::bear_swing() {
                        let (from, to, thick) = effect.bear_arm_at(k);
                        let (from, to) = (crate::fx3(from), crate::fx3(to));
                        let r = thick.to_f32_for_render();
                        for end in [from, to] {
                            gizmos.sphere(Isometry3d::from_translation(end), r, PILLAR);
                        }
                        gizmos.line(from, to, PILLAR);
                    }
                }
            }
            // The Lever: the ball at the blade's point that both its blows
            // test.
            EffectKind::Lever => {
                if effect.age <= sim::effects::LeverPhase::over() {
                    gizmos.sphere(
                        Isometry3d::from_translation(crate::fx3(effect.home.add(effect.dir))),
                        effect.field_radius().to_f32_for_render(),
                        PILLAR,
                    );
                }
            }
            // The cuts: the line they land along.
            EffectKind::Cuts => {
                gizmos.line(
                    crate::fx3(effect.pos),
                    crate::fx3(effect.cuts_end()),
                    PILLAR,
                );
            }
            // The Dual mage's spellbook: the black sun's and a sigil's ground,
            // each star's ball, and every place a burst strikes -- the
            // volumes they test (`World::inside`).
            EffectKind::Abyss | EffectKind::Sigil => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.field_radius().to_f32_for_render(),
                    sim::tuning::body_height().to_f32_for_render(),
                    PILLAR,
                );
            }
            EffectKind::Stars => {
                for star in 0..2 {
                    gizmos.sphere(
                        Isometry3d::from_translation(crate::fx3(effect.star_at(star))),
                        effect.field_radius().to_f32_for_render(),
                        PILLAR,
                    );
                }
            }
            EffectKind::Burst => {
                for k in 0..sim::effects::BURST_CENTRES {
                    if let Some(centre) = effect.burst_at(k) {
                        gizmos.sphere(
                            Isometry3d::from_translation(crate::fx3(centre)),
                            effect.field_radius().to_f32_for_render(),
                            PILLAR,
                        );
                    }
                }
            }
            // The Air ball: the ball the carry reads, at its size now.
            EffectKind::AirBall => {
                gizmos.sphere(
                    Isometry3d::from_translation(crate::fx3(effect.ball_middle())),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The Fire carpet: the capsule a shot and a Thermal are tested
            // against, along its line.
            EffectKind::FireCarpet => {
                let (a, b) = effect.carpet_line();
                capsule(
                    &mut gizmos,
                    crate::fx3(a),
                    crate::fx3(b),
                    effect.field_radius().to_f32_for_render(),
                    PILLAR,
                );
            }
            // The fountain's wash: the column that burns.
            EffectKind::Fountain => {
                let slab = effect.fountain_volume();
                cylinder(
                    &mut gizmos,
                    at,
                    slab.radius.to_f32_for_render(),
                    slab.top.to_f32_for_render().max(0.01),
                    PILLAR,
                );
            }
            EffectKind::Embers => {
                let slab = effect.ember_volume();
                let bottom = slab.bottom.to_f32_for_render();
                let top = slab.top.to_f32_for_render();
                cylinder(
                    &mut gizmos,
                    at + Vec3::Y * bottom,
                    slab.radius.to_f32_for_render(),
                    (top - bottom).max(0.01),
                    PILLAR,
                );
            }
            EffectKind::BlackSpike => {
                let volume = effect.spike_volume();
                cylinder(
                    &mut gizmos,
                    at,
                    volume.radius.to_f32_for_render(),
                    volume.top.to_f32_for_render().max(0.01),
                    FIELD,
                );
            }
            // A blade and four arms: spheres, because that is exactly what the
            // hit test is -- see `World::inside`.
            EffectKind::Bloodletter => {
                gizmos.sphere(
                    Isometry3d::from_translation(v3(effect.blade_at())),
                    effect.field_radius().to_f32_for_render(),
                    FIELD,
                );
            }
            EffectKind::Haemorrhage => {
                gizmos.sphere(
                    Isometry3d::from_translation(v3(effect.bolt_at())),
                    effect.field_radius().to_f32_for_render(),
                    FIELD,
                );
            }
            EffectKind::Grasp => {
                for arm in 0..sim::effects::GRASP_ARMS {
                    gizmos.sphere(
                        Isometry3d::from_translation(v3(effect.arm_at(arm))),
                        effect.field_radius().to_f32_for_render(),
                        FIELD,
                    );
                }
            }
            // Six blades around a centre that is the shadow rather than the
            // spot this was cast on -- `effect.pos` is rewritten every frame to
            // follow it, so drawing from `pos` draws where the hit test is.
            //
            // The spokes are drawn from the middle of the **flower** rather
            // than from the shadow's feet, so the overlay shows the flat disc
            // the blades actually sweep. Drawn from the feet they fanned up out
            // of the floor and read as a cone, which is the shape this used to
            // be and is exactly the thing an overlay must not still be saying.
            EffectKind::GuillotineLotus => {
                let hub = v3(effect.lotus_hub(effect.pos));
                let wide = effect.field_radius().to_f32_for_render();
                for blade in 0..sim::effects::LOTUS_BLADES {
                    let head = v3(effect.lotus_at(blade, effect.pos, &ground));
                    // A **circle lying flat**, not a sphere: the blade is a
                    // shuriken thrown level, wide in the flower's plane and
                    // barely there across it, and a sphere drawn here would be
                    // claiming a volume from the shins to the chest that the
                    // hit test does not have. See `World::sliced`.
                    gizmos.circle(
                        Isometry3d::new(head, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                        wide,
                        FIELD,
                    );
                    gizmos.line(hub, head, FIELD);
                }
            }
            // The Dual mage's three. Both of hers that are a volume are
            // spheres or discs, drawn at `field_radius`, which already carries
            // how deep she was standing when she threw it -- see
            // `Effect::power`. That is the whole reason that number lives on
            // the effect rather than being read off her live: the hit test and
            // this drawing have to be the same size, and this one cannot see
            // the caster.
            EffectKind::LanceBurst => {
                gizmos.sphere(
                    Isometry3d::from_translation(at),
                    effect.field_radius().to_f32_for_render(),
                    FIELD,
                );
            }
            // A pool, drawn as the slab it is tested at.
            EffectKind::Pool => {
                let slab = effect.pool_slab();
                cylinder(
                    &mut gizmos,
                    at,
                    slab.radius.to_f32_for_render(),
                    slab.top.to_f32_for_render().max(0.01),
                    FIELD,
                );
            }
            EffectKind::JudgementField => {
                cylinder(
                    &mut gizmos,
                    at,
                    effect.field_radius().to_f32_for_render(),
                    sim::tuning::body_height().to_f32_for_render(),
                    FIELD,
                );
            }
            // The tether: the line it is, from her hand to the far end of the
            // throw or to whatever it caught. A beam while it is looking for
            // something, because that is the volume the catch is tested with; a
            // bare line once it has hold, because from then on nothing is being
            // hit by it and the only thing worth drawing is the leash.
            EffectKind::Tether => {
                let home = v3(effect.home);
                if effect.caught().is_some() {
                    gizmos.line(at, home, FIELD);
                } else {
                    beam(
                        &mut gizmos,
                        at,
                        home,
                        effect.field_radius().to_f32_for_render(),
                        FIELD,
                    );
                }
            }
        }
    }
}

/// A wireframe cylinder lying along a line, for an attack that is a line.
///
/// Rings at both ends and a few down the length, plus four rails joining them.
/// The rails are what make the direction readable at a glance, which is the
/// whole question you are asking of a beam.
fn beam(gizmos: &mut Gizmos, from: Vec3, to: Vec3, radius: f32, colour: Color) {
    let along = to - from;
    let length = along.length();
    if length < 1e-3 {
        return;
    }
    let dir = along / length;
    let turn = Quat::from_rotation_arc(Vec3::Z, dir);
    let (up, side) = (turn * Vec3::Y, turn * Vec3::X);

    const RINGS: usize = 6;
    for r in 0..=RINGS {
        let at = from + along * (r as f32 / RINGS as f32);
        gizmos.circle(Isometry3d::new(at, turn), radius, colour);
    }
    for spoke in [up, -up, side, -side] {
        gizmos.line(from + spoke * radius, to + spoke * radius, colour);
    }
    // The axis itself, so a beam whose radius is small still reads as a line
    // rather than as a row of rings.
    gizmos.line(from, to, colour);
}

/// A simulation position, in the renderer's units.
fn v3(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

/// Anything the class mechanic has placed in the world: a thrown shield, a
/// shadow, structures. Drawn identically because the point is "your mechanic
/// is over there", not what shape it is.
fn mechanic_markers(m: &Mechanic) -> Vec<Vec3> {
    let v3 = |v: sim::V3| {
        Vec3::new(
            v.x.to_f32_for_render(),
            v.y.to_f32_for_render(),
            v.z.to_f32_for_render(),
        )
    };
    match m {
        Mechanic::Shield(s) => s.world_pos().map(v3).into_iter().collect(),
        // Always somewhere -- at her shoulder or out on the field -- so this
        // is always drawn. Where the shadow is is where the Guillotine erupts.
        Mechanic::Shadow(shadow) => vec![v3(shadow.pos)],
        Mechanic::Structures(slots) => slots.iter().flatten().map(|s| v3(s.at)).collect(),
        _ => Vec::new(),
    }
}

/// What colour an attack volume is drawn.
///
/// Two independent facts, so two independent channels. **Hue** says what kind
/// of attack it is; **brightness** says whether it still has its hit. An
/// earlier version gave "spent" its own colour, which meant the overhead signal
/// vanished the moment a move connected -- precisely when you are stepping
/// through frames to work out what happened.
fn hitbox_colour(hits_crouching: bool, spent: bool) -> Color {
    let base = if hits_crouching { HITBOX } else { OVERHEAD };
    if spent { dim(base) } else { base }
}

/// Same hue, visibly darker. Used for an attack volume that is still out but
/// has already spent its hit.
fn dim(c: Color) -> Color {
    let s = c.to_srgba();
    Color::srgb(s.red * 0.45, s.green * 0.45, s.blue * 0.45)
}

fn body_radius() -> f32 {
    sim::tuning::body_radius().to_f32_for_render()
}

fn body_height() -> f32 {
    sim::tuning::body_height().to_f32_for_render()
}

/// A wireframe cylinder: rings top, middle and bottom, joined by uprights.
///
/// Enough lines to read as a volume at a glance and few enough not to bury the
/// fighters underneath it.
/// A capsule: the volume the Champion's weapons sweep.
///
/// Four lines along the length and a ring at each end, which is enough to read
/// where a swing is pointing and how thick it is without burying the fight
/// under gizmo lines. The ends are rings rather than hemispheres for the same
/// reason: what you are looking for when you step through frames is *where the
/// blade is*, and a wireframe ball at each end is mostly noise.
fn capsule(gizmos: &mut Gizmos, from: Vec3, to: Vec3, radius: f32, colour: Color) {
    let axis = to - from;
    let dir = axis.try_normalize().unwrap_or(Vec3::X);
    let side = dir.any_orthonormal_vector();
    let up = dir.cross(side);
    let ring = Quat::from_mat3(&Mat3::from_cols(side, up, dir));
    for end in [from, to] {
        gizmos.circle(Isometry3d::new(end, ring), radius, colour);
    }
    for k in 0..4 {
        let a = k as f32 / 4.0 * std::f32::consts::TAU;
        let off = (side * a.cos() + up * a.sin()) * radius;
        gizmos.line(from + off, to + off, colour);
    }
    // The line the weapon lies on, so a capsule seen end-on still reads.
    gizmos.line(from, to, colour);
}

fn cylinder(gizmos: &mut Gizmos, base: Vec3, radius: f32, height: f32, colour: Color) {
    let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    for h in [0.02, height * 0.5, height] {
        gizmos.circle(Isometry3d::new(base + Vec3::Y * h, flat), radius, colour);
    }
    const UPRIGHTS: usize = 8;
    for u in 0..UPRIGHTS {
        let a = u as f32 / UPRIGHTS as f32 * std::f32::consts::TAU;
        let off = Vec3::new(a.cos(), 0.0, a.sin()) * radius;
        gizmos.line(
            base + off + Vec3::Y * 0.02,
            base + off + Vec3::Y * height,
            colour,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(c: Color) -> (f32, f32, f32) {
        let s = c.to_srgba();
        (s.red, s.green, s.blue)
    }

    #[test]
    fn an_overhead_stays_an_overhead_after_it_connects() {
        // The bug this replaced: once a move had spent its hit, the overlay
        // switched to a "spent" colour and stopped saying it was an overhead.
        let live = rgb(hitbox_colour(false, false));
        let used = rgb(hitbox_colour(false, true));
        let normal = rgb(hitbox_colour(true, false));

        // Same hue: the ratio between channels survives the dimming.
        assert!(
            (live.0 / live.1 - used.0 / used.1).abs() < 0.05,
            "spent changed the hue: {live:?} became {used:?}"
        );
        assert!(used.0 < live.0, "spent is not darker");
        // And an overhead is still distinguishable from an ordinary attack.
        assert!(
            (live.1 - normal.1).abs() > 0.2,
            "an overhead looks like an ordinary attack"
        );
    }

    #[test]
    fn a_spent_overhead_is_not_mistaken_for_a_live_normal() {
        // The two dimmest cases must not collide, or the overlay is ambiguous
        // in exactly the state it is most often read in.
        let spent_overhead = rgb(hitbox_colour(false, true));
        let live_normal = rgb(hitbox_colour(true, false));
        let distance = (spent_overhead.0 - live_normal.0).abs()
            + (spent_overhead.1 - live_normal.1).abs()
            + (spent_overhead.2 - live_normal.2).abs();
        assert!(distance > 0.3, "colours too close: {distance}");
    }
}
