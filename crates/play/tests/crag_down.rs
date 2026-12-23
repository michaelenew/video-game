//! **Back off the crag** (round 14): a tester who had walked from the wreck to
//! the crag's steps asked `go -34 34` and was taken up the crag, the goal being
//! higher than its feet. A place walked from is walked back to, down and over
//! the ground seen on the way out; and `go down` from high up comes right down.

use play::Session;

/// Where the walk out went, map metres: the wreck, the fold below it, the plain, the crag's steps.
const OUT: [(f32, f32, f32); 7] = [
    (-34.0, 37.6, 34.0),
    (-12.0, 9.0, 68.0),
    (-62.0, 1.0, 150.0),
    (-96.4, 0.9, 214.4),
    (-128.0, 1.0, 280.0),
    (-150.0, 1.0, 330.0),
    (-168.7, 24.9, 359.4),
];

fn at(s: &Session) -> (f32, f32, f32) {
    let w = s.world();
    let p = w.players[0].pos.add(w.map_origin());
    (
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}

/// The ground seen as it was walked: looked round from each place along the way.
fn walked_out(to: (f32, f32, f32)) -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -new -seen -heard");
    s.world_mut().bred.on = false;
    for p in OUT.iter().chain([&to]) {
        s.stand_at(p.0, p.1 + 0.1, p.2);
        s.run("step 30; look round");
    }
    s
}

fn home(s: &mut Session) -> (f32, Vec<String>) {
    let mut said = Vec::new();
    let mut highest = at(s).1;
    for _ in 0..6 {
        let r = s.run("go -34 34 120s");
        highest = highest.max(at(s).1);
        said.push(format!("{:?} {r}", at(s)));
        if r.contains("woke: arrived") {
            break;
        }
    }
    (highest, said)
}

#[test]
fn a_place_walked_from_is_walked_back_to_from_the_steps() {
    let mut s = walked_out((-168.7, 24.9, 359.4));
    let (highest, said) = home(&mut s);
    let (x, _, z) = at(&s);
    assert!((x + 34.0).hypot(z - 34.0) < 4.0, "not home: {said:#?}");
    assert!(highest < 45.0, "up the crag, to {highest}: {said:#?}");
}

/// Up the crag as the tester went: walked, so the places stood on are a way back.
#[test]
fn go_down_from_high_on_the_crag_comes_right_down() {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -new -seen -heard");
    s.world_mut().bred.on = false;
    s.stand_at(-96.4, 1.0, 214.4);
    s.run("step 30; look round");
    for _ in 0..4 {
        for c in [
            "go crag 120s",
            "look round",
            "climb crag 120s",
            "look round",
        ] {
            s.run(c);
        }
        if at(&s).1 > 40.0 {
            break;
        }
    }
    let (_, up, _) = at(&s);
    assert!(up > 40.0, "climbed to {up}");
    let hp = s.world().players[0].health;
    let mut r = s.run("go down 120s");
    // A thing coming into view stops any walk; carried on with.
    for _ in 0..3 {
        if r.contains("woke: new") {
            r = s.run("go on 120s");
        }
    }
    let (_, down, _) = at(&s);
    assert!(down < 12.0, "from {up} only to {down} at {:?}: {r}", at(&s));
    assert_eq!(s.world().players[0].health, hp, "a fall that hurt: {r}");
}
