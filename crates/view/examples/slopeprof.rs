use sim::{Class, Fx, World};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x0, z0, dx, dz, n): (f32, f32, f32, f32, i32) = (
        a[1].parse().unwrap(),
        a[2].parse().unwrap(),
        a[3].parse().unwrap(),
        a[4].parse().unwrap(),
        a[5].parse().unwrap(),
    );
    let classes = [Class::Champion; sim::state::MAX_PLAYERS];
    let w = World::arrive(classes, Default::default(), sim::underfall::START, None, 1);
    let t = w.terrain();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    for i in 0..n {
        let (x, z) = (x0 + dx * i as f32, z0 + dz * i as f32);
        let h = t
            .relief_at(sim::atlas::lower_land(f(x), f(z)))
            .to_f32_for_render();
        let top = t
            .floor_below(sim::V3::new(f(x), f(60.0), f(z)))
            .to_f32_for_render();
        let h2 = t
            .relief_at(sim::atlas::lower_land(f(x + dx), f(z + dz)))
            .to_f32_for_render();
        let run = (dx * dx + dz * dz).sqrt();
        let slope = (h2 - h) / run;
        println!(
            "{:7.1} {:7.1}  h {:6.2} top {:6.2} slope {:5.2} {}",
            x,
            z,
            h,
            top,
            slope,
            if t.downhill(sim::atlas::lower_land(f(x), f(z))).is_some() {
                "STEEP"
            } else {
                ""
            }
        );
    }
}
