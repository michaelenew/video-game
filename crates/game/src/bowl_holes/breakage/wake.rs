//! One contact history for a free quarry and one hauling a cart. Measure
//! movement in map coordinates on simulation ticks, never camera frames.
use super::*;
use sim::arena::ArenaId;
use sim::breed::quarry::{Doing, Tail};
use sim::tuning as t;
use std::collections::BTreeMap;

type Key = (i32, i32);
fn point((x, z): Key) -> Vec2 {
    let h = |i| hash01(x as u32, z as u32, i);
    Vec2::new(x as f32 + 0.44 * h(1), z as f32 + 0.44 * h(2))
}

// Turf settles back after the buried mass passes. The crease and any
// broken banks remain. Each vertex stays on its original patch of ground.
const SETTLE: u32 = sim::TICK_HZ / 2;
/// **The swell ahead of a pass's head**: how many rises along the lead, how
/// far across each reaches (m), and for a rise `d` metres ahead of the head in
/// a lead of `lead`, how high it stands (m) and how far the crack along its
/// crest opens each side. Highest, and cracked widest, at the head.
const SWELLS: usize = 8;
/// **A pass's back is 24 m thick** (2027-01-02): the ground ahead of its head
/// rises in mounds 8 m in radius and 3 m high, as the back that follows is
/// 12 m in radius; they were 3.4 m and 1.3 for a tail.
const SWELL_RADIUS: f32 = 8.0;
fn swell(d: f32, lead: f32) -> (f32, f32) {
    let near = (1. - d / (lead * 1.25)).clamp(0., 1.);
    (3.2 * (0.5 + 0.5 * near), 0.7 + 1.1 * near)
}
/// **The earth a pass heaves up its flanks** (2027-01-02, the owner: "less
/// with heaved earth coming up its sides"): a mound round each of a few places
/// along its back, as wide as the back's radius and [`SKIRT`] metres more, as
/// high as [`HEAVE`] at the crest, pressed again every [`EVERY`] ticks so that
/// it holds while the back is up and settles when it falls.
const SKIRT: f32 = 8.;
const HEAVE: f32 = 8.5;
const EVERY: u32 = 3;
/// The pieces of the back it is pressed at.
const SAMPLES: [usize; 5] = [1, 4, 7, 10, 13];

#[derive(Default)]
pub(super) struct Soil {
    /// Whether it was ploughed down in the pit (the lower land), not the
    /// bowl: a wake keeps both, and the roof's mouth and the bowl's turf are
    /// only of the bowl's.
    low: bool,
    y: f32,
    crease: f32,
    lift: f32,
    pressed: u32,
    cut: f32,
    bank: f32,
    drag: Vec2,
    grain: f32,
    split: f32,
    /// How deep a pass's back has torn this ground (nought to one): its
    /// track, which stays for the visit (drawn as a trench between banks).
    scar: f32,
    /// The turf of the land here, for the swell ahead of a pass to be made of
    /// (all nought where it is not set: the bowl's own).
    turf: [f32; 3],
}

impl Soil {
    fn height(&self, now: u32) -> f32 {
        let left = 1. - now.saturating_sub(self.pressed).min(SETTLE) as f32 / SETTLE as f32;
        self.lift * left * left
    }
}

#[derive(Default)]
pub(crate) struct Furrow {
    pub(super) cut: BTreeMap<Key, Soil>,
    pub(super) cast: Vec<(u32, Vec3, Vec3, f32)>,
    last: [Option<Vec3>; quarry::PLATES],
    palettes: std::collections::HashMap<ArenaId, look::Palette>,
    root: Option<Vec3>,
    pub(super) breach: Option<(u32, V3)>,
    /// Water a pass's plates threw this tick, in map coordinates, for the
    /// game's splashes (`crate::splash`) to take: the same marks a swimmer
    /// and a shot make. Drained every frame by the tick loop.
    pub(crate) waves: Vec<view::splash::Mark>,
    changed: u32,
    settling: u32,
    arena: Option<ArenaId>,
    /// Is what is marked the pit's floor, under the bowl, and not the bowl's
    /// turf or the test field's? The same marks, in the pit's own earth.
    pub(super) lower: bool,
}

/// **The swell's turf is the land's, lit as the land's** (2027-01-02, the fourth
/// set: a dark blue-grey mound): what the floor there is made of, the palette of
/// the place the map point is in (`land::palette_at`, as the mesh under it and
/// `heave::grass`) and its own tone, not the fight's arena palette, which is the
/// pit's cool one.
fn turf_of(
    palettes: &mut std::collections::HashMap<ArenaId, look::Palette>,
    terrain: &sim::arena::Terrain,
    ask: Fx,
    origin: V3,
    lower: bool,
    at: Vec3,
) -> [f32; 3] {
    if !lower {
        return [0.; 3];
    }
    let atlas = sim::atlas::underfall();
    let steepest = t::terrain_steepest().to_f32_for_render();
    let (m, rise, path) = if atlas.land.is_some() {
        crate::land::ground_at(atlas, at.x, at.z, 0., steepest)
    } else {
        let fx = |v: f32| Fx::from_raw((v * 65536.) as i32);
        (
            terrain.floor_at(V3::new(fx(at.x), ask, fx(at.z)).sub(origin)),
            0.,
            99.,
        )
    };
    // An ankle stream is ground (`clock::deep`), and its turf is what banks
    // it, not the water's blue.
    let m = if m == sim::arena::Material::Water {
        sim::arena::Material::Grass
    } else {
        m
    };
    let palette = crate::land::palette_at(atlas, at.x, at.z, palettes);
    crate::land::ground_colour(&palette, m, 0., steepest, rise, path.min(99.), at.x, at.z)
}

impl Furrow {
    pub(crate) fn open(&mut self, old: &World, new: &World) {
        if old.into_the_pit() && new.arena == sim::underfall::START && !new.roof_intact() {
            self.cast.clear();
            self.breach = None;
            self.root = None;
            self.settling = 0;
            self.changed = 0;
            for v in self.cut.values_mut() {
                v.lift = 0.;
            }
        } else {
            *self = Self::default();
        }
    }

    pub(super) fn revision(&self, now: u32) -> u32 {
        self.changed.max(now.min(self.settling))
    }

    /// Disturb only the cells near this frame's contact. Leave a low skirt
    /// outside the ridge and sample the dry land once for each new vertex.
    fn work(
        &mut self,
        at: Vec3,
        radius: f32,
        y: &impl Fn(Vec2) -> f32,
        mut touch: impl FnMut(&mut Soil, Vec2),
    ) {
        let n = (radius + 1.5).ceil() as i32;
        let x = at.x.floor() as i32;
        let z = at.z.floor() as i32;
        for a in x - n..=x + n {
            for b in z - n..=z + n {
                let key = (a, b);
                let site = point(key);
                let offset = site - at.xz();
                let distance = offset.length();
                if distance > radius + 1.5 {
                    continue;
                }
                let low = self.lower;
                let soil = self.cut.entry(key).or_insert_with(|| Soil {
                    low,
                    y: y(site),
                    grain: 0.65 * patches(site.x, site.y, 6., 864)
                        + 0.35 * patches(site.x, site.y, 2.2, 317),
                    ..default()
                });
                if distance < radius {
                    touch(soil, offset);
                }
            }
        }
    }

    fn press(&mut self, now: u32, at: Vec3, radius: f32, height: f32, y: &impl Fn(Vec2) -> f32) {
        self.work(at, radius, y, |soil, d| {
            let weight = 1. - d.length_squared() / (radius * radius);
            soil.crease = soil.crease.max(weight);
            let lift = height * weight * weight;
            if lift > soil.height(now) {
                soil.lift = lift;
                soil.pressed = now;
            }
        });
        self.changed = now;
        self.settling = now.saturating_add(SETTLE);
    }

    /// **A pass's back has torn this ground**: a track that stays (`Soil::scar`,
    /// deepest on the line, nought at `radius`). Not a timer and not a list: the
    /// ground keeps it, as it keeps any plough mark.
    fn scar(&mut self, now: u32, at: Vec3, radius: f32, depth: f32, y: &impl Fn(Vec2) -> f32) {
        self.work(at, radius, y, |soil, d| {
            let weight = 1. - d.length_squared() / (radius * radius);
            soil.scar = soil.scar.max(depth * weight.sqrt());
        });
        self.changed = now;
    }

    /// **A rise in the ground travelling one way**: the same lift as a press,
    /// and along its line a crack, `crack` metres each side of it, which
    /// darkens the cells it crosses (a split, as a slam's rays leave).
    #[allow(clippy::too_many_arguments)]
    fn heave(
        &mut self,
        now: u32,
        at: Vec3,
        way: Vec2,
        radius: f32,
        height: f32,
        crack: f32,
        turf: [f32; 3],
        y: &impl Fn(Vec2) -> f32,
    ) {
        let way = way.normalize_or(Vec2::X);
        self.work(at, radius, y, |soil, d| {
            soil.turf = turf;
            let weight = 1. - d.length_squared() / (radius * radius);
            soil.crease = soil.crease.max(weight);
            let lift = height * weight * weight;
            if lift > soil.height(now) {
                soil.lift = lift;
                soil.pressed = now;
            }
            let split = 1. - d.perp_dot(way).abs() / crack;
            if split > 0. && d.dot(way).abs() < 1.45 {
                soil.split = soil.split.max(split);
            }
        });
        self.changed = now;
        self.settling = now.saturating_add(SETTLE);
    }

    /// Broken turf flies along the same rays as the fresh splits. A
    /// rotating tip or a parried attack cannot move a landed impact.
    fn shatter(&mut self, now: u32, hit: Vec3, radius: f32, y: &impl Fn(Vec2) -> f32) {
        let rays: [_; 11] = std::array::from_fn(|j| {
            let h = |salt| hash01(now, j as u32, salt);
            let theta = (j as f32 + h(1) * 0.7) * std::f32::consts::TAU / 11.;
            let dir = Vec3::new(theta.cos(), 0., theta.sin());
            let length = radius * (0.6 + 0.4 * h(2));
            for k in [3, 7] {
                let mut at = hit + dir * length * h(k) * 0.64;
                at.y = y(at.xz());
                let velocity = dir * (2. + h(k + 1) * 4.) + UP * (5. + h(k + 2) * 6.);
                self.cast.push((now, at, velocity, 0.23 + 0.48 * h(k + 3)));
            }
            (dir.xz(), length)
        });
        self.work(hit, radius, y, |soil, d| {
            // The edges kick up at impact and settle into a permanent
            // broken rim. The shake itself is still the simulation's hit.
            let mut split = 0_f32;
            for (dir, length) in rays {
                let along = d.dot(dir);
                if along >= 0. && along < length {
                    let width = 0.85 - 0.46 * along / length;
                    split = split.max(1. - d.perp_dot(dir).abs() / width);
                }
            }
            if split > 0. {
                soil.split = soil.split.max(split);
                soil.lift = 0.18 + 0.46 * (1. - split);
                soil.pressed = now;
            }
        });
        self.settling = now.saturating_add(SETTLE);
        self.changed = now;
    }

    pub(crate) fn record(&mut self, w: &World) {
        if self.arena.is_some_and(|a| a != w.arena) || w.frame < self.changed {
            *self = Self::default();
        }
        self.cast
            .retain(|(at, ..)| w.frame.saturating_sub(*at) < 2 * sim::TICK_HZ);
        let bowl = w.arena == sim::underfall::START;
        if bowl {
            self.breach = w.heave.breach().zip(w.heave.impact());
        }
        if !w.bred.on || (!bowl && w.arena != ArenaId::HIGH_PLANE) {
            return;
        }
        let Some(l) = w.bred.live.iter().find(|l| l.alive() && quarry::is(l)) else {
            return;
        };
        // The authored test line already has moving physical plates.
        if quarry::on_the_line(l).is_some_and(|(line, _)| line != heave::BOWL_LINE) {
            return;
        }
        self.arena = Some(w.arena);
        let origin = w.map_origin();
        let root = crate::fx3(l.pos().add(origin));
        let terrain = w.terrain();
        // **Down in the pit the floor is the lower land's**: the same plough,
        // over the pit's earth, with no roof's holes to cut it. Where the root
        // is asks the land that answers at its own height.
        let lower = bowl && !terrain.on_upper(l.pos());
        self.lower = lower;
        let turf = bowl && !lower;
        let ask = if lower {
            l.pos().y.add(origin.y)
        } else {
            Fx::ZERO
        };
        // A bank can still take the weight of a moving plate for a
        // while after the first break elsewhere on the span.
        let open = |at: Vec3| {
            let fx = |v: f32| Fx::from_raw((v * 65536.) as i32);
            turf && terrain.in_hole(fx(at.x).sub(origin.x), fx(at.z).sub(origin.z))
        };
        let ground = |at: Vec2| {
            if turf {
                crate::storey::upper_height(sim::atlas::underfall(), at.x, at.y)
            } else {
                let fx = |v: f32| Fx::from_raw((v * 65536.) as i32);
                terrain
                    .still_at(V3::new(fx(at.x), ask, fx(at.y)).sub(origin))
                    .add(origin.y)
                    .to_f32_for_render()
            }
        };
        // **Water is not earth**: a lake's depth under a point (deeper than
        // `clock::deep` says) throws spray and a wake, never sod or clods.
        let wet = |at: Vec3| {
            lower && {
                let fx = |v: f32| Fx::from_raw((v * 65536.) as i32);
                sim::underfall::clock::deep(&terrain, V3::new(fx(at.x), ask, fx(at.z)).sub(origin))
            }
        };
        let tail = Tail::of(l);
        // The land's own turf where the swell is made (`land::ground_colour`,
        // as the land under it is drawn), not the bowl's bed and rock.
        let palettes = std::cell::RefCell::new(std::mem::take(&mut self.palettes));
        let turf_at =
            |at: Vec3| turf_of(&mut palettes.borrow_mut(), &terrain, ask, origin, lower, at);
        let moved = self
            .root
            .replace(root)
            .is_some_and(|last| last.xz().distance_squared(root.xz()) > 0.);
        let radius = t::quarry_thick().mul(Fx::ratio(3, 2)).to_f32_for_render();
        if !open(root) && !wet(root) && (ground(root.xz()) - root.y).abs() < radius {
            match tail.doing() {
                Doing::Under if moved => self.press(w.frame, root, radius, 0.55, &ground),
                Doing::Burst if tail.frame() < t::quarry_warns() => {
                    let warning = tail.frame() as f32 / t::quarry_warns().max(1) as f32;
                    self.press(w.frame, root, radius, 0.2 + warning * 0.64, &ground);
                }
                Doing::Burst if tail.frame() == t::quarry_warns() => {
                    self.shatter(w.frame, root, radius, &ground)
                }
                _ => {}
            }
        }
        // **The ground swells and splits ahead of a pass's head**, for the
        // lead a fighter has to step out of its lane (`quarry::LEAD`): a
        // moving mound a metre high and six or seven across, a ridge every
        // 2.5 m so it is one rise and not beads, highest at the head and lower
        // to the far end of the lead, with a dark crack along its crest that
        // opens wider the nearer the head comes. (Before 2027-01-02 this was
        // four presses 0.5 m high at most, a hand's breadth once the mesh
        // took its jitter: a grey scar and no rise.)
        let lane = tail
            .going()
            .map(|way| Vec3::new(way.x.to_f32_for_render(), 0., way.z.to_f32_for_render()));
        if let Some(way) = lane {
            let lead = quarry::LEAD.to_f32_for_render();
            for k in 1..=SWELLS {
                let d = lead * k as f32 / SWELLS as f32;
                let mut at = root + way * d;
                if open(at) || wet(at) {
                    continue;
                }
                at.y = ground(at.xz());
                let (height, crack) = swell(d, lead);
                let turf = turf_at(at);
                self.heave(
                    w.frame,
                    at,
                    way.xz(),
                    SWELL_RADIUS,
                    height,
                    crack,
                    turf,
                    &ground,
                );
            }
        }
        // A pass breaker cresting is the one thing under the ground that has
        // plates out of it: they plough the floor they break, as any do.
        let passing = tail.cresting().is_some();
        // **The head's own track stays**: a shallow trench under the lane
        // between the humps (the humps are deeper, below).
        if passing && moved && !open(root) && !wet(root) {
            self.scar(w.frame, root, 0.6 * radius, 0.38, &ground);
        }
        if tail.doing() == Doing::Under && !passing {
            self.last = [None; quarry::PLATES];
            return;
        }
        let pieces = quarry::pieces(l);
        let landed = (tail.doing() == Doing::Slam && tail.frame() == quarry::lands_at())
            || tail.beating() == Some(quarry::lands_at());
        if landed && tail.repelled_at().is_none() {
            let tip = pieces[quarry::PLATES - 1].at;
            let hit = crate::fx3(V3::new(tip.x, quarry::lies_at(l), tip.z).add(origin));
            if !open(hit) && !wet(hit) {
                self.shatter(w.frame, hit, t::quarry_shock().to_f32_for_render(), &ground);
            }
        }
        for (i, p) in pieces.iter().enumerate() {
            let at = p.at.add(origin);
            let y = if turf {
                sim::atlas::underfall()
                    .relief_at(V3::new(at.x, Fx::from_int(500), at.z))
                    .max(Fx::ratio(bowl::DATUM, 100))
                    .add(w.heave.lift(w.frame, at.x, at.z))
                    .sub(origin.y)
            } else {
                terrain.relief_at(p.at)
            };
            // **A pass's back is one great swell, and earth is heaved up its
            // flanks** (2027-01-02): at a few places along it the ground is
            // pressed up round the back, as wide as the back and a skirt
            // more, and torn under it (the scar is sized to the body), and
            // sod and clods slide off it down its flanks. A plate of the
            // ordinary plough's little furrow is not made: it would be the
            // body's whole width a piece at a time.
            if passing {
                self.last[i] = None;
                let Some(k) = SAMPLES.iter().position(|&s| s == i) else {
                    continue;
                };
                let c = tail.cresting().map_or(0., |c| c.to_f32_for_render());
                let axis = crate::fx3(p.at.add(origin));
                let girth = p.girth.to_f32_for_render();
                let way = lane.unwrap_or(Vec3::X);
                let side = Vec3::new(-way.z, 0., way.x);
                if wet(axis) {
                    if (w.frame + 7 * i as u32) % 24 == 0
                        && let Some(top) =
                            terrain.water_surface_at(sim::atlas::lower_land(p.at.x, p.at.z))
                    {
                        let top = top.add(origin.y).to_f32_for_render();
                        for kind in [view::splash::Kind::Shot, view::splash::Kind::Dive] {
                            self.waves.push(view::splash::Mark {
                                kind,
                                born: w.frame,
                                at: [axis.x, top, axis.z],
                                surface: top,
                                travel: [way.x * 21., way.z * 21.],
                            });
                        }
                    }
                    continue;
                }
                if open(axis) || c < 0.02 {
                    continue;
                }
                let plane = Vec3::new(axis.x, ground(axis.xz()), axis.z);
                if (w.frame + k as u32) % EVERY == 0 {
                    let mound = girth + SKIRT;
                    let turf = turf_at(plane);
                    self.heave(
                        w.frame,
                        plane,
                        way.xz(),
                        mound,
                        HEAVE * c * girth / quarry::PASS_GIRTH.to_f32_for_render(),
                        0.6,
                        turf,
                        &ground,
                    );
                    self.scar(w.frame, plane, 1.15 * girth, 0.55 + 0.45 * c, &ground);
                }
                if (w.frame + k as u32) % 2 == 0 {
                    for sign in [-1., 1.] {
                        let h = |n: u32| hash01(i as u32, w.frame, 40 + n);
                        // Up on its flank, it rides the body's pace and slides down.
                        let at = plane
                            + side * sign * (0.7 * girth + 3. * h(4))
                            + UP * (0.55 * girth * c);
                        let velocity = side * sign * (3. + 5. * h(1) * c)
                            + way * (8. + 6. * h(2))
                            + UP * (1. + 5. * h(3) * c);
                        self.cast.push((
                            w.frame,
                            at,
                            velocity,
                            (0.6 + 1.4 * h(5)) * (0.4 + 0.6 * c),
                        ));
                    }
                }
                continue;
            }
            let Some(hit) = quarry::ground_contact(p, y) else {
                self.last[i] = None;
                continue;
            };
            let hit = crate::fx3(hit.add(origin));
            if wet(hit) {
                // A bow wave and a wake line, and drops thrown up, from the
                // plate's own motion; no soil, no clods.
                let to = self.last[i].replace(hit).unwrap_or(hit);
                if (w.frame + 7 * i as u32) % 24 == 0
                    && let Some(top) =
                        terrain.water_surface_at(sim::atlas::lower_land(p.at.x, p.at.z))
                {
                    let top = top.add(origin.y).to_f32_for_render();
                    let step = (hit.xz() - to.xz()) * sim::TICK_HZ as f32;
                    let axis = crate::fx3(p.along).xz().normalize_or(Vec2::X);
                    let go = if step.length() > 1. { step } else { axis * 6. };
                    for kind in [view::splash::Kind::Shot, view::splash::Kind::Dive] {
                        self.waves.push(view::splash::Mark {
                            kind,
                            born: w.frame,
                            at: [hit.x, top, hit.z],
                            surface: top,
                            travel: [go.x, go.y],
                        });
                    }
                }
                continue;
            }
            if open(hit) {
                self.last[i] = None;
                continue;
            }
            if self.last[i].is_some_and(|q| q.distance_squared(hit) < 0.35 * 0.35) {
                continue;
            }
            let previous = self.last[i].replace(hit).unwrap_or(hit);
            let width = p.girth.to_f32_for_render();
            let scale = (width / t::quarry_thick().to_f32_for_render()).clamp(0.15, 1.);
            let axis = crate::fx3(p.along).xz().normalize_or(Vec2::X);
            let side = axis.perp();
            // When a plate swings sideways it shoves turf ahead of it.
            // Follow the contact point, including a rotating plate. A
            // discontinuity between contacts must not draw across a gap.
            let delta = hit.xz() - previous.xz();
            let travel = if delta.length() <= width * 1.5 {
                delta
            } else {
                Vec2::ZERO
            };
            let push = travel.dot(side).clamp(-1., 1.);
            let radius = width + 0.95 * scale;
            self.work(hit, radius * 1.45 + travel.length(), &ground, |soil, d| {
                let along = (-d.dot(travel) / travel.length_squared().max(0.001)).clamp(0., 1.);
                let offset = d + travel * along;
                let shove = push * offset.dot(side) / radius;
                let depth = radius * (0.53 + 0.75 * soil.grain + 0.11 * shove) - offset.length();
                if depth <= soil.cut {
                    return;
                }
                soil.cut = depth;
                soil.bank = scale * (0.70 + 0.45 * shove).clamp(0.15, 1.);
                soil.drag = travel.normalize_or(axis);
            });
            self.changed = w.frame;
            let side = Vec3::new(side.x, 0., side.y);
            // A whole back is fourteen plates a frame: a pass throws from each
            // in turn, a third of the frames, so the air is not all clods.
            if passing && (w.frame + i as u32) % 3 != 0 {
                continue;
            }
            for sign in [-1., 1.] {
                let h = |k| hash01(i as u32, w.frame, k);
                let dir = side * sign;
                let sweep = (0.82 + sign * push * 0.47).clamp(0.36, 1.3);
                let velocity = dir * (2. + h(4) * 5.) * sweep
                    + UP * (3. + h(7) * 7.) * sweep
                    + UP.cross(dir) * (h(8) * 6. - 3.);
                self.cast.push((
                    w.frame,
                    hit + dir * (0.72 * width),
                    velocity * scale,
                    scale * (0.22 + 0.56 * h(27)),
                ));
            }
        }
    }

    pub(super) fn ground(&self, now: u32, mouth: bool, poses: &Poses) -> Tris {
        let mut tris = Tris::default();
        let at = |key: Key| {
            let soil = &self.cut[&key];
            // In the pit the turf is its earth, and what is under it the pale rock.
            let (meadow, root) = if soil.low {
                (look::bowl::BED, look::bowl::ROCK_TOP)
            } else {
                (look::bowl::MEADOW, ROOT)
            };
            let (meadow, root) = if soil.turf == [0.; 3] {
                (meadow, root)
            } else {
                (soil.turf, shaded(soil.turf, 0.6))
            };
            let p = point(key);
            let h = hash01(key.0 as u32, key.1 as u32, 53);
            let d = soil.cut;
            // The old scar is traversable. Sell the throw with moving
            // earth, leave a shallow scuff and torn sod at players' feet.
            let (height, tone) = if d > 0. {
                let tear = soil.grain + 0.35 * (h - 0.5);
                let edge = (1. - (d - 0.64).abs() / 0.74).max(0.);
                let tone = if d < 0.35 && tear < 0.56 {
                    meadow
                } else if edge > 0.52 && tear > 0.74 {
                    shaded(root, 0.75)
                } else if d < 0.80 || tear < 0.42 {
                    CUT[1]
                } else if tear > 0.63 {
                    CUT[2]
                } else {
                    CUT[3]
                };
                (
                    0.032 + soil.bank * (0.03 * h + edge * (0.03 + 0.1 * h)),
                    tone,
                )
            } else if soil.crease > 0. {
                let grass = if h > 0.28 * soil.crease { meadow } else { root };
                (soil.crease * (0.09 + 0.08 * h) - 0.03, grass)
            } else {
                (-0.15, meadow)
            };
            let (height, tone) = if soil.split > 0. {
                let ridge = 0.04 + (1. - soil.split) * h * 0.14;
                (
                    height.max(ridge),
                    if soil.split > 0.36 { CUT[2] } else { root },
                )
            } else {
                (height, tone)
            };
            // **A pass's track**: banks thrown up either side of a trench.
            let (height, tone) = if soil.scar > 0.04 {
                let s = soil.scar;
                let bank = (s / 0.35).min(1.);
                let off = if s < 0.35 {
                    0.5 * bank * bank * (3. - 2. * bank)
                } else {
                    0.5 - 0.8 * (s - 0.35) / 0.65
                };
                let earth = if s > 0.6 {
                    CUT[2]
                } else if s > 0.35 {
                    CUT[3]
                } else {
                    CUT[1]
                };
                (height + off * (0.8 + 0.4 * h), earth)
            } else {
                (height, tone)
            };
            let y = soil.y + height + soil.height(now) * (0.64 + h * 0.52);
            (Vec3::new(p.x, y, p.y), shaded(tone, 0.62 + 0.75 * h))
        };
        for &(x, z) in self.cut.keys() {
            let keys = [(x, z), (x, z + 1), (x + 1, z + 1), (x + 1, z)];
            if keys.iter().any(|k| !self.cut.contains_key(k)) {
                continue;
            }
            let mut v = keys.map(at);
            // The roof's mouth is the bowl's: what was ploughed in the pit is not cut by it.
            if mouth && !self.cut[&(x, z)].low && v.iter().any(|(p, _)| edge_off(p.x, p.z) < 0.) {
                // Carry old welts down with their sod. The permanent banks
                // stay in map space for the playable aftermath.
                if poses.is_empty() {
                    continue;
                }
                let mid = v[0].0.midpoint(v[2].0).xz();
                let Some((centre, pose)) = poses.get(&shelves::owner(mid)) else {
                    continue;
                };
                for (p, _) in &mut v {
                    *p = pose.translation + pose.rotation * (*p - *centre);
                }
            }
            let soil = &self.cut[&(x, z)];
            let (meadow, root) = if soil.low {
                (look::bowl::BED, look::bowl::ROCK_TOP)
            } else {
                (look::bowl::MEADOW, ROOT)
            };
            if soil.bank > 0.25 && soil.cut > 0.12 {
                // Peel short slivers along the plate's travel. Use the
                // local tangent plane so they follow their shelf down.
                let h = |salt| hash01(x as u32, z as u32, salt);
                if h(13) < soil.bank * (0.5 + soil.grain) {
                    let (a, b, c, d) = (v[0].0, v[1].0, v[2].0, v[3].0);
                    let long = ((d - a) * soil.drag.x + (b - a) * soil.drag.y).normalize_or_zero();
                    let up = (b - a).cross(d - a).normalize_or_zero();
                    let across = up.cross(long);
                    // The wet centre receives long parallel scrapes while
                    // intact mats on the outside curl up and show roots.
                    let scraped = soil.cut > 1.18 + 0.6 * h(71);
                    let base = a.midpoint(c) - long * 0.26;
                    let crest = if scraped {
                        base + long * (0.85 + 0.85 * h(14)) + up * 0.045
                    } else {
                        base + long * (0.52 + 0.45 * h(14)) + up * (0.05 + 0.11 * h(22))
                    };
                    let width = across
                        * if scraped {
                            0.07 + 0.08 * h(18)
                        } else {
                            0.13 + 0.21 * h(18)
                        };
                    let cap = if scraped {
                        CUT[2]
                    } else if h(21) > 0.28 {
                        meadow
                    } else {
                        root
                    };
                    tris.tri(
                        [base - width, crest - width, crest + width],
                        [CUT[1], cap, cap],
                    );
                    tris.tri(
                        [base - width, crest + width, base + width],
                        [CUT[2], cap, CUT[1]],
                    );
                    if !scraped {
                        tris.tri(
                            [crest + width, crest - width, crest - up * 0.21],
                            [CUT[1], root, CUT[2]],
                        );
                    }
                }
            }
            for idx in [[0, 1, 2], [0, 2, 3]] {
                tris.tri(idx.map(|i| v[i].0), idx.map(|i| v[i].1));
            }
        }
        tris
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Class, Input};

    #[test]
    fn waiting_near_the_lure_does_not_trigger_the_eruption() {
        let mut w = World::quarry_ambush([Class::ShadowReaver], 24, 19);
        let mut wake = Furrow::default();
        for _ in 0..120 {
            w.advance([Input::aimed(0, 16384)]);
            wake.record(&w);
        }
        assert_eq!(Tail::of(&w.bred.live[0]).doing(), Doing::Lure);
        assert!(wake.cut.values().any(|s| s.crease > 0.));
        assert!(wake.cut.values().any(|s| s.cut > 0.));
        assert!(
            wake.cut
                .values()
                .all(|s| s.height(w.frame) == 0. && s.split == 0. && s.bank < 0.6)
        );
        let trace = wake.cut.len();
        for _ in 0..360 {
            let closing = Tail::of(&w.bred.live[0]).doing() == Doing::Lure;
            w.advance([Input::aimed(if closing { Input::W } else { 0 }, 16384)]);
            wake.record(&w);
            let tail = Tail::of(&w.bred.live[0]);
            if tail.doing() == Doing::Burst && tail.frame() == t::quarry_warns() {
                let splits = wake.cut.values().filter(|s| s.split > 0.).count();
                assert!(splits > 0 && wake.cast.iter().any(|(at, ..)| *at == w.frame));
                assert!(w.roof_intact() && wake.breach.is_none());
                println!(
                    "Lure disturbed {trace} ground samples. At tick {} burst split {splits}",
                    w.frame
                );
                return;
            }
            assert!(wake.cut.values().all(|s| s.split == 0.));
        }
        panic!("closing never triggered an eruption");
    }

    #[test]
    fn the_live_crest_travels_and_the_slam_breaks_ground_under_the_tip() {
        let mut w = World::quarry_hunt([Class::Champion], 36, 1);
        w.players[1].health = 0;
        let mut wake = Furrow::default();
        let mut first = None;
        let mut burst = false;
        let mut passed = false;
        for _ in 0..2400 {
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
            wake.record(&w);
            let l = &w.bred.live[0];
            let root = crate::fx3(l.pos().add(w.map_origin()));
            let tail = Tail::of(l);
            if tail.doing() == Doing::Under && w.frame > 2 && !burst {
                let (&k, soil) = wake
                    .cut
                    .iter()
                    .max_by(|(_, a), (_, b)| a.height(w.frame).total_cmp(&b.height(w.frame)))
                    .unwrap();
                assert!(soil.height(w.frame) > 0.3 && point(k).distance(root.xz()) < 1.5);
                assert!(wake.cast.is_empty());
                let old = *first.get_or_insert(k);
                if point(old).distance(root.xz()) > 12. {
                    let old = &wake.cut[&old];
                    assert!(old.crease > 0. && old.height(w.frame) == 0. && old.cut == 0.);
                    passed = true;
                }
            }
            if tail.doing() == Doing::Burst && tail.frame() == t::quarry_warns() {
                assert!(wake.cut.values().any(|s| s.split > 0.));
                burst = true;
            }
            if tail.doing() == Doing::Slam && tail.frame() == quarry::lands_at() {
                let tip = crate::fx3(quarry::pieces(l)[quarry::PLATES - 1].at.add(w.map_origin()));
                assert!(passed && burst && tip.distance(root) > 8.);
                assert!(
                    wake.cut
                        .iter()
                        .any(|(&k, s)| point(k).distance(tip.xz()) < 1.5 && s.split > 0.)
                );
                assert!(wake.cast.iter().any(|(frame, at, v, _)| *frame == w.frame
                    && v.y > 0.
                    && at.xz().distance(tip.xz()) < 2.));
                println!(
                    "Ground broke under the live tip on tick {} at {:?}",
                    w.frame, tip
                );
                return;
            }
        }
        panic!("no slam");
    }

    /// A pass breaker's back, out of the pit's floor, ploughs it: banks and
    /// thrown earth along its length, in the pit's own earth, and nothing at
    /// all of it while it is buried.
    #[test]
    fn a_pass_cresting_in_the_pit_ploughs_the_floor() {
        let mut w = World::arrive(
            [Class::Champion, Class::Champion],
            sim::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        w.recruited(0);
        w.bred.on = true;
        w.bred.slain = u64::MAX;
        let (o, t) = (w.map_origin(), w.terrain());
        let (x, z) = (Fx::from_int(53).sub(o.x), Fx::from_int(250).sub(o.z));
        w.players[0].pos = V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
        let mut wake = Furrow::default();
        let (mut banks, mut thrown, mut early, mut up) = (0, 0, 0, false);
        let second = sim::underfall::clock::PASSES[1];
        for _ in 0..second.at + sim::underfall::clock::frames(&second) + 60 {
            w.advance([Input::default(); 2]);
            wake.record(&w);
            let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
                continue;
            };
            let crest = Tail::of(l)
                .cresting()
                .is_some_and(|c| c > sim::Fx::ratio(1, 2));
            if crest {
                banks = banks.max(wake.cut.values().filter(|s| s.scar > 0.5).count());
                thrown = thrown.max(wake.cast.len());
            }
            up |= Tail::of(l)
                .cresting()
                .is_some_and(|c| c > sim::Fx::ratio(1, 5));
            if !up && wake.cut.values().any(|s| s.cut > 0.) {
                early += 1;
            }
        }
        println!("{banks} ploughed cells, {thrown} clods in the air at most");
        assert!(wake.lower, "the pit's floor, not the bowl's");
        assert!(banks > 1000, "{banks}");
        assert!(thrown > 100, "{thrown}");
        // Nothing is ploughed before the first back comes up.
        assert_eq!(early, 0);
    }

    /// **The coil, the turf and the scar, in numbers** (`cargo test -p game
    /// the_third_pass -- --nocapture`): per plate, the top of it over the floor
    /// at six frames across the third pass (a line of 14: the top line of the
    /// body seen from the side; a minus is buried), the swell's turf beside the
    /// bowl's rock, and the scar's cells after the pass is gone and again at the
    /// end (it stays).
    #[test]
    fn the_third_pass_arcs_leaves_turf_swell_and_a_scar_that_stays() {
        const PLATES_OUT: usize = 8;
        use sim::underfall::clock::{PASSES, frames};
        let mut w = World::arrive(
            [Class::Champion, Class::Champion],
            sim::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        w.recruited(0);
        w.bred.on = true;
        w.bred.slain = u64::MAX;
        let (o, t) = (w.map_origin(), w.terrain());
        let (x, z) = (Fx::from_int(53).sub(o.x), Fx::from_int(250).sub(o.z));
        w.players[0].pos = V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
        let mut wake = Furrow::default();
        let last = PASSES[2];
        let len = frames(&last);
        let marks: [u32; 6] = std::array::from_fn(|n| 90 + (len - 180) * n as u32 / 5);
        let (mut scars, mut turf) = (0, 0);
        let mut after = None;
        let mut crown = 0;
        // Most cells of earth heaved more than 2 m at one moment, and the
        // highest any reached (the mound up the flanks, 2027-01-02).
        let (mut heaved, mut highest) = (0, 0f32);
        for _ in 0..last.at + len + 200 {
            w.advance([Input::default(); 2]);
            wake.record(&w);
            let Some(age) = w.heave.pit_age() else {
                continue;
            };
            let into = age.wrapping_sub(last.at);
            let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
                continue;
            };
            if age >= last.at && marks.contains(&into) {
                let floor = l.pos().y;
                let row: Vec<String> = quarry::pieces(l)
                    .iter()
                    .map(|p| format!("{:5.1}", p.at.y.add(p.girth).sub(floor).to_f32_for_render()))
                    .collect();
                let out = row.iter().filter(|h| !h.trim().starts_with('-')).count();
                crown = crown.max(out);
                println!(
                    "frame {into:3} tops over floor, head to tail: {}  ({out} out)",
                    row.join(" ")
                );
            }
            if age >= last.at && into <= len {
                heaved = heaved.max(wake.cut.values().filter(|s| s.height(w.frame) > 2.).count());
                highest = wake
                    .cut
                    .values()
                    .fold(highest, |h, s| h.max(s.height(w.frame)));
            }
            if age == last.at + len + 10 {
                scars = wake.cut.values().filter(|s| s.scar > 0.5).count();
                turf = wake.cut.values().filter(|s| s.turf != [0.; 3]).count();
                after = Some(wake.cut.values().filter(|s| s.scar > 0.04).count());
            }
        }
        let tones: Vec<[f32; 3]> = wake
            .cut
            .values()
            .filter(|s| s.turf != [0.; 3])
            .map(|s| s.turf)
            .collect();
        let mean = tones
            .iter()
            .fold([0f32; 3], |a, t| [a[0] + t[0], a[1] + t[1], a[2] + t[2]]);
        let n = tones.len().max(1) as f32;
        println!(
            "scar cells deep {scars}, any {after:?}, at the end {}; swell turf cells {turf}, mean tone {:.2} {:.2} {:.2} (rock top {:?})",
            wake.cut.values().filter(|s| s.scar > 0.04).count(),
            mean[0] / n,
            mean[1] / n,
            mean[2] / n,
            look::bowl::ROCK_TOP
        );
        println!("earth heaved: {heaved} cells more than 2 m at once, {highest:.1} m at most");
        // The lanes: the axis of each pass's back from the Recruit, and the
        // near edge of the earth it heaves (20 m less).
        let (o, t) = (w.map_origin(), w.terrain());
        let me = V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
        for k in 0..PASSES.len() {
            if let Some((start, heading)) = sim::underfall::clock::lay(&t, me, o, k) {
                let dir = V3::from_turns(Fx::from_raw(heading.raw()));
                let rel = me.sub(start);
                let axis = dir
                    .x
                    .mul(rel.z)
                    .sub(dir.z.mul(rel.x))
                    .abs()
                    .to_f32_for_render();
                println!(
                    "pass {k}: axis {axis:.0} m off the Recruit, near edge of the heaved earth {:.0} m (body edge {:.0} m)",
                    axis - sim::underfall::clock::PASS_EDGE as f32,
                    axis - quarry::PASS_GIRTH.to_f32_for_render()
                );
            }
        }
        assert!(crown >= PLATES_OUT, "{crown}");
        assert!(heaved > 200, "earth is heaved up its flanks: {heaved}");
        assert!(scars > 150, "the scar is deep where it was out: {scars}");
        assert!(turf > 100, "the swell is the land's turf: {turf}");
        // Lit as the grass beside it is: the land's own palette, not the pit's.
        let grass = crate::land::ground_colour(
            &look::palette::of(ArenaId::UNDERFALL),
            sim::arena::Material::Grass,
            0.,
            1.,
            0.,
            99.,
            53.,
            250.,
        );
        println!(
            "swell turf lit {:?}, pit-arena grass lit {:?}",
            look::palette::lit(mean.map(|v| v / n)),
            look::palette::lit(grass)
        );
        assert_eq!(
            after,
            Some(wake.cut.values().filter(|s| s.scar > 0.04).count())
        );
    }
}
