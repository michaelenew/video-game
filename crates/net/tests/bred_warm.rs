//! A world taken in by bytes builds the Underfall's creatures before its first
//! awake frame, not inside it (`sim::breed::world::warm_for`).

use sim::breed::world;
use sim::{Class, World};

#[test]
fn a_world_off_the_wire_arrives_with_its_creatures_built() {
    let bytes = {
        let w = World::bred_hunt([Class::Champion; 2], 23, 6);
        net::raw::world_bytes(&w)
    };
    // A fresh thread has built nothing: this is a newcomer's machine.
    let warm = std::thread::spawn(move || {
        assert!(!world::is_warm(), "a fresh thread starts cold");
        let w = net::raw::world_from(&bytes).expect("a world");
        assert!(w.bred.on);
        world::is_warm()
    })
    .join()
    .unwrap();
    assert!(warm, "taking a world in left the dozen unbuilt");
}
