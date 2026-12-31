//! Inspect the same frames of the Harrowgate animal the client draws.
//! Run with --nocapture for the footprint and impact timeline in ticks.

use sim::breed::{
    build::{MoveKind, MoveSpec},
    homes::{FIRST_HUNT, HARROW_HUNT_MARK},
    world::{self, Live},
};
use sim::{Class, Fx, World};
use view::spoor::{Sign, Trace, Tracks};

fn advance(
    kind: MoveKind,
    mut visitor: impl FnMut(&World, Live, MoveSpec, &[Trace]),
) -> Vec<Trace> {
    let mut w = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD);
    assert!(w.begin_harrow_hunt());
    let (x, z) = HARROW_HUNT_MARK;
    let spot = w.terrain().over_the_lower(Fx::from_int(x), Fx::from_int(z));
    let feet = w.terrain().floor_below(spot);
    let (index, m) = world::moves_of(FIRST_HUNT)
        .0
        .into_iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == kind).map(|s| (i, s)))
        .unwrap();
    let mut tracks = Tracks::default();
    let mut all = vec![];
    for t in 0..m.startup + m.active + 2 {
        let mut l = Live {
            x: spot.x.raw(),
            y: feet.raw(),
            z: spot.z.raw(),
            act: 3,
            act_a: t as i16,
            index: index as u8,
            kind: FIRST_HUNT as u8,
            health: 1000,
            ..Live::EMPTY
        };
        // A rush climbs the actual pasture. Keep its launch x,z and use
        // the ground under the travelling body, as Actor::step_in does.
        l.y = w.terrain().relief_at(world::stands(&l)).raw();
        w.frame = 1 + t as u32;
        w.bred.live[0] = l;
        tracks.record(&w);
        let this: Vec<_> = tracks
            .shown(&w)
            .filter(|(_, age)| *age == 0)
            .map(|(e, _)| *e)
            .collect();
        tracks.record(&w);
        assert_eq!(
            this.len(),
            tracks.shown(&w).filter(|(_, age)| *age == 0).count(),
            "a repeated frame cannot double a trace"
        );
        visitor(&w, l, m, &this);
        all.extend_from_slice(&this);
    }
    w.frame = 0;
    tracks.record(&w);
    assert!(
        tracks.shown(&w).next().is_none(),
        "residue from a future frame"
    );
    println!(
        "{kind:?} warning {}f, action {}f; new traces at {:?}",
        m.startup,
        m.active,
        all.iter()
            .filter(|e| e.sign != Sign::Bristle)
            .map(|e| e.tick - 1)
            .collect::<Vec<_>>()
    );
    all
}

#[test]
fn a_charge_paws_before_launch_and_treads_the_ground_on_the_way() {
    let mut paw = 0;
    let mut run = 0;
    let mut skids = 0;
    let contacts = advance(MoveKind::Charge, |_, l, m, marks| {
        assert!(marks.iter().all(|s| s.sign == Sign::Step));
        for mark in marks.iter().filter(|s| s.skid > 0.) {
            assert_eq!(i32::from(l.act_a), m.startup + m.active - 1);
            assert!(mark.skid > mark.radius, "the claw should have slid");
            assert!(mark.to.x > Fx::ratio(9, 10), "the charge is along +x");
            skids += 1;
        }
        if i32::from(l.act_a) < m.startup {
            paw += marks.len();
        } else {
            run += marks.len();
        }
    });
    assert!(paw >= 1 && run >= 6, "paw {paw}, run {run}");
    assert_eq!(skids, 2, "only the two braking forefeet plough ahead");
    let first = contacts.first().unwrap().at;
    let last = contacts.last().unwrap().at;
    assert!(
        last.sub(first).flat_len() > Fx::from_int(6),
        "feet stayed at the launch point"
    );
    assert_eq!(contacts, advance(MoveKind::Charge, |_, _, _, _| {}));
}

#[test]
fn a_footfall_and_a_full_body_slam_have_distinct_force_and_exact_centres() {
    let impact = |kind| {
        let traces = advance(kind, |w, l, m, marks| {
            if i32::from(l.act_a) != m.startup + m.active - 1 {
                assert!(marks.is_empty(), "wrong impact tick");
                return;
            }
            let wave = world::blow_out(&l, w.frame as i32, w.map_origin(), &w.terrain()).spheres[0];
            let stamp = marks[0];
            assert_eq!(stamp.sign, Sign::Break);
            assert_eq!(
                stamp.at.sub(w.map_origin()).sub(wave.at).flat_len(),
                Fx::ZERO
            );
            assert_eq!(stamp.radius, wave.radius.to_f32_for_render());
            let at = stamp.at.sub(w.map_origin());
            assert_eq!(at.y, w.terrain().floor_below(at.add(sim::V3::Y)));
            assert_eq!(stamp.rise(0., 0.), 0.);
        });
        assert_eq!(traces.len(), 1);
        traces[0].force
    };
    assert!(impact(MoveKind::RearSlam) > impact(MoveKind::Stomp));
    assert!(advance(MoveKind::Shake, |_, _, _, _| {}).is_empty());
}

#[test]
fn the_quills_follow_the_actual_swept_shot_and_stop_where_it_stops() {
    let traces = advance(MoveKind::SpikeSpray, |w, l, _, marks| {
        let shot = world::blow_out(&l, w.frame as i32, w.map_origin(), &w.terrain());
        if shot.count == 0 {
            assert!(marks.iter().all(|m| m.sign == Sign::Bristle));
            return;
        }
        assert_eq!(marks.len(), 1);
        let segment = marks[0];
        assert_eq!(segment.sign, Sign::Flight);
        assert_eq!(segment.at, shot.spheres[0].at.add(w.map_origin()));
        assert_eq!(
            segment.to,
            shot.spheres[shot.count - 1].at.add(w.map_origin())
        );
    });
    let first = traces
        .iter()
        .find(|e| e.sign == Sign::Flight)
        .expect("quills leave the body");
    assert!(
        traces
            .iter()
            .any(|e| e.sign == Sign::Bristle && e.tick < first.tick && e.force >= 0.9)
    );
}
