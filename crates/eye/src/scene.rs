//! Reading the world into triangles: the land, the solids, the bodies.

use crate::raster::{Canvas, V, add, cross, dot, scale, sub, unit};
use crate::{Image, Look, Options};
use look::{Palette, Sky, palette};
use sim::arena::{Material, Shape, Solid, Terrain};
use sim::{Fx, V3, World};

/// A name drawn on the picture, and where.
#[derive(Clone, Debug)]
pub struct Label {
    pub text: String,
    /// Pixel position of the thing's head, which may be off the picture.
    pub at: (f32, f32),
    /// Metres from the eye.
    pub metres: f32,
    /// Whether the head is on the picture (and ahead of the eye).
    pub on_screen: bool,
}

pub(crate) fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

pub(crate) fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn v3(p: V3) -> V {
    [f(p.x), f(p.y), f(p.z)]
}

/// A cheap hash to a 0..1 jitter, for a little life in flat ground.
fn jitter(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// What the picture is made from, besides the canvas.
struct Style {
    pal: Palette,
    /// Lit colour per material, indexed by `Material as usize`.
    mats: [[f32; 3]; 16],
}

impl Style {
    fn new(pal: Palette) -> Style {
        let mut mats = [[0.5; 3]; 16];
        for m in [
            Material::Ground,
            Material::Grass,
            Material::Rock,
            Material::Stone,
            Material::Sand,
            Material::Snow,
            Material::Ash,
            Material::Peat,
            Material::Water,
            Material::Wood,
            Material::Crystal,
        ] {
            mats[m as usize] = palette::lit(pal.of(m));
        }
        Style { pal, mats }
    }
    fn of(&self, m: Material) -> [f32; 3] {
        self.mats[m as usize]
    }
}

/// How far a far sky is drawn, in metres.
const FAR_RANGE: f32 = 1800.0;

pub fn draw(world: &World, seat: usize, opts: &Options) -> Image {
    let seat = seat.min(world.players.len() - 1);
    let player = world.players[seat];
    let ground = world.terrain();
    let id = world.arena;
    let sky: Sky = look::skies::of(id).resolved();
    let style = Style::new(look::palette::of(id));

    // ---- the camera: the game's own ----------------------------------------
    let feet = v3(player.pos);
    let look = opts.look.unwrap_or_else(|| default_look(world, seat, feet));
    let vfov = opts.fov_degrees.to_radians();
    let mut rig = view::CameraRig::new(view::camera::RigConfig {
        fov: vfov,
        ..view::camera::RigConfig::default()
    });
    let framing = rig.update_around(
        1.0 / 60.0,
        feet,
        view::radians_from_aim(look.aim),
        view::radians_from_pitch(look.pitch),
        view::Surroundings {
            beasts: &world.monsters,
            aboard: player.aboard(),
            aloft: f(player.aloft),
            clear: f(player.clear),
            over: player.over,
            carried: f(player.carry_yaw),
            floored: player.impact_recovery() != sim::state::ImpactRecovery::None,
            arena: ground,
        },
    );
    let mut cv = Canvas::new(opts.w, opts.h, vfov, framing.eye, framing.look_at);
    // A far sky (the Underfall's, 2600 m) is drawn out to where the place
    // is, not to the valley's 300 m: the basin is a kilometre across and the
    // herd stands 335 m off.
    let range = if sky.reach >= 1000.0 {
        opts.range.max(sky.reach.min(FAR_RANGE))
    } else {
        opts.range.min(sky.reach.max(60.0))
    };

    cv.skip_rows = opts.survey as usize;
    cv.cur = crate::words::LAND;
    land(&mut cv, &ground, &style, range, id);
    solids(&mut cv, &ground, &style, range, feet);
    raised(&mut cv, world, &style);
    crate::climb::crystals(&mut cv, world, seat, range);
    crate::pods::draw(&mut cv, world, range);
    if sim::underfall::is(id) {
        crate::growth::draw(&mut cv, &ground, &style.pal, range, feet);
    }
    cv.cur = crate::words::BODY;

    if sim::underfall::is(id) {
        crate::hunter::draw(&mut cv, world);
    }

    let mut shimmer = Vec::new();
    let mut labels = Vec::new();
    bodies(
        &mut cv,
        world,
        seat,
        framing.hidden,
        &style,
        &mut labels,
        opts.overlay && opts.names,
        &opts.distant,
        &mut shimmer,
    );

    // Not when only the ground is read back: a spell is no part of that.
    let bright = if opts.survey {
        Vec::new()
    } else {
        crate::spells::draw(&mut cv, world, range, &shimmer, opts.game_lane)
    };
    let lamps = if opts.survey {
        Vec::new()
    } else {
        crate::climb::lights(&mut cv, world, seat, range)
    };

    let (tag, inv) = (cv.tag.clone(), cv.inv.clone());
    let (focal, eye, fwd) = (cv.focal, cv.eye, cv.fwd);
    let mut px = if opts.survey {
        vec![[0; 3]; opts.w * opts.h]
    } else {
        cv.finish(&sky, range)
    };
    if opts.overlay {
        overlay(&mut px, opts, &mut labels);
    }
    Image {
        w: opts.w,
        h: opts.h,
        px,
        labels,
        bright,
        lamps,
        depth: crate::words::Depth {
            tag,
            inv,
            focal,
            eye,
            fwd,
            range,
        },
    }
}

/// Towards the nearest creature, else along the facing.
fn default_look(world: &World, seat: usize, feet: V) -> Look {
    let mut best: Option<(f32, V)> = None;
    let mut consider = |p: V| {
        let d = (p[0] - feet[0]).powi(2) + (p[2] - feet[2]).powi(2);
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, p));
        }
    };
    for m in world.monsters.iter().flatten() {
        if m.alive() {
            consider(middle_of(m));
        }
    }
    for c in world.critters.iter() {
        if c.present() && c.alive() {
            let p = v3(c.pos);
            consider([p[0], p[1] + 0.5, p[2]]);
        }
    }
    let face = v3(world.players[seat].facing);
    Look::toward(
        feet,
        best.map_or(add(feet, add(face, [0.0, -0.3, 0.0])), |(_, at)| at),
    )
}

/// About the middle of a creature: the mean of its solid parts' centres.
fn middle_of(m: &sim::Monster) -> V {
    let (sp, rig) = (m.sp(), m.rig());
    let mut sum = [0.0f32; 3];
    let mut n = 0.0;
    for part in 0..sp.part_count() {
        let sh = sp.shape(part);
        if sh.hollow || !sh.solid {
            continue;
        }
        let mid = V3::new(
            sh.min.x.add(sh.max.x).mul(Fx::ratio(1, 2)),
            sh.min.y.add(sh.max.y).mul(Fx::ratio(1, 2)),
            sh.min.z.add(sh.max.z).mul(Fx::ratio(1, 2)),
        );
        sum = add(sum, v3(rig.part_to_world(part, mid)));
        n += 1.0;
    }
    if n > 0.0 {
        scale(sum, 1.0 / n)
    } else {
        v3(m.pos)
    }
}

// ---- the land ---------------------------------------------------------------

fn land(cv: &mut Canvas, ground: &Terrain, style: &Style, range: f32, id: sim::arena::ArenaId) {
    // The Underfall's plain is turf in the game's own picture, but its place
    // record says stone (the Lip's floor), so its land would read as grey.
    let turf = sim::underfall::is(id);
    const NEAREST: f32 = 1.5;
    const RINGS: usize = 58;
    const SECTORS: usize = 96;
    /// Rings nearer than this take their material every second quad, the rest
    /// every fourth: what a surface is made of is the dear question.
    const FINE: usize = 26;
    let ratio = (range / NEAREST).powf(1.0 / RINGS as f32);
    let (ex, ez) = (cv.eye[0], cv.eye[2]);
    let yaw = cv.fwd[2].atan2(cv.fwd[0]);
    // The cone of view round the look, as wide as its corner. How wide it is
    // across the floor grows as the look tips down, until it takes in straight
    // down and every direction is on the picture.
    let half = cv.h as f32 * 0.5 / cv.focal;
    let half_w = cv.w as f32 * 0.5 / cv.focal;
    let diag = (half * half + half_w * half_w).sqrt().atan() + 0.06;
    let pitch = cv.fwd[1].asin();
    let flat = pitch.cos().max(0.0);
    let steep = diag.sin() >= flat;
    let cone = if steep {
        0.0
    } else {
        (diag.sin() / flat).asin() + 0.05
    };
    let step = std::f32::consts::TAU / SECTORS as f32;
    let wanted: Vec<bool> = (0..SECTORS)
        .map(|j| {
            let a = j as f32 * step;
            let d = (a - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            steep || d.abs() < cone + step
        })
        .collect();
    let radius = |k: usize| NEAREST * ratio.powi(k as i32);
    let in_play = |k: usize, j: usize| wanted[j % SECTORS] || radius(k) < 6.0;

    // Height at every grid vertex, asked of the terrain.
    let stride = SECTORS + 1;
    let mut pts: Vec<V> = Vec::with_capacity((RINGS + 1) * stride);
    for k in 0..=RINGS {
        let r = radius(k);
        for j in 0..=SECTORS {
            let a = j as f32 * step;
            let (x, z) = (ex + r * a.cos(), ez + r * a.sin());
            if !in_play(k, j) {
                pts.push([x, 0.0, z]);
                continue;
            }
            pts.push([
                x,
                f(ground.relief_at(sim::atlas::lower_land(fx(x), fx(z)))),
                z,
            ]);
        }
    }
    // Material: one query for a block of quads, made when first wanted.
    let fine_w = SECTORS / 2 + 1;
    let coarse_w = SECTORS / 4 + 1;
    let mut fine: Vec<Option<Material>> = vec![None; (FINE / 2 + 1) * fine_w];
    let mut coarse: Vec<Option<Material>> = vec![None; (RINGS / 4 + 1) * coarse_w];
    let mut material = |k: usize, j: usize| -> Material {
        let (cell, slot, bk, bj) = if k < FINE {
            (k / 2 * fine_w + j / 2, &mut fine, 2, 2)
        } else {
            (k / 4 * coarse_w + j / 4, &mut coarse, 4, 4)
        };
        *slot[cell].get_or_insert_with(|| {
            let (kc, jc) = (
                (k / bk * bk) as f32 + bk as f32 * 0.5,
                (j / bj * bj) as f32 + bj as f32 * 0.5,
            );
            let r = NEAREST * ratio.powf(kc);
            let a = jc * step;
            let (x, z) = (ex + r * a.cos(), ez + r * a.sin());
            let m = ground.floor_at(sim::atlas::lower_land(fx(x), fx(z)));
            if turf && m == Material::Rock {
                // Off the map's places the land is "rock" whatever its lie:
                // the gentle part is the basin's turf.
                let h = |dx: f32, dz: f32| {
                    f(ground.relief_at(sim::atlas::lower_land(fx(x + dx), fx(z + dz))))
                };
                let rise = (h(6.0, 0.0) - h(-6.0, 0.0))
                    .abs()
                    .max((h(0.0, 6.0) - h(0.0, -6.0)).abs());
                if rise < 5.0 { Material::Grass } else { m }
            } else {
                m
            }
        })
    };
    let mut colours: Vec<Option<[f32; 3]>> = vec![None; RINGS * stride];
    for k in 0..RINGS {
        for j in 0..SECTORS {
            if !in_play(k, j) {
                continue;
            }
            let (p00, p01) = (pts[k * stride + j], pts[k * stride + j + 1]);
            let (p10, p11) = (pts[(k + 1) * stride + j], pts[(k + 1) * stride + j + 1]);
            let m = material(k, j);
            // Near, each quad is asked its own colour; far, a block of them.
            let (bk, bj) = if k < FINE { (1, 1) } else { (2, 2) };
            let cell = k / bk * bk * stride + j / bj * bj;
            let mut albedo = *colours[cell].get_or_insert_with(|| {
                let r = NEAREST * ratio.powf((k / bk * bk) as f32 + bk as f32 * 0.5);
                let a = ((j / bj * bj) as f32 + bj as f32 * 0.5) * step;
                let (x, z) = (ex + r * a.cos(), ez + r * a.sin());
                crate::ground::colour(ground, &style.pal, m, turf, x, z)
                    .unwrap_or_else(|| style.of(m))
            });
            // Ground the eye can judge distances by: a coarse checker
            // anchored to the world, and a little life on each cell.
            let (cx, cz) = ((p00[0] + p11[0]) * 0.5, (p00[2] + p11[2]) * 0.5);
            let check = if ((cx / 3.0).floor() as i32 + (cz / 3.0).floor() as i32) & 1 == 0 {
                1.0
            } else {
                0.9
            };
            let jit = check * (0.96 + 0.08 * jitter((cx * 1.5) as i32, (cz * 1.5) as i32));
            for c in albedo.iter_mut() {
                *c *= jit;
            }
            for (a, b, c) in [(p00, p10, p11), (p00, p11, p01)] {
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                // Wound either way round the ring; the ground faces up.
                if n[1] < 0.0 {
                    n = scale(n, -1.0);
                }
                cv.tri_open(a, b, c, n, albedo);
            }
        }
    }
    // The disc under the eye, inside the first ring.
    let hub = [
        ex,
        f(ground.relief_at(sim::atlas::lower_land(fx(ex), fx(ez)))),
        ez,
    ];
    let albedo = style.of(material(0, 0));
    for j in 0..SECTORS {
        let (a, b) = (pts[j], pts[j + 1]);
        cv.tri_open(hub, a, b, [0.0, 1.0, 0.0], albedo);
    }
}

// ---- solids -----------------------------------------------------------------

fn solids(cv: &mut Canvas, ground: &Terrain, style: &Style, range: f32, feet: V) {
    let chest = add(feet, [0.0, 1.2, 0.0]);
    let eye = V3::new(fx(cv.eye[0]), fx(cv.eye[1]), fx(cv.eye[2]));
    let rods = sim::underfall::seam::solids();
    for s in ground.around(eye, fx(range)) {
        if crate::climb::hidden(&s, ground.arena.id, &rods) {
            continue;
        }
        let c = [
            (f(s.min.x) + f(s.max.x)) * 0.5,
            (f(s.min.y) + f(s.max.y)) * 0.5,
            (f(s.min.z) + f(s.max.z)) * 0.5,
        ];
        let rad = {
            let d = sub([f(s.max.x), f(s.max.y), f(s.max.z)], c);
            dot(d, d).sqrt()
        };
        let to = sub(c, cv.eye);
        let ahead = dot(to, cv.fwd);
        // Behind the eye, or out of range: not in the picture.
        if ahead < -rad || dot(to, to).sqrt() - rad > range {
            continue;
        }
        // What the camera passes through and stands between it and her is seen
        // through, as the game draws it (`game::window`): left out here.
        if !s.holds_the_camera() && s.material != Material::Water && crosses(&s, cv.eye, chest) {
            continue;
        }
        let mut albedo = style.of(s.material);
        // A tall water box is a fall (`game::forms::MOUTHS` draws it as a
        // river leaving the lid): a pale white-blue band, as it reads in the
        // game, not the lake's teal.
        if s.material == Material::Water && f(s.max.y) - f(s.min.y) > 8.0 {
            albedo = [0.82, 0.92, 0.98];
        }
        // Water standing on the Underfall's lid: the lake's teal is the
        // turf's own, and a pool of it could not be told from the ground.
        if s.material == Material::Water
            && sim::underfall::is(ground.arena.id)
            && f(s.min.y) > 150.0
        {
            albedo = [0.20, 0.42, 0.85];
        }
        let jit = 0.93 + 0.14 * jitter((c[0] * 3.0) as i32, (c[2] * 3.0) as i32);
        for k in albedo.iter_mut() {
            *k *= jit;
        }
        cv.cur = crate::words::of_solid(&s);
        // The Underfall's lid: turf on top and dark down its broken sides, as
        // the game draws it. All one grey, its hole could not be told from
        // the roof round it.
        let o = ground.origin();
        let top = f(s.max.y) + f(o.y);
        if sim::underfall::is(ground.arena.id)
            && s.material == Material::Rock
            && (top - sim::underfall::layout::SHELF_TOP as f32).abs() < 0.6
            && ground.hangs(&s)
            // From above; from the pit it is the rock of a cavern's roof.
            && cv.eye[1] > f(s.min.y)
        {
            solid(cv, &s, LID_SIDE);
            lid_top(cv, &s, [f(o.x), f(o.z)], style.of(Material::Grass));
            continue;
        }
        solid(cv, &s, albedo);
    }
}

/// Does a solid stand on the line from the eye to her, short of her?
fn crosses(s: &Solid, eye: V, to: V) -> bool {
    let line = sub(to, eye);
    (0..20).any(|k| {
        let p = add(eye, scale(line, k as f32 / 21.0));
        let at = V3::new(fx(p[0]), fx(p[1]), fx(p[2]));
        at.y > s.min.y && at.y < s.max.y && s.covers_at(at.x, at.z, at.y, Fx::ratio(3, 10))
    })
}

/// The lid's broken side, and the bare pale rock along its edge.
const LID_SIDE: [f32; 3] = [0.10, 0.14, 0.19];
const LID_RIM: [f32; 3] = [0.76, 0.71, 0.62];

/// The top of a box of the lid: turf, and near the eye a pale rim along
/// whatever is open to the pit.
fn lid_top(cv: &mut Canvas, s: &Solid, o: [f32; 2], turf: [f32; 3]) {
    const NEAR: f32 = 48.0;
    const CELL: f32 = 2.0;
    let y = f(s.max.y);
    let (x0, x1, z0, z1) = (f(s.min.x), f(s.max.x), f(s.min.z), f(s.max.z));
    let (ex, ez) = (cv.eye[0], cv.eye[2]);
    let mut quad = |xa: f32, xb: f32, za: f32, zb: f32, y: f32, rgb: [f32; 3]| {
        let (a, b) = ([xa, y, za], [xb, y, za]);
        let (c, d) = ([xb, y, zb], [xa, y, zb]);
        for t in [[a, b, c], [a, c, d]] {
            cv.tri_open(t[0], t[1], t[2], [0.0, 1.0, 0.0], rgb);
        }
    };
    quad(x0, x1, z0, z1, y + 0.02, turf);
    // The rim, a cell at a time: bare where the pit is within a stride or two.
    let open = |x: f32, z: f32| {
        sim::underfall::rent::open_to_sky((x + o[0]).round() as i32, (z + o[1]).round() as i32)
    };
    let cells = |lo: f32, hi: f32, at: f32| {
        let (a, b) = (lo.max(at - NEAR), hi.min(at + NEAR));
        ((a / CELL).floor() as i32)..((b / CELL).ceil() as i32)
    };
    for i in cells(x0, x1, ex) {
        for k in cells(z0, z1, ez) {
            let (xa, za) = (i as f32 * CELL, k as f32 * CELL);
            let (cx, cz) = (xa + CELL * 0.5, za + CELL * 0.5);
            let rim = [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)]
                .iter()
                .any(|(dx, dz)| open(cx + dx, cz + dz));
            if rim {
                let (xb, zb) = ((xa + CELL).min(x1), (za + CELL).min(z1));
                quad(xa.max(x0), xb, za.max(z0), zb, y + 0.05, LID_RIM);
            }
        }
    }
}

/// What the fighters have raised out of the floor, or planted in it: stones,
/// a shield, a plant (`stones::gather`, which every collision reads).
fn raised(cv: &mut Canvas, world: &World, style: &Style) {
    for s in sim::stones::gather(&world.players).iter().flatten() {
        let up = f(s.height()) * f(s.risen());
        if up < 0.02 {
            continue;
        }
        let mut col = style.of(Material::Stone);
        if s.lit > 0 {
            col = [1.0, 0.55, 0.2];
        }
        cv.cur = crate::words::STONE;
        let r = f(s.radius());
        prism(cv, v3(s.at), up, r, r, 0.0, 12, col);
    }
}

fn solid(cv: &mut Canvas, s: &Solid, albedo: [f32; 3]) {
    let (lo, hi) = (v3(s.min), v3(s.max));
    match s.shape {
        Shape::Box => {
            let c = scale(add(lo, hi), 0.5);
            let h = scale(sub(hi, lo), 0.5);
            obox(
                cv,
                c,
                [h[0], 0.0, 0.0],
                [0.0, h[1], 0.0],
                [0.0, 0.0, h[2]],
                albedo,
            );
        }
        Shape::Turned {
            half,
            half_wide,
            cos,
            sin,
        } => {
            let c = scale(add(lo, hi), 0.5);
            let hy = (hi[1] - lo[1]) * 0.5;
            obox(
                cv,
                c,
                [f(cos) * f(half), 0.0, f(sin) * f(half)],
                [0.0, hy, 0.0],
                [-f(sin) * f(half_wide), 0.0, f(cos) * f(half_wide)],
                albedo,
            );
        }
        // The cart's deck: a turned box leaning as its top does, `hi` being
        // its highest corner.
        Shape::Deck {
            cos,
            sin,
            half,
            half_wide,
            pitch,
            roll,
        } => {
            let (half, half_wide, pitch, roll) = Shape::deck_sizes(half, half_wide, pitch, roll);
            let (climb, lean) = (f(pitch) * f(half), f(roll) * f(half_wide));
            let top = hi[1] - climb.abs() - lean.abs();
            let hy = ((top - lo[1]) * 0.5).max(0.05);
            obox(
                cv,
                [(lo[0] + hi[0]) * 0.5, top - hy, (lo[2] + hi[2]) * 0.5],
                [f(cos) * f(half), climb, f(sin) * f(half)],
                [0.0, hy, 0.0],
                [-f(sin) * f(half_wide), lean, f(cos) * f(half_wide)],
                albedo,
            );
        }
        Shape::Round {
            bottom,
            top,
            hollow,
        } => {
            let c = scale(add(lo, hi), 0.5);
            prism(
                cv,
                [c[0], lo[1], c[2]],
                hi[1] - lo[1],
                f(bottom),
                f(top),
                f(hollow),
                10,
                albedo,
            );
        }
    }
}

/// An oriented box: centre, and the three half-axes. Outward normals are the
/// unit axes.
pub(crate) fn obox(cv: &mut Canvas, c: V, hx: V, hy: V, hz: V, albedo: [f32; 3]) {
    let corner =
        |sx: f32, sy: f32, sz: f32| add(c, add(scale(hx, sx), add(scale(hy, sy), scale(hz, sz))));
    type Face = ([(f32, f32, f32); 4], V);
    let faces: [Face; 6] = [
        // +x, -x, +y, -y, +z, -z, each wound round its edge
        (
            [(1., -1., -1.), (1., 1., -1.), (1., 1., 1.), (1., -1., 1.)],
            unit(hx),
        ),
        (
            [
                (-1., -1., 1.),
                (-1., 1., 1.),
                (-1., 1., -1.),
                (-1., -1., -1.),
            ],
            scale(unit(hx), -1.0),
        ),
        (
            [(-1., 1., -1.), (-1., 1., 1.), (1., 1., 1.), (1., 1., -1.)],
            unit(hy),
        ),
        (
            [
                (-1., -1., 1.),
                (-1., -1., -1.),
                (1., -1., -1.),
                (1., -1., 1.),
            ],
            scale(unit(hy), -1.0),
        ),
        (
            [(1., -1., 1.), (1., 1., 1.), (-1., 1., 1.), (-1., -1., 1.)],
            unit(hz),
        ),
        (
            [
                (-1., -1., -1.),
                (-1., 1., -1.),
                (1., 1., -1.),
                (1., -1., -1.),
            ],
            scale(unit(hz), -1.0),
        ),
    ];
    for (q, n) in faces {
        // A degenerate axis gives a degenerate face; skip it.
        if dot(n, n) < 0.5 {
            continue;
        }
        let p = [
            corner(q[0].0, q[0].1, q[0].2),
            corner(q[1].0, q[1].1, q[1].2),
            corner(q[2].0, q[2].1, q[2].2),
            corner(q[3].0, q[3].1, q[3].2),
        ];
        cv.quad(p, n, albedo);
    }
}

/// A round solid: `bottom` radius at `base`, `top` radius `height` above it,
/// with a hole `hollow` across if above zero.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prism(
    cv: &mut Canvas,
    base: V,
    height: f32,
    bottom: f32,
    top: f32,
    hollow: f32,
    sides: usize,
    albedo: [f32; 3],
) {
    let ring = |r: f32, y: f32, i: usize| {
        let a = i as f32 / sides as f32 * std::f32::consts::TAU;
        [base[0] + r * a.cos(), base[1] + y, base[2] + r * a.sin()]
    };
    let slope = if height > 1e-4 {
        (bottom - top) / height
    } else {
        0.0
    };
    for i in 0..sides {
        let j = (i + 1) % sides;
        let mid = (i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
        let n = unit([mid.cos(), slope, mid.sin()]);
        cv.quad(
            [
                ring(bottom, 0.0, i),
                ring(bottom, 0.0, j),
                ring(top, height, j),
                ring(top, height, i),
            ],
            n,
            albedo,
        );
        let up = [0.0, 1.0, 0.0];
        let down = [0.0, -1.0, 0.0];
        if hollow > 0.0 {
            // The top as a ring, and the inside wall.
            let inner = hollow.min(top * 0.95);
            cv.quad(
                [
                    ring(top, height, i),
                    ring(top, height, j),
                    ring(inner, height, j),
                    ring(inner, height, i),
                ],
                up,
                albedo,
            );
            cv.quad(
                [
                    ring(inner, 0.0, i),
                    ring(inner, height, i),
                    ring(inner, height, j),
                    ring(inner, 0.0, j),
                ],
                [-mid.cos(), 0.0, -mid.sin()],
                albedo,
            );
        } else {
            let c_top = [base[0], base[1] + height, base[2]];
            cv.tri(
                c_top,
                ring(top, height, j),
                ring(top, height, i),
                up,
                albedo,
            );
        }
        cv.tri(
            base,
            ring(bottom, 0.0, i),
            ring(bottom, 0.0, j),
            down,
            albedo,
        );
    }
}

// ---- bodies -----------------------------------------------------------------

const SEATS: [[f32; 3]; 4] = [
    [0.30, 0.55, 0.95],
    [0.95, 0.60, 0.20],
    [0.40, 0.80, 0.40],
    [0.85, 0.40, 0.80],
];

#[allow(clippy::too_many_arguments)]
fn bodies(
    cv: &mut Canvas,
    world: &World,
    seat: usize,
    hidden: f32,
    style: &Style,
    labels: &mut Vec<Label>,
    overlay: bool,
    distant: &[crate::Distant],
    shimmer: &mut Vec<[V; 4]>,
) {
    // Fighters.
    let height = f(sim::tuning::body_height());
    let posed = view::interpolate(world, world, 1.0);
    for (i, p) in world.players.iter().enumerate() {
        // Her own body is left out only when the camera is in it. The game
        // dims it a little under the crosshair and she still sees it; at a
        // fifth hidden it was dropped, which is every level look, and tester
        // after tester did not know which figure they were.
        // Nor is one the climb's light has caught: they are light
        // (`climb::lights`).
        if !world.is_present(i) || (i == seat && hidden > 0.6) || p.drawn > 0 {
            continue;
        }
        let base = v3(p.pos);
        cv.cur = if i == seat {
            crate::words::SELF
        } else {
            crate::words::BODY
        };
        let mut c = SEATS[i % SEATS.len()];
        if p.health <= 0 {
            c = [c[0] * 0.4, c[1] * 0.4, c[2] * 0.4];
        }
        // **The body in the pose the game puts it in**, a box a bone
        // (`view::play`, the same answer the game skins its models with): a
        // swing, a dodge, a swim and a fall look like themselves, and a person
        // looks like one. A column until 2026-12-23, which one walker after
        // another could not tell for themselves.
        let input = view::play::PoseInput::of(&posed.players[i], p.class, &posed);
        let bones = view::skeleton::skeleton_for(p.class);
        let pose = view::pose::seed(world, i, view::play::pose_for(input));
        let skin = view::skeleton::solve(&bones, &pose);
        let facing = [f(p.facing.x), f(p.facing.z)];
        let turn = view::body_turn(facing);
        if p.glide > 0 {
            let hand = |left| skin.box_of(&bones, view::hand_joint(left)).0;
            let grip = view::into_world(scale(add(hand(true), hand(false)), 0.5), base, facing);
            crate::pods::bloom(cv, add(grip, [0., look::pod::GRIP, 0.]), p.glide);
        }
        for j in view::skeleton::JOINTS {
            let (at, rot) = skin.box_of(&bones, j);
            let half = bones.bone(j).half;
            let axis = |k: usize| {
                let mut e = [0.0; 3];
                e[k] = half[k];
                turn.rotate(rot.rotate(e))
            };
            // The head and the hands bare, the legs darker than the coat.
            let name = j.name().to_lowercase();
            let tone = if name.contains("head") || name.contains("hand") {
                [c[0] * 0.3 + 0.62, c[1] * 0.3 + 0.5, c[2] * 0.3 + 0.4]
            } else if ["leg", "foot", "thigh", "shin", "toe", "calf"]
                .iter()
                .any(|w| name.contains(w))
            {
                [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6]
            } else {
                c
            };
            obox(
                cv,
                view::into_world(at, base, facing),
                axis(0),
                axis(1),
                axis(2),
                tone,
            );
        }
        if i != seat {
            mark(cv, base, height, c);
        }
        if overlay && i != seat {
            let head = [base[0], base[1] + height + 0.35, base[2]];
            labels.push(label(cv, format!("P{} {}", i + 1, p.class.name()), head));
        }
    }

    cv.cur = crate::words::BODY;

    // Creatures: every part's box, at the rig's pose.
    for (slot, m) in world.monsters.iter().enumerate() {
        let Some(m) = m else { continue };
        let sp = m.sp();
        let rig = m.rig();
        let hue = species_colour(sp.name, style);
        let mut head: Option<V> = None;
        let mut top: Option<V> = None;
        for part in 0..sp.part_count() {
            let sh = sp.shape(part);
            if sh.hollow || rig.buried & (1u64 << part) != 0 {
                continue;
            }
            // A veil: what is not shown is not drawn, and what is half shown
            // is a shimmer (`World::shown`, as the game asks it).
            let shown = world.shown(slot, part);
            if shown <= Fx::ZERO {
                continue;
            }
            let info = &sp.parts[part];
            let mid = V3::new(
                sh.min.x.add(sh.max.x).mul(Fx::ratio(1, 2)),
                sh.min.y.add(sh.max.y).mul(Fx::ratio(1, 2)),
                sh.min.z.add(sh.max.z).mul(Fx::ratio(1, 2)),
            );
            let half = V3::new(
                sh.max.x.sub(sh.min.x).mul(Fx::ratio(1, 2)),
                sh.max.y.sub(sh.min.y).mul(Fx::ratio(1, 2)),
                sh.max.z.sub(sh.min.z).mul(Fx::ratio(1, 2)),
            );
            let w = |l: V3| v3(rig.part_to_world(part, l));
            let c = w(mid);
            let hx = sub(w(V3::new(mid.x.add(half.x), mid.y, mid.z)), c);
            let hy = sub(w(V3::new(mid.x, mid.y.add(half.y), mid.z)), c);
            let hz = sub(w(V3::new(mid.x, mid.y, mid.z.add(half.z))), c);
            let mut col = hue;
            if info.weak {
                col = [0.92, 0.42, 0.30];
            } else if !sh.solid {
                col = [
                    col[0] * 0.5 + 0.45,
                    col[1] * 0.5 + 0.45,
                    col[2] * 0.5 + 0.40,
                ];
            }
            if !m.alive() {
                col = [col[0] * 0.5, col[1] * 0.5, col[2] * 0.5];
            }
            if shown < Fx::ONE {
                shimmer.push([c, hx, hy, hz]);
                continue;
            }
            obox(cv, c, hx, hy, hz, col);
            let crown = [c[0], c[1] + hy[1].abs() + hx[1].abs() + hz[1].abs(), c[2]];
            if info.name.to_lowercase().contains("head") && head.is_none() {
                head = Some(crown);
            }
            if top.is_none_or(|t| crown[1] > t[1]) {
                top = Some(crown);
            }
        }
        if let Some(at) = top {
            let foot = v3(m.pos);
            mark(cv, foot, (at[1] - foot[1]).max(1.0), hue);
        }
        if overlay && let Some(at) = head.or(top) {
            let hp = if m.alive() {
                String::new()
            } else {
                " (down)".into()
            };
            labels.push(label(
                cv,
                format!("{}{}", sp.name, hp),
                add(at, [0.0, 0.5, 0.0]),
            ));
        }
    }

    if world.bred.on {
        bred(cv, world, style);
    }

    // Critters: one body box each.
    let csp = world.critters.sp();
    type Tally = (u32, [f32; 3], f32);
    let mut herd: Tally = (0, [0.0; 3], 0.0);
    let body = |cv: &mut Canvas,
                n: usize,
                c: &sim::critter::Critter,
                sp: &sim::species::Species,
                tally: &mut Tally| {
        let b = c.body(sp);
        let (cs, sn) = (f(b.cos), f(b.sin));
        let (hl, hw, ht) = (f(b.half_len), f(b.half_wid), f(b.height));
        let foot = v3(b.foot);
        // A dead one goes over on to its side.
        let over = sim::critter::died(sp, c).map_or(0.0, |d| view::wild::toppled(d as f32, ht))
            * std::f32::consts::FRAC_PI_2;
        let (ro, co) = over.sin_cos();
        let half = ht * 0.5;
        let rest = half * co.abs() + hw * ro.abs();
        let centre = [foot[0], foot[1] + rest, foot[2]];
        let mut col = SEATS[(n + 1) % 4];
        col = [col[0] * 0.6 + 0.3, col[1] * 0.4 + 0.2, col[2] * 0.3 + 0.1];
        if !c.alive() {
            col = [col[0] * 0.5, col[1] * 0.5, col[2] * 0.5];
        }
        obox(
            cv,
            centre,
            [cs * hl, 0.0, sn * hl],
            [-sn * half * ro, half * co, cs * half * ro],
            [-sn * hw * co, -hw * ro, cs * hw * co],
            col,
        );
        if c.alive() {
            mark(cv, foot, ht.max(hl), col);
            tally.0 += 1;
            tally.1 = add(tally.1, foot);
            tally.2 = tally.2.max(ht);
        }
    };
    let wading = (world.critters.species == sim::species::SpeciesId::LAKESTILTS)
        .then_some(world.pack.as_ref())
        .flatten()
        .map(sim::species::lakestilts::mood);
    for (n, c) in world.critters.iter().enumerate() {
        if let Some(mood) = wading {
            // A dead one is gone when its time is up, as the game has it.
            if c.present() && !(c.state == sim::critter::is::DEAD && c.timer == 0) {
                let tall = crate::waders::draw(cv, c, csp, mood, n);
                if c.alive() {
                    let foot = v3(c.pos);
                    mark(cv, foot, tall.max(0.5), look::waders::part_rgb(0, false));
                    herd.0 += 1;
                    herd.1 = add(herd.1, foot);
                    herd.2 = herd.2.max(tall);
                }
            }
        } else if c.present() {
            body(cv, n, c, csp, &mut herd);
        }
    }
    // The Meadow's records: the same box, at the place the game draws them.
    let mut far: Vec<(sim::species::SpeciesId, Tally)> = Vec::new();
    for d in distant {
        let at = match far.iter().position(|x| x.0 == d.species) {
            Some(k) => k,
            None => {
                far.push((d.species, (0, [0.0; 3], 0.0)));
                far.len() - 1
            }
        };
        if d.species == sim::species::SpeciesId::LAKESTILTS {
            let calm = sim::species::lakestilts::Mood::Calm;
            let tall = crate::waders::draw(cv, &d.critter, d.species.get(), calm, d.id as usize);
            let (foot, t) = (v3(d.critter.pos), &mut far[at].1);
            mark(cv, foot, tall.max(0.5), look::waders::part_rgb(0, false));
            (t.0, t.1, t.2) = (t.0 + 1, add(t.1, foot), t.2.max(tall));
            continue;
        }
        body(
            cv,
            d.id as usize,
            &d.critter,
            d.species.get(),
            &mut far[at].1,
        );
    }
    // One label for the herd, over its middle, with its head count.
    if overlay && herd.0 > 0 {
        let at = scale(herd.1, 1.0 / herd.0 as f32);
        labels.push(label(
            cv,
            format!("{} x{}", csp.name, herd.0),
            add(at, [0.0, herd.2 + 1.0, 0.0]),
        ));
    }
    if overlay {
        for (sp, (n, sum, h)) in far {
            if n > 0 {
                let at = scale(sum, 1.0 / n as f32);
                labels.push(label(
                    cv,
                    format!("{} x{} (far)", sp.get().name, n),
                    add(at, [0.0, h + 1.0, 0.0]),
                ));
            }
        }
    }
}

/// **The place's bred creatures**, awake or resting at their homes
/// (`Pool::body_of`): every box of the body
/// as the game places it (`sim::breed::world::boxes`), and a swarm as its
/// members. Until 2026-12-23 they were in a tester's words and in no picture:
/// one struck a five-metre animal a pace off, looking at bare grass.
fn bred(cv: &mut Canvas, world: &World, style: &Style) {
    use sim::breed::world as wild;
    let (now, origin) = (world.frame as i32, world.map_origin());
    let blank = wild::PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    };
    let mut boxes = [blank; sim::beast::MAX_PARTS];
    let mut members = [V3::ZERO; 256];
    if !world.bred.on {
        return;
    }
    let ground = world.terrain();
    let high = wild::on_the_lid(world);
    for kind in world.bred.drawn(world.arena) {
        let Some(l) = &world
            .bred
            .body_of(kind, world.frame as i32, origin, &ground, high)
        else {
            continue;
        };
        let mut col = species_colour(&format!("bred {}", l.kind), style);
        if !l.alive() {
            col = scale(col, 0.5);
        }
        let foot = v3(l.pos());
        let awake = world.bred.slot_of(kind).is_some();
        if wild::is_swarm(l.kind as usize) {
            if wild::is_herd(l) {
                herd(cv, world, l, awake, col);
                continue;
            }
            let h = v3(wild::member_half(l.kind as usize));
            let n = if l.alive() {
                wild::swarm_members(l, now, &ground, &mut members)
            } else {
                wild::swarm_fallen(l, &ground, &mut members)
            };
            for at in &members[..n] {
                let at = v3(*at);
                obox(
                    cv,
                    at,
                    [h[0], 0.0, 0.0],
                    [0.0, h[2], 0.0],
                    [0.0, 0.0, h[1]],
                    col,
                );
                if awake {
                    mark(cv, at, h[2] * 2.0, col);
                }
            }
            // One at rest across the lake is one thing far off, not a
            // hundred bright ones.
            if !awake {
                mark(cv, foot, h[2] * 2.0, col);
            }
            continue;
        }
        let n = wild::boxes(l, now, origin, &mut boxes);
        view::wild::fall(l, &ground, &mut boxes[..n]);
        let mut top = foot[1];
        for b in &boxes[..n] {
            let side = |k: usize, half: Fx| scale(v3(b.axes[k]), f(half));
            let (hx, hy, hz) = (side(0, b.half.x), side(2, b.half.z), side(1, b.half.y));
            let c = v3(b.centre);
            obox(cv, c, hx, hy, hz, col);
            top = top.max(c[1] + hx[1].abs() + hy[1].abs() + hz[1].abs());
        }
        mark(cv, foot, (top - foot[1]).max(0.3), col);
    }
}

/// **A herd**: every animal of it whole (`world::herd_animal`), where and as the
/// game draws it (`view::wild::mites`).
fn herd(cv: &mut Canvas, world: &World, l: &sim::breed::world::Live, awake: bool, col: [f32; 3]) {
    use sim::breed::world as wild;
    let blank = wild::PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    };
    let mut boxes = [blank; sim::beast::MAX_PARTS];
    let n = wild::herd_animal(l.kind as usize, &mut boxes);
    let mut mites = vec![view::wild::Mite::default(); view::wild::MAX_MITES];
    let many = view::wild::mites(world, &world.terrain(), &mut mites);
    for m in mites[..many].iter().filter(|m| m.whole && m.kind == l.kind) {
        let turns = m.yaw * std::f32::consts::TAU;
        let (s, c) = turns.sin_cos();
        let (os, oc) = (m.over * std::f32::consts::FRAC_PI_2).sin_cos();
        // Over about the line it looks along, and then round to its way.
        let put = |p: V| {
            let (x, y, z) = (p[0], p[1] * oc - p[2] * os, p[1] * os + p[2] * oc);
            [x * c - z * s, y, x * s + z * c]
        };
        let mut top = 0.0f32;
        for b in &boxes[..n] {
            let side = |k: usize, half: Fx| put(scale(v3(b.axes[k]), f(half)));
            let (hx, hy, hz) = (side(0, b.half.x), side(2, b.half.z), side(1, b.half.y));
            let at = add(m.at, put(v3(b.centre)));
            obox(cv, at, hx, hy, hz, col);
            top = top.max(at[1] - m.at[1]);
        }
        if awake {
            mark(cv, m.at, top.max(0.3), col);
        }
    }
    if !awake {
        mark(cv, v3(l.pos()), 1.0, col);
    }
}

/// Mark a body if it would come out under four pixels tall: where it is, in a
/// colour that holds against the haze.
fn mark(cv: &mut Canvas, foot: V, height: f32, rgb: [f32; 3]) {
    let d = sub(foot, cv.eye);
    let dist = dot(d, d).sqrt().max(0.1);
    if height / dist * cv.focal < 4.0 {
        let c = [
            (rgb[0] * 0.6 + 0.4).min(1.0),
            (rgb[1] * 0.6 + 0.25).min(1.0),
            (rgb[2] * 0.3).min(1.0),
        ];
        cv.marks.push((
            [foot[0], foot[1] + height * 0.6, foot[2]],
            look::sheet::byte(c),
        ));
    }
}

fn species_colour(name: &str, style: &Style) -> [f32; 3] {
    let mut h = 17u32;
    for b in name.bytes() {
        h = h.wrapping_mul(31).wrapping_add(b as u32);
    }
    // Derived from the arena's own accent so the creature sits in the place,
    // pushed apart from the floor so it still reads.
    let a = style.pal.accent;
    let t = (h % 5) as f32 * 0.08;
    [
        (a[0] * 0.7 + 0.05 + t).clamp(0.0, 1.0),
        (a[1] * 0.6 + 0.05).clamp(0.0, 1.0),
        (a[2] * 0.6 + 0.05 + 0.1 - t).clamp(0.0, 1.0),
    ]
}

fn label(cv: &Canvas, text: String, at: V) -> Label {
    let d = sub(at, cv.eye);
    let metres = dot(d, d).sqrt();
    match cv.project(at) {
        Some((x, y, _)) => Label {
            on_screen: x >= 0.0 && x < cv.w as f32 && y >= 0.0 && y < cv.h as f32,
            text,
            at: (x, y),
            metres,
        },
        None => Label {
            text,
            at: (f32::NAN, f32::NAN),
            metres,
            on_screen: false,
        },
    }
}

// ---- overlay ----------------------------------------------------------------

fn overlay(px: &mut [[u8; 3]], opts: &Options, labels: &mut [Label]) {
    let (w, h) = (opts.w, opts.h);
    // The crosshair: where the player's aim is, always the middle.
    let (cx, cy) = (w / 2, h / 2);
    let mut put = |x: i32, y: i32, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            px[y as usize * w + x as usize] = c;
        }
    };
    for d in -5i32..=5 {
        if d.abs() >= 2 {
            for (dx, dy) in [(d, 0), (0, d)] {
                put(cx as i32 + dx, cy as i32 + dy, [255, 255, 255]);
                put(
                    cx as i32 + dx + (dy != 0) as i32,
                    cy as i32 + dy + (dx != 0) as i32,
                    [20, 20, 20],
                );
            }
        }
    }
    // Labels, in the 3x5 font at double size, over a dark plate.
    for l in labels.iter().filter(|l| l.on_screen) {
        let text = format!("{} {:.0}M", l.text, l.metres);
        let (tw, th) = (text.chars().count() * 8, 10);
        let x0 = (l.at.0 as i32 - tw as i32 / 2).clamp(1, (w as i32 - tw as i32 - 1).max(1));
        let y0 = (l.at.1 as i32 - th as i32 - 4).clamp(1, (h as i32 - th as i32 - 1).max(1));
        look::sheet::box_at(
            px,
            w,
            ((x0 - 1) as usize, (y0 - 1) as usize),
            (tw + 1, th + 2),
            [10, 10, 14],
        );
        look::sheet::text(px, w, x0 as usize, y0 as usize, &text);
    }
}
