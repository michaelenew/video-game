//! **A morph's meal, seen and heard** (the owner, 2026-12-19: "I also fed it
//! the brackenmaw trophy and nothing happened; I'd like it if something did
//! happen").
//!
//! What a meal *does* is the simulation's (`sim::breed::morph`,
//! `sim::morph_seat`): the genome, the size it swells by, what is tallied.
//! This reads that off whichever morph is the seat's -- the world's own
//! (`World::morphs`, `--morph`) or this game's (`crate::bag`) -- and shows it:
//!
//! - **at once**: a gulp, a swell past its new size, a shake, and a flush in
//!   the eaten creature's colour. A refusal is a turn of the head away;
//! - **from then on**: its forelimbs in the colour of what it ate last, a
//!   knob on its back for each part, sized by the creature it came off, and
//!   claws on its forefeet once it has eaten a clawed part.
//!
//! **Nothing here decides anything.** A meal is noticed by the count of them
//! going up past the highest seen, so a rollback that takes one back and puts
//! it in again does not play it twice.

use bevy::prelude::*;
use sim::keep::Item;
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;

/// Knobs a back carries at most: the last eaten first.
const KNOBS: usize = 10;
/// Claws: two to a forefoot.
const CLAWS: usize = 4;
const MARKS: usize = KNOBS + CLAWS;

/// **The morph's own colour**: an electric magenta, lit from inside. Nothing
/// else in the Underfall is it (teal and green land, blue crystals, a periwinkle
/// sky, gold for what can be taken, the pod's peach-coral, pale pink birds),
/// and it is the opposite of the green grass it stands in.
pub const PET: [f32; 3] = [1.0, 0.1, 0.75];
/// The least a world morph stands, knee high (m).
pub const KNEE: f32 = 0.6;

/// How long a meal's reaction lasts, and a refusal's (s).
const GULP: f32 = 1.4;
/// The pop that shows what a meal changed: up to a third bigger and back
/// (2026-12-28), after the squash.
const POP: f32 = 0.6;
const POP_BY: f32 = 0.3;
/// How long the ring, the column and the callout of a meal last (s).
pub const BURST: f32 = 1.8;
const BALK: f32 = 1.6;
/// The gulp's squash, then the swell past the new size (s).
const SQUASH: f32 = 0.3;

/// Frames a world can go back before it is another fight.
const REWIND: u32 = 64;

/// What a seat's morph has eaten since its egg.
#[derive(Clone, Copy)]
pub struct Diet {
    /// Meals, eggs among them: what a new one is noticed by.
    pub meals: u32,
    /// Parts by species id.
    pub tally: [u8; sim::species::COUNT],
    pub last: Option<SpeciesId>,
    /// It has eaten a clawed part.
    pub clawed: Option<SpeciesId>,
}

impl Diet {
    fn none() -> Diet {
        Diet {
            meals: 0,
            tally: [0; sim::species::COUNT],
            last: None,
            clawed: None,
        }
    }
}

/// Seat `seat`'s diet, from the morph that is its own.
pub fn diet(w: &sim::World, keeping: &crate::bag::Keeping, seat: usize) -> Diet {
    let mut d = Diet::none();
    if let Some(m) = w.morph_of(seat) {
        d.meals = m.meals as u32;
        d.tally = m.eaten;
        d.last = (m.last != sim::morph_seat::NO_SPECIES).then_some(SpeciesId(m.last));
        d.clawed = (0..sim::species::COUNT as u8)
            .map(SpeciesId)
            .find(|s| m.eaten[s.0 as usize] > 0 && tend::claws(sim::keep::part_of(*s)));
        return d;
    }
    let eaten = &keeping.held().eaten[seat];
    d.meals = eaten.len() as u32;
    for item in eaten {
        match *item {
            Item::Egg(_) => {
                d = Diet {
                    meals: d.meals,
                    ..Diet::none()
                };
            }
            Item::Trophy(k, s) => {
                if let Some(n) = d.tally.get_mut(s.0 as usize) {
                    *n = n.saturating_add(1);
                }
                d.last = Some(s);
                if tend::claws(k) {
                    d.clawed = Some(s);
                }
            }
            Item::Gear(_) => {}
        }
    }
    d
}

/// Each seat's reaction, and the line a refusal left.
#[derive(Resource, Default)]
pub struct Meals {
    seen: [Option<u32>; MAX_PLAYERS],
    ate: [Option<f32>; MAX_PLAYERS],
    balked: [Option<f32>; MAX_PLAYERS],
    /// The world's morph's refusals heard of (`tend::Kept::refusals`).
    refusals: u32,
    frame: u32,
    now: f32,
    /// The valley's refusal, told until this time.
    pub said: Option<(String, f32)>,
    /// The genome each seat's morph had at its last meal, to say what the
    /// next one changed.
    genome: [Option<sim::breed::Genome>; MAX_PLAYERS],
    /// A meal just eaten: when, what creature it was, and the one new thing
    /// it gave the body, in at most three words.
    burst: [Option<(f32, u8, &'static str)>; MAX_PLAYERS],
}

/// **The one new thing a meal gave the body**, in at most three plain words
/// (the change reads without them: the body pops and the ring and the column
/// are in the eaten creature's colour). The first change that is not its size
/// when there is one.
pub fn what_changed(before: &sim::breed::Genome, after: &sim::breed::Genome) -> &'static str {
    use sim::breed::morph::{Line, changes};
    use sim::breed::{Crown, Hide, Jaw, Tail, TailTip, Tip};
    let f = changes(before, after, None);
    let line = f
        .lines
        .iter()
        .flatten()
        .find(|l| !matches!(l, Line::Size(_)))
        .or_else(|| f.lines.iter().flatten().next());
    match line {
        None | Some(Line::Size(_)) => "Bigger",
        Some(Line::Stance(_)) => "New stance",
        Some(Line::Head(_)) => "New head",
        Some(Line::Tail(Tail::None)) => "No tail",
        Some(Line::Tail(_)) => "New tail",
        Some(Line::Segments) => "New body",
        Some(Line::Limb(..)) => "New legs",
        Some(Line::NewLimb(..)) => "More legs",
        Some(Line::LostLimb(_)) => "Fewer legs",
        Some(Line::Tip(_, Tip::Claw | Tip::Talon | Tip::Blade)) => "Claws",
        Some(Line::Tip(_, Tip::Hoof)) => "Hooves",
        Some(Line::Tip(..)) => "New feet",
        Some(Line::Jaw(Jaw::Fangs)) => "Fangs",
        Some(Line::Jaw(Jaw::Beak)) => "A beak",
        Some(Line::Jaw(_)) => "New jaw",
        Some(Line::Crown(Crown::Horns)) => "Horns",
        Some(Line::Crown(Crown::Crest)) => "A crest",
        Some(Line::Crown(_)) => "New crown",
        Some(Line::TailTip(TailTip::Club)) => "Tail club",
        Some(Line::TailTip(TailTip::Sting)) => "A sting",
        Some(Line::TailTip(_)) => "Tail blade",
        Some(Line::Hide(Hide::Fur)) => "Fur",
        Some(Line::Hide(Hide::Plates)) => "Armour plates",
        Some(Line::Hide(Hide::Shell)) => "A shell",
        Some(Line::Hide(Hide::Feathers)) => "Feathers",
        Some(Line::Hide(_)) => "New hide",
        Some(Line::Back) => "A knob",
        Some(Line::Flies(true)) => "Wings",
        Some(Line::Flies(false)) => "No wings",
        Some(Line::Burrows(true)) => "Burrowing",
        Some(Line::Burrows(false)) => "No burrowing",
    }
}

/// How a body is held this moment.
#[derive(Clone, Copy)]
pub struct Pose {
    /// Over the new size, about the floor under it.
    pub scale: Vec3,
    /// A shake, metres.
    pub shake: Vec3,
    /// Flushed in the eaten creature's colour.
    pub flush: bool,
    /// Its head turned this far off (radians): a refusal.
    pub turn: f32,
}

impl Meals {
    /// Seat `seat`'s morph turns its head away.
    pub fn balk(
        &mut self,
        seat: usize,
        scape: &mut crate::sound::Soundscape,
        frame: u32,
        at: Vec3,
    ) {
        if let Some(b) = self.balked.get_mut(seat) {
            *b = Some(self.now);
            scape.say(frame, sound::cue::balk(), at);
        }
    }

    /// The clock reactions are told by.
    pub fn now(&self) -> f32 {
        self.now
    }

    /// A meal seat `seat` just had, while it is news: how long ago (s), the
    /// creature it was (species id) and what it changed.
    pub fn burst(&self, seat: usize) -> Option<(f32, u8, &'static str)> {
        let (at, of, what) = self.burst.get(seat).copied().flatten()?;
        let age = self.now - at;
        (0.0..BURST).contains(&age).then_some((age, of, what))
    }

    pub fn pose(&self, seat: usize) -> Pose {
        let mut p = Pose {
            scale: Vec3::ONE,
            shake: Vec3::ZERO,
            flush: false,
            turn: 0.0,
        };
        if let Some(t) = self.ate[seat].map(|at| self.now - at)
            && (0.0..GULP).contains(&t)
        {
            if t < SQUASH {
                // Down and wide: the gulp.
                let k = (t / SQUASH * std::f32::consts::PI).sin();
                p.scale = Vec3::new(1.0 + 0.3 * k, 1.0 - 0.35 * k, 1.0 + 0.3 * k);
            } else {
                // The pop: a third bigger and back in `POP` seconds, shaking.
                let u = (t - SQUASH) / (GULP - SQUASH);
                let pop = ((t - SQUASH) / POP).clamp(0.0, 1.0);
                p.scale = Vec3::splat(1.0 + POP_BY * (pop * std::f32::consts::PI).sin());
                let s = (1.0 - u) * 0.12;
                p.shake = Vec3::new((t * 55.0).sin() * s, 0.0, (t * 43.0).cos() * s);
            }
            // Two beats on, one off, fading out.
            p.flush = t < GULP * 0.8 && (t * 7.0).fract() < 0.7;
        }
        if let Some(t) = self.balked[seat].map(|at| self.now - at)
            && (0.0..BALK).contains(&t)
        {
            // Away quickly, held there, a little shake of it, back.
            let held = (t / 0.25).min(1.0) * ((BALK - t) / 0.35).min(1.0);
            p.turn = held * (1.2 + (t * 14.0).sin() * 0.2);
        }
        p
    }
}

/// Notice each seat's meals and the world's refusals.
pub fn watch(
    sim: Res<crate::Sim>,
    keeping: Res<crate::bag::Keeping>,
    heels: Res<crate::heel::Heels>,
    mut meals: ResMut<Meals>,
    mut scape: ResMut<crate::sound::Soundscape>,
) {
    let w = &sim.cur;
    // Told by the simulation's frames, so that a pause holds the gulp where
    // it is, and a picture can be taken in the middle of it.
    meals.now = w.frame as f32 / sim::TICK_HZ as f32;
    let fresh = w.frame.saturating_add(REWIND) < meals.frame;
    meals.frame = w.frame;
    if fresh {
        meals.seen = [None; MAX_PLAYERS];
        meals.refusals = 0;
    }
    for seat in 0..MAX_PLAYERS {
        let d = diet(w, &keeping, seat);
        let genome = crate::keep::morph_of(w, &keeping, seat).genome;
        let Some(seen) = meals.seen[seat] else {
            meals.seen[seat] = Some(d.meals);
            meals.genome[seat] = Some(genome);
            continue;
        };
        if d.meals <= seen {
            continue;
        }
        meals.seen[seat] = Some(d.meals);
        let was = meals.genome[seat].replace(genome).unwrap_or(genome);
        if let Some(last) = d.last {
            meals.burst[seat] = Some((meals.now, last.0, what_changed(&was, &genome)));
        }
        meals.ate[seat] = Some(meals.now);
        meals.balked[seat] = None;
        meals.said = None;
        // The world's own morph is heard from its own transition
        // (`sound::cue`); this game's is heard from here.
        if w.morph_of(seat).is_none() {
            let big = d
                .last
                .map_or(2.0, |s| sim::morph_seat::bulk_of(s).to_f32_for_render());
            for patch in sound::cue::meal(big) {
                scape.say(w.frame, patch, heels.seat[seat].at);
            }
        }
    }
    if let Some(k) = sim.morph.as_ref() {
        if k.refusals > meals.refusals {
            let at = Vec3::new(
                k.at.x.to_f32_for_render(),
                k.at.y.to_f32_for_render(),
                k.at.z.to_f32_for_render(),
            );
            meals.balk(k.seat, &mut scape, w.frame, at);
        }
        meals.refusals = k.refusals;
    }
}

// ---------------------------------------------------------------- the body

/// One box of a morph as it is drawn this frame, in the world.
#[derive(Clone, Copy)]
pub struct Block {
    pub at: Vec3,
    pub turn: Quat,
    pub size: Vec3,
    /// A forelimb: where claws go.
    pub fore: bool,
    /// Its back: where knobs go.
    pub back: bool,
}

/// Each seat's morph as drawn this frame, for the marks to sit on.
#[derive(Resource, Default)]
pub struct Shown {
    pub seat: [Option<Outline>; MAX_PLAYERS],
}

/// The boxes, and which way the body faces.
#[derive(Clone, Copy)]
pub struct Outline {
    pub blocks: [Block; sim::beast::MAX_PARTS],
    pub count: usize,
    pub forward: Vec3,
}

impl Outline {
    pub fn new(forward: Vec3) -> Outline {
        Outline {
            blocks: [Block {
                at: Vec3::ZERO,
                turn: Quat::IDENTITY,
                size: Vec3::ZERO,
                fore: false,
                back: false,
            }; sim::beast::MAX_PARTS],
            count: 0,
            forward,
        }
    }

    pub fn push(&mut self, b: Block) {
        if let Some(slot) = self.blocks.get_mut(self.count) {
            *slot = b;
            self.count += 1;
        }
    }

    fn blocks(&self) -> &[Block] {
        &self.blocks[..self.count]
    }
}

/// How far a box reaches from its middle along a world axis.
fn reach(b: &Block, axis: Vec3) -> f32 {
    let half = b.size * 0.5;
    (b.turn * Vec3::X).dot(axis).abs() * half.x
        + (b.turn * Vec3::Y).dot(axis).abs() * half.y
        + (b.turn * Vec3::Z).dot(axis).abs() * half.z
}

/// One mark: a knob or a claw.
#[derive(Component)]
pub struct Mark(pub usize, pub usize);

#[derive(Resource)]
pub struct Colours {
    /// By species id: its hide, and its claws.
    pub hide: Vec<Handle<StandardMaterial>>,
    pub flush: Vec<Handle<StandardMaterial>>,
    /// A knob's: lit from inside a little, so it shows on a body of its own
    /// colour.
    knob: Vec<Handle<StandardMaterial>>,
    claw: Vec<Handle<StandardMaterial>>,
}

fn solid(
    materials: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
    glow: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * glow, rgb[1] * glow, rgb[2] * glow),
        perceptual_roughness: 0.55,
        ..default()
    })
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut colours = Colours {
        hide: Vec::new(),
        flush: Vec::new(),
        knob: Vec::new(),
        claw: Vec::new(),
    };
    for id in 0..sim::species::COUNT as u8 {
        let hide = look::morsel::hide(id);
        colours.hide.push(solid(&mut materials, hide, 0.08));
        colours.flush.push(solid(&mut materials, hide, 1.6));
        colours.knob.push(solid(&mut materials, hide, 0.6));
        colours
            .claw
            .push(solid(&mut materials, look::morsel::claw(id), 0.15));
    }
    let knob = meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap());
    let claw = meshes.add(Cone {
        radius: 0.5,
        height: 1.0,
    });
    for seat in 0..MAX_PLAYERS {
        for i in 0..MARKS {
            commands.spawn((
                Mesh3d(if i < KNOBS {
                    knob.clone()
                } else {
                    claw.clone()
                }),
                MeshMaterial3d(colours.hide[0].clone()),
                Transform::default(),
                Visibility::Hidden,
                Mark(seat, i),
            ));
        }
    }
    commands.insert_resource(colours);
}

/// The species on each knob, the last eaten first.
fn knobs(d: &Diet) -> [Option<SpeciesId>; KNOBS] {
    let mut out = [None; KNOBS];
    let mut n = 0;
    let order = d.last.into_iter().chain(
        (0..sim::species::COUNT as u8)
            .map(SpeciesId)
            .filter(|s| d.last != Some(*s)),
    );
    for s in order {
        for _ in 0..d.tally[s.0 as usize] {
            if n < KNOBS {
                out[n] = Some(s);
                n += 1;
            }
        }
    }
    out
}

/// Put the knobs and claws on each morph that is drawn.
#[allow(clippy::type_complexity)]
pub fn place_marks(
    sim: Res<crate::Sim>,
    keeping: Res<crate::bag::Keeping>,
    shown: Res<Shown>,
    colours: Res<Colours>,
    mut marks: Query<(
        &Mark,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let mut placed: [[Option<(Transform, &Handle<StandardMaterial>)>; MARKS]; MAX_PLAYERS] =
        [[None; MARKS]; MAX_PLAYERS];
    for (seat, body) in shown.seat.iter().enumerate() {
        let Some(body) = body else { continue };
        let d = diet(&sim.cur, &keeping, seat);
        let forward = body.forward;
        // The back: along the body, on top of whatever is there.
        let backs = body.blocks().iter().filter(|b| b.back);
        let (mut lo, mut hi, mut mid, mut wide) = (f32::MAX, f32::MIN, Vec3::ZERO, 0.0f32);
        let mut n = 0.0;
        for b in backs.clone() {
            let (c, r) = (b.at.dot(forward), reach(b, forward));
            lo = lo.min(c - r);
            hi = hi.max(c + r);
            mid += b.at;
            wide = wide.max(reach(b, forward.cross(Vec3::Y)) * 2.0);
            n += 1.0;
        }
        if n > 0.0 {
            mid /= n;
            let length = (hi - lo).max(0.05);
            let list = knobs(&d);
            let count = list.iter().flatten().count().max(1);
            for (i, s) in list.iter().flatten().enumerate() {
                // From the shoulders back.
                let along = hi - length * (i as f32 + 0.7) / (count as f32 + 0.4);
                let top = backs
                    .clone()
                    .filter(|b| (b.at.dot(forward) - along).abs() <= reach(b, forward))
                    .map(|b| b.at.y + reach(b, Vec3::Y))
                    .fold(mid.y, f32::max);
                let big = sim::morph_seat::bulk_of(*s).to_f32_for_render();
                let size = (wide * (0.3 + big * 0.035)).clamp(0.07, wide.max(0.07) * 1.1);
                let at = mid + forward * (along - mid.dot(forward));
                placed[seat][i] = Some((
                    Transform {
                        translation: Vec3::new(at.x, top + size * 0.2, at.z),
                        rotation: Quat::IDENTITY,
                        scale: Vec3::new(size * 0.8, size, size * 0.8),
                    },
                    &colours.knob[s.0 as usize],
                ));
            }
        }
        // Claws: at the foot of each forelimb, the lowest box either side.
        let Some(s) = d.clawed else { continue };
        let right = forward.cross(Vec3::Y);
        for (side, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
            let foot = body
                .blocks()
                .iter()
                .filter(|b| b.fore && (b.at - mid).dot(right) * sign >= 0.0)
                .min_by(|a, b| {
                    (a.at.y - reach(a, Vec3::Y)).total_cmp(&(b.at.y - reach(b, Vec3::Y)))
                });
            let Some(b) = foot else { continue };
            let size = (reach(b, right) * 2.2).max(0.08);
            let tip = b.at - Vec3::Y * reach(b, Vec3::Y) * 0.7 + forward * reach(b, forward);
            // Hooked forward and down.
            let hook = Quat::from_rotation_arc(Vec3::Y, (forward - Vec3::Y * 0.5).normalize());
            for toe in 0..2 {
                let off = right * (toe as f32 - 0.5) * size * 0.9;
                placed[seat][KNOBS + side * 2 + toe] = Some((
                    Transform {
                        translation: tip + off + forward * size * 0.7,
                        rotation: hook,
                        scale: Vec3::new(size * 0.55, size * 1.7, size * 0.55),
                    },
                    &colours.claw[s.0 as usize],
                ));
            }
        }
    }
    for (mark, mut transform, mut visible, mut material) in marks.iter_mut() {
        match placed[mark.0][mark.1] {
            Some((t, m)) => {
                *transform = t;
                *visible = Visibility::Inherited;
                if material.0 != *m {
                    material.0 = m.clone();
                }
            }
            None => *visible = Visibility::Hidden,
        }
    }
}

/// `SHOT_MEAL=GIVE@120:16,FEED@300:16` in the valley (with `--dev`): at those
/// simulation frames, a part of creature 16 (the brackenmaw) is given to the
/// bag, and then fed; `EGG@f:s` gives and `HATCH@f:s` feeds an egg. **A
/// screenshot hook only**: it puts a word on the wire, as the bag window does.
pub fn shot(mut sim: ResMut<crate::Sim>, mut next: Local<usize>) {
    let Some(spec) = crate::platform::env("SHOT_MEAL") else {
        return;
    };
    let Some(step) = spec.split(',').nth(*next) else {
        return;
    };
    let Some((what, at)) = step.trim().split_once('@') else {
        return;
    };
    let Some((at, of)) = at.split_once(':') else {
        return;
    };
    let (Ok(at), Ok(of)) = (at.parse::<u32>(), of.parse::<u8>()) else {
        return;
    };
    if sim.cur.frame < at || sim.travel != sim::input::Travel::NONE {
        return;
    }
    *next += 1;
    let s = SpeciesId(of);
    let part = Item::Trophy(sim::keep::part_of(s), s);
    sim.travel = match what {
        "GIVE" => sim::input::Travel::grant(part),
        "FEED" => sim::input::Travel::feed(part),
        "EGG" => sim::input::Travel::grant(Item::Egg(s)),
        "HATCH" => sim::input::Travel::feed(Item::Egg(s)),
        _ => sim::input::Travel::NONE,
    };
}
