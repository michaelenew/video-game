//! The tester sees the Meadow's herds the way the renderer will: listed by
//! `obs` from the first frame they are on the screen, under one id across the
//! hand-over into the world, at the true distance.

use play::Session;

/// Flat distance from the fighter to animal `id`, map metres, from the truth
/// (`Session::animals`: bodies and the Meadow's records).
fn truth(s: &Session, id: usize) -> Option<(f32, (f32, f32))> {
    let w = s.world();
    let o = w.map_origin();
    let me = w.players[0].pos;
    let f = |x: sim::fixed::Fx| f64::from(x.to_f32_for_render());
    let (mx, mz) = (f(me.x) + f(o.x), f(me.z) + f(o.z));
    let (_, p) = s.animals().into_iter().find(|(i, _)| *i == id)?;
    Some(((f64::from(p.0) - mx).hypot(f64::from(p.1) - mz) as f32, p))
}

/// `(distance, doing)` of the animal `id` as `obs` lists it, if it does.
fn listed(s: &mut Session, id: usize) -> Option<f32> {
    let out = s.run("obs");
    let tag = format!("c{id} ");
    let line = out.lines().find(|l| l.starts_with(&tag))?;
    let d = line.split_whitespace().nth(2)?;
    Some(d.trim_start_matches('d').parse().expect("a number"))
}

fn in_world(s: &Session, id: usize) -> bool {
    let m = s.meadow();
    m.animals[..m.n]
        .iter()
        .find(|r| r.id as usize == id)
        .is_some_and(|r| !m.is_record(r, s.world().frame))
}

#[test]
fn a_herd_walked_up_to_is_reported_continuously_across_the_tier_line() {
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall");
    let start = s.animals();
    assert!(
        !start.is_empty(),
        "the place keeps a herd, in the world or the Meadow"
    );
    assert!(
        s.world().critters.iter().all(|c| !c.alive()),
        "from the Lip the herd is the Meadow's, not the world's"
    );
    // Not the very nearest: the herd's hunter takes an animal within the
    // first seconds (the creature's first take starts at frame 0), and the
    // one watched across the hand-over has to be one that is still there.
    // The second-nearest is still among the eight lines `obs` lists.
    let mut by_gap: Vec<usize> = s.animals().into_iter().map(|(i, _)| i).collect();
    by_gap.sort_by(|&a, &b| truth(&s, a).unwrap().0.total_cmp(&truth(&s, b).unwrap().0));
    let id = by_gap[1];
    let begins = truth(&s, id).unwrap().0;
    // The herd begins as a record (the tier line is the Oven's, not written
    // here) and a good way off.
    assert!(!in_world(&s, id) && begins > 40.0, "begins at {begins}");

    // Walk by `goto` to where the truth says the herd is, half a second at a
    // time, and between those walk on a frame at a time with `obs` after
    // each, so a jump in what is reported cannot hide inside a stride.
    let mut prev: Option<f32> = None;
    let mut goal: Option<(f32, f32)> = None;
    let mut went_in = None;
    let (mut first_listed, mut reports) = (None, 0);
    let mut log: Vec<(u32, bool)> = Vec::new();
    'walk: for _ in 0..400 {
        let (d, at) = truth(&s, id).unwrap();
        if d < 12.0 {
            break;
        }
        // A goal that holds still while the animal hardly moves, so the way
        // `goto` has rehearsed is walked on and not re-planned every half
        // second; a bolting herd drags the goal after it.
        if goal.is_none_or(|g: (f32, f32)| (g.0 - at.0).hypot(g.1 - at.1) > 15.0) {
            goal = Some(at);
        }
        let at = goal.unwrap();
        // Fine steps first, so the very first frames are watched too.
        for _ in 0..30 {
            s.run("raw w 1");
            if went_in.is_none() && in_world(&s, id) {
                went_in = Some(s.world().frame);
            }
            let (true_d, _) = truth(&s, id).unwrap();
            if true_d < 12.0 {
                break 'walk;
            }
            match listed(&mut s, id) {
                Some(d) => {
                    assert!(
                        (d - true_d).abs() < 0.5,
                        "c{id}: reported {d}, true {true_d}"
                    );
                    if let Some(p) = prev {
                        assert!(
                            (d - p).abs() <= 1.0,
                            "c{id}: the report jumped {p} -> {d} at frame {}",
                            s.world().frame
                        );
                    }
                    first_listed.get_or_insert(s.world().frame);
                    log.push((s.world().frame, true));
                    prev = Some(d);
                    reports += 1;
                }
                None => {
                    log.push((s.world().frame, false));
                    prev = None;
                }
            }
        }
        prev = None;
        let said = s.run(&format!("do goto {} {} 0.5s", at.0, at.1));
        assert!(!said.contains("woke: dead"), "{said}");
    }
    let line = went_in.expect("the herd came into the world on the walk");
    assert!(
        first_listed.is_some_and(|f| f < line),
        "listed before it came in: {first_listed:?} vs {line}"
    );
    assert!(reports > 20, "{reports} reports");
    // No gap at the hand-over: the herd is on the screen a few frames either
    // side of it (the tool only claims what the screen shows, so a fold of
    // land in the way would fail this and is the layout's to answer), and
    // listed on every frame between.
    let on = |f: u32| log.iter().find(|(g, _)| *g == f).map(|(_, l)| *l);
    assert_eq!(on(line - 4), Some(true), "in view before the hand-over");
    assert_eq!(on(line + 4), Some(true), "in view after the hand-over");
    for f in line - 4..=line + 4 {
        assert_eq!(
            on(f),
            Some(true),
            "c{id} not reported at frame {f} (hand-over at {line})"
        );
    }
    assert!(truth(&s, id).unwrap().0 < 15.0);
}
