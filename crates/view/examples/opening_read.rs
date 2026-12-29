//! Read a saved opening through the Recruit's sight cone.
//! cargo run --release -p view --example opening_read -- opening.replay [--recorded-look]
use sim::breed::quarry::{self, Doing, Tail};
use sim::cart::{FarEnd, IronState};
use sim::effects::EffectKind;
use sim::math::{wide_flat_dist, wide_flat_len};
use sim::replay::{Scene, Tape, Unfed};
use sim::scene::{NAMES, RECRUIT};
use sim::{Fx, V3, aim, stones};

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).ok_or("expected opening.replay")?;
    let tape = Tape::from_text(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    if !matches!(tape.start.scene, Some(Scene::Opening(_))) {
        return Err("expected a recording of the eight-seat opening".into());
    }
    let raw = std::env::args().any(|arg| arg == "--recorded-look");
    let mut seen = Vec::new();
    let mut audit = Vec::new();
    let mut last = 0;
    let mut in_sight = false;
    let mut rolling = false;
    let mut pinned = false;
    let mut seen_off = None;
    let mut vise_frames = 0;
    let mut framed = 0;
    let mut lines_tight = false;
    let mut boarded = false;
    let mut halfway = false;
    let mut stopped = false;
    let mut shot_by = [None; 2];
    let mut ride_hit = None;
    let mut elevated = false;
    let mut effects = [false; NAMES.len()];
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
        let insert = if raw {
            None
        } else {
            view::rehearsal::vise_shot(w)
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
        let visible = pieces.iter().any(|p| above(p) && view(p.at));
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
        if insert.is_some() != elevated {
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
        for (i, p) in w.players.iter().enumerate() {
            if p.health < before.players[i].health {
                let at = p.pos.add(V3::new(Fx::ZERO,Fx::ONE,Fx::ZERO));
                note(i == RECRUIT || view(at), format!("{} takes a hit and loses {} health.", NAMES[i], before.players[i].health - p.health));
            }
        }
        if old.doing() == Doing::Sweep && tail.doing() != Doing::Sweep {
            note(true,format!("As the sweep ends, your health is {}.",you.health));
        }
        if pieces.iter().any(above) {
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
            let what = match tail.doing() {
                Doing::Under => "The tail is underground.",
                Doing::Burst => "The buried tail begins its emergence warning.",
                Doing::Slam => "The tail winds up for a slam.",
                Doing::Sweep => "The tail draws back for a low sweep.",
                Doing::Held => "The tail is pinned down.",
                Doing::RollOn | Doing::RollBack => "The tail starts to roll.",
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
        if tail.doing() == Doing::Slam && tail.frame() == quarry::lands_at() {
            note(visible, "The tail slams down.".into());
        }
        if let Some(beat) = tail.beating() {
            if beat == 0 {
                note(visible, "The running tail rears up beside the cart.".into());
            } else if beat == quarry::lands_at() {
                note(visible, "The tail slams down alongside the cart.".into());
                ride_hit = Some((frame, you.health));
            }
        }
        if let Some((hit,health)) = ride_hit && frame >= hit + 30 {
            if health == you.health && w.cart.lashed & 1 != 0 {
                note(true, "You are still lashed to the mast, with no health lost in the last half-second.".into());
            }
            ride_hit = None;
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
            if n < effects.len() && !effects[n] {
                let at = w.players[n].pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
                note(
                    view(at) && view(e.pos),
                    format!(
                        "{} {action}, {:.0} m from you.",
                        NAMES[n],
                        wide_flat_dist(at, you.pos).to_f32_for_render()
                    ),
                );
                effects[n] = true;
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
        let moving = wide_flat_len(w.cart.vel) > Fx::from_int(3) && w.cart.lashed & 1 != 0;
        if moving && !rolling {
            note(true, "The cart jerks into motion under you.".into());
            rolling = true;
        }
        if rolling {
            dragged = dragged.add(wide_flat_dist(w.cart.pos, before.cart.pos));
            if !stopped && tail.doing() == Doing::Under && wide_flat_len(w.cart.vel) < Fx::ratio(1,2) {
                stopped = true;
                note(true,"The cart slows to a crawl. The tail is out of sight.".into());
            }
            if frame as usize == tape.len() {
                note(
                    true,
                    format!(
                        "You have ridden {:.0} m. The cart is moving at {:.0} m/s.",
                        dragged.to_f32_for_render(),
                        wide_flat_len(w.cart.vel).to_f32_for_render()
                    ),
                );
            }
        }
    })?;
    if tape.matched(&end) != Some(true) {
        return Err("replay end checksum mismatch".into());
    }
    println!(
        "RECRUIT VIEW • {:.1} seconds\n{}",
        end.frame as f32 / 60.0,
        seen.join("\n")
    );
    println!(
        "\nAUDIT • events outside the view estimate or known only to the simulation\n{}",
        audit.join("\n")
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
