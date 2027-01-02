//! **The crossing is land** (round 9, `docs/world/land9/README.md`): the
//! owner's "this isn't a game about swimming". The way from the foot of the
//! terraces to the fall is walked on dry ground, more than one way, and ends
//! on the apron the course's first step rises from.

mod pilot;

use sim::arena::Solid;
use sim::underfall::crossing::{self, Island};
use sim::underfall::layout::{self, APRON};

fn cm(v: sim::Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

fn ground(land: &sim::valley::land::Land, x: i32, z: i32) -> i32 {
    cm(land.height(sim::arena::cm(x), sim::arena::cm(z)))
}

/// **The apron is dry, round and at the height it says** (the contract with
/// the course): inside its radius the ground is 50 to 160 cm over the lake's
/// surface, its middle at `top`, and it is at least 14 m across.
#[test]
fn the_apron_is_dry_and_as_it_says() {
    let land = layout::land();
    const { assert!(APRON.radius >= 700, "an apron is 14 m across at the least") };
    assert!((50..=150).contains(&APRON.top), "top {}", APRON.top);
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for ring in 0..=APRON.radius / 100 {
        let r = ring * 100;
        for k in 0..24 {
            let a = k as f32 * std::f32::consts::TAU / 24.0;
            let (x, z) = (
                APRON.x + (r as f32 * a.cos()) as i32,
                APRON.z + (r as f32 * a.sin()) as i32,
            );
            let y = ground(&land, x, z);
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    let mid = ground(&land, APRON.x, APRON.z);
    println!("apron: middle {mid}, over its disc {lo}..{hi}");
    assert!((mid - APRON.top).abs() <= 20, "the middle is {mid}");
    assert!(lo >= 50 && hi <= 160, "the apron's ground is {lo}..{hi}");
}

use sim::arena::ArenaId;
use sim::underfall::{growth, stops};
use sim::{Class, Fx, Input, V3, World, valley};

fn recruit() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    w
}

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

/// **The least a dry way's ground is over the lake's surface**, centimetres:
/// ground that is 30 cm over the water is not wading.
const DRY: i32 = 30;

/// Walk the Novice along `line` from its first point, straight from point to
/// point (holding forward, jumping now and then as the stops' test does), and
/// return the lowest ground (map `y`, cm) its feet stood on and the farthest
/// it was from the end of the line, or what held it up.
fn walk(line: &[(i32, i32)]) -> Result<i32, String> {
    let mut w = recruit();
    let o = w.map_origin();
    let at = |p: (i32, i32)| V3::new(m(growth::height(p.0, p.1)), m(0), m(p.1)).sub(o);
    let at = |p: (i32, i32)| {
        let a = at(p);
        V3::new(m(p.0).sub(o.x), m(growth::height(p.0, p.1)).sub(o.y), a.z)
    };
    {
        let p = &mut w.players[0];
        p.pos = at(line[0]);
        p.vel = V3::ZERO;
        p.grounded = true;
        p.health = p.health.max(1000);
    }
    let mut lowest = i32::MAX;
    for goal in &line[1..] {
        let want = at(*goal);
        let (mut best, mut since) = (i64::MAX, 0);
        for f in 0..3000 {
            let here = w.players[0].pos;
            let feet = cm(here.y.add(o.y));
            lowest = lowest.min(feet);
            if feet < DRY {
                return Err(format!(
                    "wading: feet at {feet} cm on the way to {goal:?}, at ({}, {})",
                    cm(here.x.add(o.x)),
                    cm(here.z.add(o.z))
                ));
            }
            let (dx, dz) = (want.x.sub(here.x), want.z.sub(here.z));
            let d = (sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() as i64) * 100 / 65536;
            if d < 150 {
                break;
            }
            if d < best - 20 {
                best = d;
                since = f;
            }
            if f - since > 240 {
                return Err(format!(
                    "held up at ({}, {}) on the way to {goal:?}",
                    cm(here.x.add(o.x)),
                    cm(here.z.add(o.z))
                ));
            }
            let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
            let jump = if f % 90 == 89 { Input::SPACE } else { 0 };
            w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
        }
    }
    Ok(lowest)
}

/// **A dry way, on paper**: the land's own height along every metre of the
/// line is over [`DRY`] (the stair's and the plain's ground included).
fn paper(line: &[(i32, i32)], name: &str) {
    let (mut least, mut where_) = (i32::MAX, (0, 0));
    for w in line.windows(2) {
        let len =
            (((w[1].0 - w[0].0) as i64).pow(2) + ((w[1].1 - w[0].1) as i64).pow(2)).isqrt() as i32;
        for k in 0..=len / 100 {
            let (x, z) = (
                w[0].0 + (w[1].0 - w[0].0) * k * 100 / len.max(1),
                w[0].1 + (w[1].1 - w[0].1) * k * 100 / len.max(1),
            );
            let h = growth::height(x, z);
            if h < least {
                (least, where_) = (h, (x, z));
            }
        }
    }
    println!("{name}: the lowest ground on the line is {least} cm over the lake, at {where_:?}");
    assert!(
        least >= 50,
        "{name}: ground {least} cm over the lake on the line"
    );
}

/// **The Novice walks from the foot of the terraces to the apron, dry**: the
/// main way (`stops::ways`, from where the stair ends) never has its feet
/// under 30 cm over the lake's surface, and ends on the apron.
#[test]
fn the_novice_walks_the_main_way_dry_to_the_apron() {
    let line = stops::ways();
    let mut from: Vec<(i32, i32)> = vec![(-2400, 7700)];
    from.extend(&line[5..]);
    // `stops::ways` ends short of the apron, where the stops end: the walk
    // goes on to its middle.
    from.push((layout::APRON.x, layout::APRON.z));
    paper(&from, "main way");
    let lowest = walk(&from).unwrap();
    println!("the Novice's lowest footing on the main way: {lowest} cm over the lake");
    assert!(lowest >= DRY);
}

/// **A second way**, down the east bank and over the lake by the other bridge:
/// the pit is crossable more than one way and both lead on to the apron.
#[test]
fn there_is_another_dry_way_to_the_apron() {
    let mut line: Vec<(i32, i32)> = vec![(1500, 7500), (5600, 10500), (9000, 14000)];
    line.extend(layout::OTHER_WAY);
    paper(&line, "other way");
    let lowest = walk(&line).unwrap();
    println!("the Novice's lowest footing on the other way: {lowest} cm over the lake");
    assert!(lowest >= DRY);
    // The two ways are not one: they stand apart for most of the lake.
    let far = |p: (i32, i32)| {
        layout::MAIN_WAY
            .iter()
            .map(|q| (((p.0 - q.0) as i64).pow(2) + ((p.1 - q.1) as i64).pow(2)).isqrt())
            .min()
            .unwrap()
    };
    let apart = layout::OTHER_WAY.iter().filter(|&&p| far(p) > 1500).count();
    assert!(
        apart >= 8,
        "the second way is {apart} points from the first"
    );
}

/// The nearest dry ground to an island's top, as the pad a body jumps from:
/// `(gap from the island's edge, pad)`, centimetres, the pad a box whose top is
/// the lowest of the ground it covers.
fn shore_of(i: &Island) -> (i32, Solid) {
    let land = layout::land();
    let mut best: Option<(i32, (i32, i32))> = None;
    for step in 0..48 {
        let a = step as f32 * std::f32::consts::TAU / 48.0;
        for r in (i.top_radius..i.top_radius + 1500).step_by(50) {
            let (x, z) = (
                i.at.0 + (r as f32 * a.cos()) as i32,
                i.at.1 + (r as f32 * a.sin()) as i32,
            );
            // A pad needs a metre of dry ground all round its middle.
            let dry = |dx: i32, dz: i32| ground(&land, x + dx, z + dz) >= 70;
            if dry(0, 0) && dry(100, 0) && dry(-100, 0) && dry(0, 100) && dry(0, -100) {
                if best.is_none_or(|(g, _)| r - i.top_radius < g) {
                    best = Some((r - i.top_radius, (x, z)));
                }
                break;
            }
        }
    }
    let (gap, (x, z)) = best.expect("an island with no shore");
    let low = (-1..=1)
        .flat_map(|a| (-1..=1).map(move |b| (a, b)))
        .map(|(a, b)| ground(&land, x + a * 100, z + b * 100))
        .min()
        .unwrap();
    (
        gap,
        Solid::cm(
            [x - 100, low - 50, z - 100],
            [x + 100, low, z + 100],
            sim::arena::Material::Rock,
        ),
    )
}

/// **A floating island is a Novice's jump from the shore**:
/// inside the tier (a gap of 4.5 m, a rise of 3.0 m), and jumped, up and back.
#[test]
fn the_floating_islands_are_a_novices_jump_from_the_shore() {
    for (name, i) in [("fixed", crossing::FIXED), ("east", crossing::EAST)] {
        let (gap, pad) = shore_of(&i);
        let rise = i.top - (pad.max.y.raw() as i64 * 100 / 65536) as i32;
        println!("{name}: {gap} cm from the shore, {rise} cm over it");
        assert!(gap <= crossing::GAP, "{name}: a gap of {gap}");
        assert!(rise <= crossing::REACH, "{name}: a rise of {rise}");
        assert!(rise >= 150, "{name}: an island you step onto");
        let mut w = recruit();
        let (a, b) = (pilot::local(&w, pad), pilot::local(&w, i.solid()));
        pilot::jump(&mut w, a, b).unwrap_or_else(|e| panic!("{name} up: {e}"));
        pilot::jump(&mut w, b, a).unwrap_or_else(|e| panic!("{name} down: {e}"));
    }
}

/// **A ledge overhang has headroom and a way onto it**: its slab's underside is
/// 2.2 m over the ground at its bluff, none stands within 3 m of the main
/// way's line, and the step beside it is a 1.5 m hop with the slab 1.7 m
/// over it.
#[test]
fn the_overhangs_have_headroom_and_are_off_the_way() {
    let land = layout::land();
    for o in crossing::OVERHANGS {
        let [pillar, slab, step] = crossing::overhang(&land, o);
        let g = ground(&land, o.0, o.1);
        let under = (slab.min.y.raw() as i64 * 100 / 65536) as i32;
        assert!(under - g >= 220, "{o:?}: {} cm under the slab", under - g);
        let top = |s: &Solid| (s.max.y.raw() as i64 * 100 / 65536) as i32;
        let step_over = top(&step) - ground(&land, o.0, o.1);
        assert!(step_over <= 160, "the step is {step_over} cm over");
        assert!(
            top(&slab) - top(&step) <= 200,
            "the slab is out of the step's reach"
        );
        // Off the way: every box of it is 3 m or more from every segment.
        for s in [pillar, slab, step] {
            let (x0, x1) = (
                s.min.x.raw() as i64 * 100 / 65536,
                s.max.x.raw() as i64 * 100 / 65536,
            );
            let (z0, z1) = (
                s.min.z.raw() as i64 * 100 / 65536,
                s.max.z.raw() as i64 * 100 / 65536,
            );
            for w in layout::MAIN_WAY.windows(2) {
                for k in 0..=20 {
                    let (px, pz) = (
                        w[0].0 as i64 + (w[1].0 - w[0].0) as i64 * k / 20,
                        w[0].1 as i64 + (w[1].1 - w[0].1) as i64 * k / 20,
                    );
                    let (dx, dz) = ((x0 - px).max(px - x1).max(0), (z0 - pz).max(pz - z1).max(0));
                    assert!(dx * dx + dz * dz >= 300 * 300, "{o:?} is on the way");
                }
            }
        }
    }
}

/// **Nothing of the crossing's stone is in the cart's trail's sight**: each
/// piece of the trail is in sight of the one before (`tests/underfall_trail.rs`),
/// and an island or an overhang 4 m or less from that line would stand in it.
#[test]
fn the_crossings_stone_keeps_off_the_trails_sight() {
    let land = layout::land();
    for s in crossing::solids(&land) {
        let (x0, x1) = (
            s.min.x.raw() as i64 * 100 / 65536,
            s.max.x.raw() as i64 * 100 / 65536,
        );
        let (z0, z1) = (
            s.min.z.raw() as i64 * 100 / 65536,
            s.max.z.raw() as i64 * 100 / 65536,
        );
        for w in sim::underfall::cart_trail::PIECES.windows(2) {
            for k in 0..=40 {
                let (px, pz) = (
                    w[0].0 as i64 + (w[1].0 - w[0].0) as i64 * k / 40,
                    w[0].1 as i64 + (w[1].1 - w[0].1) as i64 * k / 40,
                );
                let (dx, dz) = ((x0 - px).max(px - x1).max(0), (z0 - pz).max(pz - z1).max(0));
                assert!(
                    dx * dx + dz * dz >= 400 * 400,
                    "a crossing stone at ({x0}, {z0}) is in the trail's sight"
                );
            }
        }
    }
}

/// **What the crossing adds is counted** (`docs/world/land9/README.md`): the
/// land is mounds (no triangles), the stone is a handful of rounded shapes.
#[test]
fn the_crossings_stone_is_counted() {
    let land = layout::land();
    let n = crossing::solids(&land).len();
    let rubble = layout::rubble_stones(&land).len();
    println!(
        "{} mounds of land, {n} solids of crossing stone, {rubble} of rubble",
        layout::CROSSING.len()
    );
    assert!(n <= 12, "{n} solids");
    // Round 11: ten big ones and sixty-two more of scree, so the heap is a
    // pile (`docs/world/line11/README.md`); still a table, not a search.
    assert!(rubble <= 80, "{rubble} boulders of rubble");
}

/// The late crossing used to wake plenty of bodies but draw almost no
/// attacks. Walk the islands without hitting anything, as a traveller would.
/// Leave room to dodge or run past each animal. Finding the tree must not
/// be compulsory for a Recruit.
#[test]
fn the_long_way_has_separate_challenges_beyond_the_shallows() {
    let mut w = recruit();
    let road = &layout::MAIN_WAY;
    let first = 0;
    let (x, z) = road[first];
    let start = V3::new(m(x), m(growth::height(x, z)), m(z)).sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = start;
    p.fall_over = start.y;
    p.vel = V3::ZERO;
    p.grounded = true;
    let mut seen = std::collections::BTreeSet::new();
    let mut before = false;
    let mut contacts = Vec::new();
    let mut runs = 0;
    let mut on_bank = false;
    let mut after = false;
    for &(x, z) in &road[first + 1..] {
        for _ in 0..300 {
            let p = w.players[0].pos.add(w.map_origin());
            let d = V3::new(m(x).sub(p.x), Fx::ZERO, m(z).sub(p.z));
            if d.flat_len() < m(200) {
                break;
            }
            let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
            let previous = w.players[0].health;
            w.advance([Input::looking_at(Input::W, yaw, 0), Input::default()]);
            if w.players[0].health < previous {
                contacts.push((w.frame, p.z.to_int(), previous - w.players[0].health));
            }
            for l in w.bred.live.iter().filter(|l| l.alive() && l.act == 3) {
                let k = usize::from(l.kind);
                let spec = sim::breed::world::moves_of(k).0[usize::from(l.index)].unwrap();
                if l.act_a == 1 && k == 11 && spec.kind == sim::breed::build::MoveKind::Rush {
                    runs += 1;
                }
                // The ford hunter rushes from the shallows onto dry land.
                // Check the moving body all the way through recovery. It used
                // to spend the whole punish window buried up to its shoulders.
                if k == 4 && spec.kind == sim::breed::build::MoveKind::Rush {
                    let at = sim::breed::world::stands(l);
                    let land = w.terrain().relief_at(sim::atlas::lower_land(at.x, at.z));
                    assert!(
                        at.y >= land.sub(m(1)),
                        "f{} rush {at:?} below {land:?}",
                        w.frame
                    );
                    on_bank |= land.add(w.map_origin().y) > m(DRY)
                        && i32::from(l.act_a) >= spec.startup + spec.active;
                }
                if seen.insert(l.kind) {
                    println!(
                        "f{} kind {} {:?} at z={} warning {} active {}",
                        w.frame,
                        k,
                        spec.kind,
                        p.z.to_int(),
                        spec.startup,
                        spec.active
                    );
                    // Fork the exact warning, never change health or the quarry.
                    // Wait through a human reaction and step across the lane.
                    if matches!(k, 4 | 7) {
                        let mut avoid = w.clone();
                        let delay = spec.startup - 8;
                        assert!(delay >= sim::tuning::HUMAN_REACTION_FRAMES as i32);
                        for f in 0..spec.startup + spec.active {
                            let bits = if f < delay {
                                Input::W
                            } else if f == delay {
                                Input::SHIFT | Input::D
                            } else {
                                Input::D
                            };
                            avoid.advance([Input::looking_at(bits, yaw, 0), Input::default()]);
                        }
                        assert_eq!(
                            avoid.players[0].health, w.players[0].health,
                            "sidestep at {k}"
                        );
                    }
                    before |= p.z.to_int() < 310;
                    after |= p.z.to_int() > 400;
                }
            }
        }
    }
    println!("contacts {contacts:?} small hunter rushes {runs}");
    assert!(on_bank, "the ford rush must finish on the bank");
    assert!(seen.len() >= 5 && before && after, "encounters {seen:?}");
    assert!(
        seen.is_superset(&[4, 7, 22].into_iter().collect()),
        "ford, den and far bank: {seen:?}"
    );
    // Was `< 4`. The ford hunter now chases a walker to the end of its ground
    // (`docs/context/places/underfall-exchange.md`, 2027-01-02) and floors
    // them on the way past the small hunter, which sees them stand longer.
    assert!(runs < 6, "fruitless chain of rushes {runs}");
    assert!(
        contacts.iter().any(|&(_, z, _)| z < 210) && contacts.iter().any(|&(_, z, _)| z > 330),
        "{contacts:?}"
    );
    assert!(w.players[0].health > 0 && w.players[0].pos.add(w.map_origin()).z > m(50000));
}

/// Wait three seconds at the mouth without dodging. The guard must
/// give the usual warning and reach the Recruit. Only the guard is awake.
#[test]
fn the_guard_can_strike_at_the_den_mouth() {
    use sim::breed::{homes, marks, world::KINDS};

    let mut w = recruit();
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    w.players[1].health = 0;
    w.bred.slain = !(1 << homes::FORD_GUARD) & ((1 << KINDS) - 1);

    let den = marks::marks_of(homes::FORD_GUARD).expect("the guard keeps a den");
    let at = V3::new(m(den.x), m(growth::height(den.x, den.z)), m(den.z)).sub(w.map_origin());
    let post = sim::breed::world::home_in(homes::FORD_GUARD, w.map_origin(), &w.terrain());
    let to = post.sub(at);
    let face = Input::looking_at(0, sim::math::atan2_turns(to.z, to.x).raw() as u16, 0);
    let p = &mut w.players[0];
    p.pos = at;
    p.fall_over = at.y;
    p.vel = V3::ZERO;
    p.grounded = true;
    let full = p.health;
    let mut warning = None;
    for frame in 0..3 * sim::TICK_HZ {
        w.advance([face, Input::default()]);
        if let Some(slot) = w.bred.slot_of(homes::FORD_GUARD) {
            let guard = &w.bred.live[slot];
            if guard.act == 3 && guard.act_a == 1 {
                warning = Some(frame);
            }
        }
        if w.players[0].health < full {
            let began = warning.expect("the guard struck without winding up");
            assert!(frame - began >= u32::from(sim::tuning::HUMAN_REACTION_FRAMES));
            return;
        }
    }
    panic!("the ford guard could not reach a Recruit at {den:?}");
}

/// On the approach to the second ford a warning needs to be visible
/// before the attacking animal clears the last line of trees.
#[test]
fn the_den_guard_can_be_seen_planting_before_it_rushes() {
    use sim::underfall::growth::{Kind, table};
    for i in 0..=20 {
        let x = 3700 + 45 * i;
        let z = 37600 + 70 * i;
        for p in table() {
            if p.h < 85 || !matches!(p.kind, Kind::Tree | Kind::Bush | Kind::Reed) {
                continue;
            }
            let dx = i64::from(x - p.x);
            let dz = i64::from(z - p.z);
            let width = i64::from(p.r) + 300;
            assert!(
                dx * dx + dz * dz >= width * width,
                "guard hidden at ({x}, {z}) by {p:?}"
            );
        }
    }
}

/// In the far shore encounter (`underfall_exchange 23 step`) the Recruit
/// dodges the stone, then closes on the caster. A willow at (935, 46121)
/// hid the caster and made the first spear hit look like a blow to the tree.
#[test]
fn the_far_shore_cast_and_first_counter_stay_in_view() {
    use sim::underfall::growth::{Kind, table};

    // Map centimetres at the end of the sidestep, halfway back to the
    // caster, at spear contact, and at the caster itself.
    let line = [(821, 45829), (934, 46123), (970, 46216), (1052, 46430)];
    for p in table().iter().filter(|p| p.kind == Kind::Tree) {
        for (x, z) in line {
            let dx = i64::from(x - p.x);
            let dz = i64::from(z - p.z);
            let clearance = i64::from(p.r) + 100;
            assert!(
                dx * dx + dz * dz >= clearance * clearance,
                "shore counter hidden at ({x}, {z}) by {p:?}"
            );
        }
    }
}
