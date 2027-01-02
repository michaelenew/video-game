//! **A pass shows its back** (owner, 2027-01-02: "cresting through ground it
//! splits, armored body rushing by"): while the pit's clock runs the pass
//! breaker along a pass (`sim::underfall::clock`), the quarry's own plates rise
//! through the floor (`Tail::cresting`, `quarry::pieces`), and what it ploughs
//! is heard (`Tail::ploughing`). No field of the world's own carries it: the
//! crest is a function of the frame into the pass, written into the record's
//! stage.

use sim::arena::ArenaId;
use sim::breed::quarry::{self, PLATES, Tail};
use sim::underfall::clock::{self, PASSES};
use sim::{Class, Fx, Input, V3, World, valley};

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    w.bred.on = true;
    w.bred.slain = u64::MAX;
    let o = w.map_origin();
    let t = w.terrain();
    let (x, z) = (Fx::from_int(53).sub(o.x), Fx::from_int(250).sub(o.z));
    w.players[0].pos = V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
    w
}

/// What a pass showed: its greatest crest, the frames it was out of the floor,
/// and how many plates' cores cut the floor at the most, and the frames
/// it was ploughing.
#[derive(Clone, Copy, Default, Debug)]
struct Seen {
    crest: f32,
    frames: u32,
    plates: usize,
    heard: u32,
    buried_heard: u32,
}

#[test]
fn a_pass_rises_through_the_floor_and_ploughs_it() {
    let mut w = world();
    let mut seen = [Seen::default(); 3];
    let end = PASSES[2].at + clock::frames(&PASSES[2]) + 2;
    for _ in 0..end + 400 {
        w.advance([Input::default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        if age > end {
            break;
        }
        let window = clock::window(age);
        let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
            continue;
        };
        let tail = Tail::of(l);
        let (k, into) = match window {
            Some((k, into)) if into > 0 && into < clock::frames(&PASSES[k]) => (k, into),
            _ => {
                assert!(
                    tail.cresting().is_none() || age > clock::hunt_from(),
                    "cresting outside a pass, at {age}"
                );
                continue;
            }
        };
        let c = tail.cresting().expect("a pass is cresting");
        assert_eq!(c, clock::crest(k, into), "pass {k}, frame {into}");
        let s = &mut seen[k];
        s.crest = s.crest.max(c.to_f32_for_render());
        if c > Fx::ZERO {
            s.frames += 1;
            assert!(tail.ploughing().is_some(), "silent while out, pass {k}");
            s.heard += 1;
        } else if tail.ploughing().is_some() {
            s.buried_heard += 1;
        }
        // The plates whose solid cores reach the floor under them.
        let floor = w.terrain().still_at(l.pos());
        let cut = quarry::pieces(l)
            .iter()
            .filter(|p| quarry::ground_contact(p, floor).is_some())
            .count();
        s.plates = s.plates.max(cut);
    }
    println!("{seen:?}");
    // Every pass comes up and goes down; the first is far and the least of it.
    for (k, s) in seen.iter().enumerate() {
        assert!(s.frames > 60, "pass {k} never rode out: {s:?}");
        assert_eq!(s.buried_heard, 0, "pass {k} ploughed buried");
        assert!(s.heard >= s.frames);
    }
    assert!(seen[0].crest < seen[1].crest && seen[1].crest < seen[2].crest);
    assert!(
        seen[0].plates > 0,
        "not one plate of the first broke the floor"
    );
    // The second and third show their plates along most of their length.
    assert!(seen[1].plates >= PLATES / 2, "{:?}", seen[1]);
    assert!(seen[2].plates >= PLATES * 2 / 3, "{:?}", seen[2]);
    assert!(seen[0].plates < seen[2].plates);
}

/// Rolled back and stepped on, the crest is the same: it is the frame's.
#[test]
fn the_crest_is_the_frames_and_the_pit_keeps_no_more() {
    for k in 0..PASSES.len() {
        let len = clock::frames(&PASSES[k]);
        assert_eq!(clock::crest(k, 0), Fx::ZERO);
        assert_eq!(clock::crest(k, len), Fx::ZERO);
        assert!(clock::crest(k, len / 2) > Fx::ZERO);
        assert_eq!(clock::crest(k, len / 2), clock::crest(k, len / 2 + 1));
    }
}
