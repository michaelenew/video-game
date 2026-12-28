//! **The first hunt's quarry's body**: fresh seed 33:5 of the creature generator,
//! at 5 m (the owner picked it from eighteen on 2026-12-27: "somewhere between a
//! dinosaur and a mantis"; `docs/world/creatures/generator/calibration.md`).
//!
//! A frilled, four-legged hunter, a club tail, plates, teeth. It wears the flesh
//! gene (`Menace::flesh`), so the flesh rule gives it a muzzle, haunches and a
//! neck, and the collar rule (`build::flesh::collared`) gives a frilled body its
//! whole collar standing behind a heavier head, carried low, and a brow pair of
//! horns. The genes below are the generator's own; every look is a rule of the
//! builder, not a number here. Its coat is the one its genes give
//! (`look::brood::coat_of_genome`).

use super::{
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,
    Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,
    Swarm, Tail, TailTip, Tip,
};
use crate::fixed::Fx;

#[rustfmt::skip]
pub const GENOME: Genome = Genome {
    stance: Stance::Level, head: HeadKind::Raised,
    segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
    limbs: [
        Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(25531), girth: Fx::from_raw(40675) }),
        None,
        None,
        Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22365), girth: Fx::from_raw(43925) }),
    ],
    minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Ridge },
    sliders: Sliders { size: Fx::from_raw(36734), mass: Fx::from_raw(49131), pitch: Fx::from_raw(202), speed: Fx::from_raw(21167), reaction: Fx::from_raw(29022), aggression: Fx::from_raw(36537), tempo: Fx::from_raw(19991), guard: Fx::from_raw(2427) },
    form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
    mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
    organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
    menace: Menace {
        flesh: true,
        ..Menace::NONE
    },
};

/// **The genome as the generator drew it** (seed 33:5): the dark-made eyes the
/// search gave it, and no flesh gene. The hunt is in daylight, where an eye made
/// for the dark is blind (`senses::sees`), so [`GENOME`] has the one change a
/// mind needs, `dark: false`; its look is none of that, and its coat is worked
/// out from this (`look::brood::coat_of_genome`), so the colour the owner picked
/// stays.
pub const fn drawn() -> Genome {
    let mut g = GENOME;
    g.menace = Menace::NONE;
    g.mind.senses.dark = true;
    g
}
