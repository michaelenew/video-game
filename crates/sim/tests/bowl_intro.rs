//! Exercise the recorded attack on the upper map, including replay from disk.
use sim::{
    World,
    breed::quarry::{self, Doing, Tail},
    cart::IronState,
    fixed::Fx,
    heave::BODY_LINE,
    input::{CrewWord, Travel},
    math::wide_flat_dist,
    replay::{Tape, Unfed},
    scene::{Crew, DACE, REAVER, RECRUIT, SHOWN},
    underfall::bowl,
};

// The second gunner draws the tracking slam away from the prow. Look
// at the actual core and shell boxes through the whole stroke. The
// game mesh test bounds the tip ornaments to 1.2 core diameters.
fn check_gunwale(w: &World) {
    use sim::{V3, breed::world::PartBox, cart_shape::DECK_HALF_WIDE};
    let mut boxes = [PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    }; sim::beast::MAX_PARTS];
    let n = quarry::boxes(&w.bred.live[0], &mut boxes);
    let side = w.cart.axes().1;
    for part in &boxes[..n] {
        let radius = part.axes[0]
            .dot(side)
            .abs()
            .mul(part.half.x)
            .add(part.axes[1].dot(side).abs().mul(part.half.y))
            .add(part.axes[2].dot(side).abs().mul(part.half.z));
        let near = w.cart.local(part.centre).z.sub(radius);
        assert!(
            near > DECK_HALF_WIDE,
            "{} over gunwale at {}",
            part.name,
            w.frame
        );
    }
    let tip = boxes[quarry::PLATES - 1];
    let end = tip.centre.add(tip.axes[0].scale(tip.half.x));
    let gap = w.cart.local(end).z.sub(DECK_HALF_WIDE);
    assert!(
        gap > tip.half.y.mul(Fx::ratio(12, 5)),
        "tip at {}: {gap:?}",
        w.frame
    );
}

// Check the smoothed camera rows actually shipped with Story. A clear
// ray to the target does not prove the rendered pose reads on screen.
fn check_shot(w: &World, hunters: &[usize], paw: Option<sim::V3>) {
    let row = include_str!("../../../docs/world/intro/scene/bowl.track")
        .lines()
        .nth(w.frame as usize)
        .unwrap();
    let mut parts = row
        .split_whitespace()
        .map(|n| Fx::from_raw((n.parse::<f32>().unwrap() * Fx::ONE.raw() as f32).round() as i32));
    let mut read = || {
        sim::V3::new(
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        )
    };
    let eye = read();
    let dir = sim::math::wide_normalized(read().sub(eye));
    if (1009..=1037).contains(&w.frame) {
        // The ordinary camera can fade the quarry. A tracked shot keeps
        // it solid, so check the line to Dace against the oriented boxes.
        let chest = w.players[DACE]
            .pos
            .add(sim::V3::new(Fx::ZERO, Fx::ratio(6, 5), Fx::ZERO));
        let mut boxes = [sim::breed::world::PartBox {
            centre: sim::V3::ZERO,
            axes: [sim::V3::ZERO; 3],
            half: sim::V3::ZERO,
            name: "",
        }; sim::beast::MAX_PARTS];
        let count =
            sim::breed::world::boxes(&w.bred.live[0], w.frame as i32, w.map_origin(), &mut boxes);
        for b in &boxes[..count] {
            let local = |p: sim::V3| {
                let v = p.sub(b.centre);
                sim::V3::new(v.dot(b.axes[0]), v.dot(b.axes[1]), v.dot(b.axes[2]))
            };
            assert!(
                sim::math::segment_box_gap(
                    local(eye),
                    local(chest),
                    sim::V3::ZERO.sub(b.half),
                    b.half
                ) > Fx::ZERO,
                "Dace hidden at {}",
                w.frame
            );
        }
    }
    let ground = w.terrain();
    assert!(ground.inside(eye) && ground.relief_at(eye) < eye.y);
    let stones = sim::stones::gather(&w.players);
    let scene = w.scene(&stones, &ground);
    for target in hunters
        .iter()
        .map(|&i| {
            w.players[i]
                .pos
                .add(sim::V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO))
        })
        .chain(paw)
    {
        assert!(
            sim::aim::in_view_of(eye, dir, target, Fx::ratio(29, 360), &scene),
            "lost {target:?} at {}",
            w.frame
        );
    }
}

#[test]
fn hunt_in_the_bowl() {
    let mut w = World::bowl_intro(SHOWN);
    let mut tape = Tape::begin(&w, "bowl");
    let mut crew = Crew::new();
    let root = w.bred.live[0].pos();
    assert_eq!(root.x, Fx::ratio(bowl::TAIL.0, 100));
    assert_eq!(root.z, Fx::ratio(bowl::TAIL.1, 100));
    assert!(w.terrain().on_upper(w.players[0].pos));
    assert!(w.roof_intact());
    let (x, z) = bowl::BODY[0];
    let mouth = sim::V3::new(Fx::ratio(x, 100), Fx::from_int(190), Fx::ratio(z, 100));
    assert!(w.terrain().on_upper(mouth));

    let mut loose = None;
    let mut thrown = false;
    let mut landed = false;
    let mut controls = None;
    let mut evade = None;
    let mut roll_control = None;
    let mut contact = None;
    let mut ran = false;
    let mut all_aboard = false;
    let mut cut = false;
    let mut escaped: Option<Box<World>> = None;
    let mut free = false;
    // A rescue before the blow must stop the tow without erasing the
    // predator. One after the blow should save the cart but not the roof.
    let mut early_escape = None;
    let mut bank_up = None;
    let mut shelf = None;
    let ledge = sim::V3::new(Fx::from_int(4), mouth.y, Fx::from_int(62));
    let mut final_bear = None;
    let mut no_cast: Option<Box<World>> = None;
    let mut rode_the_lip = false;
    let mut fall = None;
    let mut end_stop = false;
    let mut most_stretch = Fx::ZERO;
    for _ in 0..4500 {
        let commands = crew.inputs(&w);
        let tail = Tail::of(&w.bred.live[0]);
        if w.frame == 1074 {
            assert_eq!(tail.doing(), Doing::Slam);
            assert_eq!(tail.after(), REAVER);
            evade = Some(Box::new(w.clone()));
        }
        if let Some(open) = &mut evade {
            let mut same = commands;
            same[REAVER] = sim::Input::default();
            open.advance(same);
        }
        if w.frame == 1147 {
            let open = evade.take().unwrap();
            println!(
                "Reaver after baiting slam, actual {}, stationary {}",
                w.players[REAVER].health, open.players[REAVER].health
            );
            assert_eq!(w.players[REAVER].health - open.players[REAVER].health, 180);
        }
        // Keep the live jump, but run straight west into the rolling
        // flank instead of circling across its radius.
        if w.frame == 1297 {
            assert_eq!(tail.doing(), Doing::RollBack);
            assert_eq!(tail.after(), REAVER);
            roll_control = Some(Box::new(w.clone()));
        }
        if let Some(other) = &mut roll_control {
            let mut straight = commands;
            straight[REAVER].aim = 1 << 15;
            other.advance(straight);
        }
        if w.frame == 1441 {
            let other = roll_control.take().unwrap();
            let lost = w.players[REAVER].health - other.players[REAVER].health;
            println!("Reaver circling the roll preserves {lost} health");
            assert_eq!(lost, 290);
        }
        // The second Recruit follows the same ride except for a single
        // missing lash. Keep both branches running through the landing.
        let mut unsafe_ride = commands;
        if commands[RECRUIT].travel == Travel::crew(CrewWord::Lash) {
            assert!(loose.is_none() && !landed);
            loose = Some(Box::new(w.clone()));
            unsafe_ride[RECRUIT].travel = Travel::NONE;
            println!("Recruit lash input {}", w.frame);
        }
        if let Some(other) = &mut loose {
            let deck = other.cart;
            let p = &other.players[RECRUIT];
            let aboard = p.grounded && deck.under_foot(p);
            other.advance(unsafe_ride);
            let p = &other.players[RECRUIT];
            assert_eq!(other.cart.lashed & 1, 0);
            if !thrown && aboard && !p.grounded && p.vel.y > Fx::ZERO {
                assert!(
                    other
                        .cart
                        .irons
                        .iter()
                        .zip(deck.irons)
                        .any(|(now, then)| then.state == IronState::Fast
                            && now.state == IronState::Taut)
                );
                println!("Loose Recruit thrown at {}", other.frame);
                thrown = true;
            }
            if thrown && p.grounded && !other.cart.under_foot(p) {
                assert_ne!(w.cart.lashed & 1, 0);
                assert!(w.cart.under_foot(&w.players[RECRUIT]));
                println!("Loose Recruit lands off deck at {}", other.frame);
                landed = true;
                loose = None;
            }
        }
        if w.heave.line == BODY_LINE && w.roof_intact() {
            assert!(w.terrain().on_upper(mouth) && w.terrain().on_upper(ledge));
            let at = sim::heave::along(BODY_LINE, Fx::from_int(160)).0;
            if w.heave.lift(w.frame, at.x, at.z) > Fx::ONE && bank_up.is_none() {
                println!("Back lifts the bank over an intact roof at {}", w.frame);
                bank_up = Some(w.frame);
            }
            if w.frame == 3170 {
                early_escape = Some(Box::new(w.clone()));
            }
        }
        if let Some(rescued) = &mut early_escape {
            let mut save = commands;
            if rescued.frame == 3170 {
                save[sim::scene::GUNNERS[0]].travel = Travel::crew(CrewWord::CutOne);
                save[DACE].travel = Travel::crew(CrewWord::CutTwo);
            }
            rescued.advance(save);
            assert!(rescued.roof_intact() && rescued.heave.breach().is_none());
            assert_eq!(rescued.heave.line, BODY_LINE);
            if rescued.frame == 3400 {
                assert!(rescued.cart.irons.iter().all(|i| i.state == IronState::Cut));
                assert_ne!(Tail::of(&rescued.bred.live[0]).doing(), Doing::Run);
                assert!(rescued.terrain().on_upper(mouth));
                early_escape = None;
            }
        }
        if let Some(at) = shelf {
            assert_eq!(w.terrain().on_upper(ledge), w.frame < at);
            if w.frame == at {
                println!("Last tested shelf gives at {at}");
                shelf = None;
            }
        }
        tape.record(w.frame, commands);
        let l = &w.bred.live[0];
        let before = l.pos();
        let impact = Tail::of(l).beating() == Some(quarry::lands_at());
        let intact = w.roof_intact();
        // Fork at the start of the return sweep and feed identical commands
        // except for a single held button in each of the two controls.
        if w.frame == 949 {
            controls = Some((Box::new(w.clone()), Box::new(w.clone())));
        }
        if let Some((stay, open)) = &mut controls {
            let mut same = commands;
            same[REAVER].bits &= !sim::Input::SPACE;
            stay.advance(same);
            same = commands;
            same[DACE].bits &= !sim::Input::LEFT;
            open.advance(same);
        }
        // Leave the same rider on the same deck. Remove just his last cast.
        if w.heave.breach().is_some() && commands[DACE].travel == Travel::ABILITY {
            assert!(no_cast.is_none());
            no_cast = Some(Box::new(w.clone()));
        }
        if let Some(control) = &mut no_cast {
            let mut hold = commands;
            if hold[DACE].travel == Travel::ABILITY {
                hold[DACE].travel = Travel::NONE;
            }
            control.advance(hold);
        }
        w.advance(commands);
        for (seat, p) in w.players.iter().enumerate() {
            if w.cart.lashed & (1 << seat) != 0 {
                assert!(
                    !p.ledge.is_some(),
                    "seat {seat} caught the rim while lashed on tick {}",
                    w.frame
                );
            }
        }
        let live = &w.bred.live[0];
        let tail = Tail::of(live);
        if (1451..=1601).contains(&w.frame) {
            check_gunwale(&w);
        }
        if w.frame == 313 {
            let bait = quarry::pieces(live)[quarry::PLATES - 1].at;
            check_shot(&w, &[REAVER], Some(bait));
        }
        if matches!(w.frame, 988 | 1004) {
            check_shot(&w, &[REAVER, DACE], None);
        }
        match w.frame {
            1013..=1037 if (w.frame - 1013).is_multiple_of(4) => check_shot(&w, &[DACE], None),
            1074 | 1142 | 1147 => check_shot(&w, &[REAVER], None),
            1299 | 1359 | 1379 | 1418 => check_shot(&w, &[REAVER], None),
            1836 | 1838 => {
                let gun = usize::from(w.frame == 1838);
                assert_eq!(w.cart.irons[gun].state, IronState::Flying);
                check_shot(&w, &[sim::scene::GUNNERS[gun]], None);
            }
            // The second shot has a shorter flight. Both catch together.
            1843 => {
                for iron in w.cart.irons {
                    assert_eq!(iron.state, IronState::Fast);
                    check_shot(&w, &[], Some(iron.at));
                }
            }
            _ => {}
        }
        if let Some(stopped) = tail.repelled_at() {
            let plate = quarry::pieces(live)[11].at;
            match tail.frame() - stopped {
                0 => {
                    assert_eq!(w.frame, 1009);
                    assert_ne!(live.struck & (1 << DACE), 0);
                    assert_eq!(live.struck & (1 << REAVER), 0);
                    assert!(w.players[DACE].parried > 0);
                    check_shot(&w, &[DACE], Some(plate));
                    contact = Some(plate);
                }
                19 => assert_eq!(wide_flat_dist(contact.unwrap(), plate), Fx::ZERO),
                31 => assert!(wide_flat_dist(contact.unwrap(), plate) > Fx::ONE),
                _ => {}
            }
        }
        if w.frame == 1059 {
            assert!(contact.is_some());
            let (stay, open) = controls.take().unwrap();
            for (seat, control) in [(REAVER, stay), (DACE, open)] {
                let hp = w.players[seat].health;
                let other = control.players[seat].health;
                println!("Seat {seat} actual {hp}, single input removed {other}");
                assert_eq!(hp - other, 130);
            }
        }
        let after = w.bred.live[0].pos();
        // A root must swim back to its line, and descend into the breach.
        // Neither transition may jump to a distant target in a single tick.
        assert!(
            wide_flat_dist(before, after) < Fx::ONE,
            "horizontal jump at {}",
            w.frame
        );
        assert!(
            after.y.sub(before.y).abs() < Fx::ONE,
            "vertical jump at {}",
            w.frame
        );
        ran |= Tail::of(&w.bred.live[0]).doing() == Doing::Run;
        all_aboard |= w.cart.lashed == u8::MAX;
        if intact && !w.roof_intact() {
            assert!(impact && ran && all_aboard);
            assert_eq!(w.heave.line, BODY_LINE);
            assert!(!w.terrain().on_upper(mouth));
            let hit = w.heave.impact().unwrap();
            assert_eq!(w.heave.breach(), Some(w.frame));
            assert!(!w.terrain().on_upper(hit));
            assert!(w.terrain().on_upper(ledge));
            let delay = bowl::failure_delay(hit, ledge.x, ledge.z);
            assert!(delay >= 30);
            shelf = Some(w.frame + delay);
            assert!(bank_up.unwrap() + 120 < w.frame);
            assert!(early_escape.is_some());
            println!("Roof opens at frame {} at {hit:?}", w.frame);
            escaped = Some(Box::new(w.clone()));
            continue;
        }
        if w.heave.breach().is_some() {
            let ground = w.terrain();
            if w.cart.vel.y < Fx::ZERO && fall.is_none() {
                println!("Last skid clear at {}", w.frame);
                fall = Some(w.frame);
            }
            if w.cart.pos.y < mouth.y {
                assert!(w.cart.vel.y < Fx::ZERO, "cart descends without falling");
                assert!(sim::irons::open_span(&ground, w.cart.pos.x, w.cart.pos.z));
            }
            // Bearings crossed at 3778 in a previous take but the centre
            // then sank into intact rock for several seconds. Check each
            // attached body, including the stern, on every falling tick.
            for (seat, p) in w.players.iter().enumerate() {
                if w.cart.lashed & (1 << seat) != 0 && p.pos.y < mouth.y {
                    assert!(
                        sim::irons::open_span(&ground, p.pos.x, p.pos.z),
                        "seat {seat} in the rock at {}",
                        w.frame
                    );
                }
            }
        }
        if w.heave.breach().is_some() && w.cart.irons[1].state == IronState::Taut {
            // Payment must follow the line over the bank. A straight chord
            // to the socket cuts through the road and underpays the drum.
            let terrain = w.terrain();
            let iron = w.cart.irons[1];
            let pivot = w.cart.at(sim::cart_shape::PIVOTS[1]);
            let lip = sim::irons::tow_lip(&w, 1, &terrain).unwrap_or(iron.at);
            let run = lip.sub(pivot).len().add(iron.at.sub(lip).len());
            most_stretch = most_stretch.max(run.sub(iron.paid));
            if w.frame == 3480 {
                assert!(!sim::irons::open_span(&terrain, lip.x, lip.z));
                assert!(terrain.floor_below(lip) >= mouth.y);
                assert!(iron.paid > iron.at.sub(pivot).len().add(Fx::from_int(3)));
                for part in 0..=16 {
                    let at = sim::math::lerp3(pivot, lip, Fx::ratio(part, 16));
                    assert!(at.y >= terrain.relief_at(at));
                }
                rode_the_lip = true;
                println!("Paid {:?} over {:?} at {}", iron.paid, lip, w.frame);
            }
            if !end_stop && iron.paid >= sim::tuning::cart_line_end() {
                let nose = w.cart.at(sim::cart_shape::NOSE);
                assert!(sim::irons::open_span(&terrain, nose.x, nose.z));
                assert!(run > iron.paid);
                end_stop = true;
                println!("Drum runs out at {}", w.frame);
            }
        }
        if let Some(other) = &mut escaped {
            // The nearer Dace tries the second drum too. Only an ordinary
            // input differs. If both lines go, does the cart still fall?
            let mut save = commands;
            if commands[sim::scene::GUNNERS[1]].travel == Travel::crew(CrewWord::CutTwo) {
                save[DACE].travel = Travel::crew(CrewWord::CutTwo);
                println!("Axes at frame {}", w.frame);
                check_shot(&w, &sim::scene::GUNNERS, None);
            }
            other.advance(save);
            free |= other.cart.irons.iter().all(|i| i.state == IronState::Cut);
            cut |= w.cart.irons[0].state == IronState::Cut
                && matches!(w.cart.irons[1].state, IronState::Fast | IronState::Taut);
            if let Some(bear) = w
                .effects
                .iter()
                .flatten()
                .find(|e| e.kind == sim::effects::EffectKind::Bear && e.owner as usize == DACE)
            {
                if final_bear.is_none() {
                    assert!(bear.bear_strikes());
                    assert_eq!(w.cart.sheared, 2);
                    assert_eq!(w.cart.irons[1].state, IronState::Cut);
                    assert_ne!(
                        no_cast.as_ref().unwrap().cart.irons[1].state,
                        IronState::Cut
                    );
                    check_shot(&w, &[DACE, sim::scene::RECRUIT], Some(bear.home));
                    let local = w.cart.local(bear.home);
                    println!(
                        "Bear at frame {}, paw relative to cart {:?}",
                        w.frame, local
                    );
                    assert!(local.x.abs() <= sim::cart_shape::DECK_HALF);
                    assert!(local.z.abs() <= sim::cart_shape::DECK_HALF_WIDE);
                    assert!(local.y > Fx::ZERO && local.y < Fx::from_int(6));
                }
                final_bear = Some(w.frame);
            }
            if w.into_the_pit() {
                break;
            }
        }
    }
    tape.finish(&w);
    let text = tape.to_text();
    if let Some(path) = std::env::var_os("BOWL_TAPE") {
        std::fs::write(path, &text).unwrap();
    }
    let other = escaped.expect("no collapse");
    println!(
        "frame {} cart {:?} Recruit {:?} released cart {:?} cut={cut} free={free}",
        w.frame, w.cart.pos, w.players[0].pos, other.cart.pos
    );
    assert!(shelf.is_none() && early_escape.is_none());
    assert!(fall.is_some());
    assert!(rode_the_lip && end_stop);
    println!("Maximum extension over paid length {most_stretch:?}");
    assert!(most_stretch < Fx::from_int(12));
    assert!(cut && free);
    assert!(landed);
    assert_eq!(final_bear, Some(w.frame));
    let held = no_cast.expect("Dace never tried the last line");
    assert!(matches!(
        held.cart.irons[1].state,
        IronState::Fast | IronState::Taut
    ));
    assert!(held.into_the_pit());
    assert_eq!(w.cart.pos, held.cart.pos);
    assert_eq!(w.cart.vel, held.cart.vel);
    assert!(w.into_the_pit() && !other.into_the_pit());
    assert!(w.heave.head() > Fx::from_int(100));
    let restored = Tape::from_text(&text).unwrap();
    let end = restored.play(&mut Unfed, |_, _, _| {}).unwrap();
    assert_eq!(restored.matched(&end), Some(true));
    assert!(end.into_the_pit());
}

#[test]
fn the_trap_waits_for_the_hunter() {
    let mut w = World::bowl_intro(SHOWN);
    let mut crew = Crew::new();
    let mut watching = None;
    let mut rooted = None;
    while w.frame < 414 {
        let commands = crew.inputs(&w);
        let tail = Tail::of(&w.bred.live[0]);
        if w.frame == 86 {
            assert_eq!(tail.doing(), Doing::Lure);
            assert_ne!(commands[REAVER].bits & sim::Input::W, 0);
            watching = Some(Box::new(w.clone()));
        }
        if let Some(other) = &mut watching {
            let mut stay = commands;
            stay[REAVER].bits &= !sim::Input::W;
            other.advance(stay);
            assert_eq!(Tail::of(&other.bred.live[0]).doing(), Doing::Lure);
        }
        if w.frame == 330 {
            assert_eq!(tail.doing(), Doing::Burst);
            assert_eq!(tail.after(), REAVER);
            rooted = Some(Box::new(w.clone()));
        }
        if let Some(other) = &mut rooted {
            let mut stay = commands;
            stay[REAVER] = sim::Input::default();
            other.advance(stay);
        }
        w.advance(commands);
    }
    let stayed = rooted.unwrap().players[REAVER].health;
    let escaped = w.players[REAVER].health;
    println!("Reaver after eruption {escaped}, standing still {stayed}");
    assert_eq!(escaped - stayed, sim::tuning::quarry_bursts());
}
