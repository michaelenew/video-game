//! Replay a play log and say where the Brackenmaw is, which the agent cannot
//! see: `cargo run --release -p play --example peek -- FILE`.

fn main() {
    let path = std::env::args().nth(1).expect("a log file");
    let mut s = play::Session::new();
    for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
        s.replay(line);
    }
    let w = s.world();
    let o = w.map_origin();
    for m in w.monsters.iter().flatten() {
        println!(
            "t={} {} at {:.1},{:.1} hp {} phase {:?} doing {:?} looks {:?}; fighter at {:.1},{:.1}",
            w.frame,
            m.sp().name,
            m.pos.x.add(o.x).to_f32_for_render(),
            m.pos.z.add(o.z).to_f32_for_render(),
            m.health,
            sim::species::brackenmaw::take_phase(m),
            m.doing,
            sim::species::brackenmaw::looks(m),
            w.players[0].pos.x.add(o.x).to_f32_for_render(),
            w.players[0].pos.z.add(o.z).to_f32_for_render(),
        );
    }
    for m in sim::underfall::trail::marks(w) {
        println!(
            "mark {:?} at {:.1},{:.1}",
            m.kind,
            m.x as f32 / 100.0,
            m.z as f32 / 100.0
        );
    }
}
