//! Does the opening's tail (the Underfall quarry, `breed::quarry`) ever floor
//! a fighter? Each class, the Recruit too, stands heedless (never dodges,
//! jumps or steps aside) and trades with it; `downed` counts the frames a
//! fighter goes from on their feet to airborne-from-a-blow.
use hunt::quarry::{self, How};
use sim::Class;

fn main() {
    for class in sim::class::MOVERS.into_iter().chain([Class::Recruit]) {
        let (mut taken, mut downed, mut down_frames, mut lost) = (0, 0, 0, 0);
        for seed in 1..=6u32 {
            for standoff in [14, 20] {
                let how = How {
                    heedless: true,
                    ..How::default()
                };
                let f = quarry::play(class, how, seed, standoff, 10800);
                taken += f.taken;
                downed += f.downed;
                down_frames += f.down_frames;
                lost += f.lost as u32;
            }
        }
        println!(
            "{class:?}: 12 fights, damage taken {taken}, floored {downed} times, {down_frames} frames not free, died in {lost}"
        );
    }
}
