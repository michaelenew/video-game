//! The course's stands and hops, as a table: `cargo run --release -p play --example course_dump [from] [to]`
//! (stand indices; default the foot). Round 12, ease.
use sim::underfall::course::{course, gap};

fn main() {
    let a: Vec<usize> = std::env::args()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    let c = course();
    let (lo, hi) = (
        a.first().copied().unwrap_or(0),
        a.get(1).copied().unwrap_or(c.line[0] + 1),
    );
    let name = |r: &sim::underfall::course::Route| format!("{} {:?}", r.name, r.stands);
    for r in c.arms.iter().chain(&c.ramps) {
        println!("route {}", name(r));
    }
    println!("shore {:?}\nline {:?}", c.shore, c.line);
    for (i, s) in c.stands.iter().enumerate().take(hi).skip(lo) {
        println!(
            "{i:3} {:?}/{:?} at {:7.1},{:7.1} top {:6.2} r {:.1} form {:?}",
            s.tier,
            s.sort,
            s.at.0 as f32 / 100.0,
            s.at.1 as f32 / 100.0,
            s.top as f32 / 100.0,
            s.radius_at(s.top) as f32 / 100.0,
            s.form
        );
    }
    println!("hops of the arms and the line (gap m, rise m)");
    let line: Vec<usize> = std::iter::once(c.lookout)
        .chain(c.line.iter().copied())
        .collect();
    for r in c
        .arms
        .iter()
        .map(|r| r.stands.clone())
        .chain(c.ramps.iter().map(|r| r.stands.clone()))
        .chain([line])
    {
        for w in r.windows(2) {
            let (p, q) = (&c.stands[w[0]], &c.stands[w[1]]);
            println!(
                "{:3} -> {:3} gap {:5.2} rise {:5.2} width {:.1}",
                w[0],
                w[1],
                gap(&p.poly(), &q.poly()) as f32 / 100.0,
                (q.top - p.top) as f32 / 100.0,
                2.0 * q.radius_at(q.top) as f32 / 100.0
            );
        }
        println!();
    }
}
