//! Where the land is too steep to walk, and where it is a wall:
//! `slopescan x0 x1 z0 z1 step [valley]`. `.` walks, `#`
//! is a wall of land (`Terrain::footing_at`).
use sim::arena::Footing;
use sim::{Class, Fx, World};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<i32>().unwrap();
    let (x0, x1, z0, z1, step) = (n(1), n(2), n(3), n(4), n(5));
    let classes = [Class::Champion, Class::Bulwark];
    let w = if a.get(6).is_some() {
        World::arrive(
            classes,
            Default::default(),
            sim::arena::ArenaId::SADDLE,
            Some(0),
            1,
        )
    } else {
        World::arrive(classes, Default::default(), sim::underfall::START, None, 1)
    };
    let t = w.terrain();
    let o = w.map_origin();
    let (mut walk, mut wall) = (0, 0);
    let mut z = z0;
    while z <= z1 {
        let mut line = format!("{z:5} ");
        let mut x = x0;
        while x <= x1 {
            let c = match t.footing_at(sim::atlas::lower_land(
                Fx::from_int(x).sub(o.x),
                Fx::from_int(z).sub(o.z),
            )) {
                Footing::Walk => {
                    walk += 1;
                    '.'
                }
                Footing::Wall => {
                    wall += 1;
                    '#'
                }
            };
            line.push(c);
            x += step;
        }
        if a.len() < 8 {
            println!("{line}");
        }
        z += step;
    }
    println!("walk {walk} wall {wall}");
}
