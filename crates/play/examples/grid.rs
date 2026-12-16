use sim::fixed::Fx;
use sim::math::V3;
fn main() {
    let mut s = play::Session::new();
    s.run("start underfall-b");
    let w = s.world();
    let t = w.terrain();
    for k in 0..=24 {
        let z = 24 - k * 4;
        let mut row = format!("{z:4} ");
        for x in (-110..=70).step_by(4) {
            let p = V3::new(Fx::from_int(x), Fx::from_int(45), Fx::from_int(z));
            let y = t.floor_below(p).to_int();
            row.push(if y == 45 {
                '.'
            } else if y > 45 {
                '^'
            } else {
                'v'
            });
        }
        println!("{row}");
    }
}
