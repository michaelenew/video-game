//! The recruit's two encounters with the back below the basin (intro script,
//! scene 3). The same line twice, under the bank first, then through it.
//! Both use the head in the snapshot. No second timer to rewind or sync.

use super::{Fx, Heave, Knot, ONE, PIT_LINE, cm, eased, length, mul};

pub(super) const SPEED: i32 = 1000;
pub(super) const LEAD: i32 = SPEED * 360;
fn warning_offset() -> i64 {
    cm(SPEED * crate::tuning::pit_warning_lead())
}
pub(super) const PULSE_FRAMES: i64 = 180;

// Dry ground west of the water. A low way across the final ridge near
// either end leaves the path along the water's edge open.
pub(super) const BANK: [Knot; 5] = [
    Knot {
        x: -12400,
        z: 24300,
        high: 120,
        wide: 1000,
    },
    Knot {
        x: -9800,
        z: 24500,
        high: 550,
        wide: 1600,
    },
    Knot {
        x: -6800,
        z: 25400,
        high: 760,
        wide: 1900,
    },
    Knot {
        x: -3200,
        z: 25400,
        high: 660,
        wide: 1800,
    },
    Knot {
        x: -800,
        z: 26100,
        high: 120,
        wide: 900,
    },
];

impl Heave {
    /// Only the first swell and the final upheaval affect the ground.
    pub(crate) fn pit_quiet(&self) -> bool {
        if self.line != PIT_LINE || self.head >= 0 {
            return false;
        }
        let front = self.head as i64 + warning_offset();
        (front < 0 || front > length(PIT_LINE).raw() as i64 + cm(SPEED * 4))
            && self.pit_rumble() == Fx::ZERO
    }

    /// **How many frames since the Recruit woke in the pit**: the head's own
    /// clock read back (it starts `lead` short of the line and goes a frame's
    /// step each frame), so nothing is kept for it. `None` on any other line,
    /// and before the head has begun. It stops counting where the head
    /// reaches the line's end (`Heave::advance`), some minutes in.
    pub fn pit_age(&self) -> Option<u32> {
        if self.line != PIT_LINE {
            return None;
        }
        let line = self.the_line()?;
        let step = cm(line.speed) * crate::DT.raw() as i64 / ONE;
        let since = self.head as i64 + cm(line.lead);
        (step > 0 && since >= 0).then(|| (since / step) as u32)
    }

    pub(super) fn pulse_age(&self, from: i64) -> Option<i64> {
        let distance = self.head as i64 + warning_offset() - from;
        if distance < 0 {
            return None;
        }
        let age = distance * crate::TICK_HZ as i64 / cm(SPEED);
        (age < PULSE_FRAMES).then_some(age)
    }

    /// Strength of the two warnings, ramping over the four seconds before
    /// the animal reaches the bank and fading as it leaves.
    pub fn pit_rumble(&self) -> Fx {
        if self.line != PIT_LINE {
            return Fx::ZERO;
        }
        let envelope = |front: i64| {
            let before = front + cm(SPEED * 4);
            let after = length(PIT_LINE).raw() as i64 - front;
            eased((before.min(after) * ONE / cm(SPEED * 4)).clamp(0, ONE))
        };
        Fx::from_raw(
            (envelope(self.head as i64 + warning_offset()) / 2 + envelope(self.head as i64)) as i32,
        )
    }

    /// The crest opens after the head passes. A stretch of plated back
    /// follows through, then sinks while the plates stay in the air.
    pub fn pit_back(&self, at: Fx) -> Fx {
        if self.line != PIT_LINE {
            return Fx::ZERO;
        }
        let behind = self.head as i64 - at.raw() as i64;
        let up = eased(((behind - cm(600)) * ONE / cm(1200)).clamp(0, ONE));
        let down = eased(((cm(6100) - behind) * ONE / cm(2000)).clamp(0, ONE));
        let edge = eased(
            ((length(PIT_LINE).raw() as i64 - cm(6100) - at.raw() as i64) * ONE / cm(900))
                .clamp(0, ONE),
        );
        Fx::from_raw(mul(mul(up, down), edge) as i32)
    }
}
