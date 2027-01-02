//! A live, staged walk from the summit's captain to the first Harrowgate quarry,
//! as the Recruit, and the class the plate buys.
//!
//! The summit is deliberately staged at the captain's mark; this observer hears
//! him out and sends the real leaving word (`wreck::Camp::leave`), then drives
//! the resulting world with ordinary movement inputs and reports observations
//! from that world. The hunt itself is not fought here (`tell journey` does): the
//! last step is a second staged start, the Recruit on a camp hunter's mark with
//! the plate (`harrow::start::recruit_with_plate_start`), and its one X.

use std::fmt::Write;

use sim::arena::ArenaId;
use sim::breed::homes::{self, FIRST_HUNT};
use sim::class::Class;
use sim::input::{Input, Travel};
use sim::math::{V3, atan2_turns};
use sim::replay::Start;
use sim::salvage::{Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::camp;
use sim::wreck::Camp;

fn ask(w: &mut World, travel: Travel) {
    w.advance([Input::default().travelling(travel), Input::default()]);
}

fn idle(w: &mut World) {
    w.advance([Input::default(); 2]);
}

fn staged_summit() -> World {
    let mut w = Start {
        classes: [Class::Recruit; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world();
    ask(&mut w, Travel::NOVICE);
    w.players[0]
        .kit
        .take(Piece::Weapon(Weapon::Spear))
        .expect("staged spear");
    w.players[0].kit.take(Piece::Salve).expect("staged salve");
    let local = camp::at(camp::CAPTAIN.at).sub(w.map_origin());
    {
        let p = &mut w.players[0];
        p.pos = local.add(V3::new(sim::Fx::ZERO, sim::Fx::ZERO, sim::Fx::from_int(1)));
        p.vel = V3::ZERO;
    }
    for _ in 0..30 {
        idle(&mut w);
    }
    w
}

fn map_pos(w: &World) -> V3 {
    w.players[0].pos.add(w.map_origin())
}

fn dist(a: V3, b: V3) -> f32 {
    a.sub(b).flat_len().to_f32_for_render()
}

fn xyz(v: V3) -> String {
    format!(
        "({:.1}, {:.1}, {:.1})",
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render()
    )
}

/// Leave the summit as the Recruit, walk toward the live quarry until its
/// opening warning has actually begun, then hand a staged plate to a hunter.
pub fn run() -> Result<String, String> {
    let mut out = String::new();
    let mut w = staged_summit();
    writeln!(out, "Staged start: a Recruit with a spear and a salve, already before the relief captain on the Underfall summit; the climb and approach to camp are not part of this run.").unwrap();

    // Staged at the summit with an unformed companion already rescued.
    w.morphs[0] = sim::morph_seat::MorphSeat::unformed(0);
    // Hear him out. The game asks the same rule for its prompt.
    let mut talk = Camp::wake(&w);
    talk.word();
    let heard_from = w.frame;
    let mut lines = 0;
    while !talk.can_leave(&w) {
        if w.frame - heard_from > camp::DONE + camp::BREATH + 60 {
            return Err("the captain never let the Recruit go".into());
        }
        idle(&mut w);
        lines += u32::from(talk.hear(&w).is_some());
    }
    let prompt = talk.prompt(&w).ok_or("no prompt at the captain")?;
    writeln!(
        out,
        "Observed summit: {lines} lines heard in {:.1} s, then the prompt \"{prompt}\".",
        (w.frame - heard_from) as f32 / 60.0
    )
    .unwrap();
    let kit = w.players[0].kit;
    if !talk.leave(&w) {
        return Err("the leaving word was refused".into());
    }
    ask(&mut w, talk.word());
    idle(&mut w);
    if w.arena != ArenaId::YARD || !w.harrow_hunt_laid() {
        return Err("Harrowgate arrival did not lay the first quarry".into());
    }
    if w.players[0].class != Class::Recruit || w.players[0].kit != kit || !w.morphs[0].has {
        return Err(format!(
            "the Recruit did not come through: {:?}; kit {:?}, morph {}",
            w.players[0].class, w.players[0].kit, w.morphs[0].has
        ));
    }

    // The first crossing stands on the east rise, a 28 s walk through the
    // camp from the hunt road (`harrow::ROAD`); this staged route is the hunt
    // road's own, so it starts where a restart stands the Recruit up.
    ask(&mut w, Travel::RESTART);
    idle(&mut w);
    let mark = V3::new(
        sim::Fx::from_int(homes::HARROW_HUNT_MARK.0),
        sim::Fx::ZERO,
        sim::Fx::from_int(homes::HARROW_HUNT_MARK.1),
    );
    // The live sim's charge check is measured from the same 14 m north point
    // used by its quarry test; reaching it by controls keeps the route real.
    let approach = mark.add(V3::new(sim::Fx::ZERO, sim::Fx::ZERO, sim::Fx::from_int(14)));
    let start_gap = dist(map_pos(&w), approach);
    let awake_on_arrival = w.bred.slot_of(FIRST_HUNT).is_some();
    writeln!(out, "Observed arrival: Harrowgate yard, still a Recruit, spear, salve and morph kept; the 14 m quarry approach point is {start_gap:.1} m away, and the quarry is {} on arrival.", if awake_on_arrival { "awake" } else { "not awake yet" }).unwrap();
    let mut nearest: Option<(f32, V3, V3)> = None;
    let mut final_state: Option<(u8, i16, V3)> = None;
    let mut contact = false;
    let mut held_at_contact = false;
    let mut first_action = None;
    let mut warning_at = None;
    let (moves, n) = sim::breed::world::moves_of(FIRST_HUNT);
    let health_before = w.players[0].health;
    let max_frames = 2_400;
    for frame in 0..max_frames {
        let here = map_pos(&w);
        let delta = approach.sub(here);
        let gap = delta.flat_len().to_f32_for_render();
        let slot_before = w.bred.slot_of(FIRST_HUNT);
        let target = if held_at_contact {
            slot_before
                .map(|slot| w.bred.live[slot].pos().add(w.map_origin()))
                .unwrap_or(approach)
        } else {
            approach
        };
        let toward = target.sub(here);
        let yaw = atan2_turns(toward.z, toward.x).raw() as u16;
        held_at_contact |= gap <= 0.75;
        let bits = if held_at_contact { 0 } else { Input::W };
        w.advance([Input::looking_at(bits, yaw, 0), Input::default()]);

        let Some(slot) = w.bred.slot_of(FIRST_HUNT) else {
            continue;
        };
        let live = w.bred.live[slot];
        let player_at = map_pos(&w);
        let quarry_at = live.pos().add(w.map_origin());
        let gap = dist(player_at, quarry_at);
        final_state = Some((live.act, live.act_a, quarry_at));
        if nearest.is_none_or(|(best, ..)| gap < best) {
            nearest = Some((gap, player_at, quarry_at));
        }
        contact |= gap <= 18.0;
        if live.act == 3 {
            let kind = (live.index as usize)
                .lt(&n)
                .then(|| moves[live.index as usize].map(|m| m.kind))
                .flatten();
            if first_action.is_none() {
                first_action = Some((frame, gap, live.index, live.act_a, kind));
            }
            if kind == Some(sim::breed::build::MoveKind::Charge) && warning_at.is_none() {
                warning_at = Some((frame, gap, live.index, live.act_a));
            }
        }
        if warning_at.is_some() && frame > warning_at.unwrap().0 + 120 {
            break;
        }
        if gap < 2.5 && warning_at.is_some() {
            break;
        }
    }

    let Some((nearest_gap, nearest_player, nearest_quarry)) = nearest else {
        return Err("route reached the quarry mark area, but the first quarry never appeared in the live simulation".into());
    };
    let (last_act, last_phase, final_quarry) =
        final_state.expect("live state recorded with nearest gap");
    writeln!(out, "Live route observation: moved toward the quarry mark with W and a continuously updated look, then held at the 14 m approach point; closest live separation was {nearest_gap:.1} m.").unwrap();
    if let Some((frame, gap, index, phase, kind)) = first_action {
        writeln!(out, "First observed quarry action: slot {index} ({kind:?}) at frame {frame}, {gap:.1} m away, phase {phase}.").unwrap();
    }
    if !contact {
        return Err(format!(
            "route failed: never reached quarry contact range (18 m); closest live separation {nearest_gap:.1} m at player {}, quarry {}; final positions player {}, quarry {}, state act={last_act} act_a={last_phase}",
            xyz(nearest_player),
            xyz(nearest_quarry),
            xyz(map_pos(&w)),
            xyz(final_quarry)
        ));
    }
    let Some((frame, gap, move_index, phase)) = warning_at else {
        return Err(format!(
            "route reached quarry contact range but no opening Charge warning began in {max_frames} frames; closest live separation {nearest_gap:.1} m at player {}, quarry {}; first action {first_action:?}; final positions player {}, quarry {}, state act={last_act} act_a={last_phase}, health={}",
            xyz(nearest_player),
            xyz(nearest_quarry),
            xyz(map_pos(&w)),
            xyz(final_quarry),
            w.players[0].health
        ));
    };
    if move_index as usize >= n
        || moves[move_index as usize].map(|m| m.kind) != Some(sim::breed::build::MoveKind::Charge)
    {
        return Err(format!(
            "quarry entered move slot {move_index} at phase {phase}, but it was not the expected opening charge; kit moves: {:?}",
            moves[..n]
                .iter()
                .enumerate()
                .map(|(i, m)| (i, m.map(|m| m.kind)))
                .collect::<Vec<_>>()
        ));
    }
    if phase < 0 || phase as i32 > sim::tuning::first_charge_warning() + 5 {
        return Err(format!(
            "quarry charge warning was first observed at phase {phase}, outside its configured warning window ({} frames)",
            sim::tuning::first_charge_warning()
        ));
    }
    let lost = health_before - w.players[0].health;
    writeln!(out, "Verified quarry contact: within 18 m; the quarry entered its move state at frame {frame}, {gap:.1} m away (move slot {move_index}, warning phase {phase}). Player health change during the live approach: {}.", -lost).unwrap();
    let class = Class::ShadowReaver;
    let mut w = sim::harrow::start::recruit_with_plate_start(class).world();
    ask(&mut w, Travel::TAKE);
    if w.became(0) != Some(class)
        || w.bred.first_hunt != sim::breed::world::FirstHunt::HarrowNotched
        || !w.players[0].kit.is_graduated()
    {
        return Err(format!(
            "the plate did not buy the class: {:?}, {:?}",
            w.players[0].class, w.bred.first_hunt
        ));
    }
    writeln!(out, "Staged second start: the Recruit with the plate on the {}'s mark in camp. One X: I become the {}, and the notch is cut on the same frame.", class.name(), class.name()).unwrap();
    writeln!(out, "Result: the leaving, Harrowgate arrival as a Recruit, live route, quarry warning and class all completed.").unwrap();
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn staged_first_hour_reaches_the_live_quarry_warning() {
        let text = super::run().expect("the staged summit route should reach the warning");
        assert!(text.contains("Staged start:"));
        assert!(text.contains("Observed arrival: Harrowgate yard"));
        assert!(text.contains("still a Recruit"));
        assert!(text.contains(sim::underfall::camp::LEAVE));
        assert!(text.contains("Verified quarry contact:"));
        assert!(text.contains("I become the Shadow Reaver"));
    }
}
