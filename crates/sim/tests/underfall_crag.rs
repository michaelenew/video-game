//! **The two walls on the skyline are rock with a shape** (`sim::underfall::
//! crag`): the chimney's wall and the spill's rib. What is asked: each is
//! tiled to its outline in a few tens of boxes, the collision lies inside
//! the section it is tiled from (a body is never held up over air, and never
//! stopped short of the drawn edge by more than a metre where it is steep),
//! the chimney's front stays within a quarter metre of four metres off the
//! face at every height and the wall is narrower at the crown than at the
//! foot (it leans back, and never forward), and the spill's side on the face
//! is the face.

use sim::underfall::crag::{self, CRAGS};
use sim::underfall::layout::{CHIMNEY_GAP, FACE, LIP_Y};

fn cm(v: sim::Fx) -> i32 {
    ((v.raw() as i64 * 100 + 32768) >> 16) as i32
}

#[test]
fn each_is_a_few_boxes() {
    for c in CRAGS.iter() {
        let n = crag::slices(c).len();
        println!("{}: {n} boxes", c.name);
        let mut bands = std::collections::BTreeMap::new();
        for b in crag::slices(c) {
            *bands.entry((cm(b.min.y), cm(b.max.y))).or_insert(0) += 1;
        }
        println!("{bands:?}");
        assert!((3..=80).contains(&n), "{}: {n} boxes", c.name);
    }
}

#[test]
fn the_collision_stands_inside_the_section() {
    for c in CRAGS.iter() {
        for s in crag::slices(c) {
            let (x0, x1) = (cm(s.min.x), cm(s.max.x));
            let (y0, y1) = (cm(s.min.y), cm(s.max.y));
            let (z0, z1) = (cm(s.min.z), cm(s.max.z));
            // At the foot and the crown of the box, across it.
            for y in [y0, y1] {
                let sec = crag::section(c, y);
                let mut x = x0;
                while x <= x1 {
                    let (lo, hi) = crag::span_of(&sec, x).unwrap_or_else(|| {
                        panic!(
                            "{}: a box stands where there is no section at x {x} y {y}",
                            c.name
                        )
                    });
                    // Inside the edge, by no more than the rounding of the
                    // sampling out and a metre in.
                    assert!(
                        z0 >= lo - 3,
                        "{}: box z {z0} out of {lo} at x {x} y {y}",
                        c.name
                    );
                    assert!(
                        z1 <= hi + 3,
                        "{}: box z {z1} out of {hi} at x {x} y {y}",
                        c.name
                    );
                    assert!(
                        z0 - lo <= 150 && hi - z1 <= 150,
                        "{}: too far inside at x {x} y {y}",
                        c.name
                    );
                    x += 25;
                }
            }
        }
    }
}

#[test]
fn the_chimney_front_is_where_the_climb_is() {
    let c = &CRAGS[0];
    let want = (FACE + CHIMNEY_GAP) * 100;
    for y in (c.bottom * 100..=c.top * 100).step_by(100) {
        for x in (200..=1000).step_by(50) {
            let f = crag::chimney_front(x, y).expect("the wall is there");
            assert!((f - want).abs() <= 30, "front {f} at x {x} y {y}");
        }
    }
    // Leaning back: the crown is narrower and shallower than the foot.
    let (foot, crown) = (
        crag::section(c, c.bottom * 100),
        crag::section(c, c.top * 100),
    );
    let depth = |s: &[(i32, i32)]| {
        s.iter().map(|p| p.1).max().unwrap() - s.iter().map(|p| p.1).min().unwrap()
    };
    let wide = |s: &[(i32, i32)]| {
        s.iter().map(|p| p.0).max().unwrap() - s.iter().map(|p| p.0).min().unwrap()
    };
    assert!(depth(&crown) < depth(&foot) && wide(&crown) < wide(&foot));
    // And it ends where it did: never past x 0..12, and wall to the top
    // across the middle of it.
    for p in foot.iter().chain(crown.iter()) {
        assert!((0..=1200).contains(&p.0), "{p:?}");
    }
    for x in (200..=1000).step_by(100) {
        assert!(crag::chimney_front(x, c.top * 100).is_some());
    }
    assert!(c.top > LIP_Y);
}

#[test]
fn the_rib_is_flush_with_the_face_and_leans_back() {
    let c = &CRAGS[1];
    for y in (c.bottom * 100..=c.top * 100).step_by(100) {
        let s = crag::section(c, y);
        let lowest = s.iter().map(|p| p.1).min().unwrap();
        assert_eq!(
            lowest,
            FACE * 100,
            "its side on the face is the face at y {y}"
        );
        let far = s.iter().map(|p| p.1).max().unwrap();
        assert!(
            far <= FACE * 100 + 300,
            "no more than three metres out: {far}"
        );
    }
    let far = |y: i32| crag::section(c, y).iter().map(|p| p.1).max().unwrap();
    assert!(far(c.top * 100) < far(c.bottom * 100));
}
