//! A caster should win by catching the quarry as it recovers. Even a
//! successful test is misleading if most damage is chip through the guard.
use hunt::bred::{BredPlan, stood_up};
use sim::breed::{homes::FIRST_HUNT, world};
use sim::{Class, Fx, Input, World, arena::ArenaId, input::Travel, salvage::Carry};

fn hunt(retry: bool) {
    // A staged graduation. Take the same road as a hunter leaving the camp.
    let mut w = World::versus_in([Class::Elementalist; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::MORPH)]);
    w.players[0].kit = Carry::GRADUATED;
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());

    let mut plan = BredPlan::new(0, FIRST_HUNT, 1);
    let mut guarded = 0;
    let mut exposed = 0;
    let mut active = !retry;
    let mut start = w.frame;
    for _ in 0..360 * 60 {
        let p = w.players[0];
        let Some(i) = w.bred.slot_of(FIRST_HUNT) else {
            let to = w.harrow_saddle().sub(p.pos);
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            w.advance([Input::looking_at(Input::W, yaw, 0)]);
            continue;
        };
        let before = w.bred.live[i];
        let input = if active {
            plan.watch(&w);
            plan.act(&w)
        } else {
            // Deliberately take the first loss by walking into range.
            let d = before.pos().sub(p.pos);
            let keys = if d.flat_len() > Fx::from_int(4) {
                Input::W
            } else {
                0
            };
            Input::looking_at(keys, sim::math::atan2_turns(d.z, d.x).raw() as u16, 0)
        };
        w.advance([input.player_controls()]);
        if stood_up(&p, &w.players[0]) {
            assert!(!active, "defeated while fighting");
            active = true;
            start = w.frame;
            continue;
        }
        if !active {
            continue;
        }
        let after = w.bred.live[i];
        let damage = i32::from(before.health - after.health).max(0);
        if world::open(&before) || world::open(&after) {
            exposed += damage;
        } else {
            guarded += damage;
        }
        if w.first_hunt_won() {
            println!(
                "retry={retry}, {} frames. {exposed} in openings, {guarded} guarded.",
                w.frame - start
            );
            assert!(exposed > guarded, "most damage missed the openings");
            return;
        }
    }
    panic!("caster failed to clear the hunt");
}

#[test]
fn caster_uses_the_first_quarrys_openings() {
    hunt(false);
    hunt(true);
}
