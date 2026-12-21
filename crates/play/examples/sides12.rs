//! Round 12 SIDES: where the bot stops on the crag and lid-hole routes.
//! `cargo run --release -p play --example sides12 -- "go crag 90s" [asks]`
use play::Session;
use sim::fixed::Fx;
fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}
fn look_round(s: &mut Session) {
    for pitch in [0, 30, 60, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let cmd = a.first().cloned().unwrap_or("go crag 90s".into());
    let asks: u32 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(12);
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    if let (Some(x), Some(z)) = (a.get(2), a.get(3)) {
        let (x, z): (f32, f32) = (x.parse().unwrap(), z.parse().unwrap());
        let o = s.world().map_origin();
        let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        let p = sim::math::V3::new(f(x).sub(o.x), Fx::from_int(60).sub(o.y), f(z).sub(o.z));
        let y = m(s.world().terrain().ground_under(p).add(o.y));
        s.stand_at(x, y, z);
        s.run("step 2");
    }
    look_round(&mut s);
    for _ in 0..asks {
        let r = s.run(&cmd);
        let w = s.world();
        let (p, o) = (w.players[0].pos, w.map_origin());
        let last = r
            .lines()
            .rev()
            .find(|l| l.starts_with("woke:"))
            .unwrap_or(r.trim());
        println!(
            "at {:.1},{:.1} y {:.1} | {}",
            m(p.x.add(o.x)),
            m(p.z.add(o.z)),
            m(p.y.add(o.y)),
            last
        );
        if last.contains("unseen") {
            look_round(&mut s);
        }
        if last.contains("arrived") || last.contains("dead") {
            break;
        }
    }
}
