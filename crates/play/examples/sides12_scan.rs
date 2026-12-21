//! Round 12 SIDES: the bot's `hemmed_in` scan (what a stop says is round the feet), run at every stand
//! of the Underfall's hill, course and the land round them, to find stops whose only higher ground is a
//! little over a jump.  `cargo run --release -p play --example sides12_scan`
use play::Session;
use sim::fixed::Fx;
use sim::math::V3;
fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}
const JUMP: f32 = 3.97;
fn scan(s: &mut Session, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    s.stand_at(x, y, z);
    s.run("step 1");
    let w = s.world();
    let me = w.players[0];
    let t = w.terrain();
    let (mut lo, mut inr, mut deep) = (f32::MAX, 0f32, 0f32);
    for r in [2.5f32, 4.0, 5.5, 7.0, 9.0] {
        for k in 0..24 {
            let d = V3::from_turns(Fx::from_raw(65536 * k / 24));
            let p = me.pos.add(d.scale(Fx::from_raw((r * 65536.0) as i32)));
            let q = V3::new(p.x, me.pos.y.add(Fx::from_int(30)), p.z);
            let dy = m(t.ground_under(q)) - m(me.pos.y);
            if dy > JUMP && dy < 30.0 {
                lo = lo.min(dy);
            } else if dy > 0.5 && dy <= JUMP {
                inr = inr.max(dy);
            }
            deep = deep.max(-dy);
        }
    }
    (inr, lo, deep)
}
fn main() {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    let mut hits = 0;
    let mut check = |s: &mut Session, name: &str, x: f32, y: f32, z: f32| {
        let (inr, lo, d) = scan(s, x, y, z);
        if inr == 0.0 && lo < 5.0 && lo > 3.97 {
            hits += 1;
            println!(
                "{name} ({x:.0},{z:.0}) y {y:.1}: nothing in reach, next {lo:.2} up, drop {d:.0}"
            );
        }
    };
    if let Ok(v) = std::env::var("FINE") {
        let n: Vec<f32> = v.split(',').map(|t| t.parse().unwrap()).collect();
        let mut z = n[2];
        while z <= n[3] {
            let mut row = String::new();
            let mut x = n[0];
            while x <= n[1] {
                s.stand_at(x, 120.0, z);
                let y = {
                    let w = s.world();
                    let p = V3::new(
                        w.players[0].pos.x,
                        Fx::from_int(120).sub(w.map_origin().y),
                        w.players[0].pos.z,
                    );
                    m(w.terrain().ground_under(p)) + m(w.map_origin().y)
                };
                let (inr, lo, _) = scan(&mut s, x, y + 0.05, z);
                row.push_str(&format!(
                    "{}{} ",
                    if inr > 0.0 {
                        format!("{inr:.0}")
                    } else {
                        "-".into()
                    },
                    if lo < 30.0 {
                        format!("/{lo:.1}")
                    } else {
                        "".into()
                    }
                ));
                x += 2.0;
            }
            println!("z{z:.0} y~ {row}");
            z += 2.0;
        }
        return;
    }
    let grid: Vec<(i32, i32)> = (0..)
        .map(|k| k)
        .take_while(|&k| k < 1)
        .map(|_| (0, 0))
        .collect();
    let _ = grid;
    for z in (-60..560).step_by(4) {
        for x in (-200..200).step_by(4) {
            // The ground there, from under the lid.
            s.stand_at(x as f32, 120.0, z as f32);
            let y = {
                let w = s.world();
                let p = V3::new(
                    w.players[0].pos.x,
                    Fx::from_int(120).sub(w.map_origin().y),
                    w.players[0].pos.z,
                );
                m(w.terrain().ground_under(p)) + m(w.map_origin().y)
            };
            if y < 0.0 {
                continue;
            }
            check(&mut s, "land", x as f32, y + 0.05, z as f32);
        }
    }
    println!("hits {hits}");
}
