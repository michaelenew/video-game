//! **A colour for each of the five classes that move** (`sim::class::MOVERS`),
//! taken from what each is dressed in (`art/<class>/build.py`) and its magic,
//! and pushed far enough apart to be told at a glance. What the hunters at the camp on
//! the top of the climb wear, and what flares round a fighter who takes one
//! there. sRGB, each channel at or under one.

use sim::Class;

/// The class's colour. The Bulwark is offered nowhere these are used.
pub fn colour(class: Class) -> [f32; 3] {
    match class {
        Class::Champion | Class::Recruit => [0.22, 0.52, 1.0],
        Class::ShadowReaver => [0.66, 0.26, 0.95],
        Class::DualMage => [1.0, 0.86, 0.38],
        Class::Elementalist => [1.0, 0.42, 0.06],
        Class::BloodMage => [0.86, 0.04, 0.12],
        _ => [0.62, 0.60, 0.56],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_movers_are_told_apart() {
        let all = sim::class::MOVERS.map(colour);
        for (i, a) in all.iter().enumerate() {
            assert!(a.iter().all(|v| (0.0..=1.0).contains(v)));
            for b in &all[..i] {
                let apart: f32 = a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum();
                assert!(apart > 0.4, "{a:?} and {b:?}");
            }
        }
    }
}
