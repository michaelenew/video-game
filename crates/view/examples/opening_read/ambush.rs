//! A free hunt has no designated Recruit, crew marks or scripted look.
//! Separate the player's estimated sight from what only the replay knows.
use sim::breed::quarry::{self, Doing, Tail};
use sim::math::{wide_flat_dist, wide_normalized};
use sim::replay::{Tape, Unfed};
use sim::state::Action;
use sim::{Fx, V3, aim, stones, tuning};

fn metres(a: V3, b: V3) -> f32 {
    wide_flat_dist(a, b).to_f32_for_render()
}

fn location(p: V3) -> String {
    format!(
        "x {:.1}, z {:.1}",
        p.x.to_f32_for_render(),
        p.z.to_f32_for_render()
    )
}

pub(super) fn read(tape: &Tape, track: Option<&[(V3, V3)]>) -> Result<(), String> {
    let mut observations = Vec::new();
    let mut audit = Vec::new();
    let mut approach = 0.;
    let mut bait_seen = 0;
    let mut exposed = 0;
    let mut sight = false;
    let mut committed = None;
    let watch = |before: &sim::World,
                 inputs: [sim::Input; sim::state::MAX_PLAYERS],
                 w: &sim::World| {
        let tick = w.frame - tape.first_frame;
        let label = format!("{:05.2}s  {tick:>4}  ", tick as f32 / sim::TICK_HZ as f32);
        let mut note = |line: String| observations.push(format!("{label}{line}"));
        let mut record = |line: String| audit.push(format!("{label}{line}"));
        let (you, was) = (&w.players[0], &before.players[0]);
        let (live, prior) = (&w.bred.live[0], &before.bred.live[0]);
        let tail = Tail::of(live);
        let doing = tail.doing();
        let old = Tail::of(prior).doing();
        let (root, feet) = (live.pos(), you.pos);
        let distance = metres(feet, root);
        let terrain = w.terrain();
        let field = stones::gather(&w.players);
        let scene = w.scene(&field, &terrain);
        let angle = Fx::ratio(29, 360);
        let shoulder = aim::in_view_all(0, inputs[0], angle, &scene);
        let view = |at| match track {
            Some(rows) => {
                let (eye, to) = rows[tick as usize];
                aim::in_view_of(eye, wide_normalized(to.sub(eye)), at, angle, &scene)
            }
            None => shoulder(at),
        };
        let pieces = quarry::pieces(live);
        let tip = pieces[quarry::PLATES - 1];
        let end = tip.at.add(tip.along.scale(tip.long));
        let above = |at: V3| at.y > terrain.relief_at(V3::new(at.x, root.y, at.z));
        let offering = doing == Doing::Lure && above(end);
        let withdrawing = doing == Doing::Burst && tail.frame() < tuning::quarry_warns();
        let in_sight = (offering || (withdrawing && above(end))) && view(end);
        exposed += u32::from(offering);
        bait_seen += u32::from(in_sight && offering);
        if in_sight && !sight {
            note(format!(
                "A plated tip comes into view {:.1} m away.",
                metres(feet, end)
            ));
        }
        if sight && !in_sight {
            note(
                if above(end) {
                    "The tip leaves the view estimate."
                } else {
                    "The tip slips below the surface."
                }
                .into(),
            );
        }
        sight = in_sight;
        if old == Doing::Under {
            approach += metres(prior.pos(), root);
        }
        if doing != old {
            let visible = pieces.iter().any(|p| above(p.at) && view(p.at));
            match doing {
                Doing::Lure => {
                    record(format!(
                        "After {approach:.1} m underground the animal offers the tip. Its base is {distance:.1} m away."
                    ));
                    approach = 0.;
                }
                Doing::Under => record("The animal goes underground again.".into()),
                Doing::Burst => {
                    committed = Some((root, you.health));
                    let cause = if live.health < prior.health {
                        "The animal took damage"
                    } else {
                        "A hunter closed in"
                    };
                    record(format!(
                        "{cause}. The animal commits to {}. You are {distance:.1} m from the base.",
                        location(root)
                    ));
                }
                Doing::Loom | Doing::Sweep | Doing::Slam | Doing::RollOn | Doing::RollBack => {
                    let line = match doing {
                        Doing::Loom => "The tail is up and coiled.",
                        Doing::Sweep => "The tail draws back for a low sweep.",
                        Doing::Slam => "The tail rears for a slam.",
                        _ => "The tail coils to roll.",
                    };
                    if visible {
                        note(line.into())
                    } else {
                        record(format!("{line} Outside the view estimate."))
                    }
                }
                Doing::Dead => record("The quarry dies.".into()),
                _ => {}
            }
            if old == Doing::Burst
                && let Some((_, health)) = committed.take()
            {
                record(if you.health == health {
                    format!("The burst ends. Your health is unchanged at {health}.")
                } else {
                    format!(
                        "The burst ends. Your health went from {health} to {}.",
                        you.health
                    )
                });
            }
        }
        if doing == Doing::Burst
            && tail.frame() == tuning::quarry_warns()
            && let Some((at, _)) = committed
        {
            let where_at = if view(root.add(V3::Y)) {
                "in"
            } else {
                "outside"
            };
            record(format!(
                "Eruption at {}, {where_at} the view estimate. Centre moved {:.2} m after commitment. You are {distance:.1} m away.",
                location(root),
                metres(at, root)
            ));
        }
        if doing == Doing::Slam && tail.frame() == quarry::lands_at() {
            let hit = V3::new(tip.at.x, quarry::lies_at(live), tip.at.z);
            let where_at = if view(hit.add(V3::Y)) {
                "in"
            } else {
                "outside"
            };
            record(format!(
                "Slam lands at {}, {:.1} m from you. Ground strike {where_at} the view estimate.",
                location(hit),
                metres(feet, hit)
            ));
        }
        if matches!(you.action, Action::Dodge { .. }) && !matches!(was.action, Action::Dodge { .. })
        {
            note(format!("You dodge {distance:.1} m from the base."));
        }
        if !was.action.guarding() && you.action.guarding() {
            note("You raise your guard.".into());
        }
        if was.grounded && !you.grounded && you.jump_hold > 0 && you.vel.y > Fx::ZERO {
            note("You jump.".into());
        }
        if tail.repelled_at() == Some(tail.frame()) {
            record("A Clash stops the sweep.".into());
        }
        if live.struck & !prior.struck & 1 != 0 {
            record(format!(
                "Tail contact during {doing:?}. You are at {}.",
                location(feet)
            ));
        }
        if you.health < was.health {
            note(format!(
                "You lose {} health, leaving {}.",
                was.health - you.health,
                you.health
            ));
        }
        if live.health < prior.health {
            record(format!(
                "The animal loses {} health.",
                prior.health - live.health
            ));
        }
    };
    let end = tape.play(&mut Unfed, watch)?;
    if tape.matched(&end) != Some(true) {
        return Err("ambush replay end checksum mismatch".into());
    }
    let camera = if track.is_some() {
        "directed track"
    } else {
        "recorded look"
    };
    println!(
        "UNDERFALL AMBUSH • {} • first hunter, {camera} • {} ticks",
        end.players[0].class.name(),
        tape.len()
    );
    println!(
        "Time    Tick  Hunter and estimated view\n{}",
        observations.join("\n")
    );
    println!("\nTime    Tick  Simulation audit\n{}", audit.join("\n"));
    println!(
        "\nReplay matched. The tip endpoint was in the estimated view for {bait_seen} of {exposed} ticks above ground during the lure."
    );
    println!(
        "Distances are horizontal. Sight uses a 29° half-angle and terrain. It cannot establish rendered size, occlusion by bodies, visible soil damage, sound or whether anyone believed the bait. A dodge alone does not prove it prevented a hit."
    );
    Ok(())
}
