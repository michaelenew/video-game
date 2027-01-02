//! **The lit way to the first hunt** (`World::harrow_hunt_way`): the road's
//! own points from the seat out to the crest, clipped to where it stands.

use sim::{
    Class, Fx, Input, V3, World,
    arena::{ArenaId, cm},
    breed::world::FirstHunt,
    harrow::{ARRIVAL, BY_FIRE, Spot, way::LIGHTS},
    input::{CourseWord, Travel},
};

fn laid() -> World {
    let mut w = World::versus_in([Class::Champion; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::NOVICE)]);
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    w
}

fn stand(w: &mut World, s: Spot) {
    let p = V3::new(cm(s.x), Fx::from_int(30), cm(s.z)).sub(w.map_origin());
    w.players[0].pos = V3::new(p.x, w.terrain().ground_under(p), p.z);
    w.players[0].vel = V3::ZERO;
}

fn lit(w: &World) -> Vec<V3> {
    w.harrow_hunt_way(0).into_iter().flatten().collect()
}

#[test]
fn from_the_arrival_it_runs_west_to_the_crest_and_stops_short_of_it() {
    let mut w = laid();
    stand(&mut w, ARRIVAL);
    let way = lit(&w);
    let crest = w.harrow_saddle();
    assert!(way.len() >= 12, "a long run: {}", way.len());
    // Each light is west of the one before (the road only runs west from the
    // turn), on the ground, and the last stands short of the crest.
    assert!(way.windows(2).all(|p| p[1].x < p[0].x));
    assert!(way.iter().all(|p| p.x > crest.x));
    let last = way.last().unwrap();
    let gap = last.sub(crest).flat_len();
    assert!(gap < Fx::from_int(14) && gap > Fx::from_int(4), "{gap:?}");
    for p in &way {
        assert_eq!(
            p.y,
            w.terrain()
                .ground_under(V3::new(p.x, Fx::from_int(40), p.z))
        );
    }
    // Eight metres apart along the road: never bunched, never far apart.
    for p in way.windows(2) {
        let d = p[1].sub(p[0]).flat_len();
        assert!(
            d > Fx::from_int(5) && d <= Fx::from_int(8).add(Fx::ratio(1, 10)),
            "{d:?}"
        );
    }
}

#[test]
fn from_the_fire_it_is_clipped_to_the_roads_nearest_point() {
    let mut w = laid();
    stand(&mut w, BY_FIRE);
    let way = lit(&w);
    assert!(!way.is_empty() && way.len() <= LIGHTS);
    let me = w.players[0].pos;
    let first = way[0].sub(me).flat_len();
    assert!(first < Fx::from_int(40), "starts near the seat: {first:?}");
    // It leads on: the last light is far nearer the crest than the seat.
    let crest = w.harrow_saddle();
    assert!(way.last().unwrap().sub(crest).flat_len() < Fx::from_int(14));
    // Further along the road there are fewer lights, never more.
    let mut v = w.clone();
    stand(&mut v, ARRIVAL);
    assert!(lit(&v).len() < way.len());
}

#[test]
fn walking_the_road_only_ever_takes_lights_away() {
    let mut w = laid();
    stand(&mut w, ARRIVAL);
    let crest = w.harrow_saddle();
    let mut last = lit(&w).len();
    let mut at = w.players[0].pos;
    while at.x > crest.x.add(Fx::from_int(20)) {
        at.x = at.x.sub(Fx::from_int(10));
        w.players[0].pos = at;
        let n = lit(&w).len();
        // Off the road the nearest point may step back a little, never more
        // than a light or two.
        assert!(n <= last + 2, "{n} after {last}");
        last = n;
    }
    assert!(last <= 2, "{last} lights left by the crest");
}

#[test]
fn past_the_crest_in_a_lesson_dead_or_after_the_hunt_it_is_empty() {
    let mut w = laid();
    stand(&mut w, ARRIVAL);
    assert!(!lit(&w).is_empty());
    let mut v = w.clone();
    v.players[0].pos = v.harrow_saddle();
    assert!(lit(&v).is_empty(), "on the crest");
    v.players[0].pos.x = v.players[0].pos.x.sub(Fx::from_int(5));
    assert!(lit(&v).is_empty(), "past it");
    let mut v = w.clone();
    v.players[0].health = 0;
    assert!(lit(&v).is_empty(), "down");
    for phase in [FirstHunt::HarrowWon, FirstHunt::HarrowPlate] {
        let mut v = w.clone();
        v.bred.first_hunt = phase;
        assert!(lit(&v).is_empty(), "{phase:?}");
    }
    let mut v = w.clone();
    v.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    if v.standing_course().is_some() {
        assert!(lit(&v).is_empty(), "in a course");
    }
}

#[test]
fn it_is_a_pure_function_of_the_world() {
    let mut w = laid();
    stand(&mut w, BY_FIRE);
    assert_eq!(w.harrow_hunt_way(0), w.clone().harrow_hunt_way(0));
}
