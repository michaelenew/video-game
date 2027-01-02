//! **What the game marks for the player**: the warnings on the floor under a
//! blow that is coming, a species' own signs, what lies on the floor and
//! hurts, the ground a Blood mage holds, the Reaver's shadow, the loot and its
//! beams. Each is asked where the game asks it (`game::beast::signs`,
//! `signs`, `ground`, `claimed`, `novice`), and drawn plainly.
//!
//! The raised stones are solid, and drawn with the solids (`scene::raised`).

use sim::monster::Telegraph;
use sim::sign::{Says, Shape};
use sim::species::MarkLook;
use sim::{Fx, V3, World};

use crate::spells::{Brush, FIRE, STEEL, STONE, Skin};

const COMING: Skin = (
    "an amber warning on the floor, a blow coming",
    [1.0, 0.72, 0.15],
);
/// The first hunt's lane as the game paints it, rgb for rgb
/// (`crates/game/src/spoor.rs:199-207`, `Batch::lane`): not yet reached
/// (0.4, 0.025, 0.68), filled (0.52, 0.04, 1.0), running (1.0, 0.025, 0.01).
const LANE: Skin = ("a violet lane on the floor", [0.40, 0.025, 0.68]);
const LANE_FILL: Skin = ("", [0.52, 0.04, 1.0]);
const LANE_LIVE: Skin = ("a red lane on the floor, it is running", [1.0, 0.025, 0.01]);
/// Its other heavy moves, as the game paints them: violet from the first frame
/// of the windup and red while the blow is out (`crates/game/src/spoor.rs:243-247`
/// for the fan, `Batch::wedge`; `:261-265` for the disc, `Batch::disc`). The
/// gathering is in how solid the violet is there, which a veil does not show.
const DISC: [Skin; 2] = [
    ("a violet disc on the floor", [0.52, 0.04, 1.0]),
    ("a red disc on the floor", [1.0, 0.025, 0.01]),
];
const FAN: [Skin; 2] = [
    ("a violet fan on the floor", [0.52, 0.04, 1.0]),
    ("a red fan on the floor", [1.0, 0.025, 0.01]),
];
const FILL: Skin = ("", [1.0, 0.50, 0.05]);
const LIVE: Skin = ("a red mark on the floor, a blow landing", [1.0, 0.12, 0.08]);
const SAFE: Skin = ("a green mark on the floor", [0.25, 0.95, 0.45]);
const NO: Skin = ("a blue-grey mark on the floor", [0.45, 0.60, 0.85]);
const STOPS: Skin = ("a white ring round something solid", [0.95, 0.95, 0.95]);
const FAINT: Skin = ("a faint amber mark on the floor", [0.70, 0.55, 0.30]);
const SMOKE: Skin = ("a grey cloud", [0.55, 0.55, 0.58]);
const SLICK: Skin = ("a dark patch on the floor", [0.22, 0.16, 0.26]);
const HELD: Skin = ("a dark red patch on the floor", [0.55, 0.04, 0.08]);
const SHADOW: Skin = ("a shadowy figure, see-through grey", [0.20, 0.21, 0.30]);
/// Over whatever can be taken, in the game's own colour (`look::beacon`).
const TAKE_BEAM: Skin = (
    "a thin golden beam standing on the ground",
    look::beacon::TAKE,
);

const CURSE: Skin = (
    "a dark mote turning round a body: it is cursed, one mote a layer",
    [0.36, 0.10, 0.52],
);
const PIP: Skin = (
    "a pale violet pip over a head: a Reaver's mark on it, ready to be spent",
    [0.80, 0.62, 1.0],
);

/// **What a body carries** that the game shows on it: the Dual mage's curse, a
/// ring of motes round the chest that turns faster the fuller it is
/// (`game::main::curse_spot`), and the Reaver's marks, a ring of pips over the
/// head (`pip_spot`). Nothing else is shown on a body there: a bleed is not.
fn carried(b: &mut Brush, world: &World) {
    let mut ring = |mid: V3, n: u8, round: f32, spin: f32, size: f32, skin: Skin| {
        for k in 0..n {
            let turn = f32::from(k) / f32::from(n) * std::f32::consts::TAU + spin;
            let (x, z) = (turn.cos() * round, turn.sin() * round);
            let at = mid.add(V3::new(crate::scene::fx(x), Fx::ZERO, crate::scene::fx(z)));
            b.ball(at, crate::scene::fx(size), skin);
        }
    };
    let mut body = |curse: u8, marks: u8, chest: V3, over: V3, round: f32| {
        let n = sim::dual::stacks(curse);
        let spin = world.frame as f32 * (0.03 + 0.012 * f32::from(n));
        ring(chest, n, round, spin, 0.07 + 0.0125 * f32::from(n), CURSE);
        ring(over, marks, 0.3, 0.0, 0.08, PIP);
    };
    let up = |v: V3, by: Fx| V3::new(v.x, v.y.add(by), v.z);
    if let Some(m) = world.monster().filter(|m| m.alive()) {
        let sp = m.sp();
        let part = (0..sp.part_count())
            .find(|p| sp.parts[*p].name.to_lowercase().contains("head"))
            .unwrap_or(0);
        let head = m.rig().part_to_world(part, V3::ZERO);
        body(m.curse, m.marks, head, up(head, Fx::ratio(3, 2)), 1.3);
    }
    let tall = sim::tuning::body_height();
    for (i, p) in world.players.iter().enumerate() {
        if world.is_present(i) && p.health > 0 {
            let chest = up(p.pos, tall.mul(Fx::ratio(3, 5)));
            let over = up(p.pos, tall.add(Fx::ratio(7, 20)));
            body(p.curse, p.marks, chest, over, 0.65);
        }
    }
}

/// A single eye snapshot lacks the native history of settling dust. Show
/// what was emitted on this very tick, with the same positions and clock.
fn spoor(b: &mut Brush, w: &World) {
    use sim::breed::build::MoveKind;
    use view::spoor::{Sign, Tracks};
    let mut tracks = Tracks::default();
    tracks.record(w);
    for (t, _) in tracks.shown(w) {
        let at = t.at.sub(w.map_origin());
        let r = crate::scene::fx(t.radius);
        match t.sign {
            Sign::Saliva => b.ball(
                at,
                r,
                ("a green bead swelling at its mouth", [0.78, 1., 0.24]),
            ),
            Sign::Spatter => b.ball(at, r, ("green spittle splashing", [0.78, 1., 0.24])),
            Sign::Flight => {
                let what = match t.kind {
                    MoveKind::WebShot => ("a wad of silk in flight", [0.91, 0.93, 0.98]),
                    MoveKind::Spit | MoveKind::Spew => {
                        ("green spittle in flight", [0.69, 0.91, 0.26])
                    }
                    _ => ("a spray of quills in flight", [1., 0.82, 0.46]),
                };
                let end = t.to.sub(w.map_origin());
                b.rod(at, end, r.mul(Fx::ratio(1, 2)), what);
                b.ball(end, r.mul(Fx::ratio(3, 5)), ("", what.1));
            }
            Sign::Bristle if t.force > 0.25 => {
                let side = V3::new(t.to.z.neg(), Fx::ZERO, t.to.x);
                for i in -1..=1 {
                    let length = r.mul(crate::scene::fx(t.force));
                    let tip = at
                        .add(V3::new(Fx::ZERO, length, Fx::ZERO))
                        .add(side.scale(length.mul(Fx::from_int(i))));
                    b.rod(
                        at,
                        tip,
                        r.mul(Fx::ratio(1, 8)),
                        (
                            if i == 0 { "quills standing up" } else { "" },
                            [1., 0.82, 0.46],
                        ),
                    );
                }
            }
            Sign::Break | Sign::Step | Sign::Rake => {
                let (colour, name) = if t.surface == sim::arena::Material::Water {
                    ([0.65, 0.9, 1.], "a splash")
                } else if t.sign == Sign::Break {
                    ([0.31, 0.2, 0.1], "the ground splitting")
                } else {
                    ([0.8, 0.63, 0.38], "soil kicked up")
                };
                if t.sign == Sign::Break {
                    for i in 0..7 {
                        let ray = V3::from_turns(Fx::ratio(i, 7));
                        b.rod(
                            at,
                            at.add(ray.scale(r)),
                            r.mul(Fx::ratio(1, 24)),
                            (if i == 0 { name } else { "" }, colour),
                        );
                    }
                } else if t.sign == Sign::Rake {
                    let reach = crate::scene::fx(t.force);
                    let tip = at.add(t.to.scale(reach)).add(V3::Y.scale(reach));
                    b.rod(at, tip, r, (name, colour));
                } else {
                    b.ball(at, r, (name, colour));
                }
            }
            _ => {}
        }
    }
}

/// The lit way to the first hunt, as the game plants it
/// (`game::camp::guidance::way`): a hunter's stake with an amber lantern on
/// it at each point of `World::harrow_hunt_way`, taller the further the seat
/// is (1 m near, 2.5 m at 120 m), then a banner on the saddle's crest, taller
/// again from far off. Not in the fight (the quarry within the leash) and not
/// past the crest, as in the game.
const STAKE: Skin = (
    "a lit stake: a hunter's post with an amber lantern on it, one of a line planted along the road",
    [1.0, 0.66, 0.12],
);
const BANNER: Skin = (
    "a tall banner on the crest of the rise, lit amber",
    [1.0, 0.66, 0.12],
);
const BANNER_HUNTERS: Skin = (
    "a tall banner over the camp's hunters, lit amber: the way back ends there",
    [1.0, 0.66, 0.12],
);
const POST: Skin = ("", [0.34, 0.22, 0.12]);

fn fx(x: f32) -> Fx {
    Fx::from_raw((x * 65536.0) as i32)
}

fn lit_way(b: &mut Brush, w: &World) {
    use sim::breed::world::FirstHunt;
    let me = 0;
    if !crate::way_marks() || !w.harrow_hunt_laid() || w.standing_course().is_some() {
        return;
    }
    let fought = w
        .bred
        .slot_of(sim::breed::homes::FIRST_HUNT)
        .is_some_and(|slot| {
            let live = &w.bred.live[slot];
            w.bred.first_hunt == FirstHunt::HarrowLaid
                && sim::breed::world::stands(live)
                    .sub(w.players[me].pos)
                    .flat_len()
                    <= sim::tuning::first_hunt_leash()
        });
    if fought {
        return;
    }
    let here = w.players[me].pos;
    for at in w.harrow_hunt_way(me).into_iter().flatten() {
        let far = at.sub(here).flat_len().to_f32_for_render().min(120.0);
        let tall = fx(1.0 + 1.5 * far / 120.0);
        let foot = at;
        b.column(foot, Fx::ratio(1, 30), Fx::ZERO, tall, POST);
        b.ball(
            foot.add(V3::new(Fx::ZERO, tall, Fx::ZERO)),
            Fx::ratio(1, 6),
            STAKE,
        );
    }
    // The way ends in the banner: on the crest going out, at the camp's
    // hunters coming back (`World::harrow_way_back`).
    let end = match w.bred.first_hunt {
        FirstHunt::HarrowLaid if here.x > w.harrow_saddle().x => Some(w.harrow_saddle()),
        FirstHunt::HarrowPlate => w.harrow_way_back(me),
        _ => None,
    };
    if let Some(crest) = end {
        let away = crest.sub(here).flat_len().to_f32_for_render();
        let tall = fx(4.0 + 4.0 * ((away - 40.0) / 120.0).clamp(0.0, 1.0));
        let foot = crest;
        b.column(foot, Fx::ratio(1, 20), Fx::ZERO, tall, POST);
        b.column(
            foot.add(V3::new(Fx::ZERO, tall.mul(Fx::ratio(4, 5)), Fx::ZERO)),
            Fx::ratio(2, 5),
            Fx::ZERO,
            tall.mul(Fx::ratio(1, 5)),
            if w.bred.first_hunt == FirstHunt::HarrowPlate {
                BANNER_HUNTERS
            } else {
                BANNER
            },
        );
    }
}

/// **What the game draws at Harrowgate's camp** (`game::camp`,
/// `game::camp::guidance`), once the hunt is laid and no course is standing:
/// the captain at his board (the teacher), the five veterans where
/// `harrow::camp::HUNTERS` stands them, each with what tells the class apart
/// in hand; the blue ring over the board to a class that has lessons; the gold
/// diamond over the first quarry while the way is behind them; the gold mark
/// that leads back (`World::harrow_return_light`). The lit way is `lit_way`.
/// `tests/camp_marks.rs` in `play` keeps this list against the game's source.
const CAPTAIN: Skin = (
    "a veteran in a coat standing at a board, a roll of paper in hand: the captain, who teaches",
    [0.55, 0.47, 0.36],
);
/// One line each, in `harrow::camp::HUNTERS`' order, of what the game puts in
/// their hands. The class is not named: the game does not name it either.
const VETERANS: [Skin; 5] = [
    (
        "a veteran hunter in a cloak and scarf standing still, a long bright sword in hand, a training post beside them",
        [0.62, 0.55, 0.40],
    ),
    (
        "a veteran hunter in a cloak and scarf standing still, a dark see-through shape like a second body at their back",
        [0.40, 0.38, 0.46],
    ),
    (
        "a veteran hunter in a cloak and scarf standing still, a stone, a flame and a ring of wind turning round them",
        [0.62, 0.50, 0.32],
    ),
    (
        "a veteran hunter in a cloak and scarf standing still, a red orb in hand, a dark red pool at their feet",
        [0.60, 0.36, 0.34],
    ),
    (
        "a veteran hunter in a cloak and scarf standing still, a book in hand and a pale and a dark orb beside them",
        [0.56, 0.52, 0.56],
    ),
];
/// Within this, metres, what a veteran holds is told.
const NEAR_FIGURE: f32 = 40.0;
/// A veteran's class move shown to a Recruit within `game::camp::show::REACH`
/// (7 m): the game draws a brief set piece (2.5 s, once per approach, drawn
/// only, `Held::Fx`). The tester's picture has no clock for it, so it is
/// marked while the Recruit stands within reach: a flourish above the veteran.
const SHOW: Skin = (
    "a bright set piece thrown by the veteran: their class move, shown to you (it lasts a couple of seconds)",
    [1.0, 0.95, 0.75],
);
/// Within this, metres, a Recruit is shown a veteran's move (`camp::show::REACH`).
const SHOW_REACH: f32 = 7.0;
/// The captain's answer to a newcomer (`game::camp::captain`, `REACH` 8 m): drawn
/// only in the game, for three and a half seconds once per approach while the
/// hunt is laid and the player is a Recruit. Not in the blind walks of
/// 2027-01-02 (they read this picture, which had no such thing), so, like the
/// veterans' show, it is told while the Recruit stands within reach.
const CAPTAIN_POINTS: Skin = (
    "a veteran in a coat turned to the road, his arm thrown out toward the saddle: the captain, who teaches, pointing you to the hunt",
    [0.85, 0.78, 0.6],
);
/// Within this, metres, the captain answers a Recruit (`camp::captain::REACH`).
const CAPTAIN_REACH: f32 = 8.0;
const LESSON_RING: Skin = (
    "a blue ring floating over the captain's board: a lesson to take there",
    [0.43, 0.88, 1.0],
);
const HUNT_DIAMOND: Skin = (
    "a gold diamond floating over the big animal of the herd",
    [1.0, 0.72, 0.17],
);
const BACK_PLATE: Skin = (
    "a gold mark floating over the loose plate",
    [1.0, 0.72, 0.17],
);

fn camp(b: &mut Brush, w: &World) {
    use sim::breed::world::FirstHunt;
    let me = 0;
    if !w.harrow_hunt_laid()
        || w.standing_course().is_some()
        || !w.is_present(me)
        || w.players[me].health <= 0
    {
        return;
    }
    let terrain = w.terrain();
    let on = |x: i32, z: i32| {
        let mut p =
            V3::new(sim::arena::cm(x), Fx::from_int(12), sim::arena::cm(z)).sub(w.map_origin());
        p.y = terrain.ground_under(p);
        p
    };
    let (r, tall) = (sim::tuning::body_radius(), sim::tuning::body_height());
    // The captain, at his board beside the teacher's spot.
    let t = sim::harrow::TEACHER;
    let board = on(t.x - 120, t.z);
    // What is held in a hand is told only near: at a hundred metres a figure is a
    // figure (the game draws the props; a 0.3 m sword is not seen from there).
    let here = w.players[me].pos;
    let near = |at: V3| at.sub(here).flat_len().to_f32_for_render() <= NEAR_FIGURE;
    let captain = if w.players[me].class == sim::Class::Recruit
        && w.bred.first_hunt == FirstHunt::HarrowLaid
        && board.sub(here).flat_len().to_f32_for_render() < CAPTAIN_REACH
    {
        CAPTAIN_POINTS
    } else if near(board) {
        CAPTAIN
    } else {
        (
            "a figure in a coat standing at a board: the captain, who teaches",
            CAPTAIN.1,
        )
    };
    b.column(board, r, Fx::ZERO, tall, captain);
    let above = |at: V3, up: f32| at.add(V3::new(Fx::ZERO, fx(up), Fx::ZERO));
    for (h, skin) in sim::harrow::camp::HUNTERS.iter().zip(VETERANS) {
        let at = on(h.body.0, h.body.1);
        let skin = if near(at) {
            skin
        } else {
            ("a hunter in a cloak and scarf standing still", skin.1)
        };
        b.column(at, r, Fx::ZERO, tall, skin);
        if w.players[me].class == sim::Class::Recruit
            && at.sub(here).flat_len().to_f32_for_render() < SHOW_REACH
        {
            b.ball(above(at, 1.6), fx(0.6), SHOW);
        }
    }
    // The hunt's own markers are scaled by distance in the game; the size
    // here is the same: 0.75 + 0.028 per metre beyond eight, lifted 0.1 a metre.
    let mark = |b: &mut Brush, at: V3, height: f32, big: f32, skin: Skin| {
        let far = (at.sub(here).flat_len().to_f32_for_render() - 8.0).clamp(0.0, 45.0);
        let lift = height + 0.10 * far;
        let scale = (0.75 + 0.028 * far) * big;
        b.ball(above(at, lift), fx(0.22 * scale), skin);
    };
    let phase = w.bred.first_hunt;
    let quarry = w
        .bred
        .slot_of(sim::breed::homes::FIRST_HUNT)
        .map(|i| &w.bred.live[i]);
    let live = quarry.filter(|l| l.alive() && phase == FirstHunt::HarrowLaid);
    let leash = sim::tuning::first_hunt_leash();
    let engaged = live.is_some_and(|l| sim::breed::world::stands(l).sub(here).flat_len() <= leash);
    let lessons = sim::targets::has_lesson(w, me) && !sim::targets::near_teacher(w, me);
    if !engaged && matches!(phase, FirstHunt::HarrowLaid | FirstHunt::HarrowNotched) && lessons {
        let big = if phase == FirstHunt::HarrowNotched {
            3.0
        } else {
            1.0
        };
        mark(b, board, 2.65, big, LESSON_RING);
    }
    match phase {
        FirstHunt::HarrowLaid => {
            let crest = w.harrow_saddle();
            if let Some(l) = live
                && (here.x <= crest.x || engaged)
                && l.act != 3
                && !l.brain.pursuit.chasing()
            {
                let at = sim::breed::world::stands(l);
                let range = at.sub(here).flat_len().to_f32_for_render();
                if range > 16.0 {
                    let shrink = ((range - 16.0) / 4.0).min(1.0);
                    mark(b, at, 4.5, 1.5 * shrink, HUNT_DIAMOND);
                }
            }
        }
        // The plate lies: its own light, low over it. Held, the way back is the
        // lit stakes ending in the banner over the hunters (`lit_way`).
        FirstHunt::HarrowWon => {
            if let Some((_, at)) = w.harrow_return_light(me) {
                mark(b, at, 1.35, 1.0, BACK_PLATE);
            }
        }
        _ => {}
    }
}

/// Everything marked, onto the veil.
pub(crate) fn draw(b: &mut Brush, world: &World) {
    let terrain = world.terrain();
    carried(b, world);
    lit_way(b, world);
    camp(b, world);

    // The blows coming, in the order the game lists them: the creatures', the
    // body that is not there, the pack's, the stone creatures'.
    for m in world.monsters.iter().flatten().filter(|m| m.alive()) {
        if let Some(t) = m.telegraph().filter(|t| !(t.live && m.hit_used)) {
            blow(b, &t, &terrain);
        }
    }
    if let Some(t) = world.apparition().and_then(|(m, _)| m.telegraph()) {
        blow(b, &t, &terrain);
    }
    if world.pack.is_some() {
        for i in 0..world.critters.len() {
            let Some(c) = world.critters.get(i).filter(|c| c.alive()) else {
                continue;
            };
            let t = sim::pack::telegraph(world.pack.as_ref(), &world.critters, i)
                .filter(|t| !(t.live && c.has(sim::critter::flag::HIT_USED)));
            if let Some(t) = t {
                blow(b, &t, &terrain);
            }
        }
    }
    if world.bred.on {
        spoor(b, world);
        for l in &world.bred.live {
            let cue =
                sim::breed::world::stone_cue(l, world.frame as i32, world.map_origin(), &terrain);
            // Only the first hunt's has a field and no core: `stone_marks` lets
            // a field go as the blow lands, and the game does not (`spoor.rs`).
            let first = l.kind as usize == sim::breed::homes::FIRST_HUNT;
            if let Some(c) = cue.as_ref().filter(|c| first && c.line.is_none()) {
                landing(b, l, c, world, &terrain);
                continue;
            }
            let skins = if first {
                [LANE, LANE_FILL, LANE_LIVE]
            } else {
                [COMING, FILL, LIVE]
            };
            for t in cue.iter().flat_map(view::wild::stone_marks).flatten() {
                blow_in(b, &t, &terrain, skins);
            }
        }
    }

    // A species' own signs.
    for s in world.signs().iter() {
        let skin = match s.says {
            Says::Coming => COMING,
            Says::Live => LIVE,
            Says::Clear => SAFE,
            Says::No => NO,
            Says::Stops => STOPS,
            Says::Faint => FAINT,
        };
        let half = s.width.mul(Fx::ratio(1, 2));
        match s.shape {
            Shape::Strip => {
                let at = V3::new(s.at.x, terrain.floor_below(s.at), s.at.z);
                b.strip(at, s.along, s.length, half, skin);
                if s.says == Says::Coming {
                    b.strip(at, s.along, s.length.mul(s.progress), half, FILL);
                }
            }
            Shape::Disc => b.floor_disc(on(&terrain, s.at), half, skin),
            Shape::Ring => b.floor_ring(on(&terrain, s.at), half, skin),
        }
    }

    // What lies on the floor or hangs over it.
    for h in terrain.floor.iter() {
        let skin = if h.decl.burns {
            FIRE
        } else if h.decl.blocks_sight {
            SMOKE
        } else {
            SLICK
        };
        let mid = h.a.add(h.b).scale(Fx::ratio(1, 2));
        let foot = V3::new(
            mid.x,
            mid.y
                .max(terrain.relief_at(sim::atlas::lower_land(mid.x, mid.z))),
            mid.z,
        );
        match h.decl.shape {
            sim::hazard::Shape::Disc if h.decl.blocks_sight || h.height > Fx::ONE => {
                b.column(foot, h.radius, Fx::ZERO, h.height, skin);
            }
            sim::hazard::Shape::Disc => b.floor_disc(foot, h.radius, skin),
            sim::hazard::Shape::Strand => b.rod(h.a, h.b, h.radius, skin),
        }
    }
    for m in world.marks().items.iter().flatten() {
        let skin = match m.look {
            MarkLook::Warning => COMING,
            MarkLook::Kindling | MarkLook::Flame | MarkLook::Embers => FIRE,
            MarkLook::Iron | MarkLook::Fin | MarkLook::Notch { .. } => STEEL,
            MarkLook::Sand => STONE,
            MarkLook::Heard | MarkLook::Feel => FAINT,
        };
        let at = on(&terrain, m.at);
        if m.height > Fx::ZERO {
            b.column(at, m.radius, Fx::ZERO, m.height, skin);
        } else {
            b.floor_disc(at, m.radius, skin);
            if m.look == MarkLook::Warning {
                b.floor_disc(at, m.radius.mul(m.progress), FILL);
            }
        }
    }

    // The ground a Blood mage holds.
    for p in world.ground.iter().filter(|p| p.live()) {
        b.floor_disc(p.at, p.radius(), HELD);
    }

    // The Reaver's second body.
    for (i, p) in world.players.iter().enumerate() {
        if let sim::class::Mechanic::Shadow(s) = p.mechanic
            && world.is_present(i)
        {
            b.column(
                s.pos,
                sim::tuning::body_radius(),
                Fx::ZERO,
                sim::tuning::body_height(),
                SHADOW,
            );
        }
    }

    // The wreck's pieces, each under its beam.
    for (_, at) in sim::wreck::ground(world) {
        b.column(
            at,
            Fx::ratio(3, 20),
            Fx::ZERO,
            Fx::from_int(BEAM),
            TAKE_BEAM,
        );
        b.ball(
            at.add(V3::new(Fx::ZERO, Fx::ratio(1, 5), Fx::ZERO)),
            Fx::ratio(3, 10),
            TAKE_BEAM,
        );
    }
}

/// How tall a beam stands over a piece, metres (`game::novice`).
const BEAM: i32 = 16;

fn on(terrain: &sim::arena::Terrain, at: V3) -> V3 {
    V3::new(at.x, terrain.floor_below(at), at.z)
}

/// **Where a heavy blow of the first hunt's animal lands**, as `game::spoor::draw`
/// has it: the fan its tail sweeps, with the small disc round the root, or the disc.
fn landing(
    b: &mut Brush,
    l: &sim::breed::world::Live,
    cue: &sim::breed::stone::Cue,
    world: &World,
    terrain: &sim::arena::Terrain,
) {
    let (now, origin, live) = (world.frame as i32, world.map_origin(), cue.live as usize);
    if let Some((pivot, reach, start, span, inner)) =
        sim::breed::world::blow_wedge(l, now, origin, terrain)
    {
        let at = on(terrain, pivot);
        b.floor_fan(at, reach, start, span, FAN[live]);
        b.floor_disc(at, inner, ("", FAN[live].1));
    } else if let Some((at, radius)) = cue.field {
        b.floor_disc(on(terrain, at), radius, DISC[live]);
    }
}

/// The floor under a blow: its footprint, what of it has filled, and the lane
/// of one that travels.
fn blow(b: &mut Brush, t: &Telegraph, terrain: &sim::arena::Terrain) {
    blow_in(b, t, terrain, [COMING, FILL, LIVE]);
}

/// [`blow`], its warning in these colours: the footprint, and what has filled.
fn blow_in(b: &mut Brush, t: &Telegraph, terrain: &sim::arena::Terrain, skins: [Skin; 3]) {
    let [coming, fill, live] = skins;
    let at = on(terrain, t.anchor);
    let along = V3::new(t.along.x, Fx::ZERO, t.along.z).normalized();
    let skin = if t.live { live } else { coming };
    let travels = t.sweep > Fx::ratio(1, 20);
    b.floor_disc(at, t.radius, skin);
    if travels {
        b.strip(at, along, t.sweep, t.radius, skin);
    }
    if !t.live {
        b.floor_disc(at, t.radius.mul(t.progress), fill);
        if travels {
            b.strip(at, along, t.sweep.mul(t.progress), t.radius, fill);
        }
    }
}
