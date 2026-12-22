//! Why `do attack` at a gnawer one or two metres off looks nearly straight
//! down, and why the rig cannot fix it by aiming differently.
//!
//! `aim::stoop` (what lets a swing meet a knee-high body) needs the
//! crosshair's ray to pass through the body (`aim::stands_at`). The camera is a
//! boom over the shoulder, so at 1-2 m the ray passes through the body only
//! for a window of pitches a few degrees wide, all of them steeper than the
//! swing's 45 degree dead zone. Aiming "beyond" the body, or anywhere but at
//! it, misses it and the stoop is lost. This is the camera and aim model's, not
//! the rig's: the numbers are asserted here so a change there shows up.

use play::Session;
use sim::Input;
use sim::fixed::Fx;

#[test]
fn close_to_a_gnawer_only_a_steep_look_passes_through_it() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("do approach near 4s");
    let w = s.world();
    let me = w.players[0].pos;
    let sp = w.critters.sp();
    let foot = w
        .critters
        .iter()
        .filter(|c| c.alive())
        .map(|c| c.body(sp).foot)
        .min_by_key(|f| f.sub(me).flat_len().raw())
        .expect("a gnawer");
    let to = foot.sub(me);
    let gap = to.flat_len().raw() as f32 / 65536.0;
    assert!((0.8..2.6).contains(&gap), "gap {gap}");
    let yaw = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
    let stones = sim::stones::gather(&w.players);
    let ground = w.terrain();
    let scene = sim::aim::Scene {
        stones: &stones,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: &ground,
    };
    let through = |deg: i32| {
        let pitch = (-deg * 65536 / 360) as i16;
        let st = sim::aim::stands_at(0, Input::looking_at(0, yaw, pitch), &scene);
        st.at
            .is_some_and(|f| f.sub(foot).flat_len().raw() < Fx::from_int(1).raw())
    };
    let shallow = (0..=45).filter(|d| through(*d)).count();
    let steep = (46..=80).filter(|d| through(*d)).count();
    assert_eq!(
        shallow, 0,
        "a look inside the dead zone passes through it at {gap} m"
    );
    assert!(steep > 0, "no look at all passes through it at {gap} m");
}
