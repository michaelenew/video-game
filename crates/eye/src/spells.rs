//! **What has been thrown and what is standing**: bolts, gusts, flying stone,
//! every effect, and the swing that is out this frame, as plain bright shapes
//! seen through.
//!
//! Every place and size is asked of the simulation -- `state::hitbox`, a
//! gust's `girth`, an effect's own volumes -- so the picture shows what the
//! hit test uses. The colours are the game's, by what a thing is made of, and
//! each has a plain name so `words` can say what is on the screen.

use sim::effects::{self, Effect, EffectKind as K, Pillar};
use sim::{Fx, V3, World};

use crate::raster::{Canvas, V, add, scale, unit};

/// What a thing is made of: what it looks like in plain words, and its colour.
pub(crate) type Skin = (&'static str, [f32; 3]);
pub(crate) const FIRE: Skin = ("something bright orange", [1.0, 0.50, 0.12]);
pub(crate) const AIR: Skin = ("something bright white", [0.88, 0.97, 1.0]);
pub(crate) const STONE: Skin = ("something bright brown", [0.62, 0.45, 0.28]);
pub(crate) const BLOOD: Skin = ("something bright red", [0.80, 0.08, 0.12]);
pub(crate) const LIGHT: Skin = ("something bright pale gold", [1.0, 0.92, 0.55]);
pub(crate) const DARK: Skin = ("something bright violet", [0.45, 0.20, 0.75]);
pub(crate) const STEEL: Skin = ("something bright steel-grey", [0.70, 0.74, 0.85]);

const SHIMMER: [f32; 3] = [0.62, 0.68, 0.72];

/// One bright thing on the picture, for the words.
#[derive(Clone, Copy, Debug)]
pub struct Bright {
    pub what: &'static str,
    /// Its middle, in pixels, and how far off it is.
    pub x: f32,
    pub y: f32,
    pub metres: f32,
    /// How wide it is, in metres.
    pub wide: f32,
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn v3(p: V3) -> V {
    [f(p.x), f(p.y), f(p.z)]
}

pub(crate) struct Brush<'a> {
    cv: &'a mut Canvas,
    range: f32,
    seen: Vec<Bright>,
}

impl Brush<'_> {
    /// A flat thing on the floor, over everything as the game draws it: her
    /// own body would hide the one at her feet.
    fn over(&mut self, a: V, b: V, c: V, rgb: [f32; 3]) {
        self.cv.over = true;
        self.cv.veil_tri(a, b, c, rgb);
        self.cv.over = false;
    }

    pub(crate) fn floor_disc(&mut self, at: V3, r: Fx, skin: Skin) {
        let (mut c, r) = (v3(at), f(r));
        c[1] += 0.03;
        if r < 0.01 || !self.note(c, r * 2.0, skin) {
            return;
        }
        const ROUND: usize = 20;
        let p = |i: usize| {
            let a = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]
        };
        for i in 0..ROUND {
            self.over(c, p(i), p(i + 1), skin.1);
        }
    }

    /// A sector of a disc: from `start` turns round (zero east, toward south) on
    /// through `span` of them.
    pub(crate) fn floor_fan(&mut self, at: V3, r: Fx, start: Fx, span: Fx, skin: Skin) {
        let (mut c, r) = (v3(at), f(r));
        c[1] += 0.03;
        let turn = std::f32::consts::TAU;
        let p = |a: f32, r: f32| [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()];
        let (from, over) = (f(start) * turn, f(span) * turn);
        // Said of the middle of what it covers.
        if r < 0.01 || !self.note(p(from + over * 0.5, r * 0.5), r * 2.0, skin) {
            return;
        }
        const STEPS: usize = 24;
        let edge = |i: usize| p(from + over * i as f32 / STEPS as f32, r);
        for i in 0..STEPS {
            self.over(c, edge(i), edge(i + 1), skin.1);
        }
    }

    pub(crate) fn floor_ring(&mut self, at: V3, r: Fx, skin: Skin) {
        let (mut c, r) = (v3(at), f(r));
        c[1] += 0.03;
        if r < 0.01 || !self.note(c, r * 2.0, skin) {
            return;
        }
        const ROUND: usize = 20;
        let p = |i: usize, r: f32| {
            let a = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]
        };
        let inner = r * 0.8;
        for i in 0..ROUND {
            self.over(p(i, inner), p(i, r), p(i + 1, r), skin.1);
            self.over(p(i, inner), p(i + 1, r), p(i + 1, inner), skin.1);
        }
    }

    /// A strip from `at`, `long` along `along` and `half` either side of it.
    pub(crate) fn strip(&mut self, at: V3, along: V3, long: Fx, half: Fx, skin: Skin) {
        let (mut a, d, long, half) = (v3(at), v3(along), f(long), f(half));
        a[1] += 0.03;
        let b = add(a, scale(d, long));
        if long < 0.01 || !self.note(scale(add(a, b), 0.5), long.max(half * 2.0), skin) {
            return;
        }
        let side = scale([-d[2], 0.0, d[0]], half);
        let back = scale(side, -1.0);
        self.over(add(a, side), add(b, side), add(b, back), skin.1);
        self.over(add(a, side), add(b, back), add(a, back), skin.1);
    }

    fn note(&mut self, at: V, wide: f32, skin: Skin) -> bool {
        let d = crate::raster::sub(at, self.cv.eye);
        if crate::raster::dot(d, d).sqrt() > self.range + wide {
            return false;
        }
        if skin.0.is_empty() {
            return true;
        }
        if let Some((x, y, metres)) = self.cv.project(at) {
            if x >= 0.0 && y >= 0.0 && x < self.cv.w as f32 && y < self.cv.h as f32 {
                self.seen.push(Bright {
                    what: skin.0,
                    x,
                    y,
                    metres,
                    wide,
                });
            }
        }
        true
    }

    fn tri(&mut self, a: V, b: V, c: V, rgb: [f32; 3]) {
        self.cv.veil_tri(a, b, c, rgb);
    }

    pub(crate) fn ball(&mut self, at: V3, r: Fx, skin: Skin) {
        let at = v3(at);
        // Never under three pixels wide: the game's screen has six times as
        // many, and shows a bolt forty metres off.
        let d = crate::raster::sub(at, self.cv.eye);
        let far = crate::raster::dot(d, d).sqrt();
        let r = f(r).max(1.5 * far / self.cv.focal);
        if !self.note(at, r * 2.0, skin) {
            return;
        }
        const ROUND: usize = 10;
        const UP: usize = 5;
        let p = |i: usize, j: usize| {
            let a = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            let b = (j as f32 / UP as f32 - 0.5) * std::f32::consts::PI;
            add(
                at,
                scale([a.cos() * b.cos(), b.sin(), a.sin() * b.cos()], r),
            )
        };
        for j in 0..UP {
            for i in 0..ROUND {
                // Lighter toward the top, so it reads as round.
                let rgb = scale(skin.1, 0.75 + 0.25 * j as f32 / (UP - 1) as f32);
                self.tri(p(i, j), p(i + 1, j), p(i + 1, j + 1), rgb);
                self.tri(p(i, j), p(i + 1, j + 1), p(i, j + 1), rgb);
            }
        }
    }

    /// A column: from `bottom` to `top` over `foot`.
    pub(crate) fn column(&mut self, foot: V3, r: Fx, bottom: Fx, top: Fx, skin: Skin) {
        let (foot, r, lo, hi) = (v3(foot), f(r).max(0.06), f(bottom), f(top));
        let middle = [foot[0], foot[1] + (lo + hi) * 0.5, foot[2]];
        if !self.note(middle, r * 2.0, skin) {
            return;
        }
        const ROUND: usize = 14;
        let p = |i: usize, y: f32| {
            let a = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            [foot[0] + r * a.cos(), foot[1] + y, foot[2] + r * a.sin()]
        };
        for i in 0..ROUND {
            let rgb = scale(skin.1, if i % 2 == 0 { 0.8 } else { 0.92 });
            self.tri(p(i, lo), p(i + 1, lo), p(i + 1, hi), rgb);
            self.tri(p(i, lo), p(i + 1, hi), p(i, hi), rgb);
            self.tri(
                [foot[0], foot[1] + hi, foot[2]],
                p(i, hi),
                p(i + 1, hi),
                skin.1,
            );
        }
    }

    fn pillar(&mut self, foot: V3, it: Pillar, skin: Skin) {
        self.column(foot, it.radius, it.bottom, it.top, skin);
    }

    /// Something lying on the floor.
    fn flat(&mut self, at: V3, r: Fx, skin: Skin) {
        self.column(at, r, Fx::ZERO, Fx::ratio(3, 25), skin);
    }

    /// A line as thick as `r`.
    pub(crate) fn rod(&mut self, from: V3, to: V3, r: Fx, skin: Skin) {
        let (a, b, r) = (v3(from), v3(to), f(r).max(0.05));
        let along = crate::raster::sub(b, a);
        let long = crate::raster::dot(along, along).sqrt();
        let middle = scale(add(a, b), 0.5);
        if !self.note(middle, long.max(r * 2.0), skin) {
            return;
        }
        let run = unit(along);
        let side = if run[1].abs() > 0.95 {
            [1.0, 0.0, 0.0]
        } else {
            unit(crate::raster::cross(run, [0.0, 1.0, 0.0]))
        };
        let over = crate::raster::cross(side, run);
        const ROUND: usize = 8;
        let p = |end: V, i: usize| {
            let t = i as f32 / ROUND as f32 * std::f32::consts::TAU;
            add(end, add(scale(side, t.cos() * r), scale(over, t.sin() * r)))
        };
        for i in 0..ROUND {
            let rgb = scale(skin.1, if i % 2 == 0 { 0.8 } else { 0.95 });
            self.tri(p(a, i), p(a, i + 1), p(b, i + 1), rgb);
            self.tri(p(a, i), p(b, i + 1), p(b, i), rgb);
            self.tri(a, p(a, i), p(a, i + 1), rgb);
            self.tri(b, p(b, i), p(b, i + 1), rgb);
        }
    }
}

/// Draw them all, over what is already on the canvas and behind what is
/// nearer. Returns what is on the picture, widest on the screen first.
pub(crate) fn draw(cv: &mut Canvas, world: &World, range: f32, shimmer: &[[V; 4]]) -> Vec<Bright> {
    let ground = world.terrain();
    let mut b = Brush {
        cv,
        range,
        seen: Vec::new(),
    };
    crate::marks::draw(&mut b, world);
    // A veiled creature's parts, where they shimmer.
    for [c, x, y, z] in shimmer {
        for (n, u, v) in [(x, y, z), (y, z, x), (z, x, y)] {
            for side in [-1.0, 1.0] {
                let m = add(*c, scale(*n, side));
                let p = |a: f32, b: f32| add(m, add(scale(*u, a), scale(*v, b)));
                b.tri(p(-1., -1.), p(1., -1.), p(1., 1.), SHIMMER);
                b.tri(p(-1., -1.), p(1., 1.), p(-1., 1.), SHIMMER);
            }
        }
    }
    for bolt in world.bolts.iter().flatten() {
        b.ball(bolt.pos, sim::tuning::fire_bolt_radius(), FIRE);
    }
    for gust in world.gusts.iter().flatten() {
        b.ball(gust.pos, gust.girth(), if gust.lit { FIRE } else { AIR });
    }
    for shard in world.debris.iter().flatten() {
        b.ball(shard.pos, sim::tuning::debris_radius(), STONE);
    }
    for e in world.effects.iter().flatten() {
        effect(&mut b, e, &ground);
    }
    for (i, p) in world.players.iter().enumerate() {
        if !world.is_present(i) {
            continue;
        }
        let skin = match p.action.attack_kind() {
            Some(sim::moves::dual::DARK_AUTO) if p.class == sim::Class::DualMage => DARK,
            _ => made_of(p.class),
        };
        for hit in [sim::state::hitbox(p), sim::state::shield_hitbox(p)]
            .into_iter()
            .flatten()
        {
            if hit.is_a_beam() {
                b.rod(hit.from, hit.to, hit.radius, skin);
            } else if hit.flat {
                b.flat(hit.from, hit.radius, skin);
            } else {
                b.ball(hit.from, hit.radius, skin);
            }
        }
    }
    let mut seen = b.seen;
    seen.sort_by(|p, q| (q.wide / q.metres).total_cmp(&(p.wide / p.metres)));
    seen
}

fn made_of(class: sim::Class) -> Skin {
    match class {
        sim::Class::BloodMage => BLOOD,
        sim::Class::Elementalist => AIR,
        sim::Class::DualMage => LIGHT,
        _ => STEEL,
    }
}

/// One effect. **Every kind is named**, so a new one is drawn or does not
/// compile.
fn effect(b: &mut Brush, e: &Effect, ground: &sim::arena::Terrain) {
    let r = e.field_radius();
    match e.kind {
        K::FirePillar | K::FireTornado => {
            let at = if e.kind == K::FireTornado {
                e.tornado_pos()
            } else {
                e.pos
            };
            let (base, column) = e.pillar_volumes();
            b.pillar(at, base, FIRE);
            b.pillar(at, column, FIRE);
        }
        K::BlackSpike => {
            if e.erupted() {
                b.pillar(e.pos, e.spike_volume(), BLOOD);
            }
        }
        K::Bloodletter => b.ball(e.blade_at(), r, BLOOD),
        K::Haemorrhage => b.ball(e.bolt_at(), r, BLOOD),
        K::Nail => b.ball(e.bolt_at(), r, STEEL),
        K::Grasp => {
            for arm in 0..effects::GRASP_ARMS {
                b.ball(e.arm_at(arm), r, BLOOD);
            }
        }
        K::GuillotineLotus => {
            for blade in 0..effects::LOTUS_BLADES {
                b.ball(e.lotus_at(blade, e.pos, ground), r, STEEL);
            }
        }
        K::ShadowFan => {
            for blade in 0..sim::moves::reaver::blades(e.slot) {
                b.ball(e.fan_blade_at(blade, ground), r, STEEL);
            }
        }
        K::Tether => {
            for i in 0..effects::TETHER_BEADS {
                b.ball(e.tether_bead(i), Fx::ratio(3, 25), DARK);
            }
        }
        K::Embers => b.pillar(e.pos, e.ember_volume(), FIRE),
        K::Fountain => b.pillar(e.pos, e.fountain_volume(), FIRE),
        K::FireCarpet => {
            for i in 0..effects::CARPET_FLAMES {
                let (at, wide) = e.carpet_flame(i);
                b.ball(at, wide, FIRE);
            }
        }
        K::Rough => {
            for i in 0..effects::ROUGH_BEADS {
                b.flat(e.rough_bead(i), sim::tuning::rough_width(), STONE);
            }
        }
        K::Updraft | K::Downdraft => b.pillar(e.pos, e.draft_volume(), AIR),
        K::AirBall => b.ball(e.ball_middle(), r, AIR),
        K::AirRing => b.flat(e.pos, r, AIR),
        K::Surge => b.flat(e.surge_front(), r, STONE),
        K::FireRing | K::ShadowRing | K::Shockwave => {
            let (wide, skin) = match e.kind {
                K::FireRing => (sim::tuning::fire_ring_width(), FIRE),
                K::ShadowRing => (sim::tuning::shadow_ring_width(), STEEL),
                _ => (Fx::ratio(9, 20), STONE),
            };
            for i in 0..effects::RING_PIECES {
                b.ball(e.ring_piece(i), wide, skin);
            }
        }
        K::Stars => {
            b.ball(e.star_at(0), r, DARK);
            b.ball(e.star_at(1), r, LIGHT);
        }
        K::Burst => {
            if e.slot == sim::moves::dual::JUDGEMENT {
                for k in 0..effects::RING_PIECES {
                    if let Some(at) = e.burst_at(k) {
                        b.column(at, r, Fx::ZERO, Fx::from_int(18), LIGHT);
                    }
                }
            } else if e.slot == sim::moves::dual::STORM {
                b.rod(e.home, e.pos, Fx::ratio(1, 12), LIGHT);
            } else {
                b.ball(e.pos, r, LIGHT);
            }
        }
        K::Crescent => b.ball(e.head(ground), r, LIGHT),
        K::Javelin => {
            let head = e.head(ground);
            b.rod(
                head.sub(e.dir.scale(Fx::from_int(2))),
                head,
                Fx::ratio(3, 25),
                LIGHT,
            );
        }
        K::Cuts => b.rod(e.pos, e.cuts_end(), Fx::ratio(1, 5), LIGHT),
        K::Bear => {
            if e.age <= 4 {
                let (from, to, thick) = e.bear_arm_at(sim::tuning::bear_swing());
                b.rod(from, to, thick, LIGHT);
            }
        }
        // The Thorns: the wound they are in.
        K::Thorns => b.ball(e.pos, e.reach, BLOOD),
        K::TwinLance => {
            if let Some((from, to, thick)) = e.twin_lance() {
                b.rod(from, to, thick, LIGHT);
            }
        }
        K::Lever => {
            if e.age <= sim::effects::LeverPhase::over() {
                let blade = e.home.add(e.dir);
                b.ball(blade, e.field_radius(), DARK);
            }
        }
        // The Vise: the stretch of ridge it strikes, and where it closes.
        K::Vise => {
            if e.age >= e.vise_run() && e.age <= e.vise_slam() {
                b.column(e.home, r, Fx::ZERO, e.vise_tall(), STONE);
            } else if e.age < e.vise_run() {
                b.ball(
                    sim::math::lerp3(e.pos, e.home, e.vise_front(e.age).div(e.reach.max(Fx::ONE))),
                    Fx::ONE,
                    STONE,
                );
            }
        }
        K::LanceBurst => b.ball(e.pos, r, LIGHT),
        K::JudgementField | K::Sigil => b.flat(e.pos, r, LIGHT),
        K::Abyss => b.flat(e.pos, r, DARK),
        K::Quake => b.flat(e.pos, r, STONE),
        K::Pool => b.flat(e.pos, e.pool_radius(), BLOOD),
        K::Thrall => b.column(e.pos, e.thrall_radius(), Fx::ZERO, e.thrall_height(), BLOOD),
        K::Heart => b.ball(
            e.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)),
            Fx::ratio(3, 5),
            BLOOD,
        ),
        K::Nova | K::Plague | K::Vines | K::Cascade => b.flat(e.pos, r, BLOOD),
        K::ShadowWhirl | K::ShadowBurst => b.flat(e.pos, r, STEEL),
        K::Reaping | K::ScytheHead | K::Claw => b.ball(e.pos, r, STEEL),
    }
}

/// Those that fill most of the screen, in words (at most nine: the camp alone
/// has six people, and the banner over the hunters was crowded out at six): one
/// line a kind, the nearest
/// of it, and how many there are.
pub(crate) fn describe(seen: &[Bright], w: usize) -> Vec<String> {
    let mut lines: Vec<(&Bright, usize)> = Vec::new();
    for s in seen {
        match lines.iter_mut().find(|(b, _)| b.what == s.what) {
            Some((b, n)) => {
                *n += 1;
                if s.metres < b.metres {
                    *b = s;
                }
            }
            None => lines.push((s, 1)),
        }
    }
    lines
        .iter()
        .take(9)
        .map(|(s, n)| {
            let x = s.x / w as f32;
            let side = if x < 0.35 {
                "left of the crosshair"
            } else if x > 0.65 {
                "right of the crosshair"
            } else {
                "near the crosshair"
            };
            let more = if *n > 1 {
                format!(" (the nearest of {n})")
            } else {
                String::new()
            };
            format!(
                "{}, {side}, {:.0} m away, {:.1} m across{more}",
                s.what, s.metres, s.wide
            )
        })
        .collect()
}
