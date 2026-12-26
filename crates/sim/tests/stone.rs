//! **A stone creature's attacks** (`sim::breed::stone`, `docs/world/creatures/
//! magic/stone.md`): each stone look brings an attack, every attack is told on
//! the body and on the ground for a human reaction before it lands, every
//! attack has an answer that works, and a hit lands in the world's own frame,
//! not only in a rig.
//!
//! **Kinds are found by their looks in the baked table, never by row**: the
//! table is re-baked and rows move. Where no baked kind wears a look (the
//! table has none with spades or a club today), the attack is checked on a
//! body made to wear it from one that is baked, at the actor; the world's
//! frame is checked on whichever baked kinds have it.

use sim::breed::actor::Actor;
use sim::breed::bred::TABLE;
use sim::breed::build::{MoveKind, MoveSpec};
use sim::breed::place::Place;
use sim::breed::senses::OpenGround;
use sim::breed::stone::{self, Attack};
use sim::breed::world::{self, ALL, KINDS, LIVE};
use sim::breed::{
    Build, Genome, Magic, School, Schools, Tail, TailTip, organ, posture, strike, verdict,
};
use sim::fixed::Fx;
use sim::state::Action;
use sim::tuning::{self, HUMAN_REACTION_FRAMES};
use sim::{Class, Input, V3, World};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations_during(body: impl FnOnce()) -> u64 {
    let before = ALLOCATIONS.with(Cell::get);
    body();
    ALLOCATIONS.with(Cell::get) - before
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn at(x: i32, z: i32) -> V3 {
    V3::new(m(x), Fx::ZERO, m(z))
}

fn f(x: Fx) -> f32 {
    x.to_f32_for_render()
}

// ---------------------------------------------------------------------------
// Finding kinds by their looks
// ---------------------------------------------------------------------------

/// Every baked kind (either place) whose stone magic has this attack, by what
/// the body wears.
fn kinds_with(attack: Attack) -> Vec<usize> {
    (0..ALL.min(TABLE.len()))
        .filter(|&k| stone::attacks(&TABLE[k].genome).contains(&Some(attack)))
        .filter(|&k| TABLE[k].genome.organ.magic == Magic::Stone)
        .collect()
}

/// The ones that are the Underfall's (the world these tests fight in).
fn underfall_with(attack: Attack) -> Vec<usize> {
    kinds_with(attack)
        .into_iter()
        .filter(|&k| k < KINDS)
        .collect()
}

/// A body made to wear a stone look: a baked stone kind with legs, made to
/// have what the look needs and to wear that look first.
fn wearing(attack: Attack) -> Genome {
    let look = match attack {
        Attack::Hurl => 0,
        Attack::Crack => 3,
        Attack::Stamp => 1,
    };
    // A body that stands tall enough to hold a slab at its chest (two metres
    // long; the first one with legs was a metre long once the table was
    // re-stocked, 2026-12-22, and carries it at the knee) and has the crusted
    // limb the first look is worn on.
    let mut g = (0..KINDS)
        .map(|k| TABLE[k].genome)
        .find(|g| {
            g.organ.magic == Magic::Stone
                && g.limbs.iter().flatten().any(|p| p.role.grounded())
                && g.mind.swarm.count == 0
                && sim::breed::build::length_m(g.sliders.size) >= m(2)
                && stone::attacks(g).contains(&Some(Attack::Hurl))
        })
        .expect("a stone kind with legs");
    // Only the part this attack's look needs: a body given the other one
    // too wears it as its second look, and then has two attacks.
    if attack == Attack::Crack {
        for p in g.limbs.iter_mut().flatten() {
            if p.role.grounded() {
                p.build = Build::Spade;
                break;
            }
        }
    }
    if attack == Attack::Stamp {
        g.segments.tail = Tail::Level;
        g.minors.tail_tip = TailTip::Club;
    }
    g.organ.schools = Schools::new(School::Stone, School::None, look, 0);
    // The stamp's body wears no second look, so it has the one attack: the
    // second part a body derives depends on which row it starts from, and a
    // striking pair would bring the hurl with it.
    if attack == Attack::Stamp {
        g.organ.schools = g.organ.schools.with_second(sim::breed::organ::SECOND_NONE);
    }
    g
}

#[test]
fn each_stone_look_brings_its_attack_and_two_looks_two_attacks() {
    for (look, want) in [
        (0, Attack::Hurl),
        (1, Attack::Stamp),
        (2, Attack::Stamp),
        (3, Attack::Crack),
        (4, Attack::Stamp),
    ] {
        assert_eq!(Attack::of_look(look), want, "look {look}");
        // The table the mapping reads is the design's.
        let name = School::Stone.looks()[look as usize].name;
        assert!(name.starts_with("look.stone."), "{name}");
    }
    // A made body wears the look and has its attack, first.
    for attack in Attack::ALL {
        let g = wearing(attack);
        let parts = organ::Parts::of(&g);
        let worn: Vec<_> = organ::indicators(&g.organ.schools, &parts)
            .iter()
            .flatten()
            .map(|i| i.look().name)
            .collect();
        assert!(!worn.is_empty(), "{attack:?}: wears nothing");
        assert_eq!(stone::attacks(&g)[0], Some(attack), "{attack:?}: {worn:?}");
    }
    // The baked table: the Underfall has stone kinds of at least two looks
    // that mean different attacks, and they are told apart by what they do.
    let stampers: Vec<usize> = (0..KINDS)
        .filter(|&k| stone::attacks(&TABLE[k].genome) == [Some(Attack::Stamp), None])
        .collect();
    let hurlers: Vec<usize> = underfall_with(Attack::Hurl);
    assert!(!stampers.is_empty(), "no baked stamp-only stone kind");
    assert!(
        !hurlers.is_empty(),
        "no baked stone kind with a crusted limb"
    );
    let stamper = stampers[0];
    let hurler = hurlers[0];
    let reach_of = |k: usize| conjure_of(k).1.reach;
    let stamper_cue = first_cue(&TABLE[stamper].genome, m(1));
    let hurler_cue = first_cue(&TABLE[hurler].genome, reach_of(hurler));
    // What is told on the floor differs: a disc and its centre, against a
    // landing mark, a lane and a slab in the hand.
    assert_eq!(stamper_cue.attack, Attack::Stamp);
    assert!(stamper_cue.core.is_some() && stamper_cue.line.is_none());
    assert_eq!(hurler_cue.attack, Attack::Hurl);
    assert!(hurler_cue.line.is_some() && hurler_cue.slab.is_some() && hurler_cue.core.is_none());
    // A body with a stamp and a hurl uses the one the target's range says.
    let g = &TABLE[hurler].genome;
    let (moves, n) = world::moves_of(hurler);
    let reach = moves[..n]
        .iter()
        .flatten()
        .find(|s| s.kind == MoveKind::Conjure)
        .unwrap()
        .reach;
    let near = reach.mul(tuning::stone_near());
    assert_eq!(stone::pick(g, near, reach), Attack::Stamp);
    assert_eq!(
        stone::pick(g, near.add(Fx::ratio(1, 2)), reach),
        Attack::Hurl
    );
    assert_eq!(
        stone::pick(&TABLE[stamper].genome, reach, reach),
        Attack::Stamp
    );
}

// ---------------------------------------------------------------------------
// At the actor: told for a reaction
// ---------------------------------------------------------------------------

/// The conjure of a genome, played from `(0, 0)` facing `+x`, aimed `aimed`
/// metres ahead on a flat floor, frame by frame: each frame's cue, and what
/// it hits.
struct Played {
    spec: MoveSpec,
    frames: Vec<(Option<stone::Cue>, usize)>,
}

fn play(g: &Genome, aimed: Fx) -> Played {
    let mut a = Actor::new(g, at(0, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).expect("a conjure");
    let (spec, _) = a.kit[k].unwrap();
    assert!(a.strike_at(k, Fx::ZERO, aimed));
    // Index is the move's frame: nought is the one it was begun on.
    let mut frames = vec![(a.stone(&OpenGround), 0)];
    for _ in 0..strike::frames(&spec) {
        a.step_in(&OpenGround);
        let hits = if strike::beat(&spec, a.striking().map_or(0, |(_, f, _)| f))
            == strike::Beat::Strike
            || stone::blowing(&a, &OpenGround)
        {
            a.hit_in(&OpenGround).count
        } else {
            0
        };
        frames.push((a.stone(&OpenGround), hits));
    }
    Played { spec, frames }
}

fn first_cue(g: &Genome, aimed: Fx) -> stone::Cue {
    play(g, aimed)
        .frames
        .iter()
        .find_map(|(c, _)| *c)
        .expect("a cue")
}

/// Every stone attack of every baked stone kind, and a made body for each
/// look nobody baked wears: (name, genome, an aim that makes it that attack).
fn every_attack() -> Vec<(String, Genome, Fx)> {
    let mut out = Vec::new();
    for (k, row) in TABLE.iter().enumerate().take(ALL) {
        let g = row.genome;
        if g.organ.magic != Magic::Stone {
            continue;
        }
        let (moves, n) = world::moves_of(k);
        let reach = moves[..n]
            .iter()
            .flatten()
            .find(|s| s.kind == MoveKind::Conjure)
            .map(|s| s.reach)
            .unwrap();
        for attack in stone::attacks(&g).into_iter().flatten() {
            // Near enough for the nearer of two, far enough for the farther.
            for aimed in [reach.mul(Fx::ratio(1, 5)), reach] {
                if stone::pick(&g, aimed, reach) == attack {
                    out.push((format!("baked row {k} {}", attack.name()), g, aimed));
                    break;
                }
            }
        }
    }
    for attack in Attack::ALL {
        let g = wearing(attack);
        let reach = Actor::new(&g, at(0, 0), Fx::ZERO)
            .kit
            .iter()
            .flatten()
            .find(|(s, _)| s.kind == MoveKind::Conjure)
            .map(|(s, _)| s.reach)
            .unwrap();
        out.push((
            format!("made {}", attack.name()),
            g,
            reach.mul(Fx::ratio(3, 4)),
        ));
    }
    out
}

#[test]
fn every_attack_is_told_on_the_body_and_on_the_ground_for_a_reaction_before_it_lands() {
    let all = every_attack();
    assert!(all.len() >= 5, "{} attacks to check", all.len());
    for (name, g, aimed) in &all {
        let want = stone::pick(g, *aimed, {
            let a = Actor::new(g, at(0, 0), Fx::ZERO);
            a.kit
                .iter()
                .flatten()
                .find(|(s, _)| s.kind == MoveKind::Conjure)
                .map(|(s, _)| s.reach)
                .unwrap()
        });
        let played = play(g, *aimed);
        let spec = played.spec;
        // The body: the windup is at least a reaction, the whole body moves
        // in it and the indicator's tell grows through it.
        assert!(
            spec.startup >= HUMAN_REACTION_FRAMES as i32,
            "{name}: a {}-frame windup",
            spec.startup
        );
        let q = posture::posture(g);
        let rest = sim::breed::build::body_in(g, &q);
        let (kit, n) = strike::kit(g, &q);
        let k = kit[..n]
            .iter()
            .position(|e| e.is_some_and(|(s, _)| s.kind == MoveKind::Conjure))
            .unwrap();
        let (s, mo) = kit[k].unwrap();
        let reading = verdict::read(g, &q, &rest, &s, &mo);
        assert!(reading.reactable(), "{name}: tell {}", reading.tell);
        assert!(
            reading.legible(sim::breed::build::proportions(g).len),
            "{name}: the body does not show it"
        );
        // The ground: the mark is there on every frame of the windup, which
        // is at least a reaction, and the blow is not out on any of them.
        let mut told = 0;
        let mut last = Fx::ZERO;
        for (frame, (cue, hits)) in played.frames.iter().enumerate() {
            if (frame as i32) >= spec.startup {
                break;
            }
            let cue = cue.unwrap_or_else(|| panic!("{name}: no cue at windup frame {frame}"));
            assert_eq!(cue.attack, want, "{name}");
            assert!(!cue.live, "{name}: live in the windup at {frame}");
            assert_eq!(*hits, 0, "{name}: a blow in the windup at {frame}");
            assert!(
                cue.field.is_some() || cue.line.is_some(),
                "{name}: nothing marked the floor at windup frame {frame}"
            );
            assert!(cue.progress >= last, "{name}: the tell went backwards");
            last = cue.progress;
            told += 1;
        }
        assert!(
            told >= HUMAN_REACTION_FRAMES as i32,
            "{name}: the floor was marked for {told} frames"
        );
        assert!(last >= Fx::ratio(9, 10), "{name}: the tell never filled");
        println!(
            "{name}: windup {} frames, floor marked {told}, body tell {} frames of change, {} live",
            spec.startup,
            reading.tell,
            played.frames.iter().filter(|(_, h)| *h > 0).count()
        );
        // And then it lands: the strike has something to hit.
        let struck = played
            .frames
            .iter()
            .skip(spec.startup as usize)
            .any(|(_, h)| *h > 0);
        assert!(struck, "{name}: nothing hit after the windup");
        // Nothing is out before the windup is over, by the move's own count.
        let first_hit = played.frames.iter().position(|(_, h)| *h > 0).unwrap();
        assert!(
            first_hit as i32 >= spec.startup - 1,
            "{name}: the first blow at frame {first_hit}"
        );
    }
}

// ---------------------------------------------------------------------------
// At the actor: what each attack is
// ---------------------------------------------------------------------------

#[test]
fn the_stamp_shivers_a_disc_and_raises_the_slab_at_its_centre_alone() {
    let g = wearing(Attack::Stamp);
    let played = play(&g, m(3));
    let cue = played.frames[10].0.expect("a cue");
    let (centre, disc) = cue.field.unwrap();
    let (core, slab) = cue.core.unwrap();
    assert_eq!(centre, core);
    assert!(
        (f(centre.x) - 3.0).abs() < 0.5,
        "the centre is where it was aimed"
    );
    // The disc is the width of the eruption times the knob; the slab is the
    // eruption's own.
    assert_eq!(disc, slab.mul(tuning::stone_disc()));
    assert!(
        disc > slab.mul(Fx::from_int(2)),
        "the disc is wider than the hit"
    );
    // The hit is at the centre and no wider than the eruption's radius.
    let mut a = Actor::new(&g, at(0, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).unwrap();
    a.strike_at(k, Fx::ZERO, m(3));
    let mut hits = 0;
    for _ in 0..strike::frames(&played.spec) {
        a.step_in(&OpenGround);
        for s in a.hit_in(&OpenGround).iter() {
            assert!(sim::math::wide_flat_dist(s.at, centre).raw() < Fx::ratio(1, 2).raw());
            assert!(s.radius <= slab);
            hits += 1;
        }
    }
    assert!(hits > 0);
    // The shiver is over the frame the slab comes up.
    let mut b = Actor::new(&g, at(0, 0), Fx::ZERO);
    b.strike_at(k, Fx::ZERO, m(3));
    for frame in 0..played.spec.startup {
        b.step_in(&OpenGround);
        let f_now = b.striking().map_or(0, |(_, f, _)| f);
        assert_eq!(
            stone::shiver(&b).is_some(),
            f_now < played.spec.startup,
            "frame {frame}"
        );
    }
    b.step_in(&OpenGround);
    assert!(stone::shiver(&b).is_none());
}

#[test]
fn the_crack_is_a_line_along_the_floor_in_a_direction_that_can_be_read_then_it_breaks() {
    let g = wearing(Attack::Crack);
    let played = play(&g, m(30));
    let cue = played.frames[5].0.expect("a cue");
    let line = cue.line.expect("a line on the floor");
    assert!(cue.field.is_none() && cue.slab.is_none());
    // It points where it was aimed (here, straight ahead) and is as long as
    // the move reaches, from the front of the body.
    assert!(
        f(line.dir.x) > 0.99 && f(line.dir.z).abs() < 0.01,
        "{:?}",
        line.dir
    );
    assert!(f(line.length) > 2.0 && line.length <= played.spec.reach);
    // The same line is there every frame of the windup: the direction is
    // told from the first frame.
    for (frame, (c, _)) in played
        .frames
        .iter()
        .enumerate()
        .take(played.spec.startup as usize)
    {
        assert_eq!(c.unwrap().line, Some(line), "frame {frame}");
    }
    // It breaks along its length: the hit covers the whole line, low
    // (a jump clears it), and nothing off to the side of it.
    let mut a = Actor::new(&g, at(0, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).unwrap();
    a.strike_at(k, Fx::ZERO, m(30));
    let mut seen_far = Fx::ZERO;
    for _ in 0..strike::frames(&played.spec) {
        a.step_in(&OpenGround);
        for s in a.hit_in(&OpenGround).iter() {
            assert!(s.height > Fx::ZERO && s.height <= strike::SHOCK_HEIGHT);
            assert!(s.at.z.abs() <= Fx::ratio(1, 100), "off the line");
            seen_far = seen_far.max(s.at.x);
        }
    }
    assert!(
        f(seen_far) + 0.5 >= f(line.from.x.add(line.length)),
        "the break stopped at {} of {}",
        f(seen_far),
        f(line.from.x.add(line.length))
    );
}

#[test]
fn the_hurl_cups_a_slab_marks_where_it_lands_and_flies_to_it() {
    let g = wearing(Attack::Hurl);
    let played = play(&g, m(30));
    let spec = played.spec;
    // The windup: the slab is in the hand, at the chest, off the floor, and
    // the landing is marked, with the lane to it.
    let cue = played.frames[10].0.expect("a cue");
    let (land, size) = cue.field.expect("a landing mark");
    let (hand, _) = cue.slab.expect("a slab in the hand");
    assert!(f(hand.y) > 0.3, "the slab is on the floor: {:?}", hand);
    assert!(f(hand.x) < f(land.x));
    let lane = cue.line.expect("the lane");
    assert!(lane.half == size);
    // Then it flies: through the flight it moves toward the mark, and the
    // blow is where the slab is.
    let flight = tuning::stone_hurl_flight().min(spec.active + spec.recovery);
    let mut was = hand.x;
    for frame in spec.startup..spec.startup + flight {
        let (c, hits) = played.frames[frame as usize];
        let c = c.unwrap_or_else(|| panic!("no cue in flight at {frame}"));
        assert!(c.live);
        let (slab, _) = c.slab.unwrap();
        assert!(slab.x >= was, "the slab went backwards");
        was = slab.x;
        assert!(hits > 0, "no blow at flight frame {frame}");
    }
    assert!(played.frames[(spec.startup + flight) as usize].0.is_none());
    assert!(
        f(was) + 1.0 >= f(land.x),
        "it stopped short: {} of {}",
        f(was),
        f(land.x)
    );
}

// ---------------------------------------------------------------------------
// In the world's own frame
// ---------------------------------------------------------------------------

/// Where the Conjure is in a kind's kit.
fn conjure_of(kind: usize) -> (u8, MoveSpec) {
    let (moves, n) = world::moves_of(kind);
    moves[..n]
        .iter()
        .enumerate()
        .find_map(|(i, s)| {
            s.filter(|s| s.kind == MoveKind::Conjure)
                .map(|s| (i as u8, s))
        })
        .expect("a stone kind has a conjure")
}

/// A fight with `kind` alone awake and `seats` fighters, all well off from it
/// until the staging puts them where it wants. The creature is up and still.
fn stage(kind: usize, seats: usize) -> (World, usize) {
    assert!(
        kind < KINDS,
        "the world these tests fight in is the Underfall"
    );
    let mut w = match seats {
        2 => World::bred_hunt([Class::Champion; 2], kind, 14),
        3 => World::bred_hunt([Class::Champion; 3], kind, 14),
        _ => World::bred_hunt([Class::Champion; 4], kind, 14),
    };
    let blank = [Input::default(); 4];
    for _ in 0..90 {
        advance_n(&mut w, seats, blank);
        if w.bred.slot_of(kind).is_some() {
            break;
        }
    }
    let slot = w.bred.slot_of(kind).expect("it woke");
    // It stays put and its mind is somewhere else.
    w.bred.live[slot].act = 0;
    w.bred.live[slot].brain.rest = u16::MAX;
    (w, slot)
}

/// [`stage`] for a kind of either place: the Wood's are woken by walking up
/// to their homes in the Wood's own world.
fn stage_any(kind: usize) -> (World, usize) {
    if kind < KINDS {
        return stage(kind, 2);
    }
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::WOOD,
        Some(0),
        2,
    );
    w.monsters = Default::default();
    w.bred.slain = !(1u64 << kind);
    let ground = w.terrain();
    let home = world::home_in(kind, w.map_origin(), &ground);
    put(&mut w, 0, V3::new(home.x.add(m(12)), home.y, home.z));
    put(
        &mut w,
        1,
        V3::new(home.x.add(m(12)), home.y, home.z.add(m(2))),
    );
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
        if w.bred.slot_of(kind).is_some() {
            break;
        }
    }
    let slot = w.bred.slot_of(kind).expect("it woke");
    w.bred.live[slot].act = 0;
    w.bred.live[slot].brain.rest = u16::MAX;
    (w, slot)
}

fn advance_n(w: &mut World, seats: usize, inputs: [Input; 4]) {
    match seats {
        2 => w.advance([inputs[0], inputs[1]]),
        3 => w.advance([inputs[0], inputs[1], inputs[2]]),
        _ => w.advance(inputs),
    }
}

fn put(w: &mut World, who: usize, to: V3) {
    let ground = w.terrain();
    let y = ground.floor_below(V3::new(to.x, m(1000), to.z));
    w.players[who].pos = V3::new(to.x, y, to.z);
    w.players[who].vel = V3::ZERO;
    w.players[who].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
}

/// Make the creature in `slot` begin its conjure toward `toward`, aimed that
/// far, the way the brain commits to one (`Brain::commit`).
fn begin(w: &mut World, slot: usize, toward: V3) -> (MoveSpec, V3) {
    let l = &mut w.bred.live[slot];
    let (index, spec) = conjure_of(l.kind as usize);
    let at = l.pos();
    let (dx, dz) = (toward.x.sub(at.x), toward.z.sub(at.z));
    let turns = sim::math::atan2_turns(dz, dx);
    l.facing = turns.raw() as i16;
    l.act = 3;
    l.index = index;
    l.act_a = 0;
    l.act_b = 0;
    l.dist = V3::new(dx, Fx::ZERO, dz).flat_len().raw();
    l.struck = 0;
    l.brain.rest = u16::MAX;
    let dir = V3::new(dx, Fx::ZERO, dz).normalized();
    (spec, dir)
}

fn health(w: &World, who: usize) -> i32 {
    w.players[who].health
}

fn staggered(w: &World, who: usize) -> bool {
    matches!(
        w.players[who].action,
        Action::HitStun { .. } | Action::Stagger { .. }
    )
}

/// **Whether a kind's home is somewhere [`begin`] can stage a blow**: it writes
/// one straight into the record of a creature standing at home, with fighters
/// put on the floor round it. So the floor is level where they go (a fighter
/// two metres off is not on a ledge over it), and the water, if any, too
/// shallow for this body to dive: one resting under the water does not begin a
/// blow there, it comes up to the blow's depth first so that the windup is seen
/// (`Actor::step_in`; `tests/water_dive.rs` holds that for every swimmer).
fn stageable(k: usize) -> bool {
    use sim::breed::place::Place;
    let w = World::bred_hunt([Class::Champion; 2], k, 14);
    let t = w.terrain();
    let home = world::home_in(k, w.map_origin(), &t);
    let level = (-3..=3).all(|dx| {
        (-3..=3).all(|dz| {
            let there = V3::new(home.x.add(m(dx)), m(1000), home.z.add(m(dz)));
            t.floor_below(there).sub(home.y).abs() <= Fx::ratio(1, 4)
        })
    });
    let tall = Actor::new(&TABLE[k].genome, home, Fx::ZERO).height();
    let dives = t
        .water_column(sim::atlas::lower_land(home.x, home.z))
        .is_some_and(|(surface, bed)| sim::water::depths(surface, bed, tall).is_some());
    level && !dives
}

/// The stone kinds the world fights in, one for each attack (the first
/// baked kind with that attack whose home a blow can be staged at).
fn world_kind(attack: Attack) -> usize {
    underfall_with(attack)
        .into_iter()
        .filter(|&k| stageable(k))
        .find(|&k| {
            // The attack the kind's cast is, at the range the test aims at,
            // is the one asked for: a creature with two uses the range.
            let (_, spec) = conjure_of(k);
            let aimed = match attack {
                Attack::Stamp => spec.reach.mul(Fx::ratio(1, 4)),
                _ => spec.reach,
            };
            stone::pick(&TABLE[k].genome, aimed, spec.reach) == attack
        })
        .unwrap_or_else(|| panic!("no baked Underfall kind has a {}", attack.name()))
}

#[test]
fn the_stamp_staggers_a_mover_spares_one_standing_still_and_hits_the_centre() {
    let kind = world_kind(Attack::Stamp);
    let (mut w, slot) = stage(kind, 4);
    w.players[3].health = 0;
    let (_, spec) = conjure_of(kind);
    let aimed = spec.reach.mul(Fx::ratio(1, 2));
    let from = w.bred.live[slot].pos();
    // The centre is `aimed` ahead along +x; the disc round it.
    let centre = V3::new(from.x.add(aimed), from.y, from.z);
    let r = strike::mark_radius(sim::breed::build::proportions(&TABLE[kind].genome).len);
    let disc = r.mul(tuning::stone_disc());
    let off = disc.mul(Fx::ratio(7, 10));
    // Player 0 stands still in the disc, off the centre; player 1 walks about
    // in it, off the centre; player 2 stands at the centre.
    put(&mut w, 0, V3::new(centre.x, from.y, centre.z.add(off)));
    put(&mut w, 1, V3::new(centre.x, from.y, centre.z.sub(off)));
    put(&mut w, 2, centre);
    for _ in 0..30 {
        advance_n(&mut w, 3, [Input::default(); 4]);
        for p in w.players.iter_mut().take(3) {
            p.vel = V3::ZERO;
        }
    }
    let (spec, _) = begin(&mut w, slot, centre);
    let before = [health(&w, 0), health(&w, 1), health(&w, 2)];
    let mut mover_staggered_at = None;
    let mut told = 0;
    for frame in 0..strike::frames(&spec) {
        // The mover walks, along the disc's edge, back and forth, but stays in it.
        let walk = if frame % 8 < 4 { Input::W } else { Input::S };
        let toward = Input::looking_at(walk, 0, 0);
        advance_n(
            &mut w,
            3,
            [Input::default(), toward, Input::default(), Input::default()],
        );
        let l = w.bred.live[slot];
        if l.act == 3 && l.act_a < spec.startup as i16 {
            told += 1;
            // Nothing is hurt in the windup, standing or moving.
            assert_eq!(
                health(&w, 0),
                before[0],
                "the one standing still was hurt at {frame}"
            );
            assert_eq!(health(&w, 1), before[1], "a stagger did damage at {frame}");
            assert_eq!(
                health(&w, 2),
                before[2],
                "hurt before the slab came up at {frame}"
            );
            assert!(
                !staggered(&w, 0),
                "the one standing still was staggered at {frame}"
            );
        }
        if staggered(&w, 1) && mover_staggered_at.is_none() {
            mover_staggered_at = Some(frame);
        }
        // Keep the one who is meant to be still, still.
        w.players[0].vel = V3::ZERO;
        w.players[2].vel = V3::ZERO;
        w.players[2].pos = V3::new(centre.x, w.players[2].pos.y, centre.z);
    }
    assert!(
        told >= HUMAN_REACTION_FRAMES as i32,
        "told for {told} frames"
    );
    assert!(
        mover_staggered_at.is_some_and(|f| f < spec.startup),
        "the one moving in the disc was never staggered in the windup"
    );
    assert_eq!(
        health(&w, 0),
        before[0],
        "standing still away from the centre was hit"
    );
    assert!(
        health(&w, 2) < before[2],
        "standing at the centre was not hit by the slab"
    );
}

#[test]
fn the_hurl_hits_where_it_lands_and_a_sidestep_is_not_hit() {
    let kind = world_kind(Attack::Hurl);
    let (mut w, slot) = stage(kind, 3);
    let (_, spec) = conjure_of(kind);
    let from = w.bred.live[slot].pos();
    let land = V3::new(from.x.add(spec.reach), from.y, from.z);
    // Player 0 stays at the mark; player 1 starts there and steps off it.
    put(&mut w, 0, land);
    put(
        &mut w,
        1,
        V3::new(land.x, from.y, land.z.add(Fx::ratio(3, 10))),
    );
    put(&mut w, 2, V3::new(land.x, from.y, land.z.sub(m(6))));
    for _ in 0..30 {
        advance_n(&mut w, 3, [Input::default(); 4]);
    }
    put(&mut w, 0, land);
    put(
        &mut w,
        1,
        V3::new(land.x, from.y, land.z.add(Fx::ratio(3, 10))),
    );
    let (spec, _) = begin(&mut w, slot, land);
    let before = [health(&w, 0), health(&w, 1)];
    // Player 1 steps away along z (look at +z: the x-axis is where the slab comes from).
    let look_z = (sim::math::atan2_turns(Fx::ONE, Fx::ZERO)).raw() as u16;
    let mut told = 0;
    for frame in 0..strike::frames(&spec) {
        let sidestep = if frame < 20 {
            Input::looking_at(Input::W, look_z, 0)
        } else {
            Input::default()
        };
        advance_n(
            &mut w,
            3,
            [
                Input::default(),
                sidestep,
                Input::default(),
                Input::default(),
            ],
        );
        let l = w.bred.live[slot];
        if l.act == 3 && l.act_a < spec.startup as i16 {
            told += 1;
            assert_eq!(health(&w, 0), before[0], "hit in the windup");
        }
        w.players[0].vel = V3::ZERO;
        w.players[0].pos = V3::new(land.x, w.players[0].pos.y, land.z);
    }
    assert!(told >= HUMAN_REACTION_FRAMES as i32);
    let gap = (f(w.players[1].pos.z) - f(land.z)).abs();
    assert!(gap > 2.0, "the sidestep went only {gap} m");
    assert!(
        health(&w, 0) < before[0],
        "standing on the mark was not hit by the slab"
    );
    assert_eq!(health(&w, 1), before[1], "the one who stepped off was hit");
}

#[test]
fn leaving_the_crack_is_not_hit_and_standing_on_it_is() {
    // The crack is checked in the world's frame where a baked kind wears the
    // spades; where none does, the same two answers are checked at the actor
    // against what `reaches` asks of a fighter's column.
    let g = wearing(Attack::Crack);
    let aimed = m(30);
    let mut a = Actor::new(&g, at(0, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).unwrap();
    let (spec, _) = a.kit[k].unwrap();
    a.strike_at(k, Fx::ZERO, aimed);
    let body = sim::tuning::body_radius();
    let tall = sim::tuning::body_height();
    let length = a.stone(&OpenGround);
    let on_line = V3::new(m(3), Fx::ZERO, Fx::ZERO);
    let off_line = V3::new(m(3), Fx::ZERO, m(3));
    let jumping = V3::new(m(3), Fx::ONE, Fx::ZERO);
    let (mut hit_on, mut hit_off, mut hit_air) = (false, false, false);
    let _ = length;
    for _ in 0..strike::frames(&spec) {
        a.step_in(&OpenGround);
        let h = a.hit_in(&OpenGround);
        for s in h.iter() {
            hit_on |= world::reaches(s, on_line, tall, body);
            hit_off |= world::reaches(s, off_line, tall, body);
            hit_air |= world::reaches(s, jumping, tall, body);
        }
    }
    assert!(hit_on, "standing on the line was not hit");
    assert!(!hit_off, "three metres off the line was hit");
    assert!(!hit_air, "a jump over the line was hit");
}

/// **The crack in the world's frame**, on whichever baked kind wears the
/// spades (the Underfall's has three since it was re-stocked, the Wood one).
/// Skipped, loudly, if the table has none at all.
#[test]
fn in_the_world_the_crack_hits_one_standing_on_its_line_and_not_one_who_leaves_it() {
    // Of those, the first whose line runs on its own floor: where a ledge is
    // over the half-way mark (the west wall's, a stone kind's home since the
    // table was re-stocked, 2026-12-22) the fighter `put` there stands above
    // the line and the crack, low, goes under him.
    let Some((kind, mut w, slot)) = kinds_with(Attack::Crack)
        .into_iter()
        .filter(|&k| {
            let (_, spec) = conjure_of(k);
            stone::pick(&TABLE[k].genome, spec.reach, spec.reach) == Attack::Crack
        })
        .find_map(|k| {
            let (w, slot) = stage_any(k);
            let (_, spec) = conjure_of(k);
            let from = w.bred.live[slot].pos();
            let x = from.x.add(spec.reach.mul(Fx::ratio(1, 2)));
            let floor = w.terrain().floor_below(V3::new(x, m(1000), from.z));
            (floor.sub(from.y).abs() < Fx::ratio(1, 4)).then_some((k, w, slot))
        })
    else {
        println!("no baked kind wears spades: the crack is checked at the actor only");
        return;
    };
    let (_, spec) = conjure_of(kind);
    let from = w.bred.live[slot].pos();
    let target = V3::new(from.x.add(spec.reach.mul(Fx::ratio(9, 10))), from.y, from.z);
    let on = V3::new(from.x.add(spec.reach.mul(Fx::ratio(1, 2))), from.y, from.z);
    put(&mut w, 0, on);
    put(&mut w, 1, V3::new(on.x, from.y, on.z.add(Fx::ratio(1, 2))));
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    put(&mut w, 0, on);
    put(&mut w, 1, V3::new(on.x, from.y, on.z.add(Fx::ratio(1, 2))));
    let (spec, _) = begin(&mut w, slot, target);
    let before = [health(&w, 0), health(&w, 1)];
    let look_z = sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16;
    let mut told = 0;
    for frame in 0..strike::frames(&spec) {
        // Player 1 leaves the line, along +z, in the first half of the windup.
        let go = if frame < spec.startup / 2 {
            Input::looking_at(Input::W, look_z, 0)
        } else {
            Input::default()
        };
        w.advance([Input::default(), go]);
        let l = w.bred.live[slot];
        if l.act == 3 && l.act_a < spec.startup as i16 {
            told += 1;
            assert_eq!(health(&w, 0), before[0], "hit in the windup");
        }
        w.players[0].vel = V3::ZERO;
        w.players[0].pos = V3::new(on.x, w.players[0].pos.y, on.z);
    }
    assert!(told >= HUMAN_REACTION_FRAMES as i32);
    assert!(
        health(&w, 0) < before[0],
        "standing on the crack was not hit"
    );
    assert_eq!(
        health(&w, 1),
        before[1],
        "the one who left the line was hit"
    );
}

// ---------------------------------------------------------------------------
// Hits land both ways, in the world's own frame
// ---------------------------------------------------------------------------

#[test]
fn a_fighters_blow_lands_on_a_stone_creature_in_the_world() {
    let kind = world_kind(Attack::Stamp);
    let (mut w, slot) = stage(kind, 2);
    let full = w.bred.live[slot].health;
    let at = w.bred.live[slot].pos();
    // Beside its flank, a Champion swinging at it.
    let mut hurt = false;
    for dx in [3, 2, 4] {
        let from = V3::new(at.x.sub(m(dx)), at.y, at.z);
        put(&mut w, 0, from);
        let mut w2 = w.clone();
        for frame in 0..90 {
            let keep = if frame % 20 < 3 { Input::LEFT } else { 0 };
            w2.bred.live[slot].act = 0;
            w2.bred.live[slot].brain.rest = u16::MAX;
            w2.advance([Input::looking_at(Input::W | keep, 0, 0), Input::default()]);
            if w2.bred.live[slot].health < full {
                hurt = true;
                break;
            }
        }
        if hurt {
            break;
        }
    }
    assert!(hurt, "no swing of a Champion's hurt a stone creature");
}

#[test]
fn a_stone_attack_in_the_world_is_the_same_twice_and_after_a_rollback_and_allocates_nothing() {
    let run = |frames: i32| {
        let kind = world_kind(Attack::Hurl);
        let (mut w, slot) = stage(kind, 2);
        let (_, spec) = conjure_of(kind);
        let from = w.bred.live[slot].pos();
        let land = V3::new(from.x.add(spec.reach), from.y, from.z);
        put(&mut w, 0, land);
        begin(&mut w, slot, land);
        for _ in 0..frames {
            w.advance([Input::default(); 2]);
        }
        w
    };
    let (a, b) = (run(60), run(60));
    assert_eq!(a, b);
    // From a snapshot in the windup, replayed through the flight.
    let kind = world_kind(Attack::Hurl);
    let (mut w, slot) = stage(kind, 2);
    let (_, spec) = conjure_of(kind);
    let from = w.bred.live[slot].pos();
    let land = V3::new(from.x.add(spec.reach), from.y, from.z);
    put(&mut w, 0, land);
    begin(&mut w, slot, land);
    for _ in 0..20 {
        w.advance([Input::default(); 2]);
    }
    let snap = w.clone();
    let mut spent = 0;
    for _ in 0..70 {
        spent += allocations_during(|| w.advance([Input::default(); 2]));
    }
    assert_eq!(spent, 0, "a frame of a stone attack allocated");
    let mut again = snap;
    for _ in 0..70 {
        again.advance([Input::default(); 2]);
    }
    assert_eq!(w, again, "a replay from a snapshot differs");
    let _ = (
        LIVE,
        Place::floor(&OpenGround, sim::atlas::lower_land(Fx::ZERO, Fx::ZERO)),
    );
}
