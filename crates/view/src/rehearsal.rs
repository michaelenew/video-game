//! Framing for the opening recording, separate from all eight input streams.
//! The Recruit runs for the cart facing away from the first sweep. Follow
//! the beast from the Recruit's shoulder during that flight, the roll from
//! above the deck, then frame the Elementalist and trap together.
use sim::breed::quarry::{self, Doing, Tail};
use sim::scene::{ELEMENTALIST, RECRUIT};
use sim::{Fx, Input, V3, World, aim, math, moves};

/// Return a camera look only. The fight must advance with the original inputs.
pub fn recruit_look(w: &World, recorded: Input) -> Input {
    let body = &w.bred.live[0];
    if !quarry::is(body) {
        return recorded;
    }
    let tail = Tail::of(body);
    let at = if matches!(tail.doing(), Doing::Burst | Doing::Loom | Doing::Sweep)
        && w.cart.lashed & (1 << RECRUIT) == 0
    {
        body.pos().add(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO))
    } else {
        return recorded;
    };
    let p = &w.players[RECRUIT];
    let delta = at.sub(p.pos);
    let yaw = math::atan2_turns(delta.z, delta.x).raw() as u16;
    let pitch = aim::look_onto_closely(p.pos, yaw, p.aloft, p.clear, at);
    Input::looking_at(0, yaw, pitch)
}

/// Two inserts over the cart. Turning the Recruit alone leaves the mast
/// across the fight. Follow Maren and the tail through the roll, then
/// on the next approach hold ridge and plate together until the pin.
pub fn cart_shot(w: &World) -> Option<(V3, V3)> {
    if !w.cart.there
        || !quarry::is(&w.bred.live[0])
        || w.players.map(|p| p.class) != sim::scene::CLASSES
    {
        return None;
    }
    let caster = &w.players[ELEMENTALIST];
    let phase = Tail::of(&w.bred.live[0]).doing();
    let eye = w.players[RECRUIT]
        .pos
        .add(V3::new(Fx::ZERO, Fx::from_int(7), Fx::from_int(3)));
    if matches!(phase, Doing::RollBack | Doing::RollOn) {
        let maren = w.players[sim::scene::MAREN]
            .pos
            .add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
        let plate = quarry::pieces(&w.bred.live[0])[sim::scene::PLATE].at;
        return Some((eye, maren.add(plate.sub(maren).scale(Fx::ratio(1, 2)))));
    }
    let casting = (phase == Doing::Slam
        && caster.action.attack_kind() == moves::ability(caster.class))
        || w.effects.iter().flatten().any(|e| {
            e.kind == sim::effects::EffectKind::Vise && e.age <= e.vise_slam().saturating_add(6)
        });
    if !casting || !matches!(phase, Doing::Slam | Doing::Held) {
        return None;
    }
    let hand = caster.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
    let plate = quarry::pieces(&w.bred.live[0])[sim::scene::GRIPPED].at;
    let centre = hand.add(plate.sub(hand).scale(Fx::ratio(1, 2)));
    Some((eye, centre))
}
