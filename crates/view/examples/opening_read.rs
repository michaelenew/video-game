//! Read a saved opening through the Recruit's sight cone or an ambush through the first hunter’s.
//! cargo run --release -p view --example opening_read -- opening.replay [--recorded-look | --track bowl.track]
#[path = "opening_read/ambush.rs"]
mod ambush;
#[path = "opening_read/approach.rs"]
mod approach;

use sim::breed::quarry::{self, Doing, Tail};
use sim::cart::{FarEnd, IronState};
use sim::effects::EffectKind;
use sim::input::Travel;
use sim::math::{wide_flat_dist, wide_flat_len};
use sim::replay::{Scene, Tape, Unfed};
use sim::scene::{ELEMENTALIST, NAMES, RECRUIT};
use sim::state::Action;
use sim::{Fx, V3, aim, moves, stones};

/// Estimate the view from the same smoothed camera rows the game consumes.
fn camera(path: String, rows: usize) -> Result<Vec<(V3, V3)>, String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut track = Vec::new();
    for row in data.lines() {
        let mut parts = row.split_whitespace();
        let mut read = || {
            parts
                .next()
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite() && v.abs() < 32768.)
                .map(|v| Fx::from_raw((v * Fx::ONE.raw() as f32).round() as i32))
                .ok_or("invalid camera coordinate")
        };
        let eye = V3::new(read()?, read()?, read()?);
        let at = V3::new(read()?, read()?, read()?);
        if eye == at || parts.next().is_some() {
            return Err("invalid camera row".into());
        }
        track.push((eye, at));
    }
    if track.len() != rows {
        return Err("camera length does not match recording".into());
    }
    Ok(track)
}

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).ok_or("expected opening.replay")?;
    let tape = Tape::from_text(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    if !matches!(
        tape.start.scene,
        Some(Scene::Opening(_) | Scene::Approach | Scene::Ambush { .. })
    ) {
        return Err("expected an opening, approach or Underfall ambush recording".into());
    }
    let raw = std::env::args().any(|arg| arg == "--recorded-look");
    let track = if let Some(i) = std::env::args().position(|x| x == "--track") {
        if raw {
            return Err("use either the recorded look or the camera track".into());
        }
        Some(camera(
            std::env::args().nth(i + 1).ok_or("missing track")?,
            tape.len() + 1,
        )?)
    } else {
        None
    };
    if tape.start.scene == Some(Scene::Approach) {
        return approach::read(&tape, track.as_deref());
    }
    if matches!(tape.start.scene, Some(Scene::Ambush { .. })) {
        return ambush::read(&tape, track.as_deref());
    }
    let mut seen = Vec::new();
    let mut audit = Vec::new();
    let mut last = 0;
    let mut in_sight = false;
    let mut rolling = false;
    let mut roll_start = None;
    let mut pinned = false;
    let mut attempts = 0;
    let mut contacts = 0;
    let mut starts_by = [0; NAMES.len()];
    let mut swings_by = [0; NAMES.len()];
    let mut before_vise = None;
    let mut loss_events = 0;
    let mut tail_loss = 0;
    let mut threats = 0;
    let mut moved = 0u8;
    let mut hit_during = 0u8;
    let mut countered = false;
    let mut witnessed_contact = false;
    let mut first_pin = None;
    let mut seen_off = None;
    let mut vise_frames = 0;
    let mut framed = 0;
    let mut lines_tight = false;
    let mut boarded = false;
    let mut halfway = false;
    let mut stopped = false;
    let mut shot_by = [None; 2];
    let mut flung = false;
    let mut left_deck = false;
    let mut elevated = false;
    let mut last_tree = 0;
    let mut loaded = None;
    let mut last_line = false;
    let mut saw_line = false;
    let mut diving = false;
    let mut over_edge = false;
    let mut slid_free = false;
    let mut buried = 0;
    let mut first_buried = None;
    let (mut offered, mut sighted, mut together) = (0, 0, 0);
    let mut visible_tip = false;
    let mut approached = false;
    let mut hidden = 0;
    let mut exposed = 0;
    let mut lost = 0;
    let mut stretch = 0;
    let mut dragged = Fx::ZERO;
    let end = tape.play(&mut Unfed, |before, inputs, w| {
        let frame = w.frame;
        let t = frame as f32 / 60.0;
        let terrain = w.terrain();
        let field = stones::gather(&w.players);
        let scene = w.scene(&field, &terrain);
        let look = if raw {
            inputs[RECRUIT]
        } else {
            view::rehearsal::recruit_look(before, inputs[RECRUIT])
        };
        let angle = Fx::ratio(29, 360);
        let shoulder = aim::in_view_all(RECRUIT, look, angle, &scene);
        let insert = if let Some(track)=&track { Some(track[frame as usize]) } else if raw {
            None
        } else {
            view::rehearsal::cart_shot(w)
        };
        let view = |at| match insert {
            Some((eye, centre)) => aim::in_view_of(
                eye,
                sim::math::wide_normalized(centre.sub(eye)),
                at,
                angle,
                &scene,
            ),
            None => shoulder(at),
        };
        let you = &w.players[RECRUIT];
        let live = &w.bred.live[0];
        let tail = Tail::of(live);
        let old = Tail::of(&before.bred.live[0]);
        let pieces = quarry::pieces(live);
        let above = |p: &quarry::Piece| p.at.y > live.pos().y;
        let tip = pieces[quarry::PLATES - 1];
        let end = tip.at.add(tip.along.scale(tip.long));
        let showing = tail.doing() == Doing::Lure
            || (tail.doing() == Doing::Burst && tail.frame() < sim::tuning::quarry_warns());
        let presented = showing && end.y > terrain.relief_at(V3::new(end.x, live.pos().y, end.z));
        let visible = !showing && pieces.iter().any(|p| above(p) && view(p.at));
        let mut note = |yes: bool, line: String| {
            let line = format!("{t:05.2}s  {line}");
            if yes {
                if frame - last >= 4 * 60 {
                    seen.push(format!(
                        "        {:.1}s without a new observed event.",
                        (frame - last) as f32 / 60.0
                    ));
                }
                seen.push(line);
                last = frame;
            } else {
                audit.push(line);
            }
        };
        if track.is_none() && insert.is_some() != elevated {
            elevated = insert.is_some();
            note(
                true,
                if elevated {
                    "The view lifts above your cart.".into()
                } else {
                    "Back at your shoulder.".into()
                },
            );
        }
        if frame == 1 {
            note(
                true,
                format!(
                    "Your hands are empty. The cart is {:.0} m away.",
                    wide_flat_dist(you.pos, w.cart.pos).to_f32_for_render()
                ),
            );
        }
        let distance = wide_flat_dist(you.pos, w.cart.pos);
        if !halfway && distance < Fx::from_int(14) {
            halfway = true;
            note(true, "You close to within 14 m of the cart.".into());
        }
        if !boarded && w.cart.under_foot(you) && you.grounded {
            boarded = true;
            note(true, "Your feet land on the cart deck.".into());
        }
        let prior = &before.bred.live[0];
        let exchange = first_pin.is_none() && tail.doing() != Doing::Held;
        if tail.doing() == Doing::Held {
            first_pin.get_or_insert(t);
        }
        let is_attack = |action| matches!(
            action, Doing::Sweep | Doing::Slam | Doing::RollBack | Doing::RollOn
        );
        if exchange && inputs[ELEMENTALIST].travel == Travel::ABILITY {
            before_vise.get_or_insert((t, loss_events, tail_loss));
        }
        if exchange && live.health < prior.health {
            loss_events += 1;
            let loss = i32::from(prior.health) - i32::from(live.health);
            tail_loss += loss;
            // Damage is a world fact. Simultaneous attacks cannot each claim it.
            note(false, format!("Tail health {} → {} (−{loss}).", prior.health, live.health));
        }
        for (i, p) in w.players.iter().enumerate() {
            let prev = &before.players[i];
            let at = p.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
            let here = (track.is_none() && i == RECRUIT) || view(at);
            let bit = 1 << i;
            let name = NAMES[i];
            let hit = live.struck & !prior.struck & bit != 0;
            if hit && p.parried > prev.parried && tail.repelled_at()==Some(tail.frame()) {
                let near=pieces.iter().min_by_key(|q|sim::math::wide_len(q.at.sub(at)));
                let read=here&&near.is_some_and(|q|view(q.at));
                note(read,format!("Clash. {name} meets the low sweep with a heavy blow. The tail stops against the weapon."));
                note(false,format!("Clash witness {name} HP {} → {}, attack {:?}, through tick {} of the sweep.",prev.health,p.health,p.action,tail.frame()));
            }
            if hit {
                hit_during |= bit;
            }
            if p.health < prev.health {
                let loss = prev.health - p.health;
                if hit && visible {
                    note(here, format!("The tail hits {name}, who loses {loss} health."));
                } else {
                    note(here, format!("{name} loses {loss} health."));
                }
            }
            if !exchange {
                continue;
            }
            // Observe executed actions. A jump during a wind-up may also be
            // a jump onto the cart. It does not prove a hit would have landed.
            if is_attack(old.doing()) {
                if prev.grounded && !p.grounded && p.vel.y > Fx::ZERO && p.jump_hold > 0 {
                    moved |= bit;
                    note(here, if i == RECRUIT { "You jump.".into() } else { format!("{name} jumps.") });
                }
                if matches!(p.action, Action::Dodge { .. }) && !matches!(prev.action, Action::Dodge { .. }) {
                    moved |= bit;
                    note(here, if i == RECRUIT { "You dodge.".into() } else { format!("{name} dodges.") });
                }
            }
            if inputs[i].has(sim::Input::MECHANIC)
                && matches!(prev.mechanic, sim::Mechanic::Forms { rush: 0, .. })
                && matches!(p.mechanic, sim::Mechanic::Forms { rush, .. } if rush > 0)
            {
                note(here, format!("{name} uses Rush."));
            }
            if p.class.uses_the_grid()
                && let Some(kind) = p.action.attack_kind()
                && prev.action.attack_kind().and_then(moves::champion::full_charge) == Some(kind)
            {
                let movement = moves::get(p.class, kind).name;
                note(here, format!("{name} turns the held strike into {movement}."));
            } else if let Some(kind) = p.action.attack_kind()
                && prev.action.attack_kind() != Some(kind)
                && moves::ability(p.class) != Some(kind)
            {
                attempts += 1;
                starts_by[i] += 1;
                let movement = moves::get(p.class, kind).name;
                let nearest = pieces.iter()
                    .filter(|q| above(q))
                    .min_by_key(|q| sim::math::wide_len(q.at.sub(at)));
                let range = nearest.filter(|q| view(q.at)).map_or(String::new(), |q| {
                    let gap = sim::math::wide_len(q.at.sub(at)).to_f32_for_render();
                    format!(", {gap:.1} m from the nearest exposed plate centre")
                });
                if matches!(p.action, Action::Channel { .. }) || (p.class.uses_the_grid() && moves::champion::full_charge(kind).is_some() && old.doing() == Doing::Sweep) {
                    note(here, format!("{name} winds up {movement}."));
                } else {
                    note(here, format!("{name} starts {movement}{range}."));
                }
            }
            let swing = live.swung & !prior.swung & bit != 0;
            let effect = live.seared & !prior.seared & bit != 0;
            if swing || effect {
                witnessed_contact |= here && visible;
            }
            if swing {
                contacts += 1;
                swings_by[i] += 1;
                note(here && visible, format!("{name}’s swing connects with the tail."));
            }
            if effect {
                note(here && visible, format!("{name}’s effect reaches the tail."));
            }
        }
        if let Some(t)=tail.repelled_at()
            && tail.frame()==t+i32::from(sim::tuning::clash_freeze())+1 {
            note(visible,"The tail pulls back from the stopped sweep.".into());
        }
        if old.doing() != tail.doing() && is_attack(old.doing()) && moved != 0 {
            let report = |mask: u8| {
                if mask == 0 {
                    return "none".to_string();
                }
                NAMES.iter().enumerate()
                    .filter_map(|(i, name)| (mask & (1 << i) != 0).then_some(*name))
                    .collect::<Vec<_>>().join(", ")
            };
            note(false, format!("{:?} ends. Jumped or dodged with no tail contact recorded [{}]. Moved but took contact [{}].",
                old.doing(), report(moved & !hit_during), report(moved & hit_during)));
        }
        if old.doing() != tail.doing() {
            moved = 0;
            hit_during = 0;
        }
        if old.doing() == Doing::Sweep && tail.doing() != Doing::Sweep {
            note(true,format!("As the sweep ends, your health is {}.",you.health));
        }
        // The lure can clear the surface while its plate centre is buried.
        // Judge the endpoint. Do not identify the predator before it emerges.
        let seen_tip = presented && view(end);
        if presented && tail.doing() == Doing::Lure {
            offered += 1;
            sighted += u32::from(seen_tip);
            let (i, hunter) = w.players.iter().enumerate().min_by_key(|(_, p)| {
                wide_flat_dist(p.pos, end)
            }).unwrap();
            let gap = wide_flat_dist(hunter.pos, end).to_f32_for_render();
            let both = seen_tip && view(hunter.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)));
            together += u32::from(both);
            if both && !approached && gap < 6. {
                approached = true;
                note(true, format!("{} is {gap:.1} m from the small shape.", NAMES[i]));
            }
        }
        if seen_tip && !visible_tip {
            note(true, "A small plated shape shows above the turf.".into());
        } else if !seen_tip && visible_tip {
            note(true, if !presented && view(end.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO))) {
                "The small shape slips below the surface.".into()
            } else {
                "The small shape is out of view.".into()
            });
        }
        visible_tip = seen_tip;
        if !showing && pieces.iter().any(above) {
            exposed += 1;
            if !visible {
                hidden += 1;
                stretch += 1;
                lost = lost.max(stretch);
            } else {
                stretch = 0;
            }
        } else {
            stretch = 0;
        }
        if visible != in_sight {
            let distance = wide_flat_dist(you.pos, live.pos()).to_f32_for_render();
            note(
                true,
                if visible {
                    format!("A plated tail comes into view. Its base is {distance:.0} m away.")
                } else {
                    "The tail slips out of view.".into()
                },
            );
            in_sight = visible;
        }
        if old.doing() != tail.doing() {
            if exchange && is_attack(tail.doing()) {
                threats += 1;
                if witnessed_contact && !countered {
                    countered = true;
                    note(false, "First new tail attack after a visible contact. Sequence alone cannot establish the trigger.".into());
                }
            }
            let what = match tail.doing() {
                Doing::Under => "The tail is underground.",
                Doing::Lure => "Only the tip stirs above the soil.",
                Doing::Burst => "The buried tail begins its emergence warning.",
                Doing::Slam => "The tail winds up for a slam.",
                Doing::Sweep => "The tail draws back for a low sweep.",
                Doing::Held => "The tail is pinned down.",
                Doing::RollOn | Doing::RollBack => "The tail winds up to roll.",
                Doing::Dive | Doing::Sinks => "The tail starts sinking.",
                Doing::Run => "The tail pulls away.",
                Doing::Dead => "The tail goes still.",
                Doing::Loom => "The tail rises.",
            };
            note(
                visible && !matches!(tail.doing(), Doing::Burst | Doing::Under),
                what.into(),
            );
        }
        let reaver = &w.players[sim::scene::REAVER];
        let reaver_visible = view(reaver.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)));
        if old.doing() != tail.doing() && tail.doing().rolls().is_some() {
            roll_start = (visible && reaver_visible).then_some(reaver.pos);
        }
        if matches!(tail.doing(), Doing::RollOn | Doing::RollBack)
            && tail.frame() == sim::tuning::quarry_roll_warns()
        {
            note(visible, "The tail rolls sideways across the ground.".into());
            if let Some(start) = roll_start.take() {
                let moved = wide_flat_dist(start, reaver.pos).to_f32_for_render();
                if moved > 1. {
                    note(visible && reaver_visible, format!("The Reaver is {moved:.1} m from where she stood at the warning."));
                }
            }
            note(false, format!("Roll direction in the simulation: {:?}.", tail.doing()));
        }
        if tail.doing() == Doing::Slam && tail.frame() == quarry::lands_at() {
            note(visible, "The tail slams down.".into());
        }
        if let Some(beat) = tail.beating() {
            if beat == 0 {
                note(visible, "The running tail rears up.".into());
            } else if beat == quarry::lands_at() {
                // The moving slam hits with the outer half (quarry::out).
                // Measure horizontally, from the cart centre to the nearest
                // striking section. The tip is where the shock follows.
                let near = pieces[quarry::PLATES / 2..].iter()
                    .min_by_key(|q| wide_flat_dist(q.at, w.cart.pos)).unwrap();
                let gap = wide_flat_dist(near.at, w.cart.pos).to_f32_for_render();
                let ahead = w.cart.local(near.at).x.to_f32_for_render();
                let tip = &pieces[quarry::PLATES-1];
                let tip_gap = wide_flat_dist(tip.at, w.cart.pos).to_f32_for_render();
                note(false,format!("Slam from cart centre, nearest striking section {gap:.1} m horizontally ({ahead:.1} m forward), tip {tip_gap:.1} m."));
                if w.cart.under_foot(you) && view(near.at) {
                    let where_at = if ahead >= gap * 0.7 { "ahead of" } else { "from" };
                    note(true,format!("The tail slams down about {gap:.0} m {where_at} the cart."));
                } else {
                    note(visible,"The tail slams down.".into());
                }
            }
        }
        for e in w.effects.iter().flatten() {
            let n = e.owner as usize;
            if e.kind == EffectKind::Vise && !pinned {
                let caster = w.players[n].pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
                vise_frames += 1;
                if view(caster) && view(e.pos) && view(pieces[sim::scene::GRIPPED].at) {
                    framed += 1;
                }
                if e.age == e.vise_run() {
                    note(view(e.home), "Stone rises at the end of the ridge.".into());
                }
                pinned = tail.doing() == Doing::Held;
            }
            if e.kind == EffectKind::Lever
                && let aim::LeverHold::Plate(i) = aim::LeverHold::from_code(e.banked)
                && let Some(p) = pieces.get(i)
                && e.age == sim::effects::LeverPhase::wrenches()
                && old.plate(i) == quarry::Plate::Cracked
                && (tail.open(i) > old.open(i) || tail.plate(i) == quarry::Plate::Off)
            {
                let at = w.players[n].pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
                note(above(p) && view(p.at) && view(at), format!("{} wrenches the cracked plate up.", NAMES[n]));
            }
            if e.kind == EffectKind::Thorns && !e.thorns_broken()
                && e.age == e.thorns_burst()
                && let Some(mark) = e.thorn_mark()
                && mark.body == sim::thorns::Body::Tail
            {
                let where_at = if old.plate(mark.part) == quarry::Plate::Off {
                    "the exposed tail"
                } else {
                    "the tail"
                };
                note(view(e.pos), format!("Thorns burst from {where_at}."));
            }
            let action = match e.kind {
                EffectKind::Vise => "raises the Vise",
                EffectKind::Bear => "calls up the Bear",
                EffectKind::Lever => "uses the Lever",
                EffectKind::Thorns => "raises Thorns",
                EffectKind::TwinLance => "casts the Twin lance",
                _ => continue,
            };
            if n < NAMES.len() && !before.effects.iter().flatten().any(|old| old.owner == e.owner && old.kind == e.kind) {
                let at = w.players[n].pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
                note(
                    view(at) && view(e.pos),
                    format!(
                        "{} {action}, {:.0} m from you.",
                        NAMES[n],
                        wide_flat_dist(at, you.pos).to_f32_for_render()
                    ),
                );
            }
        }
        for (i, p) in pieces.iter().enumerate() {
            if tail.plate(i) != old.plate(i) {
                let what = match tail.plate(i) {
                    quarry::Plate::Cracked => "A plate cracks.",
                    quarry::Plate::Off => {
                        let another = seen_off.is_some_and(|previous| previous != i);
                        if above(p) && view(p.at) {
                            seen_off = Some(i);
                        }
                        if another { "A different plate tears free." } else { "A plate tears free." }
                    }
                    quarry::Plate::Whole => continue,
                };
                note(above(p) && view(p.at), what.into());
            }
        }
        for (k, iron) in w.cart.irons.iter().enumerate() {
            if iron.state == IronState::Cut && before.cart.irons[k].state != IronState::Cut {
                // The Bear meets the pivot before the cart moves. Sight the
                // top of the engine after the step, clear of its own solid.
                if w.cart.sheared & (1 << k) != 0 {
                    let seen = w.effects.iter().flatten().any(|e| {
                        e.kind == EffectKind::Bear && e.bear_strikes() && view(e.pos) && view(e.home)
                    });
                    let top = w.cart.engine_high().add(Fx::ratio(1, 20));
                    let engine = w.cart.at(sim::cart_shape::ENGINES[k].add(V3::new(Fx::ZERO, top, Fx::ZERO)));
                    note(view(engine) && seen,
                        format!("The Bear shears harpoon line {} at the engine.", k+1));
                } else {
                    let top = sim::cart_shape::DRUM_HIGH.add(Fx::ratio(1, 20));
                    let drum = w.cart.at(sim::cart_shape::DRUMS[k].add(V3::new(Fx::ZERO, top, Fx::ZERO)));
                    note(view(drum),format!("Harpoon line {} parts at the cart.", k+1));
                }
            }
            if iron.state == IronState::Flying && before.cart.irons[k].state != IronState::Flying {
                let n = iron.slot as usize;
                let at = w.players[n].pos.add(V3::new(Fx::ZERO,Fx::ONE,Fx::ZERO));
                shot_by[k] = view(at).then_some(NAMES[n]);
                note(view(at),format!("{} fires harpoon {} from the cart.", NAMES[n], k+1));
            }
            let fast = |i: &sim::cart::Iron| {
                i.far == FarEnd::Bred && matches!(i.state, IronState::Fast | IronState::Taut)
            };
            if fast(iron) && !fast(&before.cart.irons[k]) {
                note(
                    view(iron.at),
                    match shot_by[k] {
                        Some(name) => format!("{name}’s harpoon catches in the tail."),
                        None => format!("Harpoon {} on a line from the cart catches in the tail.", k+1),
                    },
                );
            }
        }
        if w.cart.lashed & 1 != 0 && before.cart.lashed & 1 == 0 {
            note(true, "You lash yourself to the mast.".into());
        }
        if w.cart.lashed == u8::MAX && before.cart.lashed != u8::MAX {
            note(false, "All eight seats are lashed.".into());
        }
        if !lines_tight && w.cart.irons.iter().any(|i| i.state == IronState::Taut) {
            lines_tight = true;
            note(
                w.cart
                    .irons
                    .iter()
                    .any(|i| i.state == IronState::Taut && view(i.at)),
                "A harpoon line pulls tight.".into(),
            );
        }
        let was = &before.players[RECRUIT];
        let strapped = w.cart.lashed & 1 != 0;
        if before.roof_intact() && let Some(impact) = w.heave.impact() {
            note(view(impact),format!("The ground opens under the striking tail, {:.0} m from the cart.",
                wide_flat_dist(impact,w.cart.pos).to_f32_for_render()));
        }
        if w.heave.line == sim::heave::BODY_LINE {
            // Track the first clearly tipping crown in each stand. Trunk
            // heights are relative to the still ground beneath the foot.
            if frame - last_tree >= 90 {
                for k in 0..w.heave.trees() {
                    let Some(tree) = w.heave.tree(k, frame) else { continue };
                    if tree.age != tree.falls_in / 2 {
                        continue;
                    }
                    let mut foot = tree.foot.sub(w.map_origin());
                    foot.y = Fx::from_int(500);
                    let mut tip = tree.tip.sub(w.map_origin());
                    tip.y = tip.y.add(terrain.still_at(foot));
                    let timing = if w.roof_intact() { "The ground ahead of the tow still holds." }
                                 else { "The roof has already broken." };
                    note(view(tip), format!("A {:.0} m tree tips over on the rising bank. {timing}",tree.high.to_f32_for_render()));
                    last_tree = frame;
                    break;
                }
            }
            // Sample one point out towards the far bank. Report actual
            // support, independently of the renderer and its loose turf.
            if let Some(hit) = w.heave.impact() {
                if before.roof_intact() {
                    let check = V3::new(Fx::ZERO,hit.y,Fx::from_int(55)).sub(w.map_origin());
                    if terrain.on_upper(check) {
                        note(view(check),"The opposite shelf still stands.".into());
                        loaded = Some((check,frame));
                    }
                }
                if let Some((at, since)) = loaded && !terrain.on_upper(at) {
                    note(view(at),format!("The opposite shelf gives way {:.2} s after the blow.", (frame-since) as f32 / 60.));
                    loaded = None;
                }
            }
            // Follow the surviving iron after the tail has gone below
            // the visible surface. The pivot is inside the engine's
            // collision box. Test a real section beyond the muzzle
            // along the same supported run the renderer uses.
            if w.heave.breach().is_some() {
                for (k,iron) in w.cart.irons.iter().enumerate() {
                    if iron.state != IronState::Taut ||
                        matches!(w.cart.irons[1-k].state,IronState::Fast|IronState::Taut) {
                        continue;
                    }
                    let drum = w.cart.at(sim::cart_shape::PIVOTS[k]);
                    let edge = sim::irons::tow_lip(w,k,&terrain).unwrap_or(iron.at);
                    let along = sim::math::wide_normalized(edge.sub(drum));
                    let mouth = drum.add(along.scale(sim::cart_shape::MUZZLE));
                    let taut = view(sim::math::lerp3(mouth,edge,Fx::ratio(1,4)))
                        && view(sim::math::lerp3(mouth,edge,Fx::ratio(3,4)));
                    if !last_line {
                        note(taut,format!("Line {} still pulls on the cart.",k+1));
                        last_line = true;
                        saw_line = taut;
                    }
                    if taut && !saw_line {
                        note(true,format!("The surviving line comes into view, taut at drum {}.",k+1));
                        saw_line = true;
                    }
                    let limit = sim::tuning::cart_line_end();
                    if iron.paid >= limit && before.cart.irons[k].paid < limit {
                        note(taut,format!("The last line runs out at {:.0} m.",limit.to_f32_for_render()));
                    }
                    if !diving && drum.y.sub(iron.at.y) > wide_flat_dist(drum,iron.at) {
                        note(taut,"The iron has sunk farther than the cart is from it across the ground.".into());
                        diving = true;
                    }
                }
                let prow = w.cart.at(sim::cart_shape::NOSE);
                if !over_edge && sim::irons::open_span(&terrain,prow.x,prow.z) {
                    note(view(prow),"The prow hangs out over the opening.".into());
                    over_edge = true;
                }
            }
            // The atlas cut includes the standing rim. A camera can
            // still frame a rider whose body has gone through that rock.
            if w.heave.breach().is_some() && w.cart.there {
                if !slid_free && w.cart.vel.y < Fx::ZERO {
                    // The deck centre is inside its own solid. Follow
                    // the rear skid that actually lost its support.
                    use sim::cart_shape::{SKID_HALF, SKID_SIDE};
                    let seen = [SKID_SIDE, SKID_SIDE.neg()].into_iter().any(|z| {
                        let end = V3::new(SKID_HALF.neg(),Fx::ratio(2,5),z);
                        let was = before.cart.at(end);
                        !sim::irons::open_span(&terrain,was.x,was.z)
                            && view(w.cart.at(end))
                    });
                    note(seen, "The last runner leaves the bank.".into());
                    slid_free = true;
                }
                let overlaps = w.players.iter().enumerate().any(|(seat,p)| {
                    w.cart.lashed & (1<<seat) != 0
                        && p.pos.y < Fx::ratio(sim::underfall::bowl::DATUM,100)
                        && !sim::irons::open_span(&terrain,p.pos.x,p.pos.z)
                });
                if overlaps {
                    first_buried.get_or_insert(frame);
                    buried += 1;
                }
            }
            // Sample the actual uplift along the path. The test can
            // establish a visible crest, not the colour of its mesh.
            for metres in [80, 160, 240, 320, 400, 480] {
                let at = Fx::from_int(metres);
                let past = at.add(Fx::from_int(25));
                if before.heave.head() < past && w.heave.head() >= past {
                    let mut p = sim::heave::along(w.heave.line, at).0;
                    let lift = w.heave.lift(w.frame, p.x, p.z);
                    p.y = Fx::from_int(500);
                    p.y = terrain.relief_at(p).add(Fx::ONE);
                    if lift > Fx::ONE {
                        let rise = lift.to_f32_for_render();
                        note(view(p), format!("A ridge rises {rise:.1} m above the ground, {metres} m along the animal’s back."));
                    }
                }
            }
            for level in [185, 175, 160] {
                let y = Fx::from_int(level);
                if was.pos.y >= y && you.pos.y < y {
                    note(strapped,match level {
                        185 => "The deck drops under you.".into(),
                        175 => "Still lashed to the mast, you keep falling.".into(),
                        _ => "You drop below the roof of the pit.".into(),
                    });
                    note(false,format!("Recruit below {level} m, cart height {:.1} m.", w.cart.pos.y.to_f32_for_render()));
                }
            }
        }
        if before.cart.under_foot(was) && was.grounded && w.cart.irons.iter()
            .zip(before.cart.irons).any(|(now,old)| now.state == IronState::Taut && old.state != IronState::Taut)
        {
            let at = before.cart.local(was.pos);
            let jump = wide_flat_len(w.cart.deck_velocity(at).sub(before.cart.deck_velocity(at)));
            let limit = sim::tuning::cart_throw_jerk();
            note(false,format!("Deck velocity change at your feet {:.3} m/s, throw threshold {:.3} m/s.",
                jump.to_f32_for_render(), limit.to_f32_for_render()));
            if jump > limit && !strapped && !you.grounded && you.vel.y > Fx::ZERO {
                flung = true;
                note(true,"The deck kicks you into the air.".into());
            } else if strapped && jump > Fx::ONE {
                note(true,"The deck jolts underfoot. You stay lashed to the mast.".into());
            }
        }
        if flung && !left_deck && !w.cart.under_foot(you) {
            left_deck = true;
            note(true,"You clear the edge of the deck.".into());
        }
        if flung && you.grounded {
            flung = false;
            if w.cart.under_foot(you) {
                note(true,"You land back on the deck.".into());
            } else {
                note(true,"You hit the ground off the cart.".into());
                note(false,format!("Cart centre {:.1} m away at landing. Health {}.",distance.to_f32_for_render(),you.health));
            }
        }
        if left_deck && frame as usize == tape.len() {
            note(view(w.cart.pos),format!("The cart is now {:.0} m away.",distance.to_f32_for_render()));
        }
        let moving = wide_flat_len(w.cart.vel) > Fx::from_int(3) && w.cart.lashed & 1 != 0;
        if moving && !rolling {
            note(true, "The cart jerks into motion under you.".into());
            rolling = true;
        }
        if rolling {
            dragged = dragged.add(wide_flat_dist(w.cart.pos, before.cart.pos));
            if !slid_free && !stopped && tail.doing() == Doing::Under && wide_flat_len(w.cart.vel) < Fx::ratio(1,2) {
                stopped = true;
                note(true,"The cart slows to a crawl. The tail is out of sight.".into());
            }
            if frame as usize == tape.len() {
                let drop = (before.cart.pos.y.to_f32_for_render() - w.cart.pos.y.to_f32_for_render()) * 60.;
                let distance = dragged.to_f32_for_render();
                if drop > 1. && w.cart.lashed & 1 != 0 {
                    note(true, format!("You have ridden {distance:.0} m across the bowl. The deck is dropping at {drop:.0} m/s."));
                } else {
                    note(true, format!("You have ridden {distance:.0} m. The cart is moving at {:.0} m/s.", wide_flat_len(w.cart.vel).to_f32_for_render()));
                }
            }
        }
    })?;
    if let Some(start) = first_buried {
        return Err(format!(
            "A lashed rider entered solid roof at {start}, {buried} affected frames"
        ));
    }
    if tape.matched(&end) != Some(true) {
        return Err("replay end checksum mismatch".into());
    }
    println!(
        "{} • {:.1} seconds\n{}",
        if track.is_some() {
            "DIRECTED VIEW"
        } else {
            "RECRUIT VIEW"
        },
        end.frame as f32 / 60.0,
        seen.join("\n")
    );
    println!(
        "\nAUDIT • events outside the view estimate or known only to the simulation\n{}",
        audit.join("\n")
    );
    for (i, name) in NAMES.iter().enumerate() {
        if starts_by[i] != 0 || swings_by[i] != 0 {
            println!(
                "{name} before pin: {} ordinary starts, {} swing contacts.",
                starts_by[i], swings_by[i]
            );
        }
    }
    if offered > 0 {
        println!(
            "Visible bait endpoint in {sighted}/{offered} offered ticks, nearest hunter framed with it in {together}."
        );
    }
    if let Some((t, count, damage)) = before_vise {
        println!("Before the Vise input at {t:.2}s: {count} tail health drops totalling {damage}.");
    }
    let boundary = first_pin.map_or("through the recording".to_string(), |at| {
        format!("before the first pin at {at:.2}s")
    });
    println!(
        "Exchange {boundary}: {threats} tail attack starts, {attempts} ordinary move starts, {contacts} new swing contacts, {tail_loss} tail health lost. Contacts count new swing flags, not damage or all projectile hits. Jumps and dodges do not establish evasion."
    );
    println!(
        "Vise onset through pin, caster, origin and target plate together in {framed} of {vise_frames} frames."
    );
    println!(
        "\n{} of {} exposed frames outside the cone. Longest loss {:.1}s.\nReplay matched. Sight uses a 29° half-angle and terrain checks, not rendered pixels. Ability attribution requires both caster and effect origin in view at onset. Audio and body occlusion are not assessed.",
        hidden,
        exposed,
        lost as f32 / 60.0
    );
    Ok(())
}
