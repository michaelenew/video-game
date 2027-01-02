//! The recovery from a physical blow that takes a fighter's feet away.

use super::{Action, Fx, Hit, Input, Player, hazard::Underfoot, move_dir, t};

/// What a fighter can do about a knockdown on the next unfrozen tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ImpactRecovery {
    #[default]
    None,
    Airborne {
        can_recover: bool,
    },
    Prone {
        can_recover: bool,
    },
    Rising,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
enum Phase {
    #[default]
    None,
    Air,
    Floor,
    Rise,
}

/// Compact rollback state. The phase's ordinary countdown lives in HitStun.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Fall {
    phase: Phase,
    strength: u8,
    shift_held: bool,
    /// Just off a fall and not yet back on their feet: a blow wounds and
    /// flinches but cannot floor them again. Cleared by the first grounded,
    /// actionable frame (`Player::settle_wariness`), so a chain of heavy
    /// blows cannot deny every answer to the one before.
    pub(super) wary: bool,
}

use crate::oven::{self, Scalar};

pub(super) fn armour(p: &Player) -> Fx {
    let retained = 100 - i32::from(p.kit.worn());
    Fx::ratio(retained, 100)
}

pub(super) fn compress(v: Fx, knee: Fx) -> Fx {
    let knee = knee.max(Fx::ONE);
    if v <= knee {
        v
    } else {
        knee.add(knee.mul(v.sub(knee).div(v)))
    }
}

/// **How hard a blow floors a body of `weight`**, in eighths of an octave over
/// its threshold, or `None` below it: `impulse` (metres a second) held for
/// `hitstun` frames against `ImpactThreshold` x `weight` held for half a
/// second. One rule for a fighter (`Fall::from_hit`) and for a small bred
/// animal (`thrown_strength`), so a tuning of the threshold moves both.
fn strength_of(impulse: Fx, hitstun: u16, weight: Fx) -> Option<u8> {
    let threshold = Fx::from_raw(oven::scalar(Scalar::ImpactThreshold))
        .mul(weight)
        .max(Fx::ONE);
    // Compare speed x ticks in one division. Rounding the frame share
    // first makes an exact threshold depend on how it was factored.
    let delivered = u64::from(impulse.raw() as u32) * u64::from(hitstun);
    let required = u64::from(threshold.raw() as u32) * u64::from(crate::TICK_HZ / 2);
    if delivered < required {
        return None;
    }
    // Each doubling adds one octave. Interpolate within it so two
    // neighbours do not jump a whole grade at a power of two.
    let raw = ((delivered << crate::fixed::FRAC_BITS) / required).min(i32::MAX as u64) as u32;
    let octave = raw.ilog2() - crate::fixed::FRAC_BITS;
    let base = 1 << raw.ilog2();
    let eighths = (u64::from(raw - base) * 8 / u64::from(base)) as u32;
    Some((octave * 8 + eighths) as u8)
}

/// **A small bred animal's fall** (`breed::world::Pool::throw`): the strength a
/// blow of `impulse` held `hitstun` frames has against a body of `weight`
/// (its height over a fighter's), or `None` if it does not throw it.
pub(crate) fn thrown_strength(impulse: Fx, hitstun: u16, weight: Fx) -> Option<u8> {
    strength_of(impulse, hitstun, weight)
}

/// The velocity a thrown animal leaves at, flat and up: a fighter's launch.
pub(crate) fn thrown_launch(strength: u8, shove: Fx, lift: Fx) -> (Fx, Fx) {
    Fall {
        phase: Phase::Air,
        strength,
        shift_held: false,
        wary: false,
    }
    .launch(shove, lift)
}

/// How long a thrown animal lies (frames), and then takes to stand: the
/// fighter's `land_impact` window and `ImpactRise`.
pub(crate) fn thrown_lying(strength: u8) -> (u16, u16) {
    let fall = Fall {
        phase: Phase::Floor,
        strength,
        shift_held: false,
        wary: false,
    };
    (
        Fall::prone_window().saturating_add(fall.air_lock() / 2),
        oven::scalar(Scalar::ImpactRise).max(1) as u16,
    )
}

impl Fall {
    /// Off a fall, not yet back on their feet.
    pub(super) fn wary() -> Self {
        Self {
            wary: true,
            ..Self::default()
        }
    }

    pub(super) fn active(self) -> bool {
        self.phase != Phase::None
    }

    pub(super) fn bits(self) -> u32 {
        self.phase as u32
            | (u32::from(self.strength) << 8)
            | (u32::from(self.shift_held) << 16)
            | (u32::from(self.wary) << 17)
    }

    pub(super) fn from_hit(p: &Player, hit: &Hit, armour: Fx) -> Option<Self> {
        // A spike has a landing of its own. Hooks, holds, wards, and damage
        // without a physical impulse cannot throw somebody off their feet.
        if !hit.interrupts
            || !hit.floors
            || hit.damage <= 0
            || hit.grabs > 0
            || hit.knockback < Fx::ZERO
            || hit.launch < Fx::ZERO
            || p.health <= 0
            || p.aboard()
            || p.swimming()
            || matches!(p.action, Action::Stagger { .. })
            || p.impact.wary
        {
            return None;
        }
        let impulse = hit.knockback.max(hit.launch).mul(armour);
        let weight = t::weight_of(p.class);
        let strength = strength_of(impulse, hit.hitstun, weight)?;
        Some(Self {
            phase: Phase::Air,
            strength,
            shift_held: true,
            wary: false,
        })
    }

    /// An ordinary launch keeps its authored velocity. Above the knee each
    /// extra unit buys less distance, approaching twice the knee.
    pub(super) fn launch(self, shove: Fx, lift: Fx) -> (Fx, Fx) {
        // Stronger blows add up to one more base lift over three doublings.
        let base = oven::scalar(Scalar::ImpactLift);
        let steps = i32::from(self.strength.min(24)) / 3;
        let turnover = t::jump_speed().mul(Fx::ratio(base * (8 + steps), 800));
        (
            compress(shove, t::dodge_speed()),
            compress(lift.max(turnover), t::jump_speed()),
        )
    }

    pub(super) fn begin(self, p: &mut Player, lift: Fx) {
        p.impact = self;
        p.air_stall = 0;
        p.jump_hold = 0;
        p.space_ago = u8::MAX;
        p.wall_press = 0;
        // The same upper limit returns control on a fall with no floor,
        // even when the blow is too severe to right above level ground.
        let mut frames = self.air_lock() + crate::TICK_HZ as u16 / 2;
        if self.strength >= 16 {
            // Reserve the level-floor flight before applying the cliff
            // failsafe. Light classes accelerate and descend more slowly.
            let mobility = p.class.mobility();
            let gravity = t::gravity().mul(mobility.gravity).abs().max(Fx::ONE);
            let terminal = t::fall_cap()
                .mul(mobility.fall_cap)
                .mul(crate::dual::fall_scale(p))
                .abs()
                .max(Fx::ONE);
            let rising = lift.div(gravity);
            let falling = if lift <= terminal {
                rising
            } else {
                // The fall reaches terminal speed before returning to
                // launch height. Integrate the accelerating and capped legs.
                let h = lift.mul(rising).sub(terminal.mul(terminal.div(gravity)));
                terminal.div(gravity).add(h.div(terminal.add(terminal)))
            };
            let hz = crate::TICK_HZ as i32;
            let arc = rising.add(falling).mul(Fx::from_int(hz)).to_int() + 2;
            frames = frames.max(arc.clamp(1, 3 * hz) as u16);
        }
        p.stun_total = frames;
        p.action = Action::HitStun { left: frames };
    }

    fn air_lock(self) -> u16 {
        let base = oven::scalar(Scalar::ImpactLock);
        let per_octave = oven::scalar(Scalar::ImpactOctave);
        (base + i32::from(self.strength) * per_octave / 8).clamp(1, crate::TICK_HZ as i32) as u16
    }

    fn prone_window() -> u16 {
        oven::scalar(Scalar::ImpactProne).max(1) as u16
    }
}

impl Player {
    pub(super) fn fallen_height(&self) -> Option<Fx> {
        let down = || t::body_radius().add(t::body_radius());
        match self.impact_recovery() {
            ImpactRecovery::Prone { .. } => Some(down()),
            ImpactRecovery::Rising => {
                let elapsed = self.stun_total.saturating_sub(self.action.frames_left());
                let progress = Fx::ratio(i32::from(elapsed), i32::from(self.stun_total.max(1)));
                Some(down().add(t::body_height().sub(down()).mul(progress)))
            }
            _ => None,
        }
    }

    pub(super) fn below_high_attack(&self) -> bool {
        self.crouching
            || self.impact.active()
                && self
                    .fallen_height()
                    .is_some_and(|h| h <= t::body_height().mul(t::crouch_height_scale()))
    }

    pub fn impact_recovery(&self) -> ImpactRecovery {
        let Action::HitStun { left } = self.action else {
            return ImpactRecovery::None;
        };
        match self.impact.phase {
            Phase::None => ImpactRecovery::None,
            Phase::Air => ImpactRecovery::Airborne {
                can_recover: self.impact.strength < 16
                    && self.stun_total.saturating_sub(left) >= self.impact.air_lock(),
            },
            Phase::Floor => ImpactRecovery::Prone {
                can_recover: left <= Fall::prone_window(),
            },
            Phase::Rise => ImpactRecovery::Rising,
        }
    }

    /// How many frames the recovery window has been open -- 0 on the frame
    /// it opens -- or `None` while `can_recover` is false (or there is no
    /// fall). Derived from the same countdowns as
    /// [`Player::impact_recovery`], so it is in the snapshot already: what
    /// the picture's "you can act now" cue reads, and the only thing it reads.
    pub fn recovery_open_for(&self) -> Option<u16> {
        let Action::HitStun { left } = self.action else {
            return None;
        };
        match self.impact_recovery() {
            ImpactRecovery::Airborne { can_recover: true } => Some(
                self.stun_total
                    .saturating_sub(left)
                    .saturating_sub(self.impact.air_lock()),
            ),
            ImpactRecovery::Prone { can_recover: true } => {
                Some(Fall::prone_window().saturating_sub(left))
            }
            _ => None,
        }
    }

    /// The first frame on their feet and free ends the wariness.
    pub(super) fn settle_wariness(&mut self) {
        if self.impact.wary && self.grounded && matches!(self.action, Action::Free) {
            self.impact = Fall::default();
        }
    }

    pub(super) fn land_impact(&mut self) {
        self.impact.phase = Phase::Floor;
        let frames = Fall::prone_window().saturating_add(self.impact.air_lock() / 2);
        self.stun_total = frames;
        self.action = Action::HitStun { left: frames };
        self.space_ago = u8::MAX;
        self.wall_press = 0;
    }

    pub(super) fn finish_impact(&mut self) {
        self.impact = Fall::wary();
        self.taken = 0;
        self.action = Action::Free;
        self.space_ago = u8::MAX;
        self.wall_press = 0;
    }

    /// Returns the action for this tick so a recovery input cannot also
    /// spend a class move or begin an attack. Ground takeoff still uses the
    /// ordinary jump later in the frame, including the surface underfoot.
    pub(super) fn step_impact(
        &mut self,
        input: Input,
        jump: bool,
        foot: Underfoot,
    ) -> Option<Action> {
        let phase = self.impact_recovery();
        if phase == ImpactRecovery::None {
            return None;
        }
        let shift = input.has(Input::SHIFT);
        let roll = shift && !self.impact.shift_held;
        self.impact.shift_held = if self.class == crate::class::Class::Recruit {
            self.kit.holding_dodge()
        } else {
            shift
        };
        self.space_ago = u8::MAX;
        self.wall_press = 0;
        let left = self.action.frames_left();
        match phase {
            ImpactRecovery::Airborne { can_recover } if jump && can_recover || left <= 1 => {
                self.finish_impact();
                Some(Action::Free)
            }
            ImpactRecovery::Prone { can_recover: true }
                if jump && self.grounded && foot.jump > Fx::ZERO =>
            {
                self.finish_impact();
                self.space_ago = 0;
                Some(Action::Free)
            }
            ImpactRecovery::Prone { can_recover: true }
                if roll
                    && self.grounded
                    && foot.dodge > Fx::ZERO
                    && input.move_axis() != (0, 0) =>
            {
                let (x, z) = input.move_axis();
                let dir = move_dir(input.aim_turns(), x, z);
                self.finish_impact();
                Some(super::ground_roll(self, dir, foot.dodge))
            }
            ImpactRecovery::Prone { .. } if left <= 1 => {
                self.impact.phase = Phase::Rise;
                self.stun_total = oven::scalar(Scalar::ImpactRise).max(1) as u16;
                Some(Action::HitStun {
                    left: self.stun_total,
                })
            }
            ImpactRecovery::Rising if left <= 1 => {
                self.finish_impact();
                Some(Action::Free)
            }
            _ => Some(Action::HitStun {
                left: left.saturating_sub(1),
            }),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/support/impact.rs"]
mod tests;
