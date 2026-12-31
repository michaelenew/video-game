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
}

use crate::oven::{self, Scalar};

pub(super) fn armour(p: &Player) -> Fx {
    Fx::ratio(100 - i32::from(p.kit.worn()), 100)
}

pub(super) fn compress(v: Fx, knee: Fx) -> Fx {
    let knee = knee.max(Fx::ONE);
    if v <= knee {
        v
    } else {
        knee.add(knee.mul(v.sub(knee).div(v)))
    }
}

impl Fall {
    pub(super) fn active(self) -> bool {
        self.phase != Phase::None
    }

    pub(super) fn bits(self) -> u32 {
        self.phase as u32 | (u32::from(self.strength) << 8) | (u32::from(self.shift_held) << 16)
    }

    pub(super) fn from_hit(p: &Player, hit: &Hit, armour: Fx) -> Option<Self> {
        // A spike has a landing of its own. Hooks, holds, wards, and damage
        // without a physical impulse cannot throw somebody off their feet.
        if !hit.interrupts
            || hit.damage <= 0
            || hit.grabs > 0
            || hit.knockback < Fx::ZERO
            || hit.launch < Fx::ZERO
            || p.health <= 0
            || p.aboard()
            || p.swimming()
            || matches!(p.action, Action::Stagger { .. })
        {
            return None;
        }
        let impulse = hit.knockback.max(hit.launch).mul(armour);
        let weight = t::weight_of(p.class).max(Fx::ratio(1, 4));
        let threshold = Fx::from_raw(oven::scalar(Scalar::ImpactThreshold))
            .mul(weight)
            .max(Fx::ONE);
        // Compare speed × ticks in one division. Rounding the frame share
        // first makes an exact threshold depend on how it was factored.
        let delivered = u64::from(impulse.raw() as u32) * u64::from(hit.hitstun);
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
        Some(Self {
            phase: Phase::Air,
            strength: (octave * 8 + eighths) as u8,
            shift_held: true,
        })
    }

    /// An ordinary launch keeps its authored velocity. Above the knee each
    /// extra unit buys less distance, approaching twice the knee.
    pub(super) fn launch(self, shove: Fx, lift: Fx) -> (Fx, Fx) {
        let turnover = t::jump_speed().mul(Fx::ratio(8 + i32::from(self.strength.min(24)) / 3, 20));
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

    pub(super) fn land_impact(&mut self) {
        self.impact.phase = Phase::Floor;
        let frames = Fall::prone_window().saturating_add(self.impact.air_lock() / 2);
        self.stun_total = frames;
        self.action = Action::HitStun { left: frames };
        self.space_ago = u8::MAX;
        self.wall_press = 0;
    }

    pub(super) fn finish_impact(&mut self) {
        self.impact = Fall::default();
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
mod tests {
    use super::*;
    use crate::{Class, V3};

    fn blow(speed: Fx) -> Hit {
        Hit {
            damage: 1,
            hitstun: 20,
            blockstun: 0,
            knockback: speed,
            launch: Fx::ZERO,
            grabs: 0,
            by: super::super::QUARRY,
            dir: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
            blocked: false,
            parried: false,
            interrupts: true,
        }
    }

    #[test]
    fn exact_force_boundaries_do_not_round_down() {
        let p = Player::new(Class::Champion);
        let strength = |v| Fall::from_hit(&p, &blow(v), Fx::ONE).map(|f| f.strength);
        let unit = Fx::from_raw(1);
        let threshold = Fx::from_int(12);
        let forced = Fx::from_int(48);
        assert_eq!(strength(threshold.sub(unit)), None);
        assert_eq!(strength(threshold), Some(0));
        assert_eq!(strength(threshold.add(unit)), Some(0));
        assert_eq!(strength(forced.sub(unit)), Some(15));
        assert_eq!(strength(forced), Some(16));
        assert_eq!(strength(forced.add(unit)), Some(16));
        let mut enormous = blow(Fx::MAX);
        enormous.hitstun = u16::MAX;
        assert!(Fall::from_hit(&p, &enormous, Fx::ONE).unwrap().strength >= 16);
    }

    fn tick(p: &mut Player, jump: bool) {
        p.action = p
            .step_impact(Input::default(), jump, Underfoot::CLEAR)
            .unwrap();
    }

    #[test]
    fn the_prone_window_and_the_rise_spend_exactly_their_frame_counts() {
        let mut p = Player::new(Class::Champion);
        p.grounded = true;
        p.land_impact();
        for _ in 0..p.impact.air_lock() / 2 {
            assert_eq!(
                p.impact_recovery(),
                ImpactRecovery::Prone { can_recover: false }
            );
            tick(&mut p, false);
        }
        for left in (1..=Fall::prone_window()).rev() {
            assert_eq!(p.action.frames_left(), left);
            assert_eq!(
                p.impact_recovery(),
                ImpactRecovery::Prone { can_recover: true }
            );
            if left == 1 {
                let mut last_chance = p;
                tick(&mut last_chance, true);
                assert_eq!(last_chance.action, Action::Free);
            }
            tick(&mut p, false);
        }
        for left in (1..=oven::scalar(Scalar::ImpactRise) as u16).rev() {
            assert_eq!(p.action.frames_left(), left);
            assert_eq!(p.impact_recovery(), ImpactRecovery::Rising);
            tick(&mut p, false);
        }
        assert_eq!(p.action, Action::Free);
    }

    #[test]
    fn one_tick_phases_transition_on_their_first_tick() {
        let mut p = Player::new(Class::Champion);
        for phase in [Phase::Floor, Phase::Rise, Phase::Air] {
            p.impact.phase = phase;
            p.stun_total = 1;
            p.action = Action::HitStun { left: 1 };
            tick(&mut p, false);
            if phase == Phase::Floor {
                assert_eq!(p.impact_recovery(), ImpactRecovery::Rising);
            } else {
                assert_eq!(p.action, Action::Free);
            }
        }
    }
    fn flat_world(class: Class) -> crate::World {
        let mut world = crate::World::with_classes([class, Class::Champion]);
        world.players[0].pos = V3::new(Fx::from_int(-6), Fx::ZERO, Fx::from_int(8));
        world.advance([Input::default(); 2]);
        assert!(world.players[0].grounded);
        world
    }

    #[test]
    fn forced_flights_reach_flat_ground_before_the_cliff_failsafe() {
        for class in crate::class::ALL_CLASSES {
            for health_divisor in [1, 4] {
                let mut world = flat_world(class);
                let p = &mut world.players[0];
                p.health /= health_divisor;
                let mut hit = blow(Fx::from_int(30));
                hit.by = 1;
                hit.launch = Fx::from_int(30);
                hit.hitstun = 60;
                // Hold the horizontal coordinate fixed to measure a full
                // arc to level ground for each class and health swell.
                hit.dir = V3::ZERO;
                super::super::apply_hit(p, hit);
                assert!(p.impact.strength >= 16);
                assert!(p.stun_total <= 180);
                let mut landed = false;
                for _ in 0..180 {
                    world.advance([Input::default(); 2]);
                    match world.players[0].impact_recovery() {
                        ImpactRecovery::Airborne { can_recover: false } => (),
                        ImpactRecovery::Prone { .. } => {
                            landed = true;
                            break;
                        }
                        other => panic!(
                            "{class:?} at 1/{health_divisor} health recovered above the floor: {other:?}"
                        ),
                    }
                }
                assert!(landed);
            }
        }
    }

    #[test]
    fn an_air_hammer_replaces_the_tumble_and_the_ground_collects_the_spike() {
        let mut world = flat_world(Class::Champion);
        let p = &mut world.players[0];
        super::super::apply_hit(p, blow(Fx::from_int(48)));
        assert!(matches!(
            p.impact_recovery(),
            ImpactRecovery::Airborne { .. }
        ));
        p.pos.y = Fx::from_int(2);
        let mut spike = blow(Fx::ZERO);
        spike.launch = Fx::from_int(-20);
        super::super::apply_hit(p, spike);
        assert_eq!(p.impact_recovery(), ImpactRecovery::None);
        assert_eq!(p.vel.y, spike.launch);
        assert_eq!(p.slam, spike.launch.abs());
        let before = p.health;
        for _ in 0..30 {
            world.advance([Input::default(); 2]);
            if world.players[0].grounded {
                break;
            }
        }
        let p = &world.players[0];
        assert!(p.grounded && p.health < before);
        assert!(matches!(p.action, Action::Stagger { .. }));
    }

    #[test]
    fn losing_footing_releases_the_floor_pose_and_the_action_lock() {
        for phase in [Phase::Floor, Phase::Rise] {
            let mut world = flat_world(Class::Champion);
            let p = &mut world.players[0];
            // Prior snapshot reported support. On this tick collision finds
            // the floor well below the feet, as when a supporting stone ends.
            p.pos.y = Fx::from_int(3);
            p.impact.phase = phase;
            p.stun_total = 10;
            p.action = Action::HitStun { left: 8 };
            world.advance([Input::default(); 2]);
            let p = &world.players[0];
            assert!(!p.grounded);
            assert_eq!(p.impact_recovery(), ImpactRecovery::None);
            assert_eq!(p.action, Action::Free);
            assert_eq!(p.hurt_height(), t::body_height());
        }
    }
}
