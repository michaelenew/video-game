//! Cut H: an egg fed to a morph that has eaten starts it over, so it is
//! asked twice (`yes`). Its own file: it sets the hunger knob, which is the
//! process's.

use play::Session;
use sim::oven::{Scalar, set_scalar};

#[test]
fn an_egg_restarts_a_fed_morph_only_when_told_yes() {
    set_scalar(Scalar::MorphFight, 1);
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    for (x, z) in [
        (-34.0, 82.0),
        (-33.0, 84.0),
        (-42.0, 83.0),
        (-41.0, 80.0),
        (-39.0, 83.0),
        (-36.0, 82.0),
    ] {
        for _ in 0..3 {
            s.run(&format!("do goto {x} {z}"));
        }
    }
    assert!(s.run("feed tooth").contains("The bars give way"));
    for _ in 0..4 {
        s.run("do goto -5 110 30s");
    }
    // A blow on anything makes it hungry (one blow is enough here).
    let mut said = String::new();
    for _ in 0..30 {
        s.run("do attack c8 5s");
        s.run("do attack c7 5s");
        said = s.run("feed egg");
        if !said.contains("not hungry yet") {
            break;
        }
    }
    assert!(said.starts_with("error restarts_it"), "{said}");
    assert!(said.contains("feed ") && said.contains(" yes"), "{said}");
    let again = s.run("feed egg yes");
    assert!(again.contains("starts over as a young hornback"), "{again}");
}
