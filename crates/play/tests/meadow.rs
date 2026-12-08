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
    Some((
        (f64::from(p.0) - mx).hypot(f64::from(p.1) - mz) as f32,
        p,
    ))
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
        .is_some_and(|r| !eye::is_record(m, r, s.world().frame))
}

#[test]
fn a_herd_walked_up_to_is_reported_continuously_across_the_tier_line() {
    let mut s = Session::new();
    s.run("start underfall");
    let start = s.animals();
    assert!(!start.is_empty(), "the place keeps a herd, in the world or the Meadow");
    assert!(
        s.world().critters.iter().all(|c| !c.alive()),
        "from the Lip the herd is the Meadow's, not the world's"
    );
    let near = |s: &Session| {
        s.animals()
            .into_iter()
            .map(|(i, _)| i)
            .min_by(|&a, &b| truth(s, a).unwrap().0.total_cmp(&truth(s, b).unwrap().0))
            .unwrap()
    };
    let id = near(&s);
    let begins = truth(&s, id).unwrap().0;
    assert!(begins > 150.0, "begins past the tier line, at {begins}");

    // Walk by `goto` to where the truth says the herd is. Wide steps until the
    // animal is close to the line, then four frames at a time, so a jump in
    // what is reported cannot hide inside a stride.
    let mut prev: Option<f32> = None;
    let mut went_in = None;
    let (mut first_listed, mut gaps, mut reports) = (None, 0, 0);
    for _ in 0..4000 {
        let (d, at) = truth(&s, id).unwrap();
        if d < 12.0 {
            break;
        }
        let fine = d < 260.0 || went_in.is_some();
        let said = s.run(&format!(
            "do goto {} {} {}",
            at.0,
            at.1,
            if fine { "4" } else { "3s" }
        ));
        assert!(!said.contains("woke: dead"), "{said}");
        if went_in.is_none() && in_world(&s, id) {
            went_in = Some(s.world().frame);
        }
        if !fine {
            continue;
        }
        let (true_d, _) = truth(&s, id).unwrap();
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
                prev = Some(d);
                reports += 1;
            }
            None if first_listed.is_some() => {
                gaps += 1;
                prev = None;
            }
            None => {}
        }
    }
    let line = went_in.expect("the herd came into the world on the walk");
    assert!(
        first_listed.is_some_and(|f| f < line),
        "listed before it came in: {first_listed:?} vs {line}"
    );
    assert!(reports > 20, "{reports} reports");
    assert_eq!(gaps, 0, "{gaps} frames-steps where a seen herd was not reported");
    assert!(truth(&s, id).unwrap().0 < 15.0);
}
