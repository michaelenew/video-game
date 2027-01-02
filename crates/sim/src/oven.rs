//! The Oven: every tuned number in the game, live.
//!
//! Feel work is a loop — change a number, play it, change it again — and the
//! loop is only as fast as its slowest step. With the values compiled in, that
//! step is a rebuild, so in practice you change one number, wait, and lose the
//! comparison you were trying to make. The Oven makes the numbers runtime state
//! so the loop closes in a frame, and adds a **bake** that writes them back to
//! the repository so a session of tuning ends as a commit rather than as
//! something you have to remember and retype.
//!
//! ## Every knob is an `i32`
//!
//! Fixed-point values are stored as their raw 16.16 bits, frame counts as
//! frames, health as health. One representation means one store, one editor
//! widget and one file format for three hundred parameters that would otherwise
//! each need their own. `Unit` says how to read the integer back.
//!
//! ## Determinism
//!
//! These are *rules*, not state: they never change during a frame, so rollback
//! neither saves nor restores them. But two peers running different rules would
//! desync silently and look like a netcode bug, so the tuning hash is folded
//! into `World::checksum` — a mismatched Oven shows up immediately as a desync
//! rather than as a mystery.
//!
//! **In a match the Oven still moves** (2026-10-25): a knob moved is asked
//! for on the player's input, kept in the world ([`Edits`]) and laid over
//! the Oven the match began with before every frame ([`adopt`]), so both
//! machines run the new number from the same frame and a rollback runs the
//! old one where it was. Moved straight into the store, as training does,
//! one machine played a different game from the next frame on.

use crate::class::{Class, KITTED};
use crate::fixed::Fx;
use crate::keyed::{self, Key};
use crate::species::{self, Species, SpeciesId};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

use crate::tuned;

/// How to read a knob's integer back, and how to show it to a person.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    /// Raw 16.16 fixed point.
    Fixed,
    /// Whole frames at 60 Hz.
    Frames,
    /// A plain count.
    Int,
    /// 0–100.
    Percent,
    /// 0 or 1.
    Flag,
}

/// Raw helper for writing fixed-point bounds readably.
const fn fx(num: i32, den: i32) -> i32 {
    Fx::ratio(num, den).raw()
}

impl Unit {
    /// Render a raw value for a human, using integer arithmetic only.
    ///
    /// No `f32` anywhere in this crate, Oven included: `sim` is float-free as a
    /// determinism guarantee, and an editor is not a good enough reason to put
    /// the first one in. Converting for display is the palette's job; this
    /// exists so a baked file can carry a readable comment.
    pub fn show(self, raw: i32) -> String {
        match self {
            Unit::Fixed => {
                // Rounded on the magnitude. A shift floors, which rounds the
                // wrong way for negatives and turned -1.0 into "-1.001".
                let sign = if raw < 0 { "-" } else { "" };
                let m = ((raw as i64).abs() * 1000 + 32768) >> 16;
                let frac = format!("{:03}", m % 1000);
                let frac = frac.trim_end_matches('0');
                if frac.is_empty() {
                    format!("{sign}{}", m / 1000)
                } else {
                    format!("{sign}{}.{frac}", m / 1000)
                }
            }
            Unit::Flag => if raw != 0 { "on" } else { "off" }.to_string(),
            _ => raw.to_string(),
        }
    }
}

// ---------------------------------------------------------------------------
// Scalars: the universal rules
// ---------------------------------------------------------------------------

macro_rules! scalars {
    ($($variant:ident, $family:literal, $label:literal, $unit:ident, $lo:expr, $hi:expr;)*) => {
        /// A universal rule, applying to every fighter.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Scalar { $($variant,)* }

        impl Scalar {
            pub const ALL: &'static [Scalar] = &[$(Scalar::$variant,)*];
            /// Each knob's key in `tuned.rs`, by position.
            const IDENTS: &'static [&'static str] = &[$(stringify!($variant),)*];

            pub const fn family(self) -> &'static str {
                match self { $(Scalar::$variant => $family,)* }
            }

            pub const fn label(self) -> &'static str {
                match self { $(Scalar::$variant => $label,)* }
            }

            pub const fn unit(self) -> Unit {
                match self { $(Scalar::$variant => Unit::$unit,)* }
            }

            /// Sensible editing bounds, in raw units. Not correctness limits --
            /// the feel tests are what stop a value being wrong. These only keep
            /// a slider usable.
            pub const fn range(self) -> (i32, i32) {
                match self { $(Scalar::$variant => ($lo, $hi),)* }
            }
        }
    };
}

// **Where a new knob goes, here and in `view_knobs!`: beside its family,
// anywhere in the list.** `tuned.rs` is read by each knob's name (`keyed`), not
// by its position, so nothing here has to be appended; the many notes below
// that say "Appended" are from before that (2026-12-24). The same holds for
// `MoveField` and `AirField`. Add the knob, add `("Name", raw),` anywhere in
// its list in `tuned.rs`, and run `bake_tuning`. **A species' lists (`Common`,
// its own, `MonsterField` and the other rows) are still read by position and
// are still appended to.**
scalars! {
    MoveSpeed,        "Movement", "Walk speed",             Fixed,   fx(1,1),   fx(20,1);
    GuardMoveSpeed,   "Movement", "Walk speed, guarding",   Fixed,   0,         fx(10,1);
    CrouchMoveSpeed,  "Movement", "Walk speed, crouching",  Fixed,   0,         fx(10,1);
    TurnRate,         "Movement", "Turn rate",              Fixed,   fx(1,100), fx(1,1);
    GuardTurnRate,    "Movement", "Turn rate, guarding",    Fixed,   fx(1,100), fx(1,1);
    PokeMobility,     "Movement", "Poke mobility (%)",      Percent, 0,         100;
    HindranceDecay,   "Movement", "Hindrance decay per frame", Fixed, 0,        fx(1,1);
    JumpSpeed,        "Air",      "Takeoff speed",          Fixed,   fx(1,1),   fx(25,1);
    Gravity,          "Air",      "Gravity",                Fixed,   fx(-80,1), fx(-1,1);
    FallCap,          "Air",      "Terminal velocity",      Fixed,   fx(-60,1), fx(-1,1);
    JumpHoldGravity,  "Air",      "Gravity while held",     Fixed,   fx(1,10),  fx(1,1);
    JumpHoldFrames,   "Air",      "Sustain window",         Frames,  0,         60;
    AirAccel,         "Air",      "Air acceleration",       Fixed,   0,         fx(40,1);
    AirSpeedCap,      "Air",      "Air speed cap (x walk)", Fixed,   fx(1,1),   fx(4,1);
    GuardArcCos,      "Defence",  "Guard arc (cos)",        Fixed,   fx(-1,1),  fx(1,1);
    ParryWindow,      "Defence",  "Parry window",           Frames,  1,         20;
    ParryStagger,     "Defence",  "Parry stagger",          Frames,  1,         100;
    DodgeFrames,      "Defence",  "Dodge length",           Frames,  1,         60;
    DodgeIframes,     "Defence",  "Dodge invulnerability",  Frames,  0,         60;
    DodgeSpeed,       "Defence",  "Dodge speed",            Fixed,   fx(1,1),   fx(40,1);
    AirDodgeFrames,   "Defence",  "Airdodge length",        Frames,  1,         60;
    AirDodgeSpeed,    "Defence",  "Airdodge speed",         Fixed,   fx(1,1),   fx(40,1);
    BodyRadius,       "Body",     "Body radius",            Fixed,   fx(1,10),  fx(2,1);
    BodyHeight,       "Body",     "Body height",            Fixed,   fx(1,2),   fx(4,1);
    CrouchHeightScale,"Body",     "Crouch height (x)",      Fixed,   fx(1,10),  fx(1,1);
    CastHeight,       "Body",     "Cast height",            Fixed,   fx(1,10),  fx(4,1);
    MaxHealth,        "Match",    "Max health",             Int,     100,       5000;
    RoundOverFrames,  "Match",    "Round-over pause",       Frames,  30,        600;
    AirStallDamp,     "Air",      "Aerial hang damping",    Fixed,   0,         fx(1,1);
    AirAttackBoost,   "Air",      "Aerial poke boost",      Fixed,   0,         fx(10,1);
    JumpReleaseCut,   "Air",      "Rise kept on release",   Fixed,   fx(1,10),  fx(1,1);
    EffectTickFrames, "Effects",  "Damage tick interval",   Frames,  1,         60;
    PillarBaseRadiusStart, "Effects", "Pillar base radius, new",  Fixed, fx(1,10), fx(6,1);
    PillarBaseRadius, "Effects",  "Pillar base radius, grown", Fixed, fx(1,10), fx(6,1);
    PillarBaseHeight, "Effects",  "Pillar base height",     Fixed,   fx(1,10),  fx(4,1);
    PillarRadiusStart,"Effects",  "Pillar column radius, new", Fixed, fx(1,10), fx(6,1);
    PillarColumnRadius,"Effects", "Pillar column radius, grown", Fixed, fx(1,10), fx(6,1);
    PillarHeightStart,"Effects",  "Pillar height, new",     Fixed,   fx(1,10),  fx(20,1);
    PillarHeight,     "Effects",  "Pillar height, grown",   Fixed,   fx(1,10),  fx(20,1);
    PillarLife,       "Effects",  "Pillar lifetime",        Frames,  10,        600;
    // The spike's radius, lifetime and drain went with the drain field: it
    // is a one-event spike now, sized by the move's own disc or the pool it
    // erupts from, standing for `SpikeErupt` frames under *Blood mage*.
    SpikeSlow,        "Effects",  "Black spike slow (x)",   Fixed,   0,         fx(1,1);
    StructureRadius,  "Stones",   "Stone radius",           Fixed,   fx(1,10),  fx(4,1);
    SlowFrames,       "Effects",  "Slow duration",          Frames,  1,         120;
    PillarDamage,     "Effects",  "Fire pillar tick",       Int,     0,         300;
    StructureRise,    "Stones",   "Rise",                   Frames,  1,         90;
    ShieldSpeed,      "Bulwark",  "Shield speed",               Fixed,   fx(1,1),   fx(40,1);
    ShieldRange,      "Bulwark",  "Shield range",               Fixed,   fx(1,1),   fx(30,1);
    ShieldRadius,     "Bulwark",  "Shield radius",              Fixed,   fx(1,10),  fx(3,1);
    ShieldDamage,     "Bulwark",  "Shield damage",              Int,     0,         600;
    ShieldHitstun,    "Bulwark",  "Shield hitstun",             Frames,  0,         90;
    ShieldBlockstun,  "Bulwark",  "Shield blockstun",           Frames,  0,         90;
    ShieldKnockback,  "Bulwark",  "Shield knockback",           Fixed,   0,         fx(30,1);
    LeapSpeed,        "Bulwark",  "Leap speed",                 Fixed,   fx(1,1),   fx(40,1);
    LeapRise,         "Bulwark",  "Leap rise",                  Fixed,   0,         fx(25,1);
    StructureAhead,   "Stones",   "Raise reach",                Fixed,   0,         fx(10,1);
    StructureHeight,  "Stones",   "Stone height",               Fixed,   fx(1,10),  fx(8,1);
    DodgeDecay,       "Defence",  "Dodge decay",                Fixed,   0,         fx(1,1);
    StunDecay,        "Defence",  "Hitstun decay",              Fixed,   0,         fx(1,1);
    SettleDecay,      "Match",    "Settle decay",               Fixed,   0,         fx(1,1);
    MeterMax,         "Dual mage","Meter range",                Int,     10,        400;
    RiseCurveX1,      "Stones",   "Rise, hold",                 Fixed,   0,         fx(1,1);
    RiseCurveY1,      "Stones",   "Rise, hold lift",            Fixed,   0,         fx(1,1);
    RiseCurveX2,      "Stones",   "Rise, burst",                Fixed,   0,         fx(1,1);
    RiseCurveY2,      "Stones",   "Rise, burst lift",           Fixed,   0,         fx(1,1);
    StoneErupt,       "Stones",   "Eruption begins at",         Fixed,   0,         fx(1,1);
    StoneChurnSlow,   "Stones",   "Churn slow (x)",             Fixed,   0,         fx(1,1);
    StoneEruptDamage, "Stones",   "Eruption damage",            Int,     0,         300;
    StoneEruptStagger,"Stones",   "Eruption stagger",           Frames,  0,         90;
    StoneLift,        "Stones",   "Lift kept (x)",              Fixed,   0,         fx(2,1);
    StoneKnockHanded, "Stones",   "Knock handed on (x)",        Fixed,   0,         fx(1,1);
    StoneKnockDamp,   "Stones",   "Knock damping (x)",          Fixed,   0,         fx(1,1);
    StoneFriction,    "Stones",   "Ground friction (x)",        Fixed,   0,         fx(1,1);
    MountSnap,        "Riding",   "Landing reach",              Fixed,   fx(1,20),  fx(2,1);
    EdgeGrace,        "Riding",   "Overhang allowed (x body)",  Fixed,   0,         fx(2,1);
    Grip,             "Riding",   "Grip (m/s2)",                Fixed,   fx(20,1),  fx(2000,1);
    BraceGrip,        "Riding",   "Grip while bracing (x)",     Fixed,   fx(1,1),   fx(6,1);
    ThrowKick,        "Riding",   "Thrown, outward",            Fixed,   0,         fx(30,1);
    ThrowLift,        "Riding",   "Thrown, upward",             Fixed,   0,         fx(30,1);
    ThrowStun,        "Riding",   "Thrown, frames helpless",    Frames,  0,         90;
    ThrowDamage,      "Riding",   "Thrown, damage taken",       Int,     0,         400;
    MountSettle,      "Riding",   "Frames to plant your feet",  Frames,  1,         30;
    RiderSpeed,       "Riding",   "Walk speed aboard (x)",      Fixed,   fx(1,10),  fx(1,1);
    LeapCarry,        "Riding",   "Momentum a leap can carry",  Fixed,   0,         fx(40,1);
    StepUp,           "Riding",   "Step you can walk up",       Fixed,   0,         fx(2,1);
    BoltKnockSpeed,    "Elementalist", "Bolt knock speed",                  Fixed,  0,        fx(60,1);
    BoltKnockRange,    "Elementalist", "Bolt knock travel",                 Fixed,  fx(1,10), fx(20,1);
    BoltKnockDecelStart,"Elementalist","Bolt knock decel starts (x path)",  Fixed,  0,        fx(1,1);
    BoltKnockMinSpeed, "Elementalist", "Bolt knock min speed to hurt",      Fixed,  0,        fx(30,1);
    BoltKnockDamagePerSpeed, "Elementalist", "Bolt knock damage per m/s",   Int,    0,        50;
    BoltKnockStagger,  "Elementalist", "Bolt knock stagger",                Frames, 0,        90;
    BoltKnockPush,     "Elementalist", "Bolt knock push (x)",               Fixed,  0,        fx(3,1);
    FireBoltSpeed,     "Elementalist", "Fire bolt speed",                   Fixed,  fx(5,1),  fx(80,1);
    FireBoltRange,     "Elementalist", "Fire bolt range",                   Fixed,  fx(1,1),  fx(40,1);
    FireBoltRadius,    "Elementalist", "Fire bolt radius",                  Fixed,  fx(1,20), fx(2,1);
    FireBoltDamage,    "Elementalist", "Fire bolt damage",                  Int,    0,        600;
    FireBoltStagger,   "Elementalist", "Fire bolt stagger",                 Frames, 0,        90;
    FireBoltBlockstun, "Elementalist", "Fire bolt blockstun",               Frames, 0,        90;
    FireBoltKnockback, "Elementalist", "Fire bolt knockback",               Fixed,  0,        fx(30,1);
    TornadoSpeed,      "Elementalist", "Fire tornado speed",                Fixed,  fx(1,1),  fx(40,1);
    TornadoPull,       "Elementalist", "Fire tornado pull (m/s2)",          Fixed,  0,        fx(100,1);
    TornadoTravelLife, "Elementalist", "Fire tornado travel time",          Frames, 1,        600;
    DebrisSpeed,       "Elementalist", "Cataclysm debris speed",            Fixed,  fx(1,1),  fx(40,1);
    DebrisRange,       "Elementalist", "Cataclysm debris range",            Fixed,  fx(1,1),  fx(20,1);
    DebrisRadius,      "Elementalist", "Cataclysm debris radius",           Fixed,  fx(1,10), fx(2,1);
    DebrisSpread,      "Elementalist", "Cataclysm debris fan (turns)",      Fixed,  0,        fx(1,4);
    DebrisDamage,      "Elementalist", "Cataclysm debris damage, per piece",Int,    0,        200;
    DebrisStagger,     "Elementalist", "Cataclysm debris stagger",          Frames, 0,        60;
    DebrisBlockstun,   "Elementalist", "Cataclysm debris blockstun",        Frames, 0,        30;
    DebrisKnockback,   "Elementalist", "Cataclysm debris knockback",        Fixed,  0,        fx(30,1);
    SpikeHeight,       "Blood mage", "Black spike height",                  Fixed,  fx(1,2),  fx(6,1);
    BloodletterFlight, "Blood mage", "Bloodletter, out and back",           Frames, 10,       180;
    BloodletterRadius, "Blood mage", "Bloodletter radius",                  Fixed,  fx(1,10), fx(2,1);
    GraspFlight,       "Blood mage", "Grasp, arms out and in",              Frames, 6,        120;
    GraspSpread,       "Blood mage", "Grasp, how wide the cone opens",      Fixed,  fx(1,10), fx(6,1);
    GraspArmRadius,    "Blood mage", "Grasp, arm radius",                   Fixed,  fx(1,10), fx(2,1);
    GraspBind,         "Blood mage", "Grasp, held still before the haul",   Frames, 0,        60;
    DisabledDamageMul, "Blood mage", "Damage to the disabled (x)",          Fixed,  fx(1,1),  fx(3,1);
    GraspMark,         "Blood mage", "Grasp, aim marker radius",            Fixed,  fx(1,20), fx(1,1);
    ReelSpeed,         "Defence",  "Grab haul speed",                       Fixed,  fx(1,1),  fx(80,1);
    RushSpeed,        "Champion", "Rush speed",                 Fixed,   fx(1,1),   fx(40,1);
    RushFrames,       "Champion", "Rush length",                Frames,  1,         60;
    RushRecharge,     "Champion", "Rush recharge",              Frames,  0,         240;
    VaultPitch,       "Champion", "Vault plants below (turns)", Fixed,   0,         fx(1,4);
    VaultCarry,       "Champion", "Vault keeps of the dash (x)",Fixed,   0,         fx(1,1);
    UppercutLeap,     "Champion", "Uppercut leap",              Fixed,   0,         fx(25,1);
    AirHitKnockback,  "Champion", "Knockback on an airborne target (x)", Fixed, fx(1,1), fx(4,1);
    SlamDamage,       "Champion", "Slam damage per m/s",        Int,     0,         40;
    SlamStagger,      "Champion", "Slam stagger",               Frames,  0,         90;
    SpearFanBoost,    "Champion", "Air spear boost on hit",     Fixed,   0,         fx(20,1);
    SweepHeight,      "Champion", "Sweep thrown from (x chest)",Fixed,   fx(1,10),  fx(3,2);
    SweepDip,         "Champion", "Sweep travels below level",  Fixed,   0,         fx(1,8);
    ThrustExtend,     "Champion", "Thrust out on the first active frame (x)", Fixed, 0, fx(1,1);
    ChainGrace,       "Champion", "Chain survives for",         Frames,  0,         120;
    ChainCancelSwap,  "Champion", "Chain, recovery owed on a swap (%)",     Percent, 0, 100;
    ChainCancelRepeat,"Champion", "Chain, recovery owed on a repeat (%)",   Percent, 0, 100;
    TakeoffWindow,    "Champion", "Takeoff window around a jump", Frames, 0,        30;
    PoleDriveBoost,   "Champion", "Pole drive, forward boost",  Fixed,   0,         fx(30,1);
    SwingLevelTo,      "Aim",       "Swing stays level to (deg down)",       Int,    0,        89;
    SwingBand,         "Aim",       "Swing finds a short body within (m of its line)", Fixed, 0, fx(3,1);
    HandOffset,        "Body",      "Hand out from the centre line",         Fixed,  0,        fx(1,1);
    OrbOut,            "Dual mage", "Orb, starts out from the shoulder (m)", Fixed,  0,        fx(1,1);
    OrbBowsOut,        "Dual mage", "Orb, bows out on its way (m)",          Fixed,  0,        fx(1,1);
    OrbSweet,          "Dual mage", "Orb, sweet spot damage (x)",            Fixed,  fx(1,1),  fx(3,1);
    MeterAutoPush,     "Dual mage", "Meter, an auto moves",                  Int,    0,        100;
    MeterCastPush,     "Dual mage", "Meter, a spell vents",                  Int,    0,        100;
    AscensionFrames,   "Dual mage", "Ascension, how long",                   Frames, 1,        600;
    AscensionDrain,    "Dual mage", "Ascension, health a frame",             Int,    0,        100;
    AscensionStun,     "Dual mage", "Ascension, stun on the way out",        Frames, 0,        120;
    ShadowTrail,      "Reaver",   "Shadow trails her by",       Fixed,   0,         fx(4,1);
    ShadowFollow,     "Reaver",   "Shadow catch-up per frame",  Fixed,   fx(1,100), fx(1,1);
    ShadowLag,        "Reaver",   "Shadow copies her this late",Frames,  0,         30;
    ShadowEcho,       "Reaver",   "Shadow damage (%)",          Percent, 0,         100;
    ShadowSendFrames, "Reaver",   "Shadow flight, out",         Frames,  1,         60;
    ShadowHomeSpeed,  "Reaver",   "Shadow speed, coming home",  Fixed,   fx(1,1),   fx(60,1);
    ShadowRecallSlow, "Reaver",   "Recall slow (x)",            Fixed,   0,         fx(1,1);
    ShadowLockCone,   "Reaver",   "Crosshair lock on the shadow", Fixed, fx(1,10),  fx(6,1);
    ShadowDashSpeed,  "Reaver",   "Dash to the shadow, speed",  Fixed,   fx(1,1),   fx(80,1);
    LotusRadius,      "Reaver",   "Lotus, how far the blades go", Fixed, fx(1,1),   fx(12,1);
    // Was "how high they arc", when the blades left the shadow's feet and rose
    // over the eruption. The flower is flat now and this slot carries the plane
    // it lies in instead -- **renamed rather than removed**, because
    // `tuned::SCALARS` is read by this enum's own discriminant and dropping one
    // from the middle would hand every knob below it its neighbour's value.
    LotusHeight,      "Reaver",   "Lotus, height off the shadow's feet", Fixed, 0,   fx(4,1);
    LotusCurl,        "Reaver",   "Lotus, curve of the path (turns)", Fixed, 0,     fx(1,4);
    LotusBladeRadius, "Reaver",   "Lotus, blade radius",        Fixed,   fx(1,10),  fx(2,1);
    LotusErupt,       "Reaver",   "Lotus, out",                 Frames,  1,         60;
    LotusHold,        "Reaver",   "Lotus, held open",           Frames,  0,         120;
    LotusReturn,      "Reaver",   "Lotus, back to the shadow",  Frames,  1,         120;
    LotusReturnDamage,"Reaver",   "Lotus, damage coming home (%)", Percent, 0,      200;
    LotusSlow,        "Reaver",   "Lotus slow (x)",             Fixed,   0,         fx(1,1);
    // Appended, and they have to be: `tuned::SCALARS` is read by the enum's own
    // discriminant, so inserting one beside its family would silently give
    // every knob after it somebody else's baked value. The palette groups by
    // family rather than by position, so these still show up next to the three
    // wing knobs above.
    OrbBack,           "Dual mage", "Orb, starts behind her (m)",            Fixed,  0,        fx(4,1);
    OrbSweetRadius,    "Dual mage", "Orb, sweet spot radius (m)",            Fixed,  fx(1,20), fx(2,1);
    ShadowBuffer,      "Reaver",    "Send shadow, press stays live",         Frames, 1,        30;
    LotusUncurl,       "Reaver",    "Lotus, turn coming home (turns)",       Fixed,  0,        fx(1,2);
    RepeatLockout,     "Offence",   "Repeat lockout",                        Frames, 0,        90;
    LotusBladeThick,   "Reaver",    "Lotus, blade half-thickness",           Fixed,  fx(1,100), fx(1,2);
    ShadowCarry,       "Reaver",    "Dash carry, the jump window",           Frames, 0,        40;
    CommittedMobility, "Movement",  "Committed mobility (%)",                Percent, 0,       100;
    // The Elementalist's air row. Appended, like everything above them, because
    // `tuned::SCALARS` is read by this enum's own discriminant -- slotting one
    // in beside the other Elementalist knobs would hand every knob below it its
    // neighbour's baked value. The palette groups by family, so they still show
    // up next to the rest of hers.
    AirBoltSpeed,      "Elementalist", "Air bolt speed",                        Fixed,  fx(5,1),  fx(80,1);
    GaleSpeed,         "Elementalist", "Gale speed",                            Fixed,  fx(1,1),  fx(40,1);
    GaleStart,         "Elementalist", "Gale size leaving her hand (x)",        Fixed,  fx(1,20), fx(1,1);
    LandfallDive,      "Elementalist", "Landfall dive speed",                   Fixed,  fx(1,1),  fx(60,1);
    LandfallAhead,     "Elementalist", "Landfall stone, how far ahead",         Fixed,  fx(1,2),  fx(8,1);
    LandfallRise,      "Elementalist", "Landfall stone rise",                   Frames, 1,        90;
    LandfallTilt,      "Elementalist", "Landfall eruption, above the floor (turns)", Fixed, 0,    fx(1,4);
    LandfallErupt,     "Elementalist", "Landfall eruption push",                Fixed,  0,        fx(40,1);
    // Appended rather than slotted in beside `GaleStart`, which is where it
    // belongs by subject and where it may not go: `tuned::SCALARS` is read by
    // this enum's own discriminant, so inserting one in the middle hands every
    // knob below it its neighbour's baked value. The palette groups by family,
    // so it still shows up next to the rest of hers.
    GaleGrow,          "Elementalist", "Gale full size after (m)",              Fixed,  fx(1,1),  fx(40,1);
    // Appended for the same reason every knob above it is: `tuned::SCALARS` is
    // read by this enum's own discriminant, so a knob slotted in beside its
    // family would hand every knob below it its neighbour's baked value. The
    // palette groups by family, so these still show up where they belong.
    //
    // **The step's run-up** is shared across the whole roster, because the
    // *shape* of a step is a rule and only its size is a per-move decision:
    // every stepping move drives for this many frames plus its own active
    // window, and arrives exactly as the weapon does. See `moves::Move::step`.
    StepLead,         "Movement", "Step, frames of run-up before contact", Frames, 0, 20;
    // **How far a diagonal cut is rolled off the vertical**, in turns. An
    // eighth of a turn is corner to corner; nothing is upright and a quarter is
    // flat, so the two ends of this slider are the other two planes. One
    // magnitude for both of the sword's mirrored cuts -- the sign is which
    // shoulder it starts over. See `moves::Plane::Diagonal`.
    CutRoll,          "Champion", "Diagonal cut, roll off the vertical (turns)", Fixed, 0, fx(1,4);
    // **Going up with them.** Jump during the hammer's finisher and the
    // knock-up is worth more and you leave the floor on the frame it lands, so
    // the pair of you arrive in the air together. Two numbers because they are
    // two decisions: how much harder they go, and how fast you follow.
    HammerLeapLaunch, "Champion", "Hammer finisher, knock-up going with them (x)", Fixed, fx(1,1), fx(3,1);
    HammerLeap,       "Champion", "Hammer finisher, your own leap",         Fixed, 0, fx(25,1);
    // The Dual mage's depth curve, and everything downstream of it. Appended
    // for the reason every knob above is: `tuned::SCALARS` is read by this
    // enum's own discriminant. The palette groups by family, so they sit with
    // the wing knobs.
    //
    // **Two numbers describe the whole class.** Power is a straight line from
    // the centre of the bar to either end, and these are its two ends: what a
    // cast is worth standing at zero, and what the same cast is worth standing
    // at the edge. Everything she throws is multiplied by a point on that line
    // -- see `state::depth`.
    DepthFloor,       "Dual mage", "Depth, power at the centre (x)",        Fixed, fx(1,10), fx(1,1);
    DepthCeiling,     "Dual mage", "Depth, power at the edge (x)",          Fixed, fx(1,1),  fx(4,1);
    // How much of that same curve the *size* of a volume takes. At nought a
    // deep cast hits harder and is no bigger; at a hundred it grows exactly as
    // fast as it hurts. The two autos are exempt whatever this says -- their
    // reach is pinned to the punch that throws them, see `moves::dual`.
    DepthSize,        "Dual mage", "Depth, how much of it the size takes (%)", Percent, 0, 100;
    // The third meter tier, and the one the design has been asking for since
    // the bar was built: an auto moves you a little, a cast moves you more, and
    // the finisher very nearly throws you over the edge.
    MeterFinisherPush,"Dual mage", "Meter, a major spends",             Int,   0,        100;
    // What the wing's tip does to the *shove* rather than to the damage. The
    // tip is the far edge of the blade, so it is where the light auto's real
    // knockback lives -- and, on the dark arm, where the pull is worth timing.
    OrbSweetShove,    "Dual mage", "Orb, sweet spot knockback (x)",         Fixed, fx(1,1),  fx(4,1);
    // Sweep's dark form. The light form spends the move's own knockback and
    // launch; the dark one spends these instead, which is what makes one
    // button two answers to the same problem.
    SweepSlow,        "Dual mage", "Sweep, dark: speed while slowed (x)",   Fixed, 0,        fx(1,1);
    SweepHeal,        "Dual mage", "Sweep, dark: health per target caught", Int,   0,        200;
    // The light Lance's burst: what detonates where the line ran out. Aimed
    // *past* somebody rather than at them, which is the whole reading of the
    // move.
    LanceBurstRadius, "Dual mage", "Light lance, burst radius",             Fixed, fx(1,2),  fx(8,1);
    LanceBurstDamage, "Dual mage", "Light lance, burst damage",             Int,   0,        400;
    LanceBurstLife,   "Dual mage", "Light lance, burst lingers",            Frames, 1,       60;
    // The dark Lance's tether: how long it can hold, what it takes per tick,
    // and how far she may stray before the line parts. The leash is the whole
    // cost of the ability -- it drains for as long as she stays near what she
    // caught, which on a fragile melee mage is not a free decision.
    TetherLife,       "Dual mage", "Dark lance, tether holds for",          Frames, 6,       300;
    TetherDrain,      "Dual mage", "Dark lance, drain per tick",            Int,    0,       120;
    TetherLeash,      "Dual mage", "Dark lance, leash before it parts",     Fixed,  fx(2,1), fx(24,1);
    // Judgement's field: the wide, low-damage ground it leaves after the
    // strike. Its radius and its life are both on the depth curve, so at the
    // centre it is a puddle that is gone before anyone walks through it.
    JudgementFieldRadius, "Dual mage", "Judgement, field radius",           Fixed,  fx(1,1), fx(12,1);
    JudgementFieldDamage, "Dual mage", "Judgement, field damage per tick",  Int,    0,       120;
    JudgementFieldLife,   "Dual mage", "Judgement, field lasts",            Frames, 1,       300;
    JudgementFieldSpeed,  "Dual mage", "Judgement, her speed inside it (x)", Fixed, fx(1,1), fx(3,1);
    // **Appended, like the camera's airborne framing above and for the same
    // reason:** `tuned::SCALARS` is indexed by this enum's own discriminant, so
    // slotting a knob in beside its relatives hands every knob below it its
    // neighbour's baked value. New scalars go here, whatever family they show
    // up under in the palette.
    //
    // What each successive aerial hang in one airtime is worth. See
    // `state::Player::air_stalls`.
    AirStallFalloff,  "Air",      "Aerial hang, each one after", Fixed,  fx(1,10), fx(1,1);
    // How much faster the Dual mage moves once she is off the floor of her own
    // bar -- deep, or ascended. See `tuning::float_move_speed`.
    FloatMoveSpeed,   "Dual mage", "Floating, walk speed (x)",   Fixed,  fx(1,1),  fx(3,1);
    // **The Blood mage's two movement experiments, and they are meant to be
    // played against each other.** Both are off unless the flag says
    // otherwise, so the four combinations are four settings of two sliders
    // rather than four builds -- see `docs/design/kits/blood-mage.md`.
    //
    // Live rather than a Cargo feature for the reason every other number in
    // here is live: the question is which of them feels like the class, and
    // that is answered by flipping one mid-match, not by a rebuild. Both are
    // folded into the tuning hash like everything else, so two peers running
    // different combinations desync loudly instead of quietly.
    GraspHauls,       "Blood mage", "Grasp hauls her to an anchor", Flag, 0,        1;
    GraspHaulSpeed,   "Blood mage", "Grasp haul, speed",          Fixed,  fx(5,1),  fx(60,1);
    DodgeBlinks,      "Blood mage", "Dodge is a blink",           Flag,   0,        1;
    BlinkRange,       "Blood mage", "Blink, how far",             Fixed,  fx(1,1),  fx(20,1);
    BlinkFrames,      "Blood mage", "Blink, frames to cross",     Frames, 1,        20;
    // Two bars and the hill between them -- v2 of the mechanic, 2026-09-23.
    // Appended after the Blood mage's flags, like everything else, so nothing
    // above moves. The band is in
    // whole units of the bar; the rates are per second, in units of the bar
    // or in health.
    MeterBand,        "Dual mage", "Band, the gap that still counts as level",  Int,   0,        400;
    DriftGain,        "Dual mage", "Drift per second, per unit outside the band", Fixed, 0,      fx(20,1);
    DriftCap,         "Dual mage", "Drift per second, at most",             Fixed, 0,        fx(100,1);
    BurnGain,         "Dual mage", "Burn per second, per unit outside the band", Fixed, 0,       fx(60,1);
    BurnCap,          "Dual mage", "Burn per second, at most",              Fixed, 0,        fx(600,1);
    MeterCalm,        "Dual mage", "Calm, both bars fall per second",       Fixed, 0,        fx(60,1);
    // The tiers, on the lower bar.
    TierBlink,        "Dual mage", "Tier, the dodge is a blink from",       Int,   0,        400;
    TierJump,         "Dual mage", "Tier, second jump and slow fall from",  Int,   0,        400;
    TierWings,        "Dual mage", "Tier, wings from (both bars)",          Int,   0,        400;
    SecondJump,       "Dual mage", "Second jump, as a share of the first (x)", Fixed, 0,     fx(2,1);
    SlowFall,         "Dual mage", "Slow fall, fall cap (x)",               Fixed, fx(1,10), fx(1,1);
    // Ascension: the refund per hit, and the floor of the graduated stagger.
    // `AscensionStun` above is its ceiling.
    AscensionRefund,  "Dual mage", "Ascension, health back per hit landed", Int,   0,        400;
    AscensionStunFloor, "Dual mage", "Ascension, stun on the way out, at least", Frames, 0,  120;
    // **The Reaver's v2**, 2026-09-23: the shadow aims itself, keeps a tally,
    // and her own hits cash it. Appended for the reason everything above
    // is. See `docs/design/shadow-reaver-v2.md`.
    ShadowAimSlack,   "Reaver",    "Shadow turns to a body this far past reach", Fixed, 0,    fx(4,1);
    ShadowEchoAttending, "Reaver", "Shadow damage, attending (%)",           Percent, 0,       100;
    MarkCap,          "Reaver",    "Marks, most a body can carry",           Int,    1,        12;
    MarkFade,         "Reaver",    "Marks, one fades every",                 Frames, 1,        600;
    MarkWorth,        "Reaver",    "Cash-in, damage a mark adds",            Int,    0,        900;
    CashStagger,      "Reaver",    "Cash-in, stagger at a full tally",       Frames, 0,        120;
    // **Health per class**, as a multiple of `MaxHealth`. Shared with the
    // Bulwark's v2, which sets its own; weight is the most legible difference a
    // character can have and health is the second.
    HealthBulwark,    "Health",    "Bulwark (x)",                            Fixed,  fx(1,2),  fx(2,1);
    HealthChampion,   "Health",    "Champion (x)",                           Fixed,  fx(1,2),  fx(2,1);
    HealthReaver,     "Health",    "Shadow Reaver (x)",                      Fixed,  fx(1,2),  fx(2,1);
    HealthElementalist, "Health",  "Elementalist (x)",                       Fixed,  fx(1,2),  fx(2,1);
    HealthBloodMage,  "Health",    "Blood mage (x)",                         Fixed,  fx(1,2),  fx(2,1);
    HealthDualMage,   "Health",    "Dual mage (x)",                          Fixed,  fx(1,2),  fx(2,1);
    HealthRecruit,    "Health",    "Recruit (x)",                            Fixed,  fx(1,2),  fx(2,1);
    // Off puts the shadow's copies back on her yaw, which is how they were
    // before v2 -- so the difference can be felt in one match rather than
    // remembered across two builds, and measured by `tally`'s `range`.
    ShadowAims,       "Reaver",    "Shadow turns its copy to a body",        Flag,   0,        1;
    // What a jump out of the dash keeps of the dash's speed. The dash stops
    // dead on the shadow now; this is the only way its speed carries on.
    DashJumpKeep,     "Reaver",    "Dash jump, keeps of the dash speed (%)", Percent, 0,       100;
    // The Bulwark's weight -- v2 of the mechanic, 2026-09-23. Every blow taken
    // on the shield is stored in it; see `crate::bulwark`. The cap and the
    // parry's deposit are in health, because weight is the damage it
    // absorbed. The drain is a clock: how long a full shield takes to empty
    // with nothing landing on it.
    WeightCap,        "Bulwark",  "Weight, the most the shield holds",    Int,     1,       3000;
    WeightDrain,      "Bulwark",  "Weight, a full shield empties in",     Frames,  1,       3600;
    ParryLoad,        "Bulwark",  "Weight, a parry loads (x its damage)", Fixed,   0,       fx(4,1);
    HeavyPushback,    "Bulwark",  "Weight, pushback at the cap (x)",      Fixed,   0,       fx(1,1);
    // Slam spends the weight -- M2 of the Bulwark's v2. What each unit of it
    // adds to the blow and to the width of the shake, what falling into it
    // adds, and the area stagger a nearly full shield buys. The stagger's
    // threshold is a share of the cap rather than the cap itself, because the
    // shield drains between the last block and the press and a threshold of
    // exactly full would be a number nobody ever reaches.
    SlamWeightDamage, "Bulwark",  "Slam, damage per weight (x)",          Fixed,   0,       fx(2,1);
    SlamWeightRadius, "Bulwark",  "Slam, shake radius added when full",   Fixed,   0,       fx(4,1);
    SlamFallDamage,   "Bulwark",  "Slam, damage per m/s fallen",          Int,     0,       40;
    SlamStaggerShare, "Bulwark",  "Slam, staggers from (% of the cap)",   Percent, 0,       100;
    SlamStaggerFrames,"Bulwark",  "Slam, stagger at the cap",             Frames,  0,       120;
    // The throw and the wall -- M3. A loaded shield flies slower and hits
    // harder, and from a share of the cap it knocks down; where it plants it
    // is a solid in the stones' own field, sized between these two multiples
    // of a stone by how full it was.
    ThrowSpeedFull,   "Bulwark",  "Throw, speed at the cap (x)",          Fixed,   fx(1,10), fx(1,1);
    ThrowWeightDamage,"Bulwark",  "Throw, damage per weight (x)",         Fixed,   0,       fx(2,1);
    KnockdownShare,   "Bulwark",  "Throw, knocks down from (% of the cap)", Percent, 0,     100;
    KnockdownFrames,  "Bulwark",  "Throw, knockdown",                     Frames,  0,       120;
    WallSizeEmpty,    "Bulwark",  "Wall, size empty (x a stone)",         Fixed,   fx(1,10), fx(3,1);
    WallSizeFull,     "Bulwark",  "Wall, size full (x a stone)",          Fixed,   fx(1,10), fx(3,1);
    // The Blood mage's rebuild, appended: grey health, the scythe that grows
    // with it, and the essence pools the other fighter bleeds onto the floor.
    // See `docs/design/blood-mage.md`.
    GreyFade,         "Blood mage", "Grey fades (health per second)",         Int,   0,        600;
    GreyGrace, "Blood mage", "Grey, holds before it fades", Frames, 0, 600;
    BecomingLength,   "Advancement", "Flash lasts (untouchable throughout)", Frames, 1, 255;
    BecomingLock,     "Advancement", "Flash, no hands for the first",        Frames, 0, 255;
    GreyReach,        "Blood mage", "Scythe reach at full grey (x)",          Fixed, fx(1,1),  fx(4,1);
    GreyDamage,       "Blood mage", "Scythe damage at full grey (x)",         Fixed, fx(1,1),  fx(4,1);
    SweepTip,         "Blood mage", "Sweep, tip as a share of the reach",     Fixed, 0,        fx(1,1);
    SweepTipDamage,   "Blood mage", "Sweep, tip damage (x)",                  Fixed, fx(1,1),  fx(4,1);
    PoolDrain,        "Blood mage", "Pool drains (volume per second)",        Int,   0,        600;
    PoolCap,          "Blood mage", "Pools at once",                          Int,   1,        64;
    PoolLock,         "Blood mage", "Crosshair lock on a pool",               Fixed, 0,        fx(6,1);
    SpikeErupt,       "Blood mage", "Black spike, eruption lasts",            Frames, 1,       120;
    // A pool is a shadowy figure the size of the body it came out of, and it
    // shrinks as it drains: full-sized at this much volume, never smaller
    // than this share of a body. Replaced a radius-per-root-of-volume and a
    // fixed slab height, which spread a Reap's pool across two and a half
    // metres of floor.
    PoolFull,         "Blood mage", "Pool, full-sized at volume",             Int,   1,        1000;
    PoolLeast,        "Blood mage", "Pool, smallest share of a body (x)",     Fixed, fx(1,20), fx(1,1);
    // What a spike cast on a pool becomes: an eruption with its own size and
    // its own weight, so that the placement the whole kit exists to arrange
    // is a different event from a spike on bare floor.
    EruptRadius,      "Blood mage", "Black spike, eruption radius per root of volume", Fixed, fx(1,100), fx(2,1);
    EruptHeight,      "Blood mage", "Black spike, eruption height",           Fixed, fx(1,2),  fx(10,1);
    EruptDamage,      "Blood mage", "Black spike, eruption damage (x)",       Fixed, fx(1,1),  fx(4,1);
    // The scythe's hit volume widens with grey as well as lengthening. The
    // weapon itself is drawn at one size; the growth is drawn as essence.
    GreyWidth,        "Blood mage", "Scythe width at full grey (x)",          Fixed, fx(1,1),  fx(4,1);
    // Haemorrhage, on right click: a bolt that opens a bleed, and every tick
    // of the bleed spills a pool under the victim wherever they have got to.
    HaemorrhageFlight, "Blood mage", "Haemorrhage, bolt flight",              Frames, 2,       120;
    HaemorrhageRadius, "Blood mage", "Haemorrhage, bolt radius",              Fixed, fx(1,10), fx(3,1);
    BleedLasts,       "Blood mage", "Bleed lasts",                            Frames, 1,       900;
    BleedTick,        "Blood mage", "Bleed ticks every",                      Frames, 1,       120;
    BleedDamage,      "Blood mage", "Bleed damage per tick",                  Int,   0,        200;
    // The Ridgeback's knobs used to be here and above. Since the creature
    // became a species they are its own, in `species/ridgeback/tuned.rs` --
    // see `species::common` and `Knob::Species`.
    LotusBladesAPass, "Reaver",   "Lotus, blades that cut one body a pass", Int, 1,      12;
    // **The impact freeze**, 2026-09-26: both bodies hold still for a few
    // frames when a blow connects, which is most of what makes a hit read as
    // heavy. Each move's own length is its `Impact freeze` column; these are
    // the two rules around it. See `moves::Move::hitstop`.
    FreezeOnBlock,    "Offence",  "Impact freeze on block (%)",           Percent, 0,       100;
    FreezeCreature,   "Offence",  "Impact freeze, the creature's blows",  Frames,  0,       30;
    // **The Elementalist's v2**, 2026-09-30, appended for the reason everything
    // above is. Fire in the air first: the Cinder spray and the cloud it
    // leaves, what a shot flown through fire is worth, and the Gale's shove on
    // a stone. See `docs/design/elementalist-v2.md` and `crate::gust`.
    CinderSpeed,      "Elementalist", "Cinder spray, speed",                  Fixed,   fx(5,1),  fx(80,1);
    EmbersRadius,     "Elementalist", "Cinder cloud, radius",                 Fixed,   fx(1,4),  fx(6,1);
    EmbersLife,       "Elementalist", "Cinder cloud, lasts",                  Frames,  1,        600;
    EmbersDamage,     "Elementalist", "Cinder cloud, damage per tick",        Int,     0,        200;
    LitBurstRadius,   "Elementalist", "Lit shot, burst radius",               Fixed,   fx(1,4),  fx(6,1);
    LitBonus,         "Elementalist", "Lit shot, damage bonus (%)",           Percent, 0,        100;
    GaleStonePush,    "Elementalist", "Gale pushes a stone at (x the kick)",  Fixed,   0,        fx(3,1);
    // The charges -- M2. Rough terrain is the scar a Fissure leaves and the
    // ground a broken-through stone leaves; the Strike's worth is the one
    // ratio the feel harness pins. See `moves::Charge`.
    RoughLife,        "Elementalist", "Rough terrain, lasts",                 Frames,  1,        900;
    RoughSlow,        "Elementalist", "Rough terrain, speed kept (x)",        Fixed,   fx(1,10), fx(1,1);
    RoughWidth,       "Elementalist", "Rough terrain, half-width",            Fixed,   fx(1,4),  fx(4,1);
    StrikeWorth,      "Elementalist", "Strike, worth (x the burn it replaces)", Fixed, 0,        fx(3,1);
    // Air on her body -- M3. The two drafts share a column; what each does to
    // what is in it, and the two bursts a landed Downdraft can end in.
    DraftRadius,      "Elementalist", "Draft, radius",                        Fixed,   fx(1,2),  fx(6,1);
    DraftHeight,      "Elementalist", "Draft, height",                        Fixed,   fx(1,1),  fx(12,1);
    DraftLife,        "Elementalist", "Draft, blows for",                     Frames,  1,        180;
    UpdraftLift,      "Elementalist", "Updraft, lift (m/s)",                  Fixed,   0,        fx(40,1);
    UpdraftStoneLift, "Elementalist", "Updraft, lifts a stone at (m/s)",      Fixed,   0,        fx(40,1);
    DowndraftDrive,   "Elementalist", "Downdraft, drive (m/s)",               Fixed,   0,        fx(60,1);
    AirRingRadius,    "Elementalist", "Air ring, radius",                     Fixed,   fx(1,2),  fx(8,1);
    AirRingPush,      "Elementalist", "Air ring, push (m/s)",                 Fixed,   0,        fx(30,1);
    AirRingStagger,   "Elementalist", "Air ring, stagger",                    Frames,  0,        60;
    AirRingLife,      "Elementalist", "Air ring, shown for",                  Frames,  1,        60;
    FireRingSpeed,    "Elementalist", "Fire ring, speed (m/s)",               Fixed,   fx(1,1),  fx(60,1);
    FireRingReach,    "Elementalist", "Fire ring, reach",                     Fixed,   fx(1,1),  fx(14,1);
    FireRingWidth,    "Elementalist", "Fire ring, width",                     Fixed,   fx(1,10), fx(3,1);
    FireRingDamage,   "Elementalist", "Fire ring, damage",                    Int,     0,        400;
    FireRingPush,     "Elementalist", "Fire ring, push (m/s)",                Fixed,   0,        fx(30,1);
    FireRingStagger,  "Elementalist", "Fire ring, stagger",                   Frames,  0,        60;
    // Fire on earth, and the two Quakes -- M4.
    LitStoneLife,     "Elementalist", "Lit stone, burns for",                 Frames,  1,        1800;
    LitStoneBurn,     "Elementalist", "Lit stone, burn per tick",             Int,     0,        200;
    QuakeRadius,      "Elementalist", "Quake, radius",                        Fixed,   fx(1,2),  fx(8,1);
    QuakeShake,       "Elementalist", "Quake, shakes for",                    Frames,  1,        180;
    QuakeStagger,     "Elementalist", "Quake, stagger on a mover",            Frames,  0,        60;
    QuakeStillSpeed,  "Elementalist", "Quake, still means under (m/s)",       Fixed,   0,        fx(8,1);
    QuakeDamage,      "Elementalist", "Quake, eruption damage",               Int,     0,        400;
    QuakePush,        "Elementalist", "Quake, eruption push (m/s)",           Fixed,   0,        fx(30,1);
    // The dodge into a stone -- M5. How far a stone may be for the dodge to
    // break through it, and how far the crosshair may miss its middle.
    BreakReach,       "Elementalist", "Break-through, reach",                 Fixed,   fx(1,2),  fx(8,1);
    BreakLock,        "Elementalist", "Break-through, crosshair slack",       Fixed,   0,        fx(4,1);
    // **Falling** (bestiary P6): one rule for the whole game, keyed to the
    // height fallen -- from the last thing stood on, lowered by any push up on
    // the way down -- rather than to the landing speed, because terminal
    // velocity arrives after four metres and every fall above that lands at
    // the same speed. Free below the first; so much a metre past it; halved
    // for a landing slower than the third. See `state::Player::fall_over`.
    FallFree,         "Air",      "Fall, free up to (m)",                   Fixed,   0,        fx(30,1);
    FallPerMetre,     "Air",      "Fall, damage per metre past it",         Int,     0,        200;
    FallSoft,         "Air",      "Fall, halved landing slower than",       Fixed,   0,        fx(40,1);
    // **The eye under a ceiling.** The aiming ray starts at the eye, and an
    // eye above a cave's vault would start inside the rock: it is held this
    // far under the lowest ceiling over it or over its fighter. See
    // `camera::eye_under`.
    EyeUnderCeiling,  "Aim",      "Eye, held under a ceiling by",           Fixed,   0,        fx(2,1);
    // **Tempers** (world W2, `docs/design/world.md` §4): a beaten creature
    // fought again, cleverer rather than tougher. Each temper is four
    // overrides on the brain knobs every species and every pack has -- the
    // glance shortens, the lead lengthens, the decisiveness rises, and the
    // strain thresholds stop falling as far with its health -- written as a
    // share of the creature's own value, so a species gets its tempers by
    // existing. Temper 0 is the creature as tuned and has no row. See
    // `crate::temper`.
    Temper1Glance,    "Tempers",  "Temper I, glance (% of its own)",        Int,     10,       100;
    Temper1Lead,      "Tempers",  "Temper I, lead (% of its own)",          Int,     100,      300;
    Temper1Decisive,  "Tempers",  "Temper I, decisiveness (+ points)",      Int,     0,        100;
    Temper1Despair,   "Tempers",  "Temper I, thresholds fall (% of its own)",  Percent, 0,        100;
    Temper2Glance,    "Tempers",  "Temper II, glance (% of its own)",       Int,     10,       100;
    Temper2Lead,      "Tempers",  "Temper II, lead (% of its own)",         Int,     100,      300;
    Temper2Decisive,  "Tempers",  "Temper II, decisiveness (+ points)",     Int,     0,        100;
    Temper2Despair,   "Tempers",  "Temper II, thresholds fall (% of its own)", Percent, 0,        100;
    Temper3Glance,    "Tempers",  "Temper III, glance (% of its own)",      Int,     10,       100;
    Temper3Lead,      "Tempers",  "Temper III, lead (% of its own)",        Int,     100,      300;
    Temper3Decisive,  "Tempers",  "Temper III, decisiveness (+ points)",    Int,     0,        100;
    Temper3Despair,   "Tempers",  "Temper III, thresholds fall (% of its own)", Percent, 0,        100;
    // How early, before the dash arrives, a jump press is kept for the dash
    // jump rather than dropped on the floor of a dodge that is not actionable.
    DashJumpBuffer,   "Reaver",    "Dash jump, press kept before arrival",  Frames, 0,        20;
    // How long the crosshair shows a refused send.
    ShadowRefusedShow, "Reaver",   "Send shadow, refusal shown (frames)",   Frames, 1,        60;
    // How fast the eye's ceiling rises per metre outside a hanging solid, so
    // passing under an island's edge glides the eye instead of jumping it.
    EyeCeilingSlope,  "Aim",       "Eye, ceiling slope away from an edge",  Fixed,  0,        fx(4,1);
    // How many frames into a jump a rising attack is still thrown from the
    // floor he just left, rather than from where the jump has got him to.
    FloorGrace,       "Champion",  "Rising attack, still from the floor",   Frames, 0,        10;
    // How many frames into a grounded swing's startup a jump still turns it
    // into the rising attack: the click-first half of the same forgiveness.
    TakeoffLate,      "Champion",  "Jump after a click still rises",        Frames, 0,        12;
    // **How far a floor may fall away under grounded feet** before it is a
    // drop: walking down a hill (`arena::relief`) or off a low step keeps the
    // feet on the ground below up to this; beyond it gravity takes over.
    StepDown,         "Movement",  "Terrain, step down (m)",                Fixed,  0,        fx(1,1);
    // **How fast an updraft carries a body up**, to its top.
    VentRise,         "Valley",    "Updraft, rising speed (m/s)",           Fixed,  fx(1,1),  fx(20,1);
    // **The steepest ground a body walks up** (`valley::land`), as a slope:
    // rise over run. Steeper is a wall you slide back down, which is what
    // makes a mountainside the edge of the world rather than a box.
    TerrainSteepest,  "Valley",    "Terrain, steepest walkable (slope)",    Fixed,  fx(1,5),  fx(3,1);
    // **How fast a body slides off ground too steep to stand on**.
    TerrainSlide,     "Valley",    "Terrain, slide speed (m/s)",            Fixed,  fx(1,1),  fx(30,1);
    SlidePace,        "Valley",    "Terrain, a fighter slides down a bank at (m/s, along the ground)", Fixed, fx(1,1), fx(20,1);
    SlideJump,        "Valley",    "Terrain, a slide this long can be jumped off", Frames, 1, 60;
    TerrainCliff,     "Valley",    "Terrain, steeper than this is a cliff and no slide (slope)", Fixed, fx(1,1), fx(12,1);
    // **The Elementalist on three clicks**, 2026-10-09: the Air ball, the Fire
    // carpet and the Thermal it makes, the Fire fountain, and the stone the
    // earth jump brings up. Appended for the reason above. See
    // `docs/design/exploration/0008_elementalist_on_three_clicks.md`.
    AirBallRadiusTap,     "Elementalist", "Air ball, radius on a tap", Fixed, fx(1,5), fx(4,1);
    AirBallRadiusFull,    "Elementalist", "Air ball, radius held full", Fixed, fx(1,2), fx(6,1);
    AirBallSpeedTap,      "Elementalist", "Air ball, speed on a tap (m/s)", Fixed, fx(1,1), fx(40,1);
    AirBallSpeedFull,     "Elementalist", "Air ball, speed held full (m/s)", Fixed, fx(1,1), fx(60,1);
    AirBallShrink,        "Elementalist", "Air ball, shrinks by (m/s)", Fixed, fx(1,20), fx(4,1);
    AirBallHolds,         "Elementalist", "Air ball, holds a body down to (m)", Fixed, 0, fx(2,1);
    AirBallCarriedShrink, "Elementalist", "Air ball, shrinks faster carrying (x)", Fixed, fx(1,1), fx(4,1);
    CarpetLife,           "Elementalist", "Fire carpet, hangs for", Frames, 1, 600;
    CarpetAhead,          "Elementalist", "Fire carpet, starts ahead of her (m)", Fixed, 0, fx(6,1);
    CarpetDamage,         "Elementalist", "Fire carpet, burn per tick", Int, 0, 120;
    ThermalLift,          "Elementalist", "Thermal, lift (m/s)", Fixed, 0, fx(60,1);
    ThermalPush,          "Elementalist", "Thermal, push along a carpet (m/s)", Fixed, 0, fx(60,1);
    FountainLife,         "Elementalist", "Fire fountain, burns for", Frames, 1, 300;
    FountainRadius,       "Elementalist", "Fire fountain, wash radius", Fixed, fx(1,2), fx(6,1);
    FountainBurst,        "Elementalist", "Fire fountain, burst lasts", Frames, 1, 30;
    FountainDamage,       "Elementalist", "Fire fountain, wash damage per tick", Int, 0, 120;
    EarthStoneKeepUp,     "Elementalist", "Earth jump, stone keeps of her rise (x)", Fixed, 0, fx(1,1);
    EarthStoneKeepFlat,   "Elementalist", "Earth jump, stone keeps of her run (x)", Fixed, 0, fx(1,1);
    EarthStoneGravity,    "Elementalist", "Earth jump, stone falls at (x gravity)", Fixed, 0, fx(1,1);
    EarthShatterJump,     "Elementalist", "Earth jump, off a stone (x)", Fixed, fx(1,1), fx(3,1);
    EarthMeteorSpeed,     "Elementalist", "Earth jump, stone driven down (m/s)", Fixed, fx(1,1), fx(80,1);
    // **The Blood mage on three clicks**, 2026-10-09: what her held blood costs,
    // the jet, the Nail's pin and the Hook. See
    // `docs/design/exploration/0009_blood_mage_on_three_clicks.md`.
    BloodPaysEvery,       "Blood mage", "Held blood, 1% of red every", Frames, 1, 60;
    JetSpeed,             "Blood mage", "Blood jet, drive (m/s)", Fixed, fx(1,1), fx(60,1);
    JetLeastRise,         "Blood mage", "Blood jet, least rise (m/s)", Fixed, 0, fx(30,1);
    JetDamagePerFrame,    "Blood mage", "Blood jet, damage per frame held", Int, 0, 20;
    NailPin,              "Blood mage", "Nail, pins in the air for", Frames, 0, 120;
    NailFlight,           "Blood mage", "Nail, flies for", Frames, 1, 60;
    HookSpeed,            "Blood mage", "Hook, pulls her at (m/s)", Fixed, fx(1,1), fx(80,1);
    BleedOnCreatures,     "Blood mage", "Haemorrhage bleeds a creature", Flag, 0, 1;
    // **The Elementalist from the second playtest**, 2026-10-09: how far a
    // stone nobody pointed down at may land below her (`aim::kept_up`), and
    // the Air ball off an edge, steered and knocked off a wall.
    PlacementDrop,        "Elementalist", "Placed, at most below her (m)", Fixed, 0, fx(20,1);
    AirBallSink,          "Elementalist", "Air ball, sinks off an edge (m/s)", Fixed, 0, fx(20,1);
    AirBallSteer,         "Elementalist", "Air ball, turns while she rides (turns/s)", Fixed, 0, fx(2,1);
    AirBallKnock,         "Elementalist", "Air ball, size kept off a wall (x)", Fixed, 0, fx(1,1);
    // **The Dual mage, every move a spell**, 2026-10-09, re-cast in place for
    // her spellbook, 2026-10-12: the curse and its purge, the stars, the black
    // sun, the Descent and the Shadowstep. See
    // `docs/design/exploration/0015_dual_mage_spellbook.md`.
    CurseEvery, "Dual mage", "Curse, ticks every", Frames, 1, 120;
    BinaryOrbits, "Dual mage", "Binary, orbits for", Frames, 1, 600;
    AbyssLife, "Dual mage", "Abyss, lasts", Frames, 1, 300;
    SpellFlash, "Dual mage", "Spell, seen for", Frames, 1, 60;
    CurseFades, "Dual mage", "Curse, one fades every", Frames, 1, 600;
    PurgeDamage, "Dual mage", "Purge, damage per stack", Int, 0, 200;
    PurgeStagger, "Dual mage", "Purge, staggers for", Frames, 0, 60;
    CurseTick, "Dual mage", "Curse, tick per stack", Int, 0, 100;
    RootSlow, "Dual mage", "Root, speed while rooted (x)", Fixed, 0, fx(1,1);
    AbyssCurseEvery, "Dual mage", "Abyss, curses every", Frames, 1, 120;
    DescentDive, "Dual mage", "Descent, dives at (m/s)", Fixed, 0, fx(60,1);
    ShadowstepCursed, "Dual mage", "Shadowstep, reaches a cursed body (m)", Fixed, fx(1,1), fx(30,1);
    EquinoxLift,          "Dual mage", "Equinox, lift at both full (m/s)", Fixed, 0, fx(40,1);
    // **The Shadow Reaver**, 2026-10-10 and 2026-10-12: the aimed plunge
    // and its ring, Gallows' blink to the shadow, the return clock and the
    // burst on collecting it, the whirl, the throws, the sweet spot, the
    // flip out of the dash and the tally's curve. See
    // `docs/design/exploration/0014_shadow_reaver_marks_and_throws.md`.
    PlungeDive,           "Shadow Reaver", "Plunge, dives at (m/s)", Fixed, 0, fx(60,1);
    PlungeCone,           "Shadow Reaver", "Plunge, cone round straight down (turns)", Fixed, 0, fx(1,4);
    // These four were Gallows' blink to the shadow and its dive until
    // 2026-10-18, when it became a drive upward; the slots are kept, because
    // `tuned::SCALARS` is read by this enum's own discriminant.
    GallowsDrive,         "Shadow Reaver", "Gallows, drives (m)", Fixed, 0, fx(15,1);
    GallowsClimb,         "Shadow Reaver", "Gallows, climbs at least (turns)", Fixed, 0, fx(1,4);
    GallowsKept,          "Shadow Reaver", "Gallows, keeps of the drive after it (%)", Percent, 0, 100;
    SendAfterDash,        "Shadow Reaver", "Send, waits after a dash collects the shadow", Frames, 0, 180;
    ShadowReturn,         "Shadow Reaver", "Shadow, comes home after a send", Frames, 1, 900;
    ShadowCollectWithin,  "Shadow Reaver", "Shadow, collected standing within (m)", Fixed, 0, fx(5,1);
    BurstDamage,          "Shadow Reaver", "Burst, damage", Int, 0, 300;
    BurstRadius,          "Shadow Reaver", "Burst, radius (m)", Fixed, fx(1,2), fx(6,1);
    BurstLife,            "Shadow Reaver", "Burst, seen for", Frames, 1, 60;
    WhirlLasts,           "Shadow Reaver", "Whirl, lasts", Frames, 1, 300;
    WhirlEvery,           "Shadow Reaver", "Whirl, cuts every", Frames, 1, 60;
    ShadowRingSpeed,      "Shadow Reaver", "Plunge ring, speed (m/s)", Fixed, fx(1,1), fx(60,1);
    ShadowRingReach,      "Shadow Reaver", "Plunge ring, reach", Fixed, fx(1,1), fx(10,1);
    ShadowRingWidth,      "Shadow Reaver", "Plunge ring, width", Fixed, fx(1,10), fx(2,1);
    ShadowRingDamage,     "Shadow Reaver", "Plunge ring, damage", Int, 0, 200;
    ShadowRingPush,       "Shadow Reaver", "Plunge ring, push (m/s)", Fixed, 0, fx(20,1);
    ShadowRingStagger,    "Shadow Reaver", "Plunge ring, stagger", Frames, 0, 60;
    DiscThickness,        "Shadow Reaver", "Burst, half-thickness (m)", Fixed, fx(1,20), fx(2,1);
    ReaveSweet,           "Shadow Reaver", "Reave, sweet spot radius (m)", Fixed, 0, fx(2,1);
    ReaveSweetDamage,     "Shadow Reaver", "Reave, sweet spot damage (x)", Fixed, fx(1,1), fx(3,1);
    DashJumpHop,          "Shadow Reaver", "Dash jump, extra hop (m/s)", Fixed, 0, fx(15,1);
    DashFlip,             "Shadow Reaver", "Dash jump, flip lasts", Frames, 1, 60;
    ThrownSpread,         "Shadow Reaver", "Thrown blades, fan spread (turns)", Fixed, 0, fx(1,8);
    ThrownSpeed,          "Shadow Reaver", "Thrown blades, fly at (m/s)", Fixed, fx(1,1), fx(80,1);
    MarkFifth,            "Shadow Reaver", "Cash-in, damage the fifth mark adds", Int, 0, 900;
    MarkGap,              "Shadow Reaver", "Cash-in, frames between one mark going off and the next", Frames, 1, 5;
    // **The Bulwark on three clicks**, 2026-10-10: the ram, the bounce, the
    // battery spent on height, the sail and the step. See
    // `docs/design/exploration/0012_bulwark_on_three_clicks.md`.
    RamSpeed,             "Bulwark", "Battering ram, speed (m/s)", Fixed, 0, fx(30,1);
    RamLift,              "Bulwark", "Battering ram, lift (m/s)", Fixed, 0, fx(20,1);
    ReboundKick,          "Bulwark", "Rebound, thrown back at (m/s)", Fixed, 0, fx(30,1);
    ReboundLift,          "Bulwark", "Rebound, thrown up at (m/s)", Fixed, 0, fx(30,1);
    UnloadLift,           "Bulwark", "Unload, lift empty (m/s)", Fixed, 0, fx(30,1);
    UnloadLiftFull,       "Bulwark", "Unload, lift added when full (m/s)", Fixed, 0, fx(30,1);
    SailFall,             "Bulwark", "Sail, falls at most (m/s)", Fixed, 0, fx(20,1);
    StepLift,             "Bulwark", "Shield step, lift empty (m/s)", Fixed, 0, fx(30,1);
    StepLiftFull,         "Bulwark", "Shield step, lift added when full (m/s)", Fixed, 0, fx(30,1);
    StepForward,          "Bulwark", "Shield step, forward (m/s)", Fixed, 0, fx(20,1);
    // **The Elementalist after the third playtest**, 2026-10-10: the Updraft
    // from the floor worth more than a jump, and the Fire carpet's recovery
    // cut short into her next move. See `docs/design/feel-log.md`.
    UpdraftFloorLift,     "Elementalist", "Updraft from the floor, lift (m/s)", Fixed, 0, fx(40,1);
    UpdraftFloorPush,     "Elementalist", "Updraft from the floor, push along her run (m/s)", Fixed, 0, fx(12,1);
    CarpetCancelFrom,     "Elementalist", "Fire carpet, cancel opens into recovery", Frames, 0, 30;
    CarpetCancelFor,      "Elementalist", "Fire carpet, cancel open for", Frames, 0, 30;
    // **The Waterfall**, 2026-10-10 (`arena::waterfall`): how hard the falling
    // water pushes down a body in it, so nobody jumps up through the curtain.
    // Appended for the reason above.
    FallsPush,            "Valley", "Waterfall, pushes down at (m/s)", Fixed, 0, fx(30,1);
    // **A hunt is not ended by a step out of its room**, 2026-10-12: it holds
    // while anybody on their feet is within this far past the room's edge, so
    // backing out through a door mid-fight leaves the creature as it was.
    // Further than that, the hunt is over, unwon. See `valley::open`.
    HuntHeldPast,         "Valley", "Hunt, held this far outside its room (m)", Fixed, 0, fx(200,1);
    // **A range beaten rests this long** before its creature is back
    // (`valley::ranges`): long enough that walking back past it is quiet,
    // short enough that the valley fills again while you are out in it.
    RangeRest,            "Valley", "Range, rests after it is beaten (s)",     Int,   0, 3600;
    // **Regions** (`docs/design/regions.md`): the overlapping hexagons every
    // build keeps its books in, and the speed of light they are sized by.
    // `reach` and `speed` are a declaration, not a rule a move obeys: the dev
    // watchdog reports every effect that outruns them, and `tests/regions.rs`
    // holds the declaration to the fastest number in this table. `delay` is
    // how old a neighbour's outcome may be, `net::MAX_ROLLBACK_FRAMES`. See
    // `crate::region`.
    RegionReach,        "Regions",  "Reach, farthest anything acts (m)",          Fixed,  fx(1,1),  fx(200,1);
    RegionSpeed,        "Regions",  "Speed, fastest anything moves (m/s)",        Fixed,  fx(1,1),  fx(500,1);
    RegionDelay,        "Regions",  "Delay, oldest outcome a region takes",       Frames, 1,        30;
    RegionOverlap,      "Regions",  "Checksum zone, reaches past its hexagon (m)", Fixed, 0,        fx(50,1);
    RegionSize,         "Regions",  "Hexagon size, centre to corner (m)",         Fixed,  fx(4,1),  fx(2000,1);
    RegionNeighbourLag, "Regions",  "Simulated neighbour, heartbeat lag",         Frames, 0,        120;
    // **The crowd field** (`crate::crowd`, exploration 0018): how often a
    // region's aggregate is summed, how late the world reads it, and how
    // slowly what it reads moves. `tests/crowd.rs` holds `tau >= lookahead`.
    CrowdEpoch,         "Crowds",   "Epoch, frames between aggregates",           Frames, 1,        600;
    CrowdLookahead,     "Crowds",   "Lookahead, an aggregate read this late",     Frames, 0,        3600;
    CrowdTau,           "Crowds",   "Crowd and flow, time constant (frames)",     Frames, 1,        3600;
    CrowdHeatTau,       "Crowds",   "Heat, time constant (frames)",               Frames, 1,        3600;
    CrowdHears,         "Crowds",   "A pack hears the valley fill at (fighters)", Fixed,  0,        fx(64,1);
    // **The Dual mage's spellbook**, 2026-10-12: the curse's cap and the
    // purge's curve, the root, the sigils, the litanies (since the hop after an auto), the twin stars, the
    // Shadowstep, the Veil, the Equinox's levelling, the majors' steeper
    // growth and Judgement's columns, the Abyss's collapse and Apotheosis.
    // Appended for the reason above. See
    // `docs/design/exploration/0015_dual_mage_spellbook.md`.
    PurgeCurve, "Dual mage", "Purge, extra per stack (x)", Fixed, 0, fx(1,1);
    PurgeStaggerFrom, "Dual mage", "Purge, staggers from (stacks)", Int, 1, 9;
    CurseMost, "Dual mage", "Curse, most stacks", Int, 1, 7;
    RootFor, "Dual mage", "Root, lasts", Frames, 0, 120;
    SigilLasts, "Dual mage", "Sigil, lasts", Frames, 1, 900;
    SigilRadius, "Dual mage", "Sigil, radius (m)", Fixed, fx(1,2), fx(8,1);
    SanctuaryRadius, "Dual mage", "Sanctuary, sigil radius (m)", Fixed, fx(1,2), fx(8,1);
    SigilWards, "Dual mage", "Sigil, wards her by (%)", Percent, 0, 100;
    SigilBurn, "Dual mage", "Sigil, burns", Int, 0, 100;
    SigilsAtOnce, "Dual mage", "Sigils, at once", Int, 1, 4;
    AutoHopRecovery, "Dual mage", "Auto, recovery after a hop", Frames, 0, 30;
    BinaryRadius, "Dual mage", "Binary, orbit radius (m)", Fixed, fx(1,2), fx(4,1);
    BinaryStar, "Dual mage", "Binary, star radius (m)", Fixed, fx(1,10), fx(2,1);
    BinaryEvery, "Dual mage", "Binary, strikes a body every", Frames, 1, 120;
    BinaryDamage, "Dual mage", "Binary, damage a strike", Int, 0, 200;
    BinarySpin, "Dual mage", "Binary, turns a second", Fixed, 0, fx(4,1);
    ShadowstepBare, "Dual mage", "Shadowstep, without a body (m)", Fixed, 0, fx(20,1);
    ShadowstepBehind, "Dual mage", "Shadowstep, arrives behind them (m)", Fixed, 0, fx(4,1);
    VeilFor, "Dual mage", "Veil, untouchable for", Frames, 0, 60;
    EquinoxLevels, "Dual mage", "Equinox, levels by", Int, 0, 100;
    MajorSizeEmpty, "Dual mage", "Majors, size at empty (x)", Fixed, fx(1,10), fx(2,1);
    MajorSizeFull, "Dual mage", "Majors, size at full (x)", Fixed, fx(1,1), fx(4,1);
    JudgementColumns, "Dual mage", "Judgement, columns at full", Int, 1, 9;
    JudgementApart, "Dual mage", "Judgement, columns stand apart (m)", Fixed, fx(1,2), fx(8,1);
    AbyssCollapse, "Dual mage", "Abyss, collapse damage", Int, 0, 400;
    ApotheosisReach, "Dual mage", "Apotheosis, reaches (m)", Fixed, fx(1,1), fx(12,1);
    ApotheosisDamage, "Dual mage", "Apotheosis, damage", Int, 0, 400;
    CurseDrains, "Dual mage", "Curse, drained to her (%)", Percent, 0, 100;
    ShadowstepProbe, "Dual mage", "Shadowstep, probe for a creature, half-width (m)", Fixed, fx(1,50), fx(1,1);
    // **Her autos carry her** (2026-10-12, the second pass): a hop after each
    // one, the way she is holding, lifted by her lower bar. See
    // `docs/design/exploration/0016_dual_mage_controls.md`.
    AutoHop, "Dual mage", "Auto, hop (m)", Fixed, 0, fx(8,1);
    AutoHopSpeed, "Dual mage", "Auto, hop speed (m/s)", Fixed, fx(1,1), fx(60,1);
    AutoHopLift, "Dual mage", "Auto, hop lifts (m)", Fixed, 0, fx(4,1);
    AutoHopLiftFull, "Dual mage", "Auto, hop lifts at full, more (m)", Fixed, 0, fx(4,1);
    // **The second pass's second day** (2026-10-12): the air hop's rise,
    // the thing hung over her head, the long holds and what they vent, the
    // chain's reach, the flurry's dash, and Phase's carry. Appended for the
    // reason above. See `docs/design/exploration/0016_dual_mage_controls.md`.
    AutoAirJump, "Dual mage", "Auto, the air hop rises, once a jump (m)", Fixed, 0, fx(6,1);
    OverheadHeight, "Dual mage", "Overhead, hangs above her feet (m)", Fixed, fx(1,1), fx(8,1);
    HoldFills, "Dual mage", "Meter, a long hold fills", Int, 0, 100;
    ChainFirst, "Dual mage", "Chain lightning, finds a body this near the crosshair (m)", Fixed, 0, fx(12,1);
    ChainHop, "Dual mage", "Chain lightning, leaps to a body this near (m)", Fixed, 0, fx(16,1);
    ChainLinks, "Dual mage", "Chain lightning, bodies it strikes", Int, 1, 6;
    ChainRadius, "Dual mage", "Chain lightning, strike radius (m)", Fixed, fx(1,10), fx(3,1);
    FlurryDashSpeed, "Dual mage", "Flurry dash, speed (m/s)", Fixed, fx(1,1), fx(80,1);
    PhaseCarry, "Dual mage", "Phase, keeps this speed along the blink (m/s)", Fixed, 0, fx(30,1);
    PhaseRise, "Dual mage", "Phase, rises (m/s)", Fixed, 0, fx(20,1);
    // 2026-10-13: how far inside a lone arena's bounds a hop stops, so it
    // does not land her on the wall that stands on them.
    HopKeepsInside, "Dual mage", "Auto, hop stops this far inside the bounds (m)", Fixed, 0, fx(4,1);
    // 2026-10-13: the Flurry dash's disk, and the jump out of its run.
    FlurryPause, "Dual mage", "Flurry dash, the disk stands before she goes", Frames, 0, 60;
    FlurryJumpBuffer, "Dual mage", "Flurry dash, a jump this near the end keeps the run", Frames, 0, 30;
    FlurryJumpKeep, "Dual mage", "Flurry dash, the jump keeps this much of the run (x)", Fixed, 0, fx(3,2);
    // **The Blood mage as the blaster**, 2026-10-12: every stain is
    // collected -- walked into, teleported to, hit through -- and a hit
    // through one is harder for it. See
    // `docs/design/exploration/0015_blood_mage_blaster.md`.
    StainHitBonus,        "Blood mage", "Stain, a hit through one adds (% of its essence)", Int, 0, 300;
    StainWalkDrinks,      "Blood mage", "Stain, walked into drinks (% of its essence)", Int, 0, 100;
    TierTwo, "Blood mage", "Charge, tier two at", Frames, 1, 180;
    TierThree, "Blood mage", "Charge, tier three at", Frames, 1, 240;
    TierTwoCost, "Blood mage", "Charge, tier two costs (% of red)", Int, 0, 50;
    TierThreeCost, "Blood mage", "Charge, tier three costs (% of red)", Int, 0, 50;
    TierTwoPower, "Blood mage", "Charge, tier two hits (x)", Fixed, fx(1,1), fx(5,1);
    TierThreePower, "Blood mage", "Charge, tier three hits (x)", Fixed, fx(1,1), fx(8,1);
    ChargeGreyFaster, "Blood mage", "Charge, faster at full grey (x)", Fixed, fx(1,1), fx(3,1);
    VesselBleedsEvery, "Blood mage", "Vessel, 1% of red every", Frames, 1, 600;
    SpikeTwoPower, "Blood mage", "Black spike, tier two each (x)", Fixed, 0, fx(2,1);
    SpikeFieldRadius, "Blood mage", "Black spike, tier three field radius", Fixed, fx(1,1), fx(8,1);
    SpikeFieldPower, "Blood mage", "Black spike, tier three each wave (x)", Fixed, 0, fx(2,1);
    SpikeWaves, "Blood mage", "Black spike, tier three waves", Int, 1, 8;
    SpikeWaveEvery, "Blood mage", "Black spike, tier three wave every", Frames, 1, 90;
    WingsFrames, "Blood mage", "Blood wings, frames to cross", Frames, 1, 40;
    TeleportReach, "Blood mage", "Teleport, to a stain within (m)", Fixed, fx(1,1), fx(40,1);
    PlagueLasts, "Blood mage", "Hemoplague, cloud lasts", Frames, 1, 900;
    PlagueTick, "Blood mage", "Hemoplague, hurts every", Frames, 1, 120;
    PlagueHeight, "Blood mage", "Hemoplague, cloud height", Fixed, fx(1,1), fx(10,1);
    ChargeCrawl, "Blood mage", "Charge, walk while holding (%)", Int, 0, 100;
    EruptChain, "Blood mage", "Black spike, an eruption sets off stains this far past its edge (m)", Fixed, 0, fx(8,1);
    // **The Blood mage: stains, thralls and the Well**, 2026-10-13. See
    // `docs/design/exploration/0016_blood_mage_thralls_and_the_well.md`.
    // Retired 2026-10-19 with the Well itself; kept so the knobs after it
    // keep their places.
    WellFull, "Blood mage", "Well, full at (retired)", Int, 1, 2000;
    StainSettles, "Blood mage", "Stain, settles before it can be drunk", Frames, 0, 60;
    // **Renamed rather than removed** (2026-10-18): the Carpet and the golem
    // are gone, and their slots carry her ground -- `tuned::SCALARS` is read
    // by this enum's own discriminant. See
    // `docs/design/exploration/0021_blood_mage_territory.md`.
    GroundStainSpread, "Blood mage", "Ground, a stain spreads round it (m)", Fixed, 0, fx(4,1);
    GroundWidest, "Blood mage", "Ground, widest patch (m)", Fixed, fx(1,1), fx(15,2);
    GroundTouchLasts, "Blood mage", "Ground, a touch lasts", Frames, 1, 900;
    GroundStainLasts, "Blood mage", "Ground, a faded stain lasts", Frames, 1, 1800;
    CoagulateReach, "Blood mage", "Coagulate, gathers stains within (m)", Fixed, fx(1,1), fx(30,1);
    CoagulateSpeed, "Blood mage", "Coagulate, stains slide at (m/s)", Fixed, fx(1,1), fx(60,1);
    GroundBridge, "Blood mage", "Ground, bridges a gap of (m)", Fixed, 0, fx(8,1);
    ThrallCap, "Blood mage", "Thralls at once", Int, 1, 8;
    ThrallSpeed, "Blood mage", "Thrall, runs at (m/s)", Fixed, fx(1,1), fx(20,1);
    ThrallSeek, "Blood mage", "Thrall, goes for a body within (m)", Fixed, 0, fx(40,1);
    ThrallReach, "Blood mage", "Thrall, bites within (m)", Fixed, fx(1,4), fx(4,1);
    ThrallBite, "Blood mage", "Thrall, a bite spends (% of it)", Int, 1, 100;
    ThrallBiteLeast, "Blood mage", "Thrall, a bite spends at least", Int, 1, 200;
    ThrallBiteEvery, "Blood mage", "Thrall, bites every", Frames, 1, 120;
    ReapCone, "Blood mage", "Rising reap, cone half-width (cos)", Fixed, 0, fx(1,1);
    ReapHurl, "Blood mage", "Rising reap, hurls thralls at (m/s)", Fixed, 0, fx(40,1);
    ReapHurlFor, "Blood mage", "Rising reap, hurls thralls for", Frames, 1, 90;
    SwimSpeed, "Blood mage", "Swim, speed (x walk)", Fixed, fx(1,2), fx(4,1);
    HeartEvery, "Blood mage", "Heart, sends a thrall every", Frames, 1, 900;
    HeartGround, "Blood mage", "Heart, holds ground round it (m)", Fixed, fx(1,2), fx(15,2);
    GroundPower, "Blood mage", "Ground, her moves hit (x)", Fixed, fx(1,1), fx(3,1);
    PlagueFrom, "Blood mage", "Hemoplague, starts at radius", Fixed, fx(1,4), fx(8,1);
    PlagueTo, "Blood mage", "Hemoplague, grows to radius", Fixed, fx(1,1), fx(16,1);
    PlagueSlow, "Blood mage", "Hemoplague, slows to (x)", Fixed, 0, fx(1,1);
    FinisherPerGrey, "Blood mage", "Finisher, damage per grey spent (x)", Fixed, 0, fx(4,1);
    VinesGrow, "Blood mage", "Black vines, erupt out over", Frames, 1, 120;
    VinesLasts, "Blood mage", "Black vines, stand for", Frames, 1, 900;
    VinesTick, "Blood mage", "Black vines, bleed what enters every", Frames, 1, 120;
    VinesSize, "Blood mage", "Black vines, radius per cloud radius (x)", Fixed, fx(1,2), fx(3,1);
    ChainDelay, "Blood mage", "Stain, a chained eruption waits", Frames, 0, 60;
    CascadeFirst, "Blood mage", "Crimson cascade, pools round the first eruption", Int, 1, 12;
    CascadeBranch, "Blood mage", "Crimson cascade, pools each eruption spills", Int, 0, 6;
    CascadeGenerations, "Blood mage", "Crimson cascade, generations", Int, 1, 8;
    CascadeFuse, "Blood mage", "Crimson cascade, a pool erupts after", Frames, 1, 180;
    CascadeStep, "Blood mage", "Crimson cascade, pools land this far out (m)", Fixed, fx(1,2), fx(10,1);
    CascadeShare, "Blood mage", "Crimson cascade, each pool of its parent (x)", Fixed, fx(1,10), fx(1,1);
    CascadeLeast, "Blood mage", "Crimson cascade, smallest pool it spills", Int, 1, 200;
    CascadeTrack, "Blood mage", "Crimson cascade, reaches for stains within (m)", Fixed, 0, fx(30,1);
    CascadePower, "Blood mage", "Crimson cascade, an eruption per full stain (x)", Fixed, fx(1,10), fx(4,1);
    FinisherRepays, "Blood mage", "Finisher, pays back her spent grey per point dealt (%)", Int, 0, 400;
    SpikeSpreadMost, "Blood mage", "Black spike, widest ring at a full hold (m)", Fixed, 0, fx(10,1);
    SpikesMost, "Blood mage", "Black spike, spikes at a full hold", Int, 1, 7;
    GroundSeedOff, "Blood mage", "Ground, thrown off her ground seeds (x)", Fixed, fx(1,1), fx(3,1);
    // **The Champion's Rush, braced** (2026-10-12, exploration 0015 C1).
    // Appended, as every scalar is. A hit taken through most of the run costs
    // a share of its damage and does not stop him; one taken in its last few
    // frames is eaten whole, once; and damage summed over one Rush past the
    // break ends it the ordinary way. Nothing outlasts the run.
    RushDamageTaken,      "Champion", "Rush, damage taken while braced (%)", Percent, 0, 100;
    RushEatFrames,        "Champion", "Rush, last frames that eat a hit",    Frames, 0, 30;
    RushBreaks,           "Champion", "Rush, damage that breaks it",         Int,    0, 1000;
    // **The shoulder.** Running into a body is a hit, and it is the string's
    // first: the next click is the second link.
    ShoulderReach,        "Champion", "Shoulder, reach past touching (m)",   Fixed,  0, fx(3,1);
    ShoulderDamage,       "Champion", "Shoulder, damage",                    Int,    0, 400;
    ShoulderHitstun,      "Champion", "Shoulder, hitstun",                   Frames, 0, 90;
    ShoulderBlockstun,    "Champion", "Shoulder, blockstun",                 Frames, 0, 90;
    ShoulderKnockback,    "Champion", "Shoulder, knockback (m/s)",           Fixed,  0, fx(30,1);
    ShoulderFreeze,       "Champion", "Shoulder, impact freeze",             Frames, 0, 30;
    // **The Beat** (C2): the next link pressed inside the freeze of a link
    // that landed is a true link, and it hits harder and sticks longer.
    TrueLinkDamage,       "Champion", "True link, extra damage (%)",         Percent, 0, 200;
    TrueLinkFreeze,       "Champion", "True link, extra freeze",             Frames, 0, 30;
    // **The Hold** (C3): a link's button still down -- pressed for it, not
    // held over from the last one -- at the top of its wind-up charges it.
    // The longest hold is each link's own `channel` column; these say when a
    // hold is anything at all, when it is full, what a part charge adds, and
    // how fast he moves while he holds.
    HoldFrom,             "Champion", "Hold, a finisher after (frames held)", Frames, 1, 60;
    HoldMobility,         "Champion", "Hold, walk speed while holding (%)",  Percent, 0, 100;    // **The full charges** (C5): what each one throws, how far and how fast.
    CrescentReach,        "Champion", "Crescent, flies (m)",                       Fixed, fx(1,1), fx(30,1);
    CrescentSpeed,        "Champion", "Crescent, speed (m/s)",                     Fixed, fx(5,1), fx(80,1);
    CrescentRadius,       "Champion", "Crescent, half-width (m)",                  Fixed, fx(1,10), fx(3,1);
    CrescentDamage,       "Champion", "Crescent, damage",                          Int, 0, 600;
    BearReach,            "Champion", "Bear, paw lands this far out (m)",          Fixed, fx(2,1), fx(16,1);
    BearPaw,              "Champion", "Bear, paw and foreleg half-thickness (m)",  Fixed, fx(1,4), fx(4,1);
    BearSwing,            "Champion", "Bear, paw comes down over the wind-up's last (frames)", Frames, 1, 30;
    BearLinger,           "Champion", "Bear, fades over (frames)",                 Frames, 0, 120;
    BearDamage,           "Champion", "Bear, paw damage",                          Int, 0, 900;
    BearFreeze,           "Champion", "Bear, paw impact freeze (frames)",          Frames, 0, 60;
    BearHigh,             "Champion", "Bear, paw starts this high (m)",            Fixed, fx(2,1), fx(14,1);
    BearStands,           "Champion", "Bear, shoulder height as it rears (m)",     Fixed, fx(1,1), fx(12,1);
    BearShoulder,         "Champion", "Bear, shoulder over the paw as it lands (m)", Fixed, 0, fx(8,1);
    BearArm,              "Champion", "Bear, shoulder short of the paw as it lands (m)", Fixed, 0, fx(8,1);
    BearBehind,           "Champion", "Bear, stands this far behind him (m)",      Fixed, 0, fx(5,1);
    BearForearm,          "Champion", "Bear, share of the foreleg that strikes",   Fixed, 0, fx(1,1);
    BearRests,            "Champion", "Bear, paw stops this far off the floor (m)", Fixed, 0, fx(3,1);
    ShockwaveReach,       "Champion", "Shockwave, ring out to (m)",                Fixed, fx(1,1), fx(15,1);
    MeteorReach,          "Champion", "Meteor, ring out to (m)",                   Fixed, fx(1,1), fx(15,1);
    ShockwaveSpeed,       "Champion", "Shockwave, ring speed (m/s)",               Fixed, fx(5,1), fx(80,1);
    ShockwaveDamage,      "Champion", "Shockwave, ring damage",                    Int, 0, 600;
    MeteorRingDamage,     "Champion", "Meteor, ring damage",                       Int, 0, 600;
    ShockwaveCrush,       "Champion", "Shockwave, guard crushed for (frames)",     Frames, 0, 120;
    MeteorRise,           "Champion", "Meteor, leap rise (m/s)",                   Fixed, 0, fx(30,1);
    CutsReach,            "Champion", "Thousand Cuts, dashes (m)",                 Fixed, fx(1,1), fx(16,1);
    CutsSpeed,            "Champion", "Thousand Cuts, dash speed (m/s)",           Fixed, fx(5,1), fx(90,1);
    CutsDelay,            "Champion", "Thousand Cuts, cuts land after",            Frames, 0, 90;
    CutsEvery,            "Champion", "Thousand Cuts, a cut every",                Frames, 1, 30;
    CutsCount,            "Champion", "Thousand Cuts, cuts",                       Int, 1, 10;
    CutsDamage,           "Champion", "Thousand Cuts, damage a cut",               Int, 0, 400;
    CutsLastDamage,       "Champion", "Thousand Cuts, the last cut",               Int, 0, 600;
    CutsLaunch,           "Champion", "Thousand Cuts, the last cut throws up (m/s)", Fixed, 0, fx(30,1);
    CutsRadius,           "Champion", "Thousand Cuts, cuts reach off the line (m)", Fixed, fx(1,10), fx(3,1);
    JavelinSpeed,         "Champion", "Heaven-piercer, javelin speed (m/s)",       Fixed, fx(5,1), fx(120,1);
    JavelinRest,          "Champion", "Heaven-piercer, waits for him",             Frames, 0, 180;
    FollowSpeed,          "Champion", "Heaven-piercer, he follows at (m/s)",       Fixed, fx(5,1), fx(90,1);
    TearRadius,           "Champion", "Heaven-piercer, tear-out radius (m)",       Fixed, fx(1,2), fx(6,1);
    TearDamage,           "Champion", "Heaven-piercer, tear-out damage",           Int, 0, 600;
    TearLaunch,           "Champion", "Heaven-piercer, tear-out throws up (m/s)",  Fixed, 0, fx(30,1);
    // **Momentum** (C4): charge banked by fighting. Three tiers -- a third,
    // two thirds, full -- and full is a full charge on a tap.
    MomentumMax,          "Champion", "Momentum, the meter holds",                       Int, 1, 1000;
    MomentumHit,          "Champion", "Momentum, a hit that lands",                      Int, 0, 200;
    MomentumSwap,         "Champion", "Momentum, more for a different weapon",           Int, 0, 200;
    MomentumBeat,         "Champion", "Momentum, more for a true link",                  Int, 0, 200;
    MomentumFull,         "Champion", "Momentum, more for a full charge",                Int, 0, 200;
    MomentumHolds,        "Champion", "Momentum, holds after a hit for",                 Frames, 0, 255;
    MomentumDrain,        "Champion", "Momentum, drains a frame after",                  Int, 0, 100;
    MomentumHurt,         "Champion", "Momentum, a hit taken costs (%)",                 Percent, 0, 100;
    MomentumBuff,         "Champion", "Momentum, a full meter adds to every hit (%)",    Percent, 0, 100;
    MomentumSpend,        "Champion", "Momentum, a full meter spent adds to a finisher (%)", Percent, 0, 300;
    MomentumStagger,      "Champion", "Momentum, a full meter spent adds stagger",       Frames, 0, 120;
    // **Break and the Clash** (C6, C7): what his blows do to a creature's
    // strain over their damage, and what meeting a swing does.
    ImpactHammer,         "Champion", "Impact, hammer blows into strain (%)",              Percent, 100, 500;
    ImpactThird,          "Champion", "Impact, third links into strain (%)",               Percent, 100, 500;
    ImpactBeat,           "Champion", "Impact, true links into strain (%)",                Percent, 100, 500;
    ImpactFull,           "Champion", "Impact, full charges into strain (%)",              Percent, 100, 800;
    ImpactPoise,          "Champion", "Impact, share of a full charge's extra into poise (%)",  Percent, 0, 100;
    MeteorStumble,        "Champion", "Meteor, stumbles a creature for",                   Frames, 0, 300;
    ClashFlinch,          "Champion", "Clash, a creature flinches for",                    Frames, 0, 180;
    ClashStagger,         "Champion", "Clash, the lighter blow staggers for",              Frames, 0, 120;
    ClashFreeze,          "Champion", "Clash, both freeze for",                            Frames, 0, 60;
    ClashReach,           "Champion", "Clash, staggers a fighter within (m)",               Fixed, 0, fx(20,1);
    SlamDive,             "Champion", "Hammer slam from the air, dive speed (m/s)",         Fixed, fx(5,1), fx(80,1);
    SlamCone,             "Champion", "Hammer slam from the air, cone round straight down (turns)", Fixed, 0, fx(1,4);
    // **The step a body walks up** (2026-10-13, from play: "trying to walk
    // into a tiny little lip completely stops the character"). A grounded
    // body walked into a box whose top is no further above its feet than
    // this is put on top of it rather than stopped by it -- a kerb, a snow
    // cap on a rock, the lip of a seam in the land. Above it, a jump. A knee
    // high, 0.5 m, since 2026-10-16: a limb's boards met one at 0.45 m.
    HeaveRise,        "Heave", "A plate takes to come up",                          Frames, 10, 55;
    HeaveSettle,      "Heave", "A plate takes to settle after",                     Frames, 30, 200;
    HeaveStays,       "Heave", "Share of the lift that stays (x)",                  Fixed, 0, fx(1,1);
    HeaveBend,        "Heave", "Bend the soil takes before it breaks (slope)",      Fixed, fx(1,20), fx(2,1);
    HeaveKnock,       "Heave", "A plate's own knock up or down, whole range (m)",   Fixed, 0, fx(3,1);
    HeaveTilt,        "Heave", "A plate's own knock of tilt, whole range (slope)",  Fixed, 0, fx(1,1);
    HeaveOpenAfter,   "Heave", "The crown begins to open, after",                   Frames, 0, 60;
    HeaveOpenFrames,  "Heave", "The crown takes to open",                           Frames, 1, 120;
    HeaveCrownGap,    "Heave", "Crown, the part that drops in (share of half width)", Fixed, 0, fx(1,2);
    HeaveDoorReach,   "Heave", "Crown, how far the doors reach (share of half width)", Fixed, fx(1,10), fx(1,1);
    HeaveCrownDrop,   "Heave", "Crown, how far it drops in (x the height)",         Fixed, 0, fx(3,2);
    HeaveDoorSteepen, "Heave", "Doors, their tilt steeper by (x)",                  Fixed, 0, fx(3,1);
    HeaveDoorTilt,    "Heave", "Doors, inner edge stood up by (slope)",             Fixed, 0, fx(2,1);
    HeaveDoorLift,    "Heave", "Doors, lifted by (m)",                              Fixed, 0, fx(3,1);
    HeaveCrossFlat,   "Heave", "Crossing, share of the lift left (x)",              Fixed, 0, fx(1,1);
    HeaveCrossEase,   "Heave", "Crossing, eased back to the ridge over (m)",        Fixed, fx(1,1), fx(30,1);
    HeaveThrowBrake,  "Heave", "Throws a rider when it stops rising harder than (m/s2)", Fixed, 0, fx(200,1);
    HeaveThrowShare,  "Heave", "Thrown with this much of its upward speed (x)",     Fixed, 0, fx(4,1);
    HeaveThrowMost,   "Heave", "Thrown no faster than (m/s)",                       Fixed, 0, fx(30,1);
    // Where something breaks out: walkable while 1.5 x deep / wide is under
    // the steepest ground.
    HeaveHoleWide,    "Heave", "A hole it breaks out of is this far across its half (m)", Fixed, fx(2,1), fx(20,1);
    HeaveHoleDeep,    "Heave", "A hole's middle is this deep (m)",                  Fixed, 0, fx(10,1);
    HeaveHoleRim,     "Heave", "The earth round a hole is heaped this high (m)",    Fixed, 0, fx(4,1);
    HeaveHoleFrames,  "Heave", "A hole takes to open",                              Frames, 1, 120;
    HeaveSlotWide,    "Heave", "The slot it drags out of a hole is this far across its half (m)", Fixed, fx(2,1), fx(12,1);
    HeaveSlotDeep,    "Heave", "The slot's floor is this deep (m)",                 Fixed, 0, fx(8,1);
    HeaveSlotRamp,    "Heave", "The slot comes up to the ground at its end over (m)", Fixed, fx(3,1), fx(20,1);
    HeaveClodUp, "Heave", "Clods, most speed upward (m/s)", Fixed, 0, fx(30,1);
    HeaveClodOut, "Heave", "Clods, most speed aside (m/s)", Fixed, 0, fx(20,1);
    HeaveClodBack, "Heave", "Clods, most speed backward (m/s)", Fixed, 0, fx(20,1);
    HeaveClodGravity, "Heave", "Clods, how hard they fall (m/s2)", Fixed, fx(5,1), fx(60,1);
    HeaveClodSmall, "Heave", "Clods, the smallest across (m)", Fixed, fx(1,5), fx(3,1);
    HeaveClodBig, "Heave", "Clods, the greatest across (m)", Fixed, fx(1,5), fx(3,1);
    HeaveClodSolid, "Heave", "Clods, stood on from this across (m)", Fixed, fx(1,5), fx(4,1);
    HeaveClodSink, "Heave", "Clods, share of one sunk in (x)", Fixed, 0, fx(1,2);
    HeaveClodDamage, "Heave", "Clods, what a flying one does", Int, 0, 300;
    HeaveClodStun, "Heave", "Clods, stun of a flying one", Frames, 0, 60;
    HeaveClodPush, "Heave", "Clods, push of a flying one (m/s)", Fixed, 0, fx(30,1);
    HeaveTreeTilt, "Heave", "Trees, go over past this lean of the ground (slope)", Fixed, fx(1,20), fx(2,1);
    HeaveTreeFall, "Heave", "Trees, take this long to fall", Frames, 10, 120;
    HeaveTreeDamage, "Heave", "Trees, what a falling one does", Int, 0, 600;
    HeaveTreeStun, "Heave", "Trees, stun of a falling one", Frames, 0, 120;
    HeaveTreePush, "Heave", "Trees, push of a falling one (m/s)", Fixed, 0, fx(30,1);
    HeaveLogHigh, "Heave", "Logs, how high one lies (x its trunk's radius)", Fixed, fx(1,2), fx(2,1);
    StepOver,             "Movement", "Step, walked up onto (m)",                         Fixed, 0, fx(1,1);
    // **Four fighters** (2026-10-14). Every arena, seam and hunt names two
    // marks; the third and fourth fighters stand beside the first and second,
    // this far to the side away from the other mark (`arena::Mark::seat`).
    SeatFlank,            "Match",    "Third and fourth fighters, beside a mark (m)",       Fixed, 0, fx(6,1);
    // **The wall slide and the wall jump** (2026-10-16). Falling against the
    // side of a solid slows the fall a little -- gravity and terminal
    // velocity both scaled -- and counts as footing for the fall rule, so a
    // wall reached is a partial recovery. Space against it is a jump up and
    // away from it; off the same face again only from lower down than the
    // last. See `state::cling_to_the_wall`.
    WallSlideGravity,     "Air",      "Wall slide, gravity (x)",                             Fixed, fx(1,10), fx(1,1);
    WallSlideFall,        "Air",      "Wall slide, terminal velocity (x)",                   Fixed, fx(1,10), fx(1,1);
    WallStick,            "Air",      "Wall slide, held to the wall at (m/s)",               Fixed, 0, fx(4,1);
    WallJumpRise,         "Air",      "Wall jump, rise (x takeoff)",                         Fixed, 0, fx(3,2);
    WallJumpPush,         "Air",      "Wall jump, pushed off at (m/s)",                      Fixed, 0, fx(20,1);
    // **Every wall jump as high as the first** (2026-11-04, the owner: "get
    // rid of the decay per jump"): this slot was each one's falloff, and
    // now carries how long the kick is not steered back into the wall --
    // `tuned::SCALARS` is read by this enum's own discriminant.
    WallJumpLock,         "Air",      "Wall jump, stick into the wall not heard for",        Frames, 0, 40;
    WallJumpGrace,        "Air",      "Wall jump, still off a wall left",                    Frames, 0, 12;
    WallSameTurn,         "Air",      "Wall jump, same wall within (cos)",                   Fixed, fx(1,2), fx(1,1);
    WallSameGap,          "Air",      "Wall jump, same wall within (m)",                     Fixed, 0, fx(4,1);
    WallJumpDrop,         "Air",      "Wall jump, same wall again once this far below (m)",  Fixed, 0, fx(6,1);
    // **Which way the stick points at a wall** (2026-10-16): within this of
    // straight into it is into it, within this of straight out is away, and
    // anything between is along it -- the same three envelopes on a wall
    // slide and a ledge. See `state::lean_against`.
    WallCone,             "Air",      "Walls, into or away within (cos)",                    Fixed, 0, fx(1,1);
    // **The wall slide, steered** (2026-10-16). Started by pushing into a
    // wall while falling beside it, left by pushing away, and neither
    // changes faster than the flip allows; along the wall the stick steers
    // a little.
    WallSlideFlip,        "Air",      "Wall slide, on or off no faster than",                Frames, 0, 60;
    WallSlideSteer,       "Air",      "Wall slide, steered along at (m/s)",                  Fixed, 0, fx(10,1);
    WallSlideGrip,        "Air",      "Wall slide, steering arrives per frame (x)",          Fixed, fx(1,100), fx(1,1);
    // **The wall jump, overhauled** (2026-10-20, the owner: "really hard to
    // stick to a wall, really hard to get a wall jump, and even when I do
    // it's really hard to have any momentum forward"). A slide bleeds the
    // speed it brought along the wall by this much a frame (0.94 since
    // 2026-11-04, when the owner asked for it to go "pretty quickly"); it
    // grabs a fall faster than its own cap down to it over a few frames,
    // which is what being caught by the wall feels like; the stick along
    // the wall at the jump carries the body that way at least this fast;
    // and a press this many frames before the wall is kept until it arrives.
    WallSlideKeep,        "Air",      "Wall slide, keeps of its speed along, a frame (x)",   Fixed, fx(9,10), fx(1,1);
    WallSlideCatch,       "Air",      "Wall slide, grabs of a faster fall, a frame (x)",     Fixed, 0, fx(1,1);
    WallJumpCarry,        "Air",      "Wall jump, along where the stick points at (m/s)",    Fixed, 0, fx(15,1);
    WallJumpBuffer,       "Air",      "Wall jump, pressed before the wall and kept",         Frames, 0, 30;
    // **Only a wall is a wall** (2026-10-20, from play: "I am getting the
    // slide animation on very thin platforms where I wouldn't be able to
    // slide at all"). A face is slid on and jumped off only where it covers
    // this much of the body's height, and this much across it, behind the
    // body: the side of a slab or a narrow post is not one.
    WallFaceHigh,         "Air",      "Walls, a face covers the body at least (m)",          Fixed, 0, fx(3,1);
    WallFaceWide,         "Air",      "Walls, a face is at least this wide (m)",             Fixed, 0, fx(3,1);
    // **The ledge grab** (2026-10-16). A forgiving way up that is plainly not
    // the quick one: a body fully off an edge, not leaving it fast, with the
    // top at its hands and the stick not pushing away, catches it; the climb
    // up is slow, letting go is quick. See `state::catch_a_ledge` and
    // `state::hang_on`.
    LedgeAway,            "Ledge",    "Caught moving away from it at up to (m/s)",           Fixed, 0, fx(20,1);
    LedgeHoldOn,          "Ledge",    "Held into the wall from the catch, climbs after",     Frames, 0, 120;
    LedgeReachLow,        "Ledge",    "Caught, top over the feet from (m)",                  Fixed, 0, fx(3,1);
    LedgeReachHigh,       "Ledge",    "Caught, top over the feet up to (m)",                 Fixed, 0, fx(4,1);
    LedgeReach,           "Ledge",    "Caught within, past the body (m)",                    Fixed, 0, fx(1,1);
    LedgeDepth,           "Ledge",    "Hanging, feet under the top (m)",                     Fixed, fx(1,2), fx(3,1);
    LedgeCatch,           "Ledge",    "Catching, settles over",                              Frames, 1, 60;
    LedgeClimb,           "Ledge",    "Climbing up takes",                                   Frames, 1, 240;
    LedgeClimbRise,       "Ledge",    "Climbing up, share spent rising (%)",                 Percent, 0, 100;
    LedgeShuffle,         "Ledge",    "Hand over hand at (m/s)",                             Fixed, 0, fx(5,1);
    LedgeLetGo,           "Ledge",    "Let go, pushed off at (m/s)",                         Fixed, 0, fx(10,1);
    LedgeRegrab,          "Ledge",    "Not caught again for",                                Frames, 0, 120;
    // **The Blood mage's territory** (2026-10-18): her ground, swimming in
    // it, her thralls stronger on it, hearts, and the scythe's three moves.
    // See `docs/design/exploration/0021_blood_mage_territory.md`.
    GroundSlack,          "Blood mage", "Ground, counts this far above or below it (m)",    Fixed, 0, fx(3,1);
    GroundJoinedEvery,    "Blood mage", "Ground, joined loses a frame of life every",       Frames, 1, 20;
    GroundBridgeEvery,    "Blood mage", "Ground, bridges are laid every",                   Frames, 1, 60;
    GroundBridgeOverlap,  "Blood mage", "Ground, a bridge reaches past both edges (m)",     Fixed, 0, fx(2,1);
    GroundTouchLeast,     "Blood mage", "Ground, a touch lays at least (m)",                Fixed, 0, fx(4,1);
    SwimHeight,           "Blood mage", "Swim, stands this tall (m)",                       Fixed, fx(1,10), fx(2,1);
    SwimPop,              "Blood mage", "Swim, pops out at the edge at (m/s)",              Fixed, 0, fx(30,1);
    ThrallGroundBite,     "Blood mage", "Thrall, on her ground bites (x)",                  Fixed, fx(1,1), fx(4,1);
    ThrallGroundSpeed,    "Blood mage", "Thrall, on her ground runs (x)",                   Fixed, fx(1,1), fx(4,1);
    ThrallLeash,          "Blood mage", "Thrall, leaves her ground by (m)",                 Fixed, 0, fx(20,1);
    HeartFromPaid,        "Blood mage", "Heart, holds what she paid (x)",                   Fixed, 0, fx(10,1);
    HeartLeast,           "Blood mage", "Heart, holds at least",                            Int, 1, 2000;
    HeartThrall,          "Blood mage", "Heart, a thrall costs it",                         Int, 1, 500;
    HeartsMost,           "Blood mage", "Hearts at once",                                   Int, 1, 4;
    ReapGroundStep,       "Blood mage", "Reap, lunges further on her ground (x)",           Fixed, fx(1,1), fx(4,1);
    SweepThird,           "Blood mage", "Sweep, the third of a string hits (x)",            Fixed, fx(1,1), fx(4,1);
    HarvestReach,         "Blood mage", "Harvest, reaches all round (m)",                   Fixed, fx(1,1), fx(12,1);
    // **A heart is earned** (2026-10-18): what she has to deal to plant one.
    HeartMeterFull,       "Blood mage", "Heart, earned by dealing",                         Int, 1, 5000;
    // **The Elementalist's QoL pass**, 2026-10-18, appended for the reason
    // everything above is. Wind that has caught fire burns.
    WindFireBurn,         "Elementalist", "Wind on fire, Air ball burns per tick",           Int, 0, 300;
    DraftFireBurn,        "Elementalist", "Wind on fire, a draft burns each body for",        Int, 0, 400;
    // Her Updraft in the air pushes her along her walk, by how much of a
    // short stretch round the press she held it: the tilt (2026-11-03).
    UpdraftTiltWindow,    "Elementalist", "Updraft, the tilt is read over (frames)",         Frames, 1, 30;
    UpdraftAirPush,       "Elementalist", "Updraft, in the air, pushed along her walk up to (m/s)", Fixed, 0, fx(30,1);
    // Fissure's surge: the stone comes up while it slides, carrying whoever
    // stands at its front and striking the rest harder the longer it was held.
    SurgeSpeed,           "Elementalist", "Fissure surge, speed (m/s)",                      Fixed, fx(1,1), fx(60,1);
    SurgeDamageGain,      "Elementalist", "Fissure surge, damage at a full hold (+x)",       Fixed, 0, fx(5,1);
    SurgeKnockGain,       "Elementalist", "Fissure surge, knockback at a full hold (+x)",    Fixed, 0, fx(5,1);
    SurgeLift,            "Elementalist", "Fissure surge, throws up at (m/s)",               Fixed, 0, fx(30,1);
    // **The Reaver's tweaks**, 2026-10-18: the dash jump's rise cut with its
    // carry, and the Fan's hang worn down by throwing it again. See
    // `docs/design/kits/shadow-reaver.md`.
    DashJumpRise,         "Shadow Reaver", "Dash jump, keeps of the rise (%)",   Percent, 0, 100;
    FanFalloff,           "Shadow Reaver", "Fan, hang each one after (x)",       Fixed, 0, fx(1,1);
    FanForget,            "Shadow Reaver", "Fan, the run forgotten after",       Frames, 1, 600;
    // **A crossbred creature in a fight** (2026-10-18, `sim::breed::actor`
    // and `brain`). Appended, as every knob above is. How fast a built body
    // turns, how often its brain glances, how long it waits between moves
    // when calm, and when it runs rather than walks to close.
    BreedTurn,            "Breeding", "Turns a second, times the root of its length",        Fixed, fx(1,20), fx(4,1);
    BreedGlance,          "Breeding", "Glances every",                                       Frames, 1, 60;
    BreedPause,           "Breeding", "Waits between moves, at no aggression",               Frames, 0, 240;
    BreedRunLengths,      "Breeding", "Runs to close beyond (body lengths)",                 Fixed, 0, fx(10,1);
    BreedRunAtLeast,      "Breeding", "Runs to close beyond, at least (m)",                  Fixed, 0, fx(40,1);
    // **Burrowing** (2026-10-18): how long a body may stay under before it
    // has to come up (bestiary §1.9: nowhere free, and under is where it
    // cannot be hit), and how fast it travels there, as a share of its
    // top speed.
    BreedUnderMost,       "Breeding", "Stays under at most",                                 Frames, 30, 1200;
    BreedUnderSpeed,      "Breeding", "Travels under at (x top speed)",                      Fixed, fx(1,10), fx(1,1);
    BreedBurrowFrom,      "Breeding", "Goes under to close beyond (mark widths)",            Fixed, 0, fx(10,1);
    // **The morph** (2026-10-18): an egg fed to it makes it that
    // creature's young; every trophy fed to it is a generation, one part
    // of the donor in a fixed order and its sliders a fixed share of the
    // way (`breed::cross::feed`, 2026-10-19: no dice), and it grows as it
    // eats.
    MorphSliderGain,      "Morph",    "Sliders pulled (x a lineage's)",                      Fixed, fx(1,1), fx(10,1);
    MorphBorn,            "Morph",    "Hatched at (share of grown)",                         Fixed, fx(1,10), fx(1,1);
    MorphGrows,           "Morph",    "Grows a trophy (share of grown)",                     Fixed, 0, fx(1,1);
    // **What you carry** (2026-10-18, `crate::keep`): eggs and trophies,
    // picked up by walking into them, and the morph at heel.
    KeepPickup,           "Keep",     "Picked up within (m)",                                Fixed, fx(1,4), fx(4,1);
    KeepEggBehind,        "Keep",     "An egg lies behind its creature by (m)",              Fixed, 0, fx(30,1);
    KeepTrophies,         "Keep",     "Trophies a beaten creature drops",                    Int, 1, 5;
    KeepFollow,           "Keep",     "At peace, the morph stays within (m)",                Fixed, fx(1,2), fx(10,1);
    KeepFollowFight,      "Keep",     "With nothing to hide behind, the morph hides back (m)", Fixed, fx(2,1), fx(30,1);
    KeepFeedCool,         "Keep",     "Eats again after",                                    Frames, 1, 240;
    KeepCatchUp,          "Keep",     "The morph, left further than this, catches up (m)",   Fixed, fx(2,1), fx(200,1);
    KeepHurry,            "Keep",     "The morph hurries at most (x its walk)",              Fixed, fx(1,1), fx(5,1);
    // **Roaming** (2026-10-19, exploration 0023, `valley::roam`): a creature
    // after somebody leaves its bounds and follows them over the map; with
    // no egg to get back it gives up in time and walks home.
    RoamFar,              "Roam",     "Far from home past its edge (m)",                     Fixed, 0, fx(100,1);
    RoamGiveUpTime,       "Roam",     "Gives up after this long far from home (s)",          Int, 1, 600;
    RoamGiveUpDistance,   "Roam",     "Gives up at once this far past its edge (m)",         Fixed, fx(10,1), fx(2000,1);
    RoamTerritorial,      "Roam",     "A territorial one keeps at it (%)",                   Percent, 0, 300;
    RoamPeaceful,         "Roam",     "A peaceful one keeps at it (%)",                      Percent, 0, 300;
    RoamPace,             "Roam",     "Travelling, at (x its gallop)",                       Fixed, fx(1,4), fx(2,1);
    RoamHomePace,         "Roam",     "Walking home, at (x its gallop) -- the pull of home",  Fixed, fx(1,10), fx(2,1);
    RoamEngage,           "Roam",     "Fights as at home within (m)",                        Fixed, fx(2,1), fx(60,1);
    RoamReach,            "Roam",     "Walking home, gone once nobody is within (m)",        Fixed, fx(10,1), fx(400,1);
    RoamProbe,            "Roam",     "Looks ahead for a way this far (m)",                  Fixed, fx(1,1), fx(20,1);
    RoamStep,             "Roam",     "Steps up at most (m)",                                Fixed, 0, fx(3,1);
    RoamDrop,             "Roam",     "Steps down at most (m)",                              Fixed, 0, fx(10,1);
    RoamDoor,             "Roam",     "Through a doorway once within (m)",                   Fixed, fx(1,2), fx(10,1);
    RoamReframe,          "Roam",     "Out, the world moves to a nearer place by (m)",       Fixed, fx(1,1), fx(200,1);
    // **The Black spike as the finisher of a bleed** (2026-10-19): a spike
    // that lands erupts out of the blow at once, sized by what it dealt and
    // worth this much of it; and every eruption spreads out over a few
    // frames rather than appearing whole, setting off the stains its edge
    // reaches as it goes. See `docs/design/kits/blood-mage.md`.
    SpikeHitErupts,       "Blood mage", "Black spike, a hit erupts for (x what it dealt)",  Fixed, 0, fx(2,1);
    EruptSpread,          "Blood mage", "Black spike, an eruption spreads out over",        Frames, 1, 30;
    // **An eruption is worth its stain** (2026-10-19): its blow is the blood
    // in the stain times this, not the spike's row -- a bleed tick's small
    // stain is a small blast, a big pool a big one.
    StainErupts,          "Blood mage", "Black spike, a stain erupts for (x its blood)",    Fixed, 0, fx(4,1);
    // **The Reaping** (2026-10-19): how long the picture of a cash-in at a
    // full tally plays. Presentation that lives in the snapshot, because its
    // clock has to survive a rollback.
    ReapingLife,          "Reaver",   "Cash-in, the Reaping plays for",                       Frames, 20, 180;
    // **Only a press throws a link** (2026-10-20): a held weapon button no
    // longer runs the string. A press made a little before the next link may
    // start is kept this long and comes out when it may.
    PressKept,            "Champion", "Chain, a press waits for its link",                    Frames, 0, 30;
    // **The Beat is a rhythm** (2026-10-20, from play): its sweet spot is a
    // stretch of the window counted from the moment he may act again, the
    // same place for every weapon, never as soon as possible.
    BeatAt,               "Champion", "Beat, falls at (% of the window)",                     Percent, 0, 100;
    BeatLasts,            "Champion", "Beat, lasts",                                          Frames, 1, 30;
    // **The Elementalist's pushes cut her recovery** (2026-10-21, from play):
    // `Q` or `E` asked for this far into the recovery of anything else she
    // throws comes out at once, so the push onto what she just made is not
    // two moves of waiting. See `state::cancel_into_a_push`.
    PushCancelFrom,       "Elementalist", "Q and E, cut a recovery from",                     Frames, 0, 30;
    // **Each carpet in a jump hangs her less** (2026-10-21, from play): the
    // carpet's long hang is for the Updraft into it, not for a string of
    // carpets that never comes down. See `state::Player::carpets`.
    CarpetHangFalloff,    "Elementalist", "Fire carpet, each hang after",                      Fixed, 0, fx(1,1);
    // **The Fire carpet sinks** (2026-10-21, from play): it comes down at
    // this speed for as long as it hangs, and an end that meets the floor
    // rests on it -- so one laid low enough ends up lying on the ground.
    CarpetSink,           "Elementalist", "Fire carpet, sinks at (m/s)",                      Fixed, 0, fx(5,1);
    // **A full Strike flashes** (2026-10-21, from play): the pillar it spent
    // shoots up and is gone over this many frames, never long enough to burn.
    StrikeFlash,          "Elementalist", "Strike, a full one flashes for",                   Frames, 1, 25;
    // **A morph getting up and getting down** (2026-10-21, `breed::climb`):
    // the creatures' one motion, for a body that is not a species and has no
    // climb row of its own -- shares of its own shoulder, so it scales with
    // what it grew into.
    MorphClimbReach,      "Morph",    "Gets up onto (x shoulder)",                            Fixed, 0, fx(3,1);
    MorphClimbDrop,       "Morph",    "Gets down off (x shoulder)",                           Fixed, 0, fx(3,1);
    MorphClimbStep,       "Morph",    "Walks up a step under (x shoulder)",                   Fixed, 0, fx(1,1);
    MorphClimbFrames,     "Morph",    "Getting up, frames",                                   Frames, 1, 240;
    MorphClimbPerMetre,   "Morph",    "Getting up, frames a metre",                           Frames, 0, 120;
    MorphClimbDown,       "Morph",    "Getting down (x getting up)",                          Fixed, fx(1,10), fx(2,1);
    MorphClimbClear,      "Morph",    "Feet clear the lip by (x shoulder)",                   Fixed, 0, fx(1,2);
    MorphClimbDip,        "Morph",    "Settles before it pushes (x shoulder)",                Fixed, 0, fx(1,2);
    // **Knockback between fighters** (2026-10-21; the stun thread of
    // 2026-09-13, `docs/design/stun.md`). What a class divides a fighter's
    // shove by -- above one is a heavy -- and the swell: how much further and
    // longer a blow holds somebody who has already lost part of their bar.
    // Fighter against fighter only; a creature's blows read none of these.
    WeightBulwark,        "Knockback", "Weight, Bulwark (x)",                                 Fixed, fx(1,2), fx(2,1);
    WeightChampion,       "Knockback", "Weight, Champion (x)",                                Fixed, fx(1,2), fx(2,1);
    WeightReaver,         "Knockback", "Weight, Shadow Reaver (x)",                           Fixed, fx(1,2), fx(2,1);
    WeightElementalist,   "Knockback", "Weight, Elementalist (x)",                            Fixed, fx(1,2), fx(2,1);
    WeightBloodMage,      "Knockback", "Weight, Blood mage (x)",                              Fixed, fx(1,2), fx(2,1);
    WeightDualMage,       "Knockback", "Weight, Dual mage (x)",                               Fixed, fx(1,2), fx(2,1);
    WeightRecruit,        "Knockback", "Weight, Recruit (x)",                                 Fixed, fx(1,2), fx(2,1);
    SwellKnockback,       "Knockback", "Swell, knockback added at death (x)",                 Fixed, 0, fx(8,1);
    SwellBlow,            "Knockback", "Swell, added per share of the bar a blow takes (x)",  Fixed, 0, fx(20,1);
    SwellHitstun,         "Knockback", "Swell, hitstun added at death (x)",                   Fixed, 0, fx(3,1);
    ComboDecay,           "Knockback", "Swell kept per hit in a string",                      Fixed, 0, fx(1,1);
    // **Knockback starts higher** (2026-10-21, from play): at full health a
    // fighter's shove is this times the table, rising in a straight line to
    // the same multiple at death it reached before. Sideways only.
    SwellStart,           "Knockback", "Knockback at full health (x)",                        Fixed, fx(1,2), fx(4,1);
    // **King of the Hill** (2026-10-21, `crate::versus`): the point is
    // locked for a while at the start, a capture takes this long for one
    // fighter (a second adds this share again), a point nobody stands on
    // drains a capture at this share of one capper, each side's clock runs
    // this long while it holds the point, and the dead stand back up after
    // this wait. Appended: `tuned::SCALARS` is read by this enum's own
    // discriminant.
    HillUnlock,           "Match",    "King of the hill, point unlocks after",               Frames, 0, 3600;
    HillCapture,          "Match",    "King of the hill, a capture takes",                   Frames, 30, 1800;
    HillSecond,           "Match",    "King of the hill, a second capper adds (%)",          Percent, 0, 100;
    HillDecay,            "Match",    "King of the hill, an empty point drains (%)",         Percent, 0, 100;
    HillClock,            "Match",    "King of the hill, each side's clock",                 Frames, 600, 36000;
    HillRespawn,          "Match",    "King of the hill, the dead are back after",           Frames, 0, 1200;
    // **The point is a column** (2026-10-21, from play): feet anywhere over
    // the disc up to this high count, so a jump on it is still on it --
    // seven metres, over the Dual mage's six-metre hop. A map's own headroom
    // caps it (`versus::Hill::room`).
    HillColumn,           "Match",    "King of the hill, the point counts up to (m)",        Fixed, 0, fx(12,1);
    // **A heavy blow holds a creature too** (2026-10-21, from play): a
    // fighter's blow on a creature from a move whose impact freeze is at
    // least this freezes both of them for it, as between two fighters.
    // Lighter blows freeze nothing, as before.
    FreezeHeavyOnCreature, "Offence", "Impact freeze on a creature, a move's at least",     Frames, 0, 30;
    // **The pick before a versus round** (2026-10-22, from the owner): a
    // class change used to restart everybody's fight, which against people
    // is the whole match stopping for one player. Now every versus round
    // opens with this long to choose, and the classes are locked for the
    // round itself (`Phase::Picking`).
    ClassPick,            "Match",    "Versus, time to choose classes before a round",       Frames, 0, 3600;
    // **The dodge grew, these two did not** (2026-10-22): the grounded dodge
    // went from 22 frames to 26 and a fifth further, from play, and the
    // Reaver's dash to her shadow and the Blood mage's pop out of her ground
    // had borrowed its length. Each keeps the length it had as its own knob,
    // so the dodge's feel is not also a change to how far either reaches.
    // Appended: `tuned::SCALARS` is read by this enum's own discriminant.
    ShadowDashFrames,     "Shadow Reaver", "Dash to the shadow, lasts at most",              Frames, 1, 60;
    SwimPopFrames,        "Blood mage", "Swim, the pop out lasts",                          Frames, 1, 60;
    // **Five points in a row** (2026-11-03, `crate::versus::Front`): the
    // middle is locked this long at the start, a round runs this long at
    // most, and every capture gives this much of it back. A capture itself
    // takes King of the Hill's time, with its share for a second capper.
    // Appended: `tuned::SCALARS` is read by this enum's own discriminant.
    FrontUnlock,          "Match",    "Five points, the middle unlocks after",               Frames, 0, 3600;
    FrontClock,           "Match",    "Five points, a round lasts at most",                  Frames, 3600, 36000;
    FrontBonus,           "Match",    "Five points, a capture adds to the clock",            Frames, 0, 7200;
    // **The tilt, and the columns that hold you** (2026-11-03, from play).
    // How far before the Updraft's press the walk is read from, and an
    // updraft's hold on a body: its flat speed bled off, and a pull to its
    // middle. Appended: `tuned::SCALARS` is read by this enum's own discriminant.
    UpdraftTiltBefore,    "Elementalist", "Updraft, the tilt is read from before the press (frames)", Frames, 0, 16;
    VentDrag,             "Valley",   "Updraft, bleeds a body's flat speed (share a second)", Fixed, 0, fx(10,1);
    VentPull,             "Valley",   "Updraft, draws a body to its middle (m/s per s at the rim)", Fixed, 0, fx(40,1);
    // **A jump is a press, not a hold** (2026-11-03): how long a press of
    // space before the feet arrive still jumps on landing.
    JumpBuffer,           "Air",      "Jump, a press before landing still jumps for (frames)", Frames, 0, 30;
    // **The least the walk keys steer in the air** (2026-11-03): a floor
    // under every class's steering. See `tuning::air_drift_floor`.
    AirDriftFloor,        "Air",      "Steering, the walk keys reach at least (m/s)",     Fixed, 0, fx(5,1);
    // **The Dual mage's magic is aimed at her** (2026-11-04,
    // `docs/design/exploration/0037_dual_mage_the_razor_edge.md`): where the
    // beings strike from, the spring out of an annihilation, the lance's
    // lunge, the storm that hunts her, and Ascension's wave and its unbidden
    // strikes. Appended: `tuned::SCALARS` is read by this enum's own
    // discriminant.
    BehindBack,           "Dual mage", "Behind, the beings strike from this far back (m)",  Fixed, 0, fx(6,1);
    BehindRise,           "Dual mage", "Behind, and this high over her middle (m)",          Fixed, 0, fx(3,1);
    SpringLift,           "Dual mage", "Annihilation, the spring rises (m/s)",               Fixed, 0, fx(40,1);
    SpringAlong,          "Dual mage", "Annihilation, the spring carries her (m/s)",         Fixed, 0, fx(30,1);
    SpringFalloff,        "Dual mage", "Annihilation, each spring after is worth (share)",   Fixed, 0, fx(1,1);
    LanceLunge,           "Dual mage", "Lance, she lunges clear at (m/s)",                   Fixed, 0, fx(40,1);
    LanceLungeUp,         "Dual mage", "Lance, and rises at (m/s)",                          Fixed, 0, fx(30,1);
    StormDash,            "Dual mage", "Storm, she dashes in and out at (m/s)",              Fixed, fx(5,1), fx(120,1);
    StormOut,             "Dual mage", "Storm, carries through at (m/s)",                    Fixed, 0, fx(40,1);
    WaveRise,             "Dual mage", "Ascension, the wave rises (a second)",               Fixed, 0, fx(200,1);
    WaveVent,             "Dual mage", "Ascension, a move she throws pushes the wave back",  Int, 0, 100;
    WaveBreaks,           "Dual mage", "Ascension, the wave breaks at",                      Int, 0, 100;
    UnbiddenEvery,        "Dual mage", "Ascension, an unbidden strike every, at the break",  Frames, 4, 240;
    UnbiddenWarn,         "Dual mage", "Ascension, an unbidden strike lands after",          Frames, 1, 120;
    UnbiddenDamage,       "Dual mage", "Ascension, an unbidden strike hurts her",            Int, 0, 400;
    UnbiddenRadius,       "Dual mage", "Ascension, an unbidden strike reaches (m)",          Fixed, fx(1,10), fx(6,1);
    BehindSide,           "Dual mage", "Behind, and this far to the side, over her shoulder (m)", Fixed, 0, fx(3,1);
    // **Strikes prime the holds; the lance costs; the grand annihilation**
    // (2026-11-04, from play). Appended: `tuned::SCALARS` is read by this
    // enum's own discriminant.
    PrimedFor,            "Dual mage", "Primed, a landed strike primes a hold for",          Frames, 0, 120;
    PrimedShare,          "Dual mage", "Primed, a primed hold keeps this share of its wind-up", Fixed, 0, fx(1,1);
    LanceSpends,          "Dual mage", "A big hold spends of its bar (the lance light, the storm dark)", Int, 0, 100;
    GrandSize,            "Dual mage", "Grand annihilation, size (x)",                       Fixed, fx(1,1), fx(5,1);
    GrandPower,           "Dual mage", "Grand annihilation, worth (x)",                      Fixed, fx(1,1), fx(10,1);
    // **The Blood mage: the world bleeds** (2026-11-04, exploration 0038):
    // the Cast and its zip, the Red Hand, the spike only from a pool and the
    // plant it leaves, and the floor the scythe cuts. Appended:
    // `tuned::SCALARS` is read by this enum's own discriminant.
    CastSpeed, "Blood mage", "Cast, the head flies at (m/s)", Fixed, fx(5,1), fx(120,1);
    CastHolds, "Blood mage", "Cast, holds for", Frames, 1, 300;
    CastSlow, "Blood mage", "Cast, slows a fighter it holds to (x)", Fixed, 0, fx(1,1);
    CastLeastLeash, "Blood mage", "Cast, the leash is at least (m)", Fixed, 0, fx(20,1);
    CastStagger, "Blood mage", "Cast, wrenched free, staggers for", Frames, 0, 60;
    CastShove, "Blood mage", "Cast, wrenched free, shoves toward her at (m/s)", Fixed, 0, fx(30,1);
    CastDrag, "Blood mage", "Cast, drags home at (m/s)", Fixed, fx(1,1), fx(80,1);
    CastBleeds, "Blood mage", "Cast, a bite in the world bleeds", Int, 0, 500;
    ZipSpeed, "Blood mage", "Zip, hauls her at (m/s)", Fixed, fx(5,1), fx(80,1);
    ZipKeeps, "Blood mage", "Zip, keeps of its speed", Fixed, 0, fx(3,2);
    ZipJumpBuffer, "Blood mage", "Zip, a jump this near the end fires on arrival (frames)", Frames, 0, 30;
    RendThird, "Blood mage", "Rend, the third of a string hits (x)", Fixed, fx(1,1), fx(4,1);
    SeizePlantReach, "Blood mage", "Seize, throws onto a plant within (m)", Fixed, 0, fx(15,1);
    SeizeRing, "Blood mage", "Seize, slammed, bleeds a ring this wide (m)", Fixed, 0, fx(5,1);
    SeizeDrive, "Blood mage", "Seize, in the air drives them down at (m/s)", Fixed, 0, fx(60,1);
    SpikeSmallPool, "Blood mage", "Black spike, a small pool holds up to", Int, 1, 500;
    SpikeBigPool, "Blood mage", "Black spike, a big pool holds at least", Int, 1, 2000;
    SpikeRiseSmall, "Blood mage", "Black spike, a small pool rises in", Frames, 1, 60;
    SpikeRiseBody, "Blood mage", "Black spike, a fighter's pool rises in", Frames, 1, 60;
    SpikeRiseBig, "Blood mage", "Black spike, a big pool rises in", Frames, 1, 60;
    SpikeLaunchesHer, "Blood mage", "Black spike, launches her at (m/s)", Fixed, 0, fx(40,1);
    PlantStands, "Blood mage", "Plant, stands for", Frames, 1, 1200;
    PlantScale, "Blood mage", "Plant, size (x a stone)", Fixed, fx(1,10), fx(3,1);
    PlantLashReach, "Blood mage", "Plant, lashes within (m)", Fixed, 0, fx(8,1);
    PlantLashEvery, "Blood mage", "Plant, lashes every", Frames, 1, 240;
    PlantLashSlow, "Blood mage", "Plant, a lash slows to (x)", Fixed, 0, fx(1,1);
    ThornsReach, "Blood mage", "Reaped thorns, fly (m)", Fixed, fx(1,1), fx(30,1);
    ThornsCone, "Blood mage", "Reaped thorns, cone half-width (cos)", Fixed, 0, fx(1,1);
    SweepBleeds, "Blood mage", "Sweep, cuts the floor for", Int, 0, 500;
    RisingReapBleeds, "Blood mage", "Rising reap, cuts the floor for", Int, 0, 500;
    // **The world bleeds, from play** (2026-11-06): the head holds the world
    // long enough to choose the zip, and a spike on bare ground rises like a
    // fighter's pool. Appended: `tuned::SCALARS` is read by this enum's own
    // discriminant.
    CastHoldsWorld, "Blood mage", "Cast, holds the world or a creature for", Frames, 1, 600;
    ZipQueue, "Blood mage", "Zip, a press while the head flies waits for its bite", Flag, 0, 1;
    SeizeLift, "Blood mage", "Seize, holds them up for", Frames, 1, 60;
    SeizeLiftHeight, "Blood mage", "Seize, lifts them this high (m)", Fixed, 0, fx(4,1);
    // **The scythe's head is a physical thing** (2026-11-07, from play: "it
    // feels like a magic skillshot"). Appended: `tuned::SCALARS` is read by
    // this enum's own discriminant.
    CastGravity, "Blood mage", "Cast, the head falls at (m/s2)", Fixed, 0, fx(80,1);
    ReelAccel, "Blood mage", "Cast, reeled home, speeds up at (m/s2)", Fixed, fx(1,1), fx(400,1);
    ZipPull, "Blood mage", "Zip, the chain pulls her at (m/s2)", Fixed, fx(1,1), fx(400,1);
    ZipStart, "Blood mage", "Zip, the first tug (m/s)", Fixed, 0, fx(30,1);
    // **Left click on the chain, the shrike, and the Red Hand's charge**
    // (2026-11-07, the owner's answers). Appended.
    ReelFull, "Blood mage", "Chain, left held this long reels them in", Frames, 1, 120;
    ChainReel, "Blood mage", "Chain, reels them in at (m/s)", Fixed, fx(1,1), fx(60,1);
    ImpaleFor, "Blood mage", "Shrike, impaled on a plant for", Frames, 1, 240;
    ShrikeSpeed, "Blood mage", "Shrike, knocked into a plant this fast impales (m/s)", Fixed, 0, fx(30,1);
    ClawSlow, "Blood mage", "Red claw, slows what it hits to (x)", Fixed, 0, fx(1,1);
    ClawGrows, "Blood mage", "Red claw, at full reach it is this much bigger (x)", Fixed, fx(1,1), fx(5,1);
    LeapFurther, "Blood mage", "Rising rend, held to its end leaps on at (m/s)", Fixed, 0, fx(40,1);
    LeapHigher, "Blood mage", "Rising rend, held to its end lifts this much more (x)", Fixed, fx(1,4), fx(3,1);
    LeapHold, "Blood mage", "Rising rend, the longest hold", Frames, 1, 120;
    FeedGrows, "Blood mage", "A plant fed by her claw grows by (x a stone)", Fixed, 0, fx(1,1);
    FeedMost, "Blood mage", "A plant is fed to at most (x a stone)", Fixed, fx(1,1), fx(4,1);
    RendSecond, "Blood mage", "Rend, the second of a string reaches (x)", Fixed, fx(1,1), fx(3,1);
    RendThirdReach, "Blood mage", "Rend, the third of a string reaches (x)", Fixed, fx(1,1), fx(3,1);
    RendThirdLaunch, "Blood mage", "Rend, the third of a string launches (m/s)", Fixed, 0, fx(30,1);
    ThornsFor, "Blood mage", "Reaped thorns, the plant breaking and its thorns fly for", Frames, 1, 120;
    LeapRides, "Blood mage", "Rising rend, held to its end the claw rides on for", Frames, 0, 60;
    HeadFlight, "Blood mage", "Cast, a head that bites nothing flies at most", Frames, 1, 600;
    ZipLimit, "Blood mage", "Zip, gives up after", Frames, 1, 600;
    CastQuickest, "Blood mage", "Cast, the throw takes at least", Frames, 1, 30;
    ZipBodyRise, "Blood mage", "Zip, onto a body she keeps at most this rise (m/s)", Fixed, 0, fx(20,1);
    ReelNear, "Blood mage", "Chain, a fighter reeled in this near is let go (m)", Fixed, fx(1,2), fx(6,1);
    // **The second round of play** (2026-11-06): a major needs a full bar;
    // the storm leaps in and carries through; the chain stays out and a
    // second tap yanks; a strike's hop is as it passes her. Appended:
    // `tuned::SCALARS` is read by this enum's own discriminant.
    MajorNeeds,           "Dual mage", "A major needs its bar at",                           Int, 0, 100;
    StormRise,            "Dual mage", "Storm, carries through rising at most (m/s)",        Fixed, 0, fx(30,1);
    StormAir,             "Dual mage", "Storm, in the air she goes this far (m)",            Fixed, 0, fx(20,1);
    ChainOut,             "Dual mage", "Chain, stays out for",                               Frames, 0, 240;
    YankSpeed,            "Dual mage", "Chain, a second tap yanks them at (m/s)",            Fixed, 0, fx(60,1);
    AutoHopsAt,           "Dual mage", "Auto, she hops as it passes her, active frame",      Frames, 0, 30;
    YankLands,            "Dual mage", "Chain, the yank drags them this far in front of her (m)", Fixed, 0, fx(6,1);
    MajorDash,            "Dual mage", "Q and E, she dashes out on the press at (m/s)",      Fixed, 0, fx(40,1);
    MajorDashUp,          "Dual mage", "Q and E, and rises at (m/s)",                        Fixed, 0, fx(20,1);
    // **The Meadow** (`crate::meadow`, exploration 0039, decision 0007): the
    // middle tier of animals held outside the snapshot. A beast comes into the
    // world when a fighter is nearer than `MeadowNear`, goes back to the
    // Meadow when nobody is within `MeadowFar` and it has rested `MeadowRest`
    // unhurt. Appended for the reason above.
    MeadowNear,           "Meadow", "Promoted into the world when a fighter is nearer than (m)", Fixed, fx(50,1), fx(400,1);
    MeadowFar,            "Meadow", "Demoted when every fighter is further than (m)",           Fixed, fx(60,1), fx(600,1);
    MeadowRest,           "Meadow", "Demoted only after it has stood at rest for",              Frames, 0, 1800;
    // **What a fighter's damage is worth on a creature** (2026-12-08, the
    // creature band, feel log): a share of the move's damage, per class, taken
    // where a fighter's blow, bleed, curse or purge lands on a creature and
    // never between fighters. The kits are sized against 1000-health fighters;
    // against a 7000-health beast the same blow is a different share of the
    // fight, and the classes' damage a second sat far apart. Appended for the
    // reason above.
    CreatureWorthBulwark,    "Creature worth", "Bulwark, damage on a creature (%)",       Percent, 0, 400;
    CreatureWorthChampion,   "Creature worth", "Champion, damage on a creature (%)",     Percent, 0, 400;
    CreatureWorthReaver,     "Creature worth", "Shadow Reaver, damage on a creature (%)", Percent, 0, 400;
    CreatureWorthElementalist, "Creature worth", "Elementalist, damage on a creature (%)", Percent, 0, 400;
    CreatureWorthBloodMage,  "Creature worth", "Blood mage, damage on a creature (%)",    Percent, 0, 400;
    CreatureWorthDualMage,   "Creature worth", "Dual mage, damage on a creature (%)",     Percent, 0, 400;
    CreatureWorthRecruit,    "Creature worth", "Recruit, damage on a creature (%)",       Percent, 0, 400;
    // **The slope band** (2026-12-12, from play: "you can progress part of
    // the way up a steep slope then just stop"). The edge of the walkable
    // land (`TerrainSteepest`) is felt before it is hit: the last `SlopeBand`
    // of slope under it slows the uphill walk, the last part of that is
    // at a fixed pace, and past the edge a body is slid back at
    // `SlopeSlideBack`. **`SlopeBand` at nought switches the whole of it
    // off**: the edge is the wall it was. Appended for the reason above.
    SlopeBand,            "Valley", "Slope band, width under the steepest (slope; 0 is off)", Fixed, 0, fx(1,1);
    SlopeScrambleAt,      "Valley", "Slope band, scramble from this share of it (%)",         Percent, 0, 100;
    SlopeScramblePace,    "Valley", "Slope band, uphill pace in the scramble (% of a walk)",  Percent, 0, 100;
    SlopeSlideBack,       "Valley", "Slope band, slide back past the edge (m/s)",             Fixed, 0, fx(30,1);
    // **One limit in every direction** (2026-12-12, the Underfall lead: "a
    // sliver of a 1.3-1.6 bank can be climbed on the diagonal only"). The
    // footing was judged per axis -- the larger of the slope across x and
    // across z -- so ground facing a diagonal was climbable up to about 1.4
    // times the steepest, and which way a body faced decided whether it moved.
    // On, the gradient's whole length is judged, the same whichever way the
    // slope faces (`Terrain::steep_by`), the band with it.
    // Off: the per-axis reading, as it was.
    SlopeRound,              "Valley",   "Slope limit is the same in every direction",   Flag, 0, 1;
    // **Salvage** (`crate::salvage`, systems cut C, decision 0108): the wreck's
    // gear as equipment that lasts a fight, a carried salve, and bare hands
    // that are slow rather than weak. Appended for the reason every knob above is.
    SalvageHandRest,      "Salvage",  "Bare hands, frames from one swing sent to the next",     Frames, 0, 255;
    SalvageJerkinSoak,    "Salvage",  "Jerkin, share of every hit it turns (%)",                Percent, 0, 100;
    SalvageJerkinWorth,   "Salvage",  "Jerkin, damage it turns before it splits",               Int, 1, 5000;
    SalvageMailSoak,      "Salvage",  "Mail, share of every hit it turns (%)",                  Percent, 0, 100;
    SalvageMailWorth,     "Salvage",  "Mail, damage it turns before it gives",                  Int, 1, 5000;
    SalvageMailLock,      "Salvage",  "Mail, the dodge is not ready again for",                 Frames, 0, 255;
    SalvageSalveHeals,    "Salvage",  "A salve heals (health)",                                 Int, 0, 1000;
    SalvageSalveCarry,    "Salvage",  "Salves carried at most",                                 Int, 1, 6;
    SalvageReach,         "Salvage",  "A piece of the wreck is taken from within (m)",          Fixed, fx(1,2), fx(6,1);
    SalvageHeard,         "Salvage",  "The wagon's creak carries (m)",                  Fixed, fx(10,1), fx(300,1);
    // **The morph's appetite** (systems morph cut Z, `crate::appetite`):
    // when it eats, how its hunger is read, and what a meal lends. Appended
    // for the reason above.
    MorphFight,           "Morph",  "It eats again after this many seconds of fighting creatures (a second counts if any damage of yours landed in it); 0: every feeding counts, it is always hungry", Int, 0, 5000;
    MorphSteps,           "Morph",  "Its hunger is read in this many steps up to eating",  Int, 2, 8;
    MorphVirtue,          "Morph",  "A meal's virtue is lent for",                         Frames, 60, 7200;
    MorphWard,            "Morph",  "A hide part turns this share of every hit (%)",       Percent, 0, 100;
    MorphEdge,            "Morph",  "Another part adds this share to every blow (%)",      Percent, 0, 100;
    MorphOfferReach,      "Morph",   "Offering a hand at the wreck, distance (m)", Fixed, fx(1,2), fx(4,1);
    MorphOfferHeight,     "Morph",   "Offering a hand at the wreck, height difference (m)", Fixed, fx(1,2), fx(3,1);
    ProofHeight,          "Salvage", "Taking or returning a plate, height difference (m)", Fixed, fx(1,2), fx(4,1);
    ProofOffset,          "Salvage", "Plate drop towards the road from the carcass (m)", Fixed, fx(1,1), fx(6,1);
    PitWarningLead,       "Underfall", "Seconds between the first swell and the breach", Int, 60, 330;
    MorphReach,           "Morph",  "A part or the morph is taken up from within (m)",     Fixed, fx(1,1), fx(8,1);
    MorphSense,           "Morph",  "Near enough to strain at a part, or for a blow to be yours (m)", Fixed, fx(2,1), fx(30,1);
    // **A salve is not wasted** (the Novice's kit in the world): the world
    // refuses one unless the seat is missing this share of what it mends.
    // Appended, as every knob above is.
    SalvageSalveFloor,    "Salvage",  "A salve is taken only when missing this share of what it mends (%)", Percent, 0, 100;
    // **A kill leaves a part** (`crate::keep::World::mourn`): where the body
    // fell, one part of its species, if a fighter was there to see it.
    // Appended, as every knob above is.
    KeepKillParts,        "Keep",     "Parts a kill leaves where the body fell",                Int, 0, 1;
    KeepKillWitness,      "Keep",     "A kill leaves its part when a fighter is within (m)",    Fixed, fx(1,1), fx(300,1);
    // **A part is easy to take** and **a grown morph goes on** (systems
    // morph cut H): a dropped part is taken from further than an egg is, wide
    // enough that `goto` to its listed spot takes it; and a morph already at
    // full growth that eats again passes a stage (`breed::morph`), each adding
    // this share of size, for at most this many stages. Appended, as every
    // knob above is.
    KeepPartReach,        "Keep",     "A dropped part is taken up from within (m)",             Fixed, fx(1,4), fx(6,1);
    MorphElder,           "Morph",    "A grown morph's next stage adds to its size (share)",    Fixed, 0, fx(1,2);
    MorphStages,          "Morph",    "Stages a grown morph passes beyond its growth",          Int, 0, 6;
    // **The forms the generator learned in round 1** (`breed::place`,
    // `breed::actor`): water as a medium, a foot that holds a roof, a body
    // rolled into a ball. Appended, as every knob above is.
    BreedDiveCover,       "Breeding", "A swimmer lurking has its back this far under the surface, up has it this far out, and keeps this off the bed (m)", Fixed, 0, fx(2,1);
    BreedSwimHold,        "Breeding", "A swimmer at rest, hurt or fleeing dives this share of the depth below the surface", Fixed, 0, fx(1,1);
    BreedSwimSpeed,       "Breeding", "Swims at (x its walking top speed)",                 Fixed, fx(1,10), fx(4,1);
    BreedClingSpeed,      "Breeding", "Moves on a wall or a roof at (x its top speed)",     Fixed, fx(1,10), fx(2,1);
    BreedRollSpeed,       "Breeding", "A ball rolls downhill at (m/s per share of slope)",  Fixed, fx(1,1), fx(40,1);
    // **What a creature senses and how it decides** (generator Pass B,
    // `breed::senses`, `breed::brain`). Appended, as every knob above is.
    BreedEye,             "Breeding", "Eyes are this share of its length off the floor",     Fixed, fx(1,20), fx(1,1);
    BreedSightPoor,       "Breeding", "Poor eyes see to (m)",                                Fixed, fx(1,1), fx(60,1);
    BreedSightSharp,      "Breeding", "Sharp eyes see to (m)",                               Fixed, fx(5,1), fx(200,1);
    BreedSightCone,       "Breeding", "Eyes see this far off its facing (turns, half-angle)", Fixed, fx(1,20), fx(1,2);
    BreedHear,            "Breeding", "Hears a moving body to (m)",                          Fixed, fx(1,1), fx(100,1);
    BreedFeel,            "Breeding", "Feels a body moving on the floor to (m)",             Fixed, fx(1,1), fx(60,1);
    BreedSmell,           "Breeding", "Smells a trail within (m)",                           Fixed, fx(1,1), fx(60,1);
    BreedCarrion,         "Breeding", "Smells a fallen body to (m)",                         Fixed, fx(1,1), fx(120,1);
    BreedStill,           "Breeding", "A body moving slower than this is still (m/s)",       Fixed, fx(1,20), fx(4,1);
    BreedDim,             "Breeding", "Ordinary eyes need this much light (share)",          Fixed, 0, fx(1,1);
    BreedDazzle,          "Breeding", "Eyes made for the dark are blinded above this light (share)", Fixed, 0, fx(1,1);
    BreedLamp,            "Breeding", "A carried light lights this far round it (m)",        Fixed, fx(1,1), fx(40,1);
    BreedGloom,           "Breeding", "The light under a roof, where a place has no light of its own (share)", Fixed, 0, fx(1,1);
    BreedMemory,          "Breeding", "A creature that senses forgets what it stopped sensing after", Frames, 1, 1200;
    // **How it decides** (B2 to B6).
    BreedAmbushReach,     "Breeding", "An ambusher springs when prey is within (x its reach)", Fixed, fx(1,2), fx(4,1);
    BreedAmbushGiveUp,    "Breeding", "A sprung ambusher lies down again beyond (x its spring)", Fixed, fx(1,1), fx(10,1);
    BreedOutmatch,        "Breeding", "Prey flees what is longer than this many of its own lengths", Fixed, fx(1,10), fx(20,1);
    BreedCrouch,          "Breeding", "A crouching body counts as this share of its height",  Fixed, fx(1,10), fx(1,1);
    BreedFlockPull,       "Breeding", "A flock runs this share toward its mates, not away",   Fixed, 0, fx(1,1);
    BreedHomeReach,       "Breeding", "A den guard is home within (m)",                      Fixed, fx(1,2), fx(20,1);
    BreedDenFury,         "Breeding", "A guard near its den, or a creature in the dark, gains this aggression", Fixed, 0, fx(1,1);
    BreedEat,             "Breeding", "A scavenger feeds within (m)",                        Fixed, fx(1,4), fx(10,1);
    BreedWary,            "Breeding", "A scavenger, or a creature that bolts, keeps this far off what it avoids (m)",   Fixed, fx(1,1), fx(60,1);
    BreedShyAbove,        "Breeding", "A light-shy creature retreats above this light (share)", Fixed, 0, fx(1,1);
    BreedShyStep,         "Breeding", "It looks for the dark this far round it (m)",         Fixed, fx(1,1), fx(30,1);
    // **A swarm drawn as many** (B7, `breed::swarm`).
    BreedSwarmRate,       "Breeding", "A swarm's members wander at (turns a second)",        Fixed, fx(1,20), fx(4,1);
    BreedSwarmBuzz,       "Breeding", "A swarm's members wander this share of its spread",   Fixed, 0, fx(1,2);
    // **What a creature shows** (generator Pass C, `breed::organ`). Appended.
    BreedLureEvery,   "Breeding", "A lure's glow dangles on this cycle", Frames, 1, 600;
    BreedLureLit,     "Breeding", "A lure is bright this share of its cycle", Fixed, 0, fx(1,1);
    BreedGlowBright,  "Breeding", "A glow this bright lights what is round it as a lamp does (share)", Fixed, 0, fx(1,1);
    BreedSpitLengths, "Breeding", "A spit flies this many of its body lengths", Fixed, fx(1,1), fx(30,1);
    BreedSpitLeast,   "Breeding", "A spit flies at least (m)", Fixed, fx(1,1), fx(60,1);
    BreedConjureReach,"Breeding", "Magic reaches (a slab, a blink, a spray) this many of its lengths", Fixed, fx(1,2), fx(10,1);
    BreedConjureBurst,"Breeding", "A gust or a flash bursts this many of its lengths wide", Fixed, fx(1,4), fx(8,1);
    BreedBloodHeal,   "Breeding", "A blood spray heals its caster this share of what it dealt", Fixed, 0, fx(1,1);
    BreedDrink,       "Breeding", "A drinking eye takes this share of the light it looks on", Fixed, 0, fx(1,1);
    BreedDrinkWide,    "Breeding", "A drinking eye drinks this many times the reach while it casts", Fixed, fx(1,1), fx(6,1);
    BredNear,         "Bred creatures", "A resting creature wakes when a fighter is within (m)", Fixed, fx(5,1), fx(200,1);
    BredFar,          "Bred creatures", "A waking creature goes back to rest when every fighter is further than (m)", Fixed, fx(10,1), fx(300,1);
    BredHealth,       "Bred creatures", "Health of a creature before its size is counted", Fixed, fx(10,1), fx(2000,1);
    BredHealthLength, "Bred creatures", "Health for each metre of its length", Fixed, 0, fx(1000,1);
    BredStun,         "Bred creatures", "A blow of theirs holds a fighter this long", Frames, 0, 120;
    BredKnock,        "Bred creatures", "A blow of theirs pushes a fighter this far (m)", Fixed, 0, fx(20,1);
    // **A flinch**: a hit holds a creature, and a windup it was in is lost.
    BredFlinchBase,   "Bred creatures", "A flinch holds a creature at least this long", Frames, 0, 120;
    BredFlinchScale,  "Bred creatures", "A blow worth all its health adds this long to a flinch", Frames, 0, 600;
    BredFlinchLeast,  "Bred creatures", "A blow worth less than this share of its health does not flinch it", Fixed, 0, fx(1,1);
    BredFlinchMax,    "Bred creatures", "A flinch holds a creature at most this long", Frames, 0, 180;
    BredSweptReturn,  "Bred creatures", "An animal that fell out of sight into deep water with nobody by wakes afresh at home after", Frames, 0, 3600;
    BredFlinchGrace,  "Bred creatures", "A flinched creature cannot be flinched again for", Frames, 0, 300;
    // **How a chase ends** (`crate::pursuit`): the same four for every bred creature.
    BredLeash,        "Bred creatures", "A chase goes no further than this from its home (m)", Fixed, fx(5,1), fx(300,1);
    BredStamina,      "Bred creatures", "A chase lasts this long unless it lands a blow", Frames, 1, 36000;
    BredChaseMemory,  "Bred creatures", "Out of its senses this long, it has lost the quarry", Frames, 1, 3600;
    BredCooldown,     "Bred creatures", "After giving up, it starts no new chase for", Frames, 1, 36000;
    BredCeiling,      "Bred creatures", "No chase lasts longer than this, blows landed or not", Frames, 1, 36000;
    // **A place's magic** (`breed::habitat`, `docs/world/creatures/magic/design.md`
    // section 3a): the generator's shares, read by the search that writes the baked
    // table. Appended: `tuned::SCALARS` is read by this enum's own discriminant.
    BreedMagicShare,     "Breeding", "Share of a place's kinds that are magical (generator)", Fixed, 0, fx(1,1);
    BreedMagicDominant,  "Breeding", "Of a place's magical kinds, the share that are its dominant school (generator)", Fixed, 0, fx(1,1);
    BreedMagicNeighbour, "Breeding", "Of a place's magical kinds, the share that are its neighbour school (generator; the rest are rare)", Fixed, 0, fx(1,1);
    // **The look spread** (`breed::search`, design section 12): no look is worn by more
    // than a share of one school's kinds in a place, and a school pulls the body toward
    // the parts its rarer looks need. Appended, as the three above.
    BreedLookShare,      "Breeding", "Look share: most of a school's kinds that share a chosen look (generator)", Fixed, 0, fx(1,1);
    BreedLookWear,       "Breeding", "Look wear: most of a school's kinds that wear any one look (generator)", Fixed, 0, fx(1,1);
    BreedLookPull,       "Breeding", "Look pull: share of magical children grown toward the rarest look (generator)", Fixed, 0, fx(1,1);
    // **What a stone creature does** (`breed::stone`, `docs/world/creatures/magic/stone.md`).
    // The stamp copies the Elementalist's Quake (`quake_stagger`, `quake_still_speed` are
    // its own knobs, read here, not copied); the rest are the crack's and the hurl's.
    // Appended, as everything above is.
    StoneDisc,        "Stone creatures", "A stamp shivers a disc this many times the width of its eruption", Fixed, fx(1,1), fx(8,1);
    StoneNear,        "Stone creatures", "With two stone attacks, the nearer is used when its target is within this share of its reach", Fixed, 0, fx(1,1);
    StoneCrackWidth,  "Stone creatures", "A crack is this share of the eruption's radius to either side of its line", Fixed, fx(1,20), fx(1,1);
    StoneCrackDamage, "Stone creatures", "A crack deals this share of the creature's conjured damage", Fixed, 0, fx(2,1);
    StoneHurlDamage,  "Stone creatures", "A hurled slab deals this share of the creature's conjured damage", Fixed, 0, fx(2,1);
    StoneHurlFlight,  "Stone creatures", "A hurled slab is in the air this long", Frames, 2, 90;
    StoneHurlSize,    "Stone creatures", "A hurled slab's radius, as a share of the eruption's radius", Fixed, fx(1,10), fx(2,1);
    StoneOpenFrom,    "Stone creatures", "A stone creature reaches for its stone first when its target is past this share of the stone's reach", Fixed, 0, fx(1,1);
    StoneOpenChance,  "Stone creatures", "At range, the chance a stone creature's choice is its stone attack", Fixed, 0, fx(1,1);
    // **Water a body wades and swims in** (`crate::water`, 2026-12-20, the
    // owner: "it is very clearly unfinished to simply walk into the water
    // with no resistance, and keep walking along the bed"). Appended, as
    // every knob above is. Depths are the water's own, over the ground.
    WaterKnee,        "Water", "Wading: no slowing in water shallower than (m)",             Fixed, 0, fx(3,1);
    WaterWaist,       "Water", "Wading: the slowing is full at this depth, the waist (m)",    Fixed, fx(1,10), fx(3,1);
    WaterWaistSlow,   "Water", "Wading: walks at (x walk) at the waist",                      Fixed, fx(1,10), fx(1,1);
    WaterSwimFrom,    "Water", "Over its head: swims, and does not walk the bed, from (m)",   Fixed, fx(1,2), fx(6,1);
    WaterSwimSpeed,   "Water", "Swimming: moves at (x walk)",                                 Fixed, fx(1,20), fx(1,1);
    WaterFloat,       "Water", "Swimming: the feet hang this far under the surface (m)",      Fixed, 0, fx(4,1);
    WaterBuoy,        "Water", "Swimming: rises or sinks to the surface line at most (m/s)",  Fixed, fx(1,1), fx(20,1);
    WaterClimbOut,    "Water", "Swimming: climbs out onto a bank no higher over the surface than (m)", Fixed, 0, fx(3,1);
    WaterRoamDeep,    "Water", "A creature on foot will not step into water deeper than (m)", Fixed, fx(1,2), fx(30,1);
    WaterClimbReach,  "Water", "Swimming: a bank is looked for this far past the body's width (m)", Fixed, 0, fx(2,1);
    // **A hold with no way up lets go** (2026-12-21, `state::hang_on`): a
    // ledge with no room on top and nothing over it, pressed into, is let go
    // of after this long.
    LedgeNowhere,     "Ledge",    "Pressed into a wall with no room on top and no roof, lets go after", Frames, 0, 240;
    // **A land creature wades by its height** (`breed::actor`): appended.
    BreedWadeShare,   "Breeding", "A land body wades no deeper than this share of its height: a tall walker fords what a short one cannot", Fixed, 0, fx(3,1);
    // **Fighting while swimming** (`state::step_player`, 2026-12-22): off is
    // a swimmer that moves and nothing else. Appended. On since the owner
    // said so the same day.
    WaterFight,       "Water", "Swimming: may attack, cast and dodge (no guard, no jump)",       Flag,  0,        1;
    WaterDodge,       "Water", "Swimming: a dodge is this share of its length (x dodge)",       Fixed, 0,        fx(1,1);
    // **A diver comes up** (`breed::actor`, `water::Depths`): appended.
    BreedDiveHurt,    "Breeding", "A swimmer with less than this share of its health is hurt: it stays deep and comes up in turns", Fixed, 0, fx(1,1);
    BreedUpEvery,     "Breeding", "A hurt or fleeing swimmer comes up once in", Frames, 60, 3600;
    BreedUpFor,       "Breeding", "and stays up (a reaction and a swing at the least: 15 and 24)", Frames, 39, 1200;
    BreedSwarmShy,        "Breeding", "A swarm's members stay this far off the face of what is solid (m)", Fixed, 0, fx(2,1);
    BreedSwarmFan,        "Breeding", "Past the end of it they fan back round at this many metres back a metre along (less, the wider)", Fixed, fx(1,4), fx(4,1);
    BreedSwarmGather,     "Breeding", "Before a swarm rushes it draws in to this share of its spread", Fixed, fx(1,4), fx(1,1);
    BreedSwarmLean,       "Breeding", "and bunches toward where it will go by this share of what spread is left", Fixed, 0, fx(1,1);
    BreedSwarmRise,       "Breeding", "and rises by (m)", Fixed, 0, fx(3,1);
    // **A shot through water** (`crate::water`, the owner: "water realism
    // less important than fun water fights. A bit of slowness but don't make
    // it painful", and "fire on water burns less, not 0"): appended.
    WaterShotPace,    "Water", "A shot under water travels at (x speed)", Fixed, fx(1,4), fx(1,1);
    WaterShotLeast,   "Water", "A shot's damage fades under water to no less than (x damage)", Fixed, 0, fx(1,1);
    WaterShotFade,    "Water", "A shot's damage is at its least after this much water along its path (m)", Fixed, fx(1,1), fx(60,1);
    WaterFireShare,   "Water", "Fire over water deeper than the knee burns at (x damage)", Fixed, 0, fx(1,1);
    // **A meal is seen** (`breed::morph::Morph::swell`, the owner 2026-12-19: "I
    // also fed it the brackenmaw trophy and nothing happened").
    MorphSwell,       "Morph", "All it has eaten swells a morph by at most (size slider)",     Fixed, 0, fx(1,4);
    MorphSwellHalf,   "Morph", "Half that swelling is reached at this much creature eaten (m)", Fixed, fx(1,1), fx(60,1);
    // **The morph's moods** (`tend::walk`, 2026-12-22, from play: "coming
    // close when no danger is around, going and hiding when there is"). What
    // is only drawn and told; nothing in a fight reads it. Appended.
    HeelTuck,         "Keep",     "Wary, the morph tucks in behind you (m)",             Fixed, fx(0,1), fx(8,1);
    HeelWaryReach,    "Keep",     "A creature within this makes the morph wary (m)",     Fixed, fx(1,1), fx(100,1);
    HeelDangerReach,  "Keep",     "A creature after you within this sends the morph into hiding (m)", Fixed, fx(1,1), fx(100,1);
    HeelRelease,      "Keep",     "The morph forgets a creature this much further off (m)", Fixed, 0, fx(20,1);
    HeelHold,         "Keep",     "The morph holds a mood at least (hiding is at once)", Frames, 1, 600;
    HeelCaution,      "Keep",     "Danger past, the morph waits before coming out",      Frames, 1, 600;
    HeelCover,        "Keep",     "The morph looks for cover within (m) of you",         Fixed, fx(2,1), fx(30,1);
    HeelLeash,        "Keep",     "Hiding, the morph moves once you are further than (m)", Fixed, fx(5,1), fx(100,1);
    HeelThreatEye,    "Keep",     "A creature looks for the hiding morph from (m) over its feet", Fixed, fx(1,4), fx(12,1);
    HeelAmble,        "Keep",     "The caged morph ambles at (m/s)",                     Fixed, fx(1,2), fx(12,1);
    HeelRun,          "Keep",     "Running to hide or to catch you, the morph goes at least (m/s)", Fixed, fx(1,1), fx(20,1);
    HeelWanderEvery,  "Keep",     "At peace, the morph wanders off every",               Frames, 30, 3600;
    HeelWanderStay,   "Keep",     "and sniffs about there for",                          Frames, 1, 600;
    HeelWanderReach,  "Keep",     "At peace, it wanders to things within (m) of you",    Fixed, fx(1,1), fx(20,1);
    // **A shot in water is late, not short** (`crate::water::water_extra`,
    // 2026-12-23; the owner: "A bit of slowness but don't make it painful").
    WaterShotReach,   "Water",    "A shot keeps this much of the reach the slower pace would cost it", Fixed, 0, fx(1,1);
    // **Along an edge that goes no further is up** (`state::hang_on`,
    // 2026-12-23), in the world and not on a stage.
    LedgeEndLean,     "Ledge",    "Where an edge ends, a stick no further off the wall than this climbs (0: square along it, below 0: into it)", Fixed, fx(-1,1), fx(1,1);
    // **The Reaver's setups and cash-ins** (2026-12-15, 0040): a full tally
    // holds and then goes all at once, the Plunge staggers, Gallows carries,
    // and `E` is the Sentence. Appended: `tuned::SCALARS` is read by this
    // enum's own discriminant.
    MarkFullHold,         "Shadow Reaver", "Marks, a full tally holds for",                   Frames, 1, 900;
    PlungeStagger,        "Shadow Reaver", "Plunge, stagger on any hit",                      Frames, 0, 90;
    PlungeCatch,          "Shadow Reaver", "Plunge, stagger added on one caught mid-attack",  Frames, 0, 90;
    GallowsKeeps,         "Shadow Reaver", "Gallows, share of the marks it leaves (%)",       Percent, 0, 100;
    SentenceFor,          "Shadow Reaver", "Sentence, runs for",                              Frames, 1, 900;
    SentenceEcho,         "Shadow Reaver", "Sentence, echoes this share of what she dealt (%)", Percent, 0, 200;
    SentencePop,          "Shadow Reaver", "Sentence, the echo is seen for",                  Frames, 1, 120;
    SentenceMarks,        "Shadow Reaver", "Sentence, marks the echo lays",                   Int, 0, 12;
    // **A Sentence is not a kill button** (2026-12-16, `R11`): the echo may
    // be no more than this much of what a full bar is.
    SentenceEchoCap,      "Shadow Reaver", "Sentence, the echo is at most this share of his full bar (%)", Percent, 0, 100;
    // **An edge is a hold because it is an edge** (`Terrain::ledge_near`,
    // 2026-12-23). Appended, as every knob above is.
    LedgeLean,            "Ledge",    "Hanging, held out from the rim by the rock under it at most (m)", Fixed, 0, fx(2,1);
    LedgeUnder,           "Ledge",    "Caught from under an overhanging rim, the body's middle at most this far in (m)", Fixed, 0, fx(2,1);
    // **A bred creature keeps out of rock** (`breed::girth`, 2026-12-23, from
    // play: "some animals will still walk into / through ... big stone
    // outcroppings"). Appended.
    BredGirth,        "Bred creatures", "A creature keeps this share of its trunk's width out of rock (nought walks through it)", Fixed, 0, fx(3,2);
    BredKerb,         "Bred creatures", "A creature steps over what is no higher than (m)", Fixed, 0, fx(2,1);
    BredShove,        "Bred creatures", "Rock pushes a body clear of it at most this far a frame (m)", Fixed, fx(1,20), fx(4,1);
    BredLookAhead,    "Bred creatures", "A walk looks this far ahead for rock to go round (x how far its nose is ahead of it)", Fixed, 0, fx(6,1);
    // **Flesh** (`breed::build::flesh`, 2026-12-24, the owner: "all still just
    // glue blocks"): how a bred body's boxes taper. Appended.
    BredThigh,        "Bred creatures", "A leg's thigh is this many times the leg's own thickness", Fixed, fx(1,1), fx(4,1);
    BredShin,         "Bred creatures", "A leg's shin is this many times the leg's own thickness", Fixed, fx(1,4), fx(2,1);
    BredDrive,        "Bred creatures", "The rearmost pair's thighs and haunches are this much thicker again", Fixed, fx(1,1), fx(3,1);
    BredRoot,         "Bred creatures", "A haunch or a shoulder is this many times its leg's thickness", Fixed, fx(1,2), fx(6,1);
    BredRootLong,     "Bred creatures", "and runs this share of the way down the thigh", Fixed, fx(1,10), fx(1,1);
    BredChestDeep,    "Bred creatures", "A chest is this many times the depth of the trunk", Fixed, fx(1,2), fx(3,1);
    BredBellyDeep,    "Bred creatures", "A belly is this many times the depth of the trunk", Fixed, fx(1,2), fx(3,1);
    BredHipsDeep,     "Bred creatures", "Hips are this many times the depth of the trunk", Fixed, fx(1,2), fx(3,1);
    BredChestWide,    "Bred creatures", "A chest is this many times the width of the trunk", Fixed, fx(1,2), fx(2,1);
    BredHipsWide,     "Bred creatures", "Hips are this many times the width of the trunk", Fixed, fx(1,4), fx(2,1);
    BredChestRound,   "Bred creatures", "A chest is at least this share as deep as the trunk is wide", Fixed, 0, fx(2,1);
    BredFleshHang,    "Bred creatures", "The share of a trunk's added depth that hangs under it", Fixed, 0, fx(1,2);
    BredNeckBase,     "Bred creatures", "A neck at the shoulders is this many times its own thickness", Fixed, fx(1,2), fx(3,1);
    BredNeckTop,      "Bred creatures", "A neck at the head is this many times its own thickness", Fixed, fx(1,2), fx(3,1);
    BredMuzzle,       "Bred creatures", "A muzzle goes past the skull by this share of half its length", Fixed, 0, fx(2,1);
    BredMuzzleThick,  "Bred creatures", "A muzzle is this share of the skull's thickness", Fixed, fx(1,5), fx(1,1);
    // How much of it each body wears, by its genome.
    BredFlesh,        "Bred creatures", "Bred bodies wear flesh: off, they are the plan's tubes", Flag, 0, 1;
    BredFleshSprung,  "Bred creatures", "A jumper's legs taper by this much of the rule", Fixed, 0, fx(3,1);
    BredFleshColumn,  "Bred creatures", "A pillar of a leg tapers by this much of the rule", Fixed, 0, fx(3,1);
    BredFleshStub,    "Bred creatures", "A squat leg tapers by this much of the rule", Fixed, 0, fx(3,1);
    BredFleshSpade,   "Bred creatures", "A digger's arm tapers by this much of the rule", Fixed, 0, fx(3,1);
    BredGut,          "Bred creatures", "A grazer carries this share of its chest's depth in its belly instead", Fixed, 0, fx(1,1);
    BredTuck,         "Bred creatures", "A body built for speed is tucked at the belly by up to this share", Fixed, 0, fx(1,1);
    BredStout,        "Bred creatures", "The heaviest body's hips and shins make up this share of what they lost", Fixed, 0, fx(1,1);
    BredThorax,       "Bred creatures", "The front segment of a body with one is this many times its own width", Fixed, fx(1,2), fx(2,1);
    BredRump,         "Bred creatures", "A rear segment is this many times its own length and depth", Fixed, fx(1,5), fx(1,1);
    BredLongBase,     "Bred creatures", "A long neck at the shoulders is this many times its own thickness", Fixed, fx(1,2), fx(3,1);
    BredLongTop,      "Bred creatures", "A long neck at the head is this many times its own thickness", Fixed, fx(1,5), fx(2,1);
    BredLongHead,     "Bred creatures", "The head on a long neck is this many times its own size", Fixed, fx(1,2), fx(3,1);
    BredHeadLevel,    "Bred creatures", "A head carried on a raised neck is tipped level by this share", Fixed, 0, fx(1,1);
    BredMuzzleGrazer, "Bred creatures", "A grazer's muzzle is this share of the skull's thickness", Fixed, fx(1,5), fx(1,1);
    BredMuzzleTeeth,  "Bred creatures", "A muzzle full of teeth, or a beak, is this many times as long", Fixed, 0, fx(3,1);
    BredRings,        "Bred creatures", "The last ring of a limbless or a many-legged body is this share of its thickness", Fixed, fx(1,10), fx(1,1);
    BredRumpTailed,   "Bred creatures", "A rear segment with a tail on it is this many times its own length", Fixed, fx(1,5), fx(1,1);
    BredChestLong,    "Bred creatures", "A chest is this share of the trunk's length", Fixed, fx(1,10), fx(3,5);
    BredHipsLong,     "Bred creatures", "Hips are this share of the trunk's length", Fixed, fx(1,10), fx(2,5);
    BredFrillWide,    "Bred creatures", "A frill is this share of the plan's width", Fixed, fx(1,5), fx(1,1);
    BredFrillTall,    "Bred creatures", "A frill is this share of the plan's height", Fixed, fx(1,5), fx(1,1);
    BredFrillCap,     "Bred creatures", "A frill is never wider or taller than this many times the trunk's width", Fixed, fx(1,5), fx(3,1);
    BredCollar,       "Bred creatures", "A frilled body that wears flesh by the gene keeps its frill whole, all the way round (1), or swept back into fans (0)", Int, 0, 1;
    BredCollarLean,   "Bred creatures", "A collar leans back over the neck by (turns)", Fixed, 0, fx(1,4);
    BredCollarRise,   "Bred creatures", "A collar's middle stands this many times the skull's half-height over the skull's middle", Fixed, 0, fx(2,1);
    BredCollarSpread, "Bred creatures", "A collar is this many times its head's width (and never narrower than the plan's)", Fixed, fx(1,1), fx(5,1);
    BredCollarRoot,   "Bred creatures", "A collar is rooted at the back of the skull, its middle this share of its height up the plate (0 stands it by the collar rise instead)", Fixed, 0, fx(3,2);
    BredHeadCarry,    "Bred creatures", "A collared head is carried this many turns lower on its neck (muzzle forward, not raised)", Fixed, 0, fx(1,4);
    BredHeadNose,     "Bred creatures", "A collared head's muzzle is this many turns below level (its own pitch, whatever its neck's)", Fixed, 0, fx(1,8);
    BredNoseHorn,     "Bred creatures", "A collared body also has a horn on its nose (1) or not (0)", Int, 0, 1;
    BredHeadDeep,     "Bred creatures", "A collared head is this many times deeper again than it is long and wide", Fixed, fx(1,1), fx(2,1);
    BredCollarBody,   "Bred creatures", "A collared body's neck and chest are this many times thicker", Fixed, fx(1,1), fx(2,1);
    BredFang,         "Bred creatures", "A collared hunter's fangs are this share of its head's height long (0 none)", Fixed, 0, fx(1,1);
    BredHeadHeavy,    "Bred creatures", "A collared head (a frill all the way round, on a body that wears flesh by the gene) is this many times its plan's size", Fixed, fx(1,1), fx(2,1);
    BredFrillLean,    "Bred creatures", "A frill leans back over the shoulders by (turns)", Fixed, 0, fx(1,5);
    BredShinLeast,    "Bred creatures", "No shin is thinner than this many times its leg's own thickness", Fixed, fx(1,5), fx(1,1);
    BredBellyHang,    "Bred creatures", "The share of a belly's added depth that hangs under it", Fixed, 0, fx(1,1);
    BredMiddle,       "Bred creatures", "A pair of legs between the first and the last has this much of their flesh", Fixed, 0, fx(1,1);
    BredRootFlat,     "Bred creatures", "A haunch or a shoulder is this much as thick across as it is deep", Fixed, fx(1,4), fx(3,2);
    BredRootCap,      "Bred creatures", "A haunch is no deeper than this many times the trunk at its deepest", Fixed, fx(1,2), fx(3,1);
    BredFleshUpright, "Bred creatures", "The pillars under a body stood up taper by this much of the rule", Fixed, 0, fx(3,1);
    // **A herd minds you** (`breed::herd`, 2026-12-24, six blind walks calling the
    // Shelf's plain empty). Appended.
    HerdMinds,        "Herds", "It minds a fighter this near (m)", Fixed, fx(10,1), fx(63,1);
    HerdLane,         "Herds", "Half the lane its members leave him (m)", Fixed, 0, fx(6,1);
    HerdWide,         "Herds", "They move aside at all this far to either side of him (m)", Fixed, fx(1,1), fx(30,1);
    HerdLong,         "Herds", "and this far ahead of him and behind (m)", Fixed, fx(1,1), fx(40,1);
    HerdBurst,        "Herds", "Struck, one beside the blow bursts away this far (m)", Fixed, 0, fx(12,1);
    HerdBursts,       "Herds", "in", Frames, 1, 45;
    HerdStays,        "Herds", "They stay scattered", Frames, 0, 60;
    HerdGathers,      "Herds", "and come together again over", Frames, 1, 110;
    HerdScattered,    "Herds", "A blow on a scattered herd is worth this share", Fixed, 0, fx(1,1);
    HerdBurstReach,   "Herds", "and one this far from it not at all (m)", Fixed, fx(1,1), fx(40,1);
    HerdMany,         "Herds", "There are this many in one", Int, 1, 57;
    HerdSpread,       "Herds", "They stand this far about its middle (m)", Fixed, fx(2,1), fx(20,1);
    HerdLongEach,     "Herds", "Each is this long (m)", Fixed, fx(1,2), fx(4,1);
    HerdLeap,         "Herds", "Startled, one bounds this high (m)", Fixed, 0, fx(3,1);
    HerdLeapLong,     "Herds", "and one bound is half this (m)", Fixed, fx(1,1), fx(8,1);
    HerdLoose,        "Herds", "One stands off its even place by up to this share", Fixed, 0, fx(1,1);
    HerdCore,         "Herds", "All but the stragglers keep within this share of the spread", Fixed, fx(1,10), fx(1,1);
    HerdStragglers,   "Herds", "and one in this many is a straggler", Int, 1, 57;
    HerdRound,         "Herds", "At the loosest one is nudged this far round the middle (turns)", Fixed, 0, fx(1,4);
    BredRootSquare,   "Bred creatures", "A leg held out to the side has a haunch no deeper than this many times its length", Fixed, fx(1,4), fx(3,1);
    BredRootFlier,    "Bred creatures", "A flier's haunches are this share of the rule", Fixed, fx(1,10), fx(1,1);
    BredHeadUp,       "Bred creatures", "A head carried high looks up no steeper than this (the sine) before it is tipped level", Fixed, 0, fx(1,1);
    BredHeadBack,     "Bred creatures", "A head carried high is tipped level in full while it leans ahead by this much (the sine), less as it is thrown back", Fixed, fx(1,100), fx(1,1);
    BredLowTuck,      "Bred creatures", "A head hung low is drawn back up its neck by this share of its muzzle", Fixed, 0, fx(1,1);
    BredOwnBuild,     "Bred creatures", "A light body has bare legs, a swallower and a long-necked shell an even trunk", Flag, 0, 1;
    BredLight,        "Bred creatures", "A body lighter than this (its mass gene) has bare legs", Fixed, 0, fx(1,1);
    BredBroadChest,   "Bred creatures", "A trunk broader than it is long: its chest is this many times its depth", Fixed, fx(1,2), fx(3,1);
    BredBroadBelly,   "Bred creatures", "A trunk broader than it is long: its middle is this many times its depth", Fixed, fx(1,2), fx(3,1);
    BredBroadHips,    "Bred creatures", "A trunk broader than it is long: its hips are this many times its depth", Fixed, fx(1,2), fx(3,1);
    BredBroadFront,   "Bred creatures", "A trunk broader than it is long: its chest is this many times its width", Fixed, fx(1,4), fx(2,1);
    BredBroadRear,    "Bred creatures", "A trunk broader than it is long: its hips are this many times its width", Fixed, fx(1,4), fx(2,1);
    BredBroadEnds,    "Bred creatures", "A trunk broader than it is long: its chest and its hips are each this share of its length", Fixed, fx(1,10), fx(2,5);
    BredBroadMost,    "Bred creatures", "A trunk broader than it is long: and it is no wider than this many times its length", Fixed, fx(1,2), fx(4,1);
    BredBackShows,    "Bred creatures", "At least this share of a sail or a ridge stands clear of the flesh under it", Fixed, 0, fx(1,1);
    BredShellOver,    "Bred creatures", "A shell on a level back stands over the flesh by this share of the trunk's half-depth", Fixed, 0, fx(1,1);
    BredLegRoom,      "Bred creatures", "A creature that splays its legs keeps this share of how far they stand out of rock", Fixed, 0, fx(3,2);
    BredLegSlack,     "Bred creatures", "And never less than their whole stand by more than this (m)", Fixed, 0, fx(2,1);
    TeachWarning,     "Bred creatures", "The one that teaches the dodge: its flash gathers for this many frames", Frames, 15, 180;
    TeachDamage,      "Bred creatures", "The one that teaches the dodge: its flash deals this much", Int, 0, 1000;
    TeachFrom,        "Bred creatures", "The one that teaches the dodge: it opens with its flash at anybody this near (m)", Fixed, 0, fx(30,1);
    FirstSmallHealth, "Bred creatures", "The first hunt's small grazers: their health, in times the teacher's (then by their length against the quarry's)", Fixed, fx(1,4), fx(6,1);
    FirstHuntHealth,  "Bred creatures", "The first small hunt's animal: its health, in times the teacher's", Fixed, fx(1,4), fx(6,1);
    BredStand,        "Bred creatures", "DEV: stand a body of the generator's in the quarry's place (1 to 33 the Underfall's rows, 34 to 51 the fresh bodies, six to a seed, 52 to 75 the surface table; SHOT_STAND=U12, 11:3 or S05), still, for pictures", Int, 0, 75;
    BredStand1,       "Bred creatures", "DEV: the first small one's body, as BredStand (SHOT_STAND1)", Int, 0, 75;
    BredStand2,       "Bred creatures", "DEV: the second small one's body (SHOT_STAND2)", Int, 0, 75;
    BredStand3,       "Bred creatures", "DEV: the third small one's body (SHOT_STAND3)", Int, 0, 75;
    BredStandLength,  "Bred creatures", "DEV: a stood body is brought to this many metres by its size slider alone (0 its own; SHOT_STAND_LEN)", Int, 0, 30;
    FirstChargeWarning, "Bred creatures", "The first hunt's quarry's charge: its warning (the head drops, a foot paws), in frames", Frames, 30, 300;
    FirstChargeSpeed, "Bred creatures", "The first hunt's quarry's charge: how fast it runs (m/s)", Fixed, fx(2,1), fx(40,1);
    FirstChargeLength, "Bred creatures", "The first hunt's quarry's charge: how far it runs, in a straight line (m)", Fixed, fx(2,1), fx(40,1);
    FirstChargeDamage, "Bred creatures", "The first hunt's quarry's charge: what it deals to one who stays in its lane", Int, 0, 2000;
    FirstChargeFrom, "Bred creatures", "The first hunt's quarry begins its charge at anybody this far off or nearer (m)", Fixed, fx(2,1), fx(40,1);
    FirstRouseShare,  "Bred creatures", "The first hunt's animal, spent, rouses when it has lost this share of its health in one rest", Fixed, fx(5,100), fx(100,100);
    FirstMendHp,      "Bred creatures", "The first hunt's animal, left alive by every hunter (none near its mark), regains this much health a second", Int, 0, 100;
    FirstResetFar,    "Bred creatures", "The first hunt's animal is whole at once only when no hunter is within this many metres of its mark (the camp is beyond)", Fixed, fx(10,1), fx(400,1);
    FirstTurn,        "Bred creatures", "The first hunt's animal turns at this many times the turn of a creature of its build: a fighter who gets behind it is not a dead stretch", Fixed, fx(1,1), fx(10,1);
    FirstFightNotice, "Bred creatures", "Once its fight has begun (it has been struck, or is after somebody), the first hunt's animal keeps a fighter who stops in mind within this many of its own lengths", Fixed, fx(1,1), fx(20,1);
    FirstNoticeLengths, "Bred creatures", "The first hunt's animal notices a fighter, still or not, within this many of its own lengths", Fixed, fx(1,1), fx(10,1);
    FirstRouseRange,  "Bred creatures", "Roused by somebody further off than this (m), the first hunt's animal spits at once, with no Shake", Fixed, fx(1,1), fx(12,1);
    FirstQuickAfter,  "Bred creatures", "The first hunt's animal keeps its quick moves (bite, back kick) back until it has lost this share of its health", Fixed, 0, fx(100,100);
    FirstBreath,      "Bred creatures", "The first hunt's animal draws breath after each close move (not the charge): frames before it chooses another", Frames, 0, 300;
    FirstBreathOut,   "Bred creatures", "The first hunt's animal, drawing breath, steps back until the fighter is this far off (m, from its body)", Fixed, 0, fx(20,1);
    FirstRecoveryScale, "Bred creatures", "The first hunt's animal: every move's recovery (its opening) times this", Fixed, fx(50,100), fx(400,100);
    FirstOpeningBonus, "Bred creatures", "What the first hunt's animal takes of a blow in the recovery of its own move, in percent of its ordinary worth: the window where more damage is dealt", Int, 100, 400;
    FirstGuardShare,  "Bred creatures", "First quarry damage share between attacks", Fixed, 0, fx(100,100);
    FirstBraceShare,  "Bred creatures", "First quarry damage share in windup and active frames", Fixed, 0, fx(100,100);
    UnderfallHealthShare, "Bred creatures", "Health share of the Underfall kinds", Fixed, fx(1,100), fx(100,100);
    BeastPace,        "Bred creatures", "The lake beast swims at (x a swimmer's own pace)", Fixed, fx(1,2), fx(2,1);
    BeastCruise,      "Bred creatures", "The lake beast wanders its loop at (m/s)", Fixed, fx(1,2), fx(8,1);
    BeastBite,        "Bred creatures", "The lake beast's blows deal (x what its kit says)", Fixed, fx(1,10), fx(10,1);
    BeastLunge,       "Bred creatures", "The lake beast's strike (its rush) carries it this far at the end (m): its pace brings it close, the lunge only bites", Fixed, fx(1,1), fx(8,1);
    BeastWind,        "Bred creatures", "The lake beast's windup before its lunge (frames), its back rising where a swimmer can see it", Frames, 10, 120;
    BeastLead,        "Bred creatures", "The lake beast aims this far ahead on its loop (m), from the loop's nearest point: how tight it keeps to the loop, and the step of its way round to a swimmer", Fixed, fx(2,1), fx(40,1);
    BeastRejoin,      "Bred creatures", "The lake beast sent off its loop swims back at its full pace from this far off it (m), its cruise on the loop", Fixed, fx(4,1), fx(40,1);
    FirstHuntLeash,   "Bred creatures", "The first hunt's animal gives up a chase this far from its mark (m)", Fixed, fx(10,1), fx(100,1);
    FirstHuntRest,    "Bred creatures", "Guarded pause after the first quarry recovers", Frames, 0, 600;
    FirstHuntLeft,    "Bred creatures", "The first small hunt's animal is whole again once nobody stands this near its mark (m)", Fixed, fx(10,1), fx(200,1);
    QuarryThick,            "The quarry's tail", "Half its thickness at the root (m)", Fixed, 0, fx(6,1);
    QuarryTapers,           "The quarry's tail", "How much of that is gone at the tip (m)", Fixed, 0, fx(6,1);
    QuarryHealth,           "The quarry's tail", "Its health", Int, 1, 30000;
    QuarryPlate,            "The quarry's tail", "A plate breaks after this much on it", Int, 1, 30000;
    QuarryThroughWhole,     "The quarry's tail", "A blow on a whole plate goes through it by (x)", Fixed, 0, fx(4,1);
    QuarryThroughCracked,   "The quarry's tail", "On a cracked one (x)", Fixed, 0, fx(4,1);
    QuarryThroughOff,       "The quarry's tail", "Where a plate is off (x)", Fixed, 0, fx(4,1);
    QuarryShuts,            "The quarry's tail", "An opened plate closes over this many frames", Frames, 1, 1200;
    QuarryHold,             "The quarry's tail", "It is held at most this long", Frames, 1, 1200;
    QuarryHeldAgain,        "The quarry's tail", "And not again for", Frames, 0, 3600;
    QuarryStaysUnder,       "The quarry's tail", "It is under the ground at least", Frames, 0, 1200;
    QuarrySwims,            "The quarry's tail", "It goes under the ground at (m/s)", Fixed, 0, fx(40,1);
    QuarryComesUp,          "The quarry's tail", "It comes up this far off somebody (m)", Fixed, 0, fx(60,1);
    QuarryClimbs,           "The quarry's tail", "It rises and sinks over broken ground at (m/s)", Fixed, fx(1,1), fx(60,1);
    QuarryPasses,           "The quarry's tail", "On a line, it goes this far past somebody first (m)", Fixed, 0, fx(40,1);
    QuarryWarns,            "The quarry's tail", "The ground works this long before it breaks out", Frames, 1, 600;
    QuarryBursts,           "The quarry's tail", "Breaking out deals", Int, 0, 1000;
    QuarryLooms,            "The quarry's tail", "It stands over them at least this long", Frames, 0, 1200;
    QuarryRests,            "The quarry's tail", "And this long more after a blow", Frames, 0, 1200;
    QuarryTurns,            "The quarry's tail", "It turns at (turns a second)", Fixed, 0, fx(4,1);
    QuarryReach,            "The quarry's tail", "It lays itself down no further off than (m)", Fixed, 0, fx(60,1);
    QuarryRear,             "The quarry's tail", "It is reared this long before it comes down", Frames, 12, 600;
    QuarryCommits,          "The quarry's tail", "And stops following him this long before", Frames, 0, 600;
    QuarryDown,             "The quarry's tail", "It lies there for", Frames, 0, 1200;
    QuarrySlam,             "The quarry's tail", "Coming down deals", Int, 0, 1000;
    QuarryShock,            "The quarry's tail", "The ground it lands on shakes this far round its end (m)", Fixed, 0, fx(30,1);
    QuarryCocks,            "The quarry's tail", "It is drawn back this long before it sweeps", Frames, 12, 600;
    QuarrySweep,            "The quarry's tail", "A sweep deals", Int, 0, 1000;
    QuarryRuns,             "The quarry's tail", "On the run, fresh, it goes at (m/s)", Fixed, 0, fx(40,1);
    QuarryRunsSpent,        "The quarry's tail", "And spent (m/s)", Fixed, 0, fx(40,1);
    QuarryRunsUp,           "The quarry's tail", "It works up to its speed over", Frames, 1, 600;
    QuarryRunsOn,           "The quarry's tail", "Its wind gone, it runs on this long before it goes under", Frames, 1, 1200;
    QuarryStops,            "The quarry's tail", "Both lines cut, it pulls up over", Frames, 1, 600;
    QuarryRing,             "The quarry's tail", "The half circles of the lane on the plain are this wide round (m)", Fixed, fx(20,1), fx(200,1);
    QuarryBend,             "The quarry's tail", "Its run bends no tighter than a circle of (m)", Fixed, fx(5,1), fx(200,1);
    QuarryTrails,           "The quarry's tail", "Its end comes round after the cart at (turns a second)", Fixed, 0, fx(1,1);
    QuarryWhips,            "The quarry's tail", "Running, it whips this far to each side (m)", Fixed, 0, fx(20,1);
    QuarryWhipEvery,        "The quarry's tail", "A whip to one side and back takes", Frames, 30, 1200;
    QuarryBeats,            "The quarry's tail", "On the run it beats the ground every", Frames, 150, 3000;
    QuarryTiresLine,        "The quarry's tail", "A taut line takes of its wind a second (x of all)", Fixed, 0, fx(1,1);
    QuarryTiresRun,         "The quarry's tail", "And running flat out on a line, a second (x)", Fixed, 0, fx(1,1);
    QuarryRecovers,         "The quarry's tail", "With every line slack it gets back a second (x)", Fixed, 0, fx(1,1);
    QuarryRoused,           "The quarry's tail", "Pain inside its sockets that rouses it", Int, 1, 30000;
    QuarryMore,             "The quarry's tail", "More health and plate worth for each hunter after the first (x)", Fixed, 0, fx(2,1);
    QuarryHastes,           "The quarry's tail", "It looms and rests the shorter for each hunter after the first (x)", Fixed, 0, fx(2,1);
    // **The climb out of the water, and the stroke** (2026-12-24, the owner:
    // "you just appear on the land"; `state::climb_from_the_water`).
    WaterOutQuick,    "Water", "Climbing out, frames for a bank level with the surface", Int, 1, 60;
    WaterOutSlow,     "Water", "Climbing out, frames for the highest bank she can climb", Int, 1, 90;
    WaterOutJump,     "Water", "Climbing out, a jump leaves it from this far through (%)", Int, 1, 100;
    WaterStroke,      "Water", "Swimming: one stroke of both arms carries her this far (m)", Fixed, fx(1,1), fx(12,1);
    // **Steep water is seen and not swum** (`water::too_steep`): the default
    // is the tangent of 30 degrees.
    WaterSwimSlope,   "Water", "Water is not swum where its surface is steeper than (rise over run)", Fixed, 0, fx(3,1);
    // **A pod's glide** (`crate::glide`).
    GlideSpeed,       "Glide", "Holding a pod, forward (m/s)", Fixed, fx(1,1), fx(30,1);
    GlideSink,        "Glide", "Holding a pod, down (m/s)", Fixed, fx(1,2), fx(20,1);
    GlideTurn,        "Glide", "Holding a pod, turns toward the look by (degrees a second)", Int, 5, 360;
    GlideReach,       "Glide", "A pod is taken by hands this near it (m)", Fixed, fx(1,4), fx(4,1);
    GlideEase,        "Glide", "Holding a pod, the frames it draws up over", Int, 1, 60;
    GlideRegrow,      "Glide", "A pod grows back after", Frames, 1, 3600;
    // **The cart** (`crate::cart`).
    CartReach,        "Cart", "The mast is worked from within (m)", Fixed, fx(1,1), fx(12,1);
    CartHaulReach,    "Cart", "A hauling line is taken up from within (m of the nose)", Fixed, fx(1,1), fx(12,1);
    CartHaulLength,   "Cart", "A hauling line, paid out (m)", Fixed, fx(1,1), fx(20,1);
    CartHaulStiff,    "Cart", "A stretched hauling line pulls (m/s2 a metre over)", Fixed, fx(1,2), fx(40,1);
    CartHaulDamp,     "Cart", "And for every m/s it is being stretched (1/s)", Fixed, 0, fx(20,1);
    CartHaulMost,     "Cart", "One hauler pulls at most (m/s2)", Fixed, fx(1,2), fx(30,1);
    CartHaulWalk,     "Cart", "A hauler's walk, of its own (%)", Percent, 10, 100;
    CartHaulHeld,     "Cart", "A hauler is pulled back by this share of the stretch, a frame", Fixed, 0, fx(1,2);
    CartHaulGive,     "Cart", "A hauling line stretches at most (m)", Fixed, fx(1,4), fx(6,1);
    CartHaulSnap,     "Cart", "A hauler carried further over than this lets go (m)", Fixed, fx(2,1), fx(30,1);
    CartSkidDrag,     "Cart", "Shut, the skids drag (m/s2)", Fixed, fx(1,10), fx(20,1);
    CartOpenDrag,     "Cart", "Open, the flukes and outriggers drag (m/s2)", Fixed, fx(1,10), fx(40,1);
    CartSideGive,     "Cart", "Of a pull across the skids, this share moves it", Fixed, 0, fx(1,1);
    CartGrip,         "Cart", "A sideways slide is lost (1/s)", Fixed, fx(1,1), fx(60,1);
    CartTopSpeed,     "Cart", "It goes no faster than (m/s)", Fixed, fx(1,1), fx(40,1);
    CartTurnGain,     "Cart", "It turns to face a pull (turns a second for each turn off)", Fixed, fx(1,10), fx(8,1);
    CartTurnMost,     "Cart", "And no faster than (degrees a second)", Int, 1, 180;
    CartTurnEase,     "Cart", "It takes up a turn, and drops it (1/s)", Fixed, fx(1,2), fx(30,1);
    CartTurnStill,    "Cart", "A turn slower than this is none (turns a second)", Fixed, 0, fx(1,20);
    CartOpenTurnLoss, "Cart", "Open, it turns this much less (%)", Percent, 0, 100;
    CartOpenFrames,   "Cart", "Opening takes", Frames, 30, 900;
    CartSteepest,     "Cart", "It lies no steeper than (slope)", Fixed, fx(1,20), fx(1,1);
    CartStep,         "Cart", "Ground this much over an end stops it (m)", Fixed, fx(1,4), fx(5,1);
    CartRides,        "Cart", "On broken ground it comes up or down no quicker than (m/s)", Fixed, fx(1,1), fx(40,1);
    CartTips,         "Cart", "On broken ground it tips no quicker than (slope a second)", Fixed, fx(1,10), fx(10,1);
    CartDevAhead,     "Cart", "--cart puts it this far ahead (m)", Int, 4, 60;
    CartEngineReach,  "Cart", "An engine and its drum are worked from within (m)", Fixed, fx(1,1), fx(12,1);
    CartIronSpeed,    "Cart", "An iron flies at (m/s)", Fixed, fx(10,1), fx(200,1);
    CartIronRange,    "Cart", "An iron flies no further than (m)", Fixed, fx(5,1), fx(150,1);
    CartIronGirth,    "Cart", "An iron is this thick to what it flies into (m)", Fixed, fx(1,20), fx(1,1);
    CartIronDamage,   "Cart", "An iron that holds in a creature deals", Int, 0, 5000;
    CartIronBodyDamage,"Cart", "An iron that knocks a fighter or a small animal deals", Int, 0, 2000;
    CartIronKnock,    "Cart", "And knocks it back at (m/s)", Fixed, 0, fx(40,1);
    CartIronLift,     "Cart", "And up at (m/s)", Fixed, 0, fx(30,1);
    CartIronSocket,   "Cart", "A crosshair this near a socket is on it (m)", Fixed, fx(1,10), fx(5,1);
    CartIronHoldsSize,"Cart", "It holds in a bred creature at least this big (m)", Fixed, 0, fx(20,1);
    CartLineOut,      "Cart", "A line that has bitten pays out to (m)", Fixed, fx(5,1), fx(100,1);
    CartLineSlack,    "Cart", "And to this much past where it bit, at least (m)", Fixed, 0, fx(30,1);
    CartLineStiff,    "Cart", "A taut line pulls (m/s2 a metre over)", Fixed, fx(1,2), fx(100,1);
    CartLineDamp,     "Cart", "And a taut line pulls for every m/s it stretches (1/s)", Fixed, 0, fx(30,1);
    CartLineMost,     "Cart", "One line pulls at most (m/s2)", Fixed, fx(1,1), fx(60,1);
    CartLineLoose,    "Cart", "The drum leaves this much slack in a line (m)", Fixed, 0, fx(40,1);
    CartLineReel,     "Cart", "A slack line is wound back at (m/s)", Fixed, 0, fx(30,1);
    CartLineEnd,      "Cart", "All the line a drum holds (m)", Fixed, fx(20,1), fx(600,1);
    CartLineEndMost,  "Cart", "At its end a line pulls at most (m/s2)", Fixed, fx(5,1), fx(100,1);
    CartLoneMost,     "Cart", "A line pulling alone pulls at most (m/s2)", Fixed, fx(5,1), fx(60,1);
    CartLoneDrag,     "Cart", "Under one line alone the cart drags more for every m/s (1/s)", Fixed, 0, fx(5,1);
    CartLineGive,     "Cart", "Stretched further than this, the drum gives line (m)", Fixed, fx(1,10), fx(10,1);
    CartLineTurnMost, "Cart", "A taut line turns it at most (degrees a second)", Int, 1, 360;
    CartJerkShare,    "Cart", "Going taut, it takes this share of the line's speed at once (%)", Percent, 0, 100;
    CartJerkMost,     "Cart", "But no more than (m/s)", Fixed, 0, fx(20,1);
    CartThrowJerk,    "Cart", "A change of speed in one frame over this throws the unlashed (m/s)", Fixed, fx(1,4), fx(20,1);
    CartThrowBack,    "Cart", "Throws them against the jerk at (m/s)", Fixed, 0, fx(30,1);
    CartThrowUp,      "Cart", "And lifts them at (m/s)", Fixed, 0, fx(20,1);
    CartLineFalls,    "Cart", "A cut line's end comes down at (m/s2)", Fixed, fx(1,1), fx(60,1);
    CartFallFrames,   "Cart", "A cut line falls and is gone in", Frames, 30, 600;
    CartLoadFrames,   "Cart", "A cut engine is loaded again after", Frames, 30, 3600;
    // Light catches, stone carries (`crate::catch`, the Underfall's climb).
    // Appended: `tuned::SCALARS` is read by this enum's own discriminant.
    CatchDrop,        "Light catches", "Caught this far under the last footing (m)", Fixed, fx(2,1), fx(40,1);
    CatchDraw,        "Light catches", "Being drawn back takes, at the least", Frames, 30, 600;
    CatchSpeed,       "Light catches", "Being drawn back is never faster than (m/s)", Fixed, fx(5,1), fx(80,1);
    LiftEase,         "Light catches", "A slab takes this long to come to its speed, and to stop", Frames, 1, 120;
    LiftBack,         "Light catches", "A slab left goes back this many times quicker", Int, 1, 6;
    LiftOver,         "Light catches", "A jumper this high over a slab is riding it still (m)", Fixed, fx(1,1), fx(20,1);
    // **What a landing costs, softened** (2026-12-24, `World::fall_softened`).
    FallWater,        "Air", "Fall, into water this much of it is left (%)", Int, 0, 100;
    FallWaterFrom,    "Air", "Fall, water from this deep takes it (m)", Fixed, fx(1,20), fx(3,2);
    FallMost,         "Air", "Fall, in the Underfall never more than this much of a whole bar (%)", Int, 1, 100;
    CatchGate,        "Light catches", "Drawn back, she comes down on to a rest from this high (m)", Fixed, fx(1,1), fx(20,1);
    CatchRound,       "Light catches", "Drawn back, she goes up this far past a rest's reach (m)", Fixed, fx(1,1), fx(20,1);
    CatchUnder,       "Light catches", "Drawn back from below, she passes this far under a rest's top (m)", Fixed, fx(2,1), fx(20,1);
    CatchTurn,        "Light catches", "Drawn back, she steers at a point this far along (m)", Fixed, fx(1,4), fx(10,1);
    // Appended at the end, as every new knob is (`tuned::SCALARS` is read by
    // place), and shown with the rest of the tail's.
    QuarryShake,      "The quarry's tail", "The shake of the ground where it lands deals", Int, 0, 1000;
    QuarryPlateTakes,      "The quarry's tail", "A plate coming off takes of its health", Int, 0, 30000;
    QuarryBlowOpens,       "The quarry's tail", "A blow on a cracked plate opens it this far (x)", Fixed, 0, fx(1,1);
    // **The Dual mage's Twin lance** (her ability, `moves::dual::TWIN_LANCE`):
    // the rest of its numbers are its move row.
    TwinOut,          "Dual mage", "Twin lance, thrusts out to its end in (frames)", Frames, 1, 12;
    TwinLinger,       "Dual mage", "Twin lance, unravels over (frames)",             Frames, 0, 120;
    QuarryRollCrew,        "The quarry's tail", "Lying, it rolls only for a crew this big", Int, 1, 16;
    QuarryRollNear,        "The quarry's tail", "And with this many of them close to where it lies", Int, 1, 16;
    QuarryRollWithin,      "The quarry's tail", "Close is this far off its side (m)", Fixed, 0, fx(20,1);
    QuarryRollAfter,       "The quarry's tail", "It has lain this long when it rolls", Frames, 0, 1200;
    QuarryRollWarns,       "The quarry's tail", "It gathers this long before it rolls", Frames, 30, 600;
    QuarryRollTurns,       "The quarry's tail", "It rolls this far round its root (turns)", Fixed, 0, fx(1,2);
    QuarryRoll,            "The quarry's tail", "Rolled on, it deals", Int, 0, 1000;
    QuarryRollMore,        "The quarry's tail", "And this much more for each hunter after the third", Int, 0, 500;
    QuarrySecond,          "The quarry's tail", "More health and plate worth for the second hunter (x)", Fixed, 0, fx(2,1);
    // **The Elementalist's Vise** (her ability, `crate::vise`): the rest of
    // its numbers are its move row.
    ViseRun,          "Elementalist", "Vise, the ridge runs its whole reach in (frames)", Frames, 6, 90;
    ViseStartsAt,     "Elementalist", "Vise, ridge speed off her feet (x its mean)",      Fixed, 0, fx(1,1);
    ViseClose,        "Elementalist", "Vise, the fingers close over (frames)",            Frames, 2, 40;
    ViseStand,        "Elementalist", "Vise, stands on nothing for (frames)",             Frames, 0, 120;
    ViseCrumble,      "Elementalist", "Vise, crumbles over (frames)",                     Frames, 1, 120;
    VisePin,          "Elementalist", "Vise, holds a fighter or a small animal (frames)", Frames, 0, 180;
    ViseRidgeDamage,  "Elementalist", "Vise, ridge damage",                               Int, 0, 300;
    ViseRidgeStun,    "Elementalist", "Vise, ridge hitstun",                              Frames, 0, 60;
    ViseRidgeToss,    "Elementalist", "Vise, ridge throws aside at (m/s)",                Fixed, 0, fx(20,1);
    ViseRidgeLift,    "Elementalist", "Vise, ridge throws up at (m/s)",                   Fixed, 0, fx(20,1);
    ViseRidgeHalf,    "Elementalist", "Vise, ridge half-width (m)",                       Fixed, fx(1,4), fx(3,1);
    ViseRidgeUp,      "Elementalist", "Vise, ridge strikes about this high (m)",          Fixed, 0, fx(3,1);
    ViseClimbs,       "Elementalist", "Vise, ridge climbs this far over its ends (m)",    Fixed, fx(1,1), fx(20,1);
    ViseTall,         "Elementalist", "Vise, fingers on a fighter stand (m)",             Fixed, fx(1,1), fx(5,1);
    ViseTallBig,      "Elementalist", "Vise, fingers on something big stand (m)",         Fixed, fx(1,1), fx(5,1);
    ViseTallSmall,    "Elementalist", "Vise, fingers on a small animal stand (m)",        Fixed, fx(1,2), fx(5,1);
    // **The Blood mage's Thorns** (her ability, `crate::thorns`): the rest of
    // its numbers are its move row.
    ThornsDraw,       "Blood mage", "Thorns, the threads reach her hand and wind in (frames)", Frames, 6, 90;
    ThornsBeat,       "Blood mage", "Thorns, everything stops for (frames)",                   Frames, 0, 60;
    ThornsBack,       "Blood mage", "Thorns, it goes back into the wound in (frames)",         Frames, 1, 30;
    ThornsStep,       "Blood mage", "Thorns, between one step of the burst and the next (frames)", Frames, 1, 15;
    ThornsStand,      "Blood mage", "Thorns, stand for (frames)",                              Frames, 0, 240;
    ThornsCrumble,    "Blood mage", "Thorns, crumble over (frames)",                           Frames, 1, 90;
    ThornsEmpty,      "Blood mage", "Thorns, recovery when her hand closes on nothing (frames)", Frames, 1, 90;
    ThornsOpens,      "Blood mage", "Thorns, force a cracked plate of the tail open (x)",      Fixed, 0, fx(1,1);
    // **The Reaver's Lever** (her ability, `moves::reaver::LEVER`): the rest
    // of its numbers are its move row.
    LeverGo,              "Shadow Reaver", "Lever, crosses to the body in (frames)", Frames, 1, 40;
    LeverPry,             "Shadow Reaver", "Lever, the wrench after the blade is in (frames)", Frames, 1, 90;
    LeverHold,            "Shadow Reaver", "Lever, holds on it after the wrench (frames)", Frames, 0, 90;
    LeverBack,            "Shadow Reaver", "Lever, goes back off it in (frames)", Frames, 1, 30;
    LeverLinger,          "Shadow Reaver", "Lever, the shadow fades over (frames)", Frames, 0, 120;
    LeverWrenchDamage,    "Shadow Reaver", "Lever, the wrench's damage", Int, 0, 900;
    LeverFreeze,          "Shadow Reaver", "Lever, the wrench's impact freeze (frames)", Frames, 0, 60;
    LeverClose,           "Shadow Reaver", "Lever, stands this close to what she is on (m)", Fixed, 0, fx(4,1);
    LeverBare,            "Shadow Reaver", "Lever, crosses this far with nobody there (m)", Fixed, fx(1,1), fx(30,1);
    LeverOff,             "Shadow Reaver", "Lever, steps back off it this far (m)", Fixed, 0, fx(12,1);
    LeverOpens,           "Shadow Reaver", "Lever, the wrench levers a cracked plate open by (share)", Fixed, 0, fx(1,1);
    LeverHigh,            "Shadow Reaver", "Lever, the blade goes in this high up a body (share)", Fixed, 0, fx(1,1);
    LeverSeek,            "Shadow Reaver", "Lever, goes to a cracked plate within (m) of the one met", Fixed, 0, fx(12,1);
    // **Break the targets** (`crate::targets`): the two clocks a target keeps.
    TargetBlowGap,        "Targets", "Takes another blow after",            Frames, 1, 60;
    TargetShake,          "Targets", "A wrong blow shakes it for",          Frames, 1, 120;
    // Append the sliders to preserve every existing scalar's match edit ID.
    // The valley monsters have their own health, strain and part budgets.
    ValleyWorthChampion,   "Valley monsters", "Champion, damage on a valley monster (%)",     Percent, 0, 400;
    ValleyWorthReaver,     "Valley monsters", "Shadow Reaver, damage on a valley monster (%)", Percent, 0, 400;
    ValleyWorthDualMage,   "Valley monsters", "Dual mage, damage on a valley monster (%)",     Percent, 0, 400;
    ValleyWorthElementalist, "Valley monsters", "Elementalist, damage on a valley monster (%)", Percent, 0, 400;
    ValleyWorthBloodMage,  "Valley monsters", "Blood mage, damage on a valley monster (%)",    Percent, 0, 400;
    HerdFan,          "Herds", "Metres back per metre along past an obstacle", Fixed, fx(1,4), fx(4,1);
    PastureWake, "Bred creatures", "Wake the pasture within (m)", Fixed, fx(5,1), fx(200,1);
    PastureSleep, "Bred creatures", "Put the pasture to rest beyond (m)", Fixed, fx(10,1), fx(300,1);
    GrazerLaneCentre, "Bred creatures", "Half width where grazers turn to the nearer side (m)", Fixed, 0, fx(2,1);
    FirstSag, "Bred creatures", "Frames to lower the frill after attacking", Frames, 1, 24;
    FirstGather, "Bred creatures", "Frames to rise at the end of recovery", Frames, 5, 18;
    BredLaneForward, "Bred creatures", "A charge or rush throws a fighter mostly aside from its lane, with this share of the throw along its run (%)", Percent, 0, 100;
    // **The crossing's threat** (the owner, 2027-01-02: the first fight should force a fight or a
    // skill to evade it). Appended; `tuned.rs` is keyed by name.
    RoutePace, "Bred creatures", "The crossing's hunters (ford 4, den guard 7, swimmer 22, far shore 23) run at this times their own pace while they chase", Fixed, fx(1,1), fx(4,1);
    RouteLeash, "Bred creatures", "The crossing's hunters (4, 7, 22, 23) chase a fighter this far from their post before they give up (m)", Fixed, fx(10,1), fx(300,1);
    RouteLead, "Bred creatures", "The spitter (17) aims its shot at where a walking target will be: this share of the windup and the flight led (%)", Percent, 0, 200;
    RouteSlack, "Bred creatures", "The crossing's hunters (4, 7, 22, 23) wait to rush a fighter who walks on until the lunge's end is this far inside its reach (m): a rush that would fall short is a chase", Fixed, 0, fx(10,1);
    RouteMemory, "Bred creatures", "The crossing's hunters (4, 7, 22, 23) keep a quarry that is out of their senses this long (frames)", Frames, 1, 3600;
    CartTowTransfer, "Cart", "Distance over which the cable shifts from the bank to the prow (m)", Fixed, fx(1,2), fx(20,1);
    HeaveBowlLead, "Heave", "Distance left in the run when the bowl starts rising (m)", Fixed, 0, fx(300,1);
    HeaveFaultHalf, "Heave", "Width of the immediate break on each side of the fault (m)", Fixed, 0, fx(20,1);
    HeaveShelfDelay, "Heave", "Collapse delay on the overhanging bank (frames/m)", Fixed, 0, fx(4,1);
    HeaveScarpDelay, "Heave", "Collapse delay on the steep bank (frames/m)", Fixed, 0, fx(4,1);
    ImpactLift, "Hit recovery", "Minimum lift at threshold (% of jump speed)", Percent, 5, 100;
    ImpactThreshold, "Hit recovery", "Tumble speed at half a second of hitstun (m/s)", Fixed, fx(1,1), fx(40,1);
    ImpactLock, "Hit recovery", "Earliest righting after a tumble", Frames, 1, 40;
    ImpactOctave, "Hit recovery", "Extra helpless frames per doubling of force", Frames, 1, 30;
    ImpactProne, "Hit recovery", "Frames to jump or roll before standing", Frames, 1, 60;
    ImpactRise, "Hit recovery", "Frames to stand without a recovery input", Frames, 1, 45;
    // **A small animal thrown by a heavy blow** (`breed::world::Pool::throw`): its weight is its
    // height over a fighter's, and the fighter's own tumble knobs above do the rest.
    BredThrownWeightMin, "Hit recovery", "A thrown animal weighs at least this share of a fighter", Fixed, fx(1,20), fx(1,1);
    // **A knockdown is the answer to a heavy blow, both ways**: the fighting small kinds (every one
    // above the weight floor) take this many times their weight's threshold, so a light thrust
    // never floors them and a maul, a hammer, a Fire pillar or a Black spike does.
    BredThrownToughness, "Hit recovery", "A thrown animal above the weight floor is this many times as hard to throw", Fixed, fx(1,1), fx(8,1);
}

// ---------------------------------------------------------------------------
// The view: numbers that decide what you see, not what happens
// ---------------------------------------------------------------------------

macro_rules! view_knobs {
    ($($variant:ident, $label:literal, $unit:ident, $lo:expr, $hi:expr;)*) => {
        /// A camera number.
        ///
        /// Separate from [`Scalar`] only as a grouping now. These **are** in
        /// [`hash`], like everything else that decides what happens.
        ///
        /// They were kept out of it for a while, on the reasoning that a camera
        /// decides what you *see* rather than what happens, so two people ought
        /// to be able to play each other with different framing. That was true
        /// exactly as long as aiming did not go through the camera.
        ///
        /// It does now: the crosshair is the aim, so the ray that decides where
        /// an ability lands starts at the eye, and where the eye sits is these
        /// numbers (`crate::camera`). A camera number is a gameplay number the
        /// moment the crosshair means something.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum ViewKnob { $($variant,)* }

        impl ViewKnob {
            pub const ALL: &'static [ViewKnob] = &[$(ViewKnob::$variant,)*];
            /// Each knob's key in `tuned.rs`, by position.
            const IDENTS: &'static [&'static str] = &[$(stringify!($variant),)*];

            pub const fn label(self) -> &'static str {
                match self { $(ViewKnob::$variant => $label,)* }
            }

            pub const fn unit(self) -> Unit {
                match self { $(ViewKnob::$variant => Unit::$unit,)* }
            }

            pub const fn range(self) -> (i32, i32) {
                match self { $(ViewKnob::$variant => ($lo, $hi),)* }
            }
        }
    };
}

// The camera is described as a set of **zones** in vertical aim angle, with the
// waypoints between them stated as where the fighter should appear on screen.
// The zone boundaries and the numbers inside each zone are here; the *shape* --
// which waypoints exist and what each one means -- is in `view::camera` and is
// not a knob, because it is the design rather than a value.
//
// Angles are degrees, negative being below the horizon. Screen fractions are
// percentages measured from the bottom of the screen, so the crosshair sits at
// 50 by definition.
//
// The camera is always on the surface of a sphere, looking inward past a tilt,
// and the mouse walks it around that sphere at a steady rate. What the zones
// change is the sphere: where it is centred, how big it is, and how far the
// view is tilted off the line to its centre. The **radius** is the distance the
// camera keeps and therefore how big the fighter is drawn; the **screen
// percentages** are the tilts, written as where the point at the sphere's
// centre should sit on screen, which is the same thing.
//
// The **smoothing** percentages are what stops a zone boundary reading as the
// camera changing its mind. Each is a share of its own zone's angular span: how
// much of that zone's ramp, at each end, is spent easing in and out. The eye
// leaves and arrives at a standstill, so a neighbouring zone that is already
// holding still has nothing to hand over against. Outside that window the ramp is
// untouched, so the waypoints stay exactly as written; at the maximum the ramp is
// eased the whole way through and its middle still lands on the waypoint, because
// the two ends give back what each other took.
//
// Two of the five have nothing to ease yet. The neutral zone and first person
// both hold their sphere still and let the mouse do all the moving, so there is
// no ramp in them to shape -- their numbers are there for when there is.
view_knobs! {
    Sphere,         "Sphere radius (m)",        Fixed,   fx(1,2), fx(30,1);
    HeadSphere,     "Sphere, at the head (m)",  Fixed,   0,       fx(3,1);
    LookDownLimit,  "Look down limit",          Int,     10,  89;
    LookUpLimit,    "Look up limit",            Int,     10,  89;
    FloorZoneFrom,  "Floor zone, from",         Int,     10,  89;
    NeutralZoneTo,  "Neutral zone, to",         Int,     1,   45;
    HeadLockAt,     "Head lock, at",            Int,     1,   45;
    FeetNeutral,    "Feet, neutral (%)",        Int,     0,   50;
    FeetFloor,      "Feet, floor (%)",          Int,     0,   50;
    HeadGapLevel,   "Head to crosshair (%)",    Int,     0,   30;
    FadeNear,       "Body gone within (m)",     Fixed,   0,       fx(6,1);
    FramingFov,     "Framing field of view",    Int,     30,  120;
    SmoothFloor,    "Smooth, floor zone (%)",   Int,     0,   100;
    SmoothNeutral,  "Smooth, neutral zone (%)", Int,     0,   100;
    SmoothTurn,     "Smooth, the turn (%)",     Int,     0,   100;
    SmoothHandover, "Smooth, handover (%)",     Int,     0,   100;
    SmoothEyes,     "Smooth, first person (%)", Int,     0,   100;
    CrosshairDim,   "Body dims to (%)",         Int,     0,   100;
    // Appended rather than placed beside the other angles, for the reason the
    // scalars above give: `tuned::VIEW` is read by this enum's own
    // discriminant, so slotting one in beside its family would hand every knob
    // below it its neighbour's baked value.
    //
    // The range runs past the floor boundary on purpose. Dragging it there and
    // seeing the view pitch toward your own feet is how you find out why the
    // opening angle belongs inside the neutral zone; what stops it being
    // *committed* there is `view/tests/camera_knobs.rs`, not the slider.
    StartPitch,     "Opening pitch, below level", Int,   1,   60;
    // **The airborne framing**, appended for the reason everything above it is:
    // `tuned::VIEW` is read by this enum's own discriminant, so slotting one in
    // beside its relatives would hand every knob below it its neighbour's baked
    // value.
    //
    // Off the ground the camera swings over to framing the fighter's head just
    // under the crosshair, and how far over it has swung is a function of how
    // high above the floor they are -- an S-curve in height, rate-limited in
    // time so that a long fall does not whip the view around. See
    // `camera::aloft_target` and `camera::aloft_step`.
    AloftFull,      "Airborne framing, full at (m)", Fixed, fx(1,2), fx(20,1);
    AloftRate,      "Airborne framing, most it takes hold a frame", Fixed, fx(1,1000), fx(1,1);
    AloftEase,      "Airborne framing, most it lets go a frame",   Fixed, fx(1,1000), fx(1,1);
    AloftCurveX1,   "Airborne framing, curve: leaves",      Fixed, 0, fx(1,1);
    AloftCurveY1,   "Airborne framing, curve: leaves lift", Fixed, 0, fx(1,1);
    AloftCurveX2,   "Airborne framing, curve: arrives",     Fixed, 0, fx(1,1);
    AloftCurveY2,   "Airborne framing, curve: arrives lift",Fixed, 0, fx(1,1);
    // **The eye's bubble** (2026-10-12), appended for the same reason. Off the
    // ground, looking up, the camera is let back out of the head to the
    // sphere's own radius as far as the floor under the fighter allows: the
    // eye keeps `Eye bubble` clear of it (the hard edge), and the first `soft`
    // metres of room ease the pull-back in (the soft edge). How fast the room
    // may grow is the third, so stepping off a ledge eases the camera back
    // rather than throwing it. See `camera::clear_step` and `camera::ball`.
    EyeBubble,      "Eye bubble, kept off the floor (m)", Fixed, 0, fx(4,1);
    EyeBubbleSoft,  "Eye bubble, soft edge (m)",          Fixed, fx(1,10), fx(6,1);
    EyeBubbleRate,  "Eye bubble, most it opens a frame (m)", Fixed, fx(1,100), fx(2,1);
    // **Standing** (2026-12-27, the owner: the camera is never inside the floor,
    // but it is still possible to look up): the eye on the ground is kept this
    // far off the floor under it and no more, rather than held in the head.
    // It grows to `Eye bubble` as the feet leave the floor.
    EyeStanding,    "Eye bubble, kept off the floor standing (m)", Fixed, 0, fx(2,1);
    // **What holds the camera off** (2026-10-20), appended for the same
    // reason. A box keeps the eye out of it -- the drawn arm pulled in, the
    // aimed-from eye held under it -- only if it is both this thick on its
    // thinnest side and this broad on its middle one: a wall, a crag, a
    // terrace. A platform, a post, a rail, a branch is passed through and
    // drawn see-through round the line to the fighter instead, because a
    // camera shoved about by every small thing it passes jerks. See
    // `arena::Solid::holds_the_camera`.
    CameraHeldThick, "Camera held off by a box this thick (m)", Fixed, 0, fx(8,1);
    CameraHeldBroad, "Camera held off by a box this broad (m)", Fixed, 0, fx(20,1);
    // **The floor behind, on a slope** (2026-12-12, from play: "the camera
    // gets all tight up to the character"). Walking up a slope and looking up
    // it, the floor under the fighter is the floor the eye is measured
    // against -- but the floor under the eye, behind and downhill, is metres
    // lower, so the bubble held the eye in the head for nothing. On the land
    // the room is read from the floor this far behind the fighter, and half
    // as far (the higher of the two). Nought is off. See `state::step_aloft`.
    EyeBubbleBehind, "Eye bubble, floor read this far behind on land (m)", Fixed, 0, fx(16,1);
    // Where the floor would bring the arm in, the eye may instead be raised
    // off it by this much first (nought: the arm comes in, as it did).
    EyeRise, "Eye bubble, may rise this far instead of coming in (m)", Fixed, 0, fx(6,1);
    // **And no more than this share of how far back the eye is** (2026-12-15):
    // a rise carries the fighter down the screen by the rise over the eye's
    // distance, so an eye raised a third of the way out has the head a quarter
    // of the screen below the crosshair and the feet off the bottom. Capping
    // the rise by the distance it buys keeps the fighter in frame. Nought: no
    // cap (the rise alone, as it was).
    EyeRiseShare, "Eye bubble, rise at most this share of the eye's distance", Fixed, 0, fx(1,1);
    // **Swimming, and in the air over a lake** (2026-12-24): the eye stays back
    // and is never lower than this over the water. See `camera::clear_afloat`.
    EyeOverWater, "Eye kept over water by (m)", Fixed, fx(1,10), fx(3,1);
    // **Behind a plate of broken ground** (`camera::over_wanted`): the eye is
    // raised until the line to the fighter's middle clears it, up to this
    // share of its distance, and past that comes in along the line.
    PlatePastEye, "Eye over plates, asks this far past the eye (share)", Fixed, fx(1,20), fx(2,1);
    PlateRiseShare, "Eye over plates, rises at most (share of its distance)", Fixed, 0, fx(1,1);
    PlateClear, "Eye over plates, line clears the ground by (m)", Fixed, 0, fx(2,1);
    PlateNearest, "Eye over plates, comes in no nearer than (share)", Fixed, fx(1,20), fx(1,1);
    PlateRiseRate, "Eye over plates, rises a frame (m)", Fixed, fx(1,100), fx(1,1);
    PlateFallRate, "Eye over plates, falls back a frame (m)", Fixed, fx(1,1000), fx(1,1);
    PlateInRate, "Eye over plates, comes in a frame (share)", Fixed, fx(1,1000), fx(1,1);
    PlateOutRate, "Eye over plates, goes out a frame (share)", Fixed, fx(1,1000), fx(1,1);
}

/// Counted from the table rather than written down, the same way
/// [`SCALAR_COUNT`] is.
pub const VIEW_COUNT: usize = ViewKnob::ALL.len();

// ---------------------------------------------------------------------------
// Per-class air, and per-move frame data
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AirField {
    Jump,
    Gravity,
    FallCap,
    AirSpeed,
}

impl AirField {
    pub const ALL: &'static [AirField] = &[
        AirField::Jump,
        AirField::Gravity,
        AirField::FallCap,
        AirField::AirSpeed,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            AirField::Jump => "Jump (x)",
            AirField::Gravity => "Gravity (x)",
            AirField::FallCap => "Fall cap (x)",
            AirField::AirSpeed => "Steering",
        }
    }

    pub const fn range(self) -> (i32, i32) {
        match self {
            AirField::AirSpeed => (0, fx(5, 1)),
            _ => (fx(3, 10), fx(5, 2)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveField {
    Startup,
    Active,
    Recovery,
    Damage,
    Reach,
    Radius,
    Hitstun,
    Blockstun,
    Knockback,
    Mobility,
    AirStall,
    Unblockable,
    HitsCrouching,
    NeedsMechanic,
    // Appended, so field indices 0..13 keep the meaning the baked file was
    // written with. Only the stride changes, which the migration handled.
    Launch,
    SelfLift,
    Grabs,
    Effect,
    // Appended again, for the Blood mage's economy: health out on the press,
    // and health back on the hit -- see `moves::Move::cost` and `leech`. The
    // second half stopped being hers when the heal became a place on the
    // floor (see `Drink`, appended at the end); it stays a column because the
    // Dual mage's dark arm reads it.
    Cost,
    Leech,
    // And again, for which line of effect a move uses: 0 swings out along the
    // body, 1 lands on the ground at the crosshair, 2 flies to what the
    // crosshair is on, 3 erupts at the class mechanic. `aim::Kind`'s own
    // numbering. See `moves::Move::aim` and `crate::aim`.
    Aim,
    // And again for the Champion's rebuild: how far a swing travels, and how
    // often a move that keeps hitting is allowed to hit again.
    Arc,
    Rehit,
    // Appended for the first channelled move. Both are questions the rest of
    // the row already answers for an ordinary one -- how long it runs, how far
    // it goes -- asked about the wind-up instead.
    Channel,
    ChannelFrom,
    // And again for the repeat lockout: this move's own share of the global
    // one, as a percentage. See `moves::Move::repeat_lock`.
    RepeatMul,
    // And the other half of that rule, for the abilities that are used more
    // than once per cast: the shortest gap between one activation and the next.
    // See `moves::Move::reactivate`.
    Reactivate,
    // Appended, like everything above it: how far the move itself carries the
    // body forward. See `moves::Move::step`.
    Step,
    // Appended for the Blood mage's rebuild: what share of an essence pool a
    // move drinks when it lands over one. See `moves::Move::drink`.
    Drink,
    // Appended for the Champion's weight pass: how many frames both bodies
    // hold still for when this move connects. See `moves::Move::hitstop`.
    Hitstop,
}

impl MoveField {
    pub const ALL: &'static [MoveField] = &[
        MoveField::Startup,
        MoveField::Active,
        MoveField::Recovery,
        MoveField::Damage,
        MoveField::Reach,
        MoveField::Radius,
        MoveField::Hitstun,
        MoveField::Blockstun,
        MoveField::Knockback,
        MoveField::Mobility,
        MoveField::AirStall,
        MoveField::Unblockable,
        MoveField::HitsCrouching,
        MoveField::NeedsMechanic,
        MoveField::Launch,
        MoveField::SelfLift,
        MoveField::Grabs,
        MoveField::Effect,
        MoveField::Cost,
        MoveField::Leech,
        MoveField::Aim,
        MoveField::Arc,
        MoveField::Rehit,
        MoveField::Channel,
        MoveField::ChannelFrom,
        MoveField::RepeatMul,
        MoveField::Reactivate,
        MoveField::Step,
        MoveField::Drink,
        MoveField::Hitstop,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            MoveField::Startup => "Startup",
            MoveField::Active => "Active",
            MoveField::Recovery => "Recovery",
            MoveField::Damage => "Damage",
            MoveField::Reach => "Reach",
            MoveField::Radius => "Radius",
            MoveField::Hitstun => "Hitstun",
            MoveField::Blockstun => "Blockstun",
            MoveField::Knockback => "Knockback",
            MoveField::Mobility => "Mobility (%)",
            MoveField::AirStall => "Aerial hang",
            MoveField::Unblockable => "Unblockable",
            MoveField::HitsCrouching => "Hits crouching",
            MoveField::NeedsMechanic => "Needs mechanic",
            MoveField::Launch => "Launch",
            MoveField::SelfLift => "Self lift",
            MoveField::Grabs => "Grab hold",
            MoveField::Effect => "Leaves behind",
            MoveField::Cost => "Health cost",
            MoveField::Leech => "Leech (%)",
            MoveField::Aim => "Line of effect (0-5)",
            MoveField::Arc => "Swing arc (turns)",
            MoveField::Rehit => "Hits again every",
            MoveField::Channel => "Channel, longest hold",
            MoveField::ChannelFrom => "Channel, reach at no hold",
            MoveField::RepeatMul => "Repeat lockout (%)",
            MoveField::Reactivate => "Reactivate no sooner than",
            MoveField::Step => "Steps forward (m)",
            MoveField::Drink => "Drinks of a pool (%)",
            MoveField::Hitstop => "Impact freeze",
        }
    }

    pub const fn unit(self) -> Unit {
        match self {
            MoveField::Startup
            | MoveField::Active
            | MoveField::Recovery
            | MoveField::Hitstun
            | MoveField::Blockstun
            | MoveField::AirStall
            | MoveField::Hitstop => Unit::Frames,
            MoveField::Damage => Unit::Int,
            MoveField::Mobility => Unit::Percent,
            MoveField::Unblockable | MoveField::HitsCrouching | MoveField::NeedsMechanic => {
                Unit::Flag
            }
            MoveField::Grabs | MoveField::Rehit | MoveField::Channel | MoveField::Reactivate => {
                Unit::Frames
            }
            MoveField::Effect | MoveField::Aim => Unit::Int,
            MoveField::Cost | MoveField::Leech | MoveField::Drink | MoveField::RepeatMul => {
                Unit::Percent
            }
            _ => Unit::Fixed,
        }
    }

    pub const fn range(self) -> (i32, i32) {
        match self {
            // Four lines of effect, and the numbering is `aim::Kind`'s. A
            // slider that ran to six hundred would let somebody pick a fifth.
            // Five since v2: the crack racing from a held stone. See `aim::Kind`.
            MoveField::Aim => (0, 5),
            // Signed, because a spike is a launch pointed the other way: the
            // Champion's aerial hammer drives an airborne target into the
            // floor with the same number that an uppercut lifts them with.
            MoveField::Launch => (fx(-30, 1), fx(30, 1)),
            // Signed for the same reason in the other axis: the sign is which
            // way the weapon travels. See `moves::Move::arc`.
            //
            // A whole turn either way, because a spin is a real shape: the
            // spear's finisher carries the pole round past the shoulder it
            // started on, and a slider that stopped at half a turn could not
            // express it. Half was the old bound and it was set by the widest
            // thing in the game at the time, not by anything geometric.
            MoveField::Arc => (fx(-1, 1), fx(1, 1)),
            // Signed, and in metres: a move may give ground as well as take it.
            // The bound is about what a body can cross inside a handful of
            // frames -- see `moves::Move::step`.
            MoveField::Step => (fx(-3, 1), fx(4, 1)),
            // A takeoff speed, in the same units the jump is: the pole vault
            // is meant to beat a jump, and a jump is already 17.7.
            MoveField::SelfLift => (0, fx(30, 1)),
            // A speed, in the units every other knockback in the Oven is
            // written in -- `ShieldKnockback`, `FireBoltKnockback` and
            // `DebrisKnockback` all run to thirty, and this one ran to twelve
            // only because it inherited the shared `Fixed` bound below. A move
            // that shoves harder than a thrown shield is a thing somebody
            // should be able to reach for; the Gale, whose whole point is
            // being the heaviest push in its class, is the first that does.
            //
            // **Signed, and the negative half is a pull.** A move with a
            // knockback below zero drags whoever it caught *toward* the
            // attacker, along the line between the two bodies rather than down
            // the attacker's facing -- see `state::resolve_hit`. The Dual
            // mage's dark auto is the first and the reason: a fragile melee
            // mage whose left hand pulls and whose right hand pushes has a
            // spacing decision on the two buttons she presses constantly.
            MoveField::Knockback => (fx(-30, 1), fx(30, 1)),
            // A reach may be as far as a shot fired corner to corner has to
            // travel, and no further: past that, more range is a number that
            // cannot change anything. That is the **diagonal** rather than the
            // width -- the proving ground's half-width is fourteen, so the floor is
            // twenty-eight across and a little under forty corner to corner.
            //
            // The shared `Fixed` bound below is twelve metres, which was every
            // move's answer right up until a class was given something to throw
            // with its feet off the floor: what being airborne buys the
            // Elementalist is reach, and both of her air shots want more of it
            // than a grounded move has ever asked for.
            MoveField::Reach => (0, fx(40, 1)),
            // Past 100, unlike every other percentage here: this one *scales*
            // the shared lockout rather than taking a share of something, and
            // a move worth locking for twice as long as the rest is the first
            // thing anybody will reach for. Zero is the other end and is a real
            // setting -- it exempts a move from the rule entirely.
            MoveField::RepeatMul => (0, 300),
            _ => match self.unit() {
                Unit::Frames => (0, 90),
                Unit::Int => (0, 600),
                Unit::Percent => (0, 100),
                Unit::Flag => (0, 1),
                Unit::Fixed => (0, fx(12, 1)),
            },
        }
    }
}

// ---------------------------------------------------------------------------
// A creature's move data
// ---------------------------------------------------------------------------

/// One tuned field of one of a creature's moves. Every species has one row of
/// these per move, in its own store -- see [`Knob::Species`].
///
/// Its own family rather than a reuse of `MoveField`, because the two tables
/// mean different things: a fighter's move is authored against a shared body
/// and a shared control scheme, and a creature's is authored in the creature's
/// own coordinates and carries what the control algorithm reads. Sharing the
/// enum would have meant a dozen fields on each side that the other ignores.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MonsterField {
    Startup,
    Active,
    Recovery,
    Damage,
    /// Where the hit volume sits, in the creature's own frame.
    HitX,
    HitZ,
    HitRadius,
    HitLow,
    HitHigh,
    /// Which articulation carries the volume: the body's, or one of the bones
    /// the species lists in `Species::follows` -- the Ridgeback's tail's
    /// swing, or its head's reach.
    Follows,
    Hitstun,
    Blockstun,
    Knockback,
    Launch,
    Unblockable,
    /// Forward speed while active. Only the charge has one.
    Advance,
    IdealRange,
    RangeSpan,
    AimCos,
    AimSpan,
    Weight,
    RiderWeight,
    /// Frames before this move can come back. What makes baiting one worth it.
    Cooldown,
    /// How fast the hit volume travels along the facing while the move is
    /// active. Zero for everything that happens where the animal is standing;
    /// the spike spray is the one move whose hit leaves it.
    Travel,
    /// Frames the fighter it hits is rooted to the spot, held by nobody.
    /// Zero is an ordinary hit.
    Root,
}

impl MonsterField {
    pub const ALL: &'static [MonsterField] = &[
        MonsterField::Startup,
        MonsterField::Active,
        MonsterField::Recovery,
        MonsterField::Damage,
        MonsterField::HitX,
        MonsterField::HitZ,
        MonsterField::HitRadius,
        MonsterField::HitLow,
        MonsterField::HitHigh,
        MonsterField::Follows,
        MonsterField::Hitstun,
        MonsterField::Blockstun,
        MonsterField::Knockback,
        MonsterField::Launch,
        MonsterField::Unblockable,
        MonsterField::Advance,
        MonsterField::IdealRange,
        MonsterField::RangeSpan,
        MonsterField::AimCos,
        MonsterField::AimSpan,
        MonsterField::Weight,
        MonsterField::RiderWeight,
        MonsterField::Cooldown,
        MonsterField::Travel,
        MonsterField::Root,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            MonsterField::Startup => "Startup",
            MonsterField::Active => "Active",
            MonsterField::Recovery => "Recovery",
            MonsterField::Damage => "Damage",
            MonsterField::HitX => "Hit, forward",
            MonsterField::HitZ => "Hit, sideways",
            MonsterField::HitRadius => "Hit radius",
            MonsterField::HitLow => "Hit, lowest",
            MonsterField::HitHigh => "Hit, highest",
            MonsterField::Follows => "Carried by",
            MonsterField::Hitstun => "Hitstun",
            MonsterField::Blockstun => "Blockstun",
            MonsterField::Knockback => "Knockback",
            MonsterField::Launch => "Launch",
            MonsterField::Unblockable => "Unblockable",
            MonsterField::Advance => "Advance while active",
            MonsterField::IdealRange => "Ideal range",
            MonsterField::RangeSpan => "Range tolerance",
            MonsterField::AimCos => "Wants the target at (cos)",
            MonsterField::AimSpan => "Bearing tolerance",
            MonsterField::Weight => "Appetite",
            MonsterField::RiderWeight => "Appetite per rider",
            MonsterField::Cooldown => "Lockout after use",
            MonsterField::Travel => "Hit travels at",
            MonsterField::Root => "Roots for",
        }
    }

    pub const fn unit(self) -> Unit {
        match self {
            MonsterField::Startup
            | MonsterField::Active
            | MonsterField::Recovery
            | MonsterField::Hitstun
            | MonsterField::Blockstun
            | MonsterField::Cooldown
            | MonsterField::Root => Unit::Frames,
            MonsterField::Damage
            | MonsterField::Follows
            | MonsterField::Weight
            | MonsterField::RiderWeight => Unit::Int,
            MonsterField::Unblockable => Unit::Flag,
            _ => Unit::Fixed,
        }
    }

    pub const fn range(self) -> (i32, i32) {
        match self {
            // To twenty seconds: the Siegeshell's beam charges at the wall for
            // twenty (it was four, for the Mireback's wallow).
            MonsterField::Startup | MonsterField::Active | MonsterField::Recovery => (0, 1200),
            // To forty seconds: the Siegeshell's beam waits thirty between
            // breaches (it was fifteen: the Veilstalker's smoke stands for
            // eight and is not vented again for fifteen; the Mantis prays at
            // most once in fifteen).
            MonsterField::Cooldown => (0, 2400),
            MonsterField::Root => (0, 300),
            // The Mantis's lunge crosses nine metres in eight frames.
            MonsterField::Travel | MonsterField::Advance => (0, fx(90, 1)),
            MonsterField::Hitstun | MonsterField::Blockstun => (0, 120),
            MonsterField::Damage => (0, 900),
            MonsterField::Follows => (0, 7),
            MonsterField::Weight | MonsterField::RiderWeight => (0, 4000),
            MonsterField::Unblockable => (0, 1),
            // Body-space coordinates run behind the creature as well as ahead
            // of it, and the sweep's preferred bearing is negative.
            MonsterField::HitX | MonsterField::HitZ | MonsterField::AimCos => {
                (fx(-10, 1), fx(10, 1))
            }
            MonsterField::AimSpan => (fx(1, 100), fx(8, 1)),
            _ => (0, fx(40, 1)),
        }
    }
}

pub const MONSTER_FIELDS: usize = 25;

/// One knob a species declares, as the Oven shows it: see
/// [`species_knobs!`](crate::species_knobs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KnobDecl {
    /// The family *within* the species: `"mind"` shows as "Ridgeback · mind",
    /// and `""` as plain "Ridgeback".
    pub family: &'static str,
    pub label: &'static str,
    pub unit: Unit,
    pub lo: i32,
    pub hi: i32,
}

/// Which of a species' knobs: one of the numbers every creature has, one of
/// its own, or one field of one of its moves. Stored in that order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tunable {
    Common(crate::species::Common),
    Own(u16),
    Move(u8, MonsterField),
    /// One of the pack's own numbers, for a species that brings a pack:
    /// `crate::pack::PackKnob`, by index.
    Pack(u16),
    /// One field of one kind of critter in its pack.
    Critter(u8, crate::critter::CritterField),
    /// One field of its senses and body row, for a species that has one
    /// (`species::FightDecl::row`).
    Fight(crate::species::FightField),
    /// One field of one of its hazard kinds (`crate::hazard`).
    Hazard(u8, crate::hazard::HazardField),
    /// One field of one of its objectives (`crate::objective`).
    Objective(u8, crate::objective::ObjectiveField),
    /// One field of its climb row, for a species with a body
    /// (`crate::climb`).
    Climb(crate::climb::ClimbField),
}

impl Tunable {
    /// Where it sits in the species' store and its baked file.
    pub fn index(self, species: &Species) -> usize {
        match self {
            Tunable::Common(c) => c as usize,
            Tunable::Own(k) => crate::species::Common::ALL.len() + k as usize,
            Tunable::Move(slot, f) => species.move_index(slot as usize, f),
            Tunable::Pack(k) => species.pack_base() + k as usize,
            Tunable::Critter(kind, f) => species.critter_index(kind as usize, f),
            Tunable::Fight(f) => species.fight_index(f),
            Tunable::Hazard(kind, f) => species.hazard_index(kind as usize, f),
            Tunable::Objective(i, f) => species.objective_index(i as usize, f),
            Tunable::Climb(f) => species.climb_index(f),
        }
    }

    fn decl(self, species: &Species) -> KnobDecl {
        match self {
            Tunable::Common(c) => crate::species::Common::DECLS[c as usize],
            Tunable::Own(k) => species.own[k as usize],
            Tunable::Move(_, f) => {
                let (lo, hi) = f.range();
                KnobDecl {
                    family: "",
                    label: f.label(),
                    unit: f.unit(),
                    lo,
                    hi,
                }
            }
            Tunable::Pack(k) => crate::pack::PackKnob::DECLS[k as usize],
            Tunable::Critter(_, f) => {
                let (lo, hi) = f.range();
                KnobDecl {
                    family: "",
                    label: f.label(),
                    unit: f.unit(),
                    lo,
                    hi,
                }
            }
            Tunable::Fight(f) => {
                let (lo, hi) = f.range();
                KnobDecl {
                    family: "senses",
                    label: f.label(),
                    unit: f.unit(),
                    lo,
                    hi,
                }
            }
            Tunable::Hazard(_, f) => {
                let (lo, hi) = f.range();
                KnobDecl {
                    family: "",
                    label: f.label(),
                    unit: f.unit(),
                    lo,
                    hi,
                }
            }
            Tunable::Objective(_, f) => {
                let (lo, hi) = f.range();
                KnobDecl {
                    family: "",
                    label: f.label(),
                    unit: f.unit(),
                    lo,
                    hi,
                }
            }
            Tunable::Climb(f) => {
                let (lo, hi) = f.range();
                KnobDecl {
                    family: "climb",
                    label: f.label(),
                    unit: f.unit(),
                    lo,
                    hi,
                }
            }
        }
    }
}

/// Room in each species' store. Far more than any species needs -- the
/// Ridgeback uses 270, most of it its eight moves -- so a species with sixteen
/// moves and a long list of its own still fits. Checked by `tests/oven.rs`.
pub const MAX_SPECIES_KNOBS: usize = 640;

/// Every class with a kit ([`crate::class::KITTED`]): the six and the Recruit.
pub const CLASSES: usize = crate::class::KITTED.len();
/// Counted from the table rather than written down: a literal here would be a
/// second statement of how many knobs there are.
pub const SCALAR_COUNT: usize = Scalar::ALL.len();
pub const AIR_COUNT: usize = CLASSES * 4;
/// Move storage is packed to each class's own slot count rather than to a
/// single width. The Champion has ten moves, the Blood mage four and everybody
/// else three, and a rectangular table would have meant seven empty rows per
/// class in the palette and in the baked file.
pub const MOVE_COUNT: usize = crate::moves::TOTAL_SLOTS * MOVE_FIELDS;
pub const MOVE_FIELDS: usize = 30;

// ---------------------------------------------------------------------------
// The keys `tuned.rs` is read by
// ---------------------------------------------------------------------------

/// A variant's own identifier, as its key.
macro_rules! idents {
    ($($ty:ident: $($variant:ident)*;)*) => {
        $(pub(super) const fn $ty(v: $ty) -> &'static str {
            match v { $($ty::$variant => stringify!($variant),)* }
        })*
    };
}

#[allow(non_snake_case)]
mod ident {
    use super::{AirField, Class, MoveField};
    idents! {
        Class: Bulwark Champion ShadowReaver Elementalist BloodMage DualMage Recruit;
        AirField: Jump Gravity FallCap AirSpeed;
        MoveField: Startup Active Recovery Damage Reach Radius Hitstun Blockstun
            Knockback Mobility AirStall Unblockable HitsCrouching NeedsMechanic
            Launch SelfLift Grabs Effect Cost Leech Aim Arc Rehit Channel
            ChannelFrom RepeatMul Reactivate Step Drink Hitstop;
    }
}

const fn flat_keys<const N: usize>(names: &[&str]) -> [Key; N] {
    let mut keys = [Key::EMPTY; N];
    let mut i = 0;
    while i < N {
        keys[i] = Key::of(&[names[i]]);
        i += 1;
    }
    keys
}

static SCALAR_KEYS: [Key; SCALAR_COUNT] = flat_keys(Scalar::IDENTS);
static VIEW_KEYS: [Key; VIEW_COUNT] = flat_keys(ViewKnob::IDENTS);

static AIR_KEYS: [Key; AIR_COUNT] = {
    let mut keys = [Key::EMPTY; AIR_COUNT];
    let mut c = 0;
    while c < CLASSES {
        let class = KITTED[c];
        let mut f = 0;
        while f < AirField::ALL.len() {
            let field = AirField::ALL[f];
            keys[air_index(class, field)] = Key::of(&[ident::Class(class), ident::AirField(field)]);
            f += 1;
        }
        c += 1;
    }
    keys
};

/// `Class.move name.Field`: the move by its name, so that a move added or put
/// in another slot takes no other's numbers.
static MOVE_KEYS: [Key; MOVE_COUNT] = {
    assert!(MoveField::ALL.len() == MOVE_FIELDS);
    let mut keys = [Key::EMPTY; MOVE_COUNT];
    let mut c = 0;
    while c < CLASSES {
        let class = KITTED[c];
        let mut slot = 0;
        while slot < crate::moves::slots(class) {
            let name = crate::moves::NAMES[class as usize][slot];
            let mut f = 0;
            while f < MOVE_FIELDS {
                let field = MoveField::ALL[f];
                keys[move_index(class, slot, field)] =
                    Key::of(&[ident::Class(class), name, ident::MoveField(field)]);
                f += 1;
            }
            slot += 1;
        }
        c += 1;
    }
    keys
};

// ---------------------------------------------------------------------------
// The live store
// ---------------------------------------------------------------------------

fn cells<const N: usize>(seed: &'static [i32; N]) -> [AtomicI32; N] {
    std::array::from_fn(|i| AtomicI32::new(seed[i]))
}

/// **Every edit the Oven has taken**, counted: anything that memoises a
/// function of the tuning (`Monster::rig`) keys on it, so a slider moved in
/// the running game is never answered from before it moved.
static EDITS: AtomicU32 = AtomicU32::new(0);

/// How many edits the Oven has taken: see [`EDITS`].
pub fn edits() -> u32 {
    EDITS.load(Ordering::Relaxed)
}

/// What `tuned.rs` holds, by position: worked out while the crate compiles.
static BAKED_SCALARS: [i32; SCALAR_COUNT] = keyed::table("SCALARS", &SCALAR_KEYS, tuned::SCALARS);
static BAKED_AIR: [i32; AIR_COUNT] = keyed::table("AIR", &AIR_KEYS, tuned::AIR);
static BAKED_MOVES: [i32; MOVE_COUNT] = keyed::table("MOVES", &MOVE_KEYS, tuned::MOVES);
static BAKED_VIEW: [i32; VIEW_COUNT] = keyed::table("VIEW", &VIEW_KEYS, tuned::VIEW);

static SCALAR_CELLS: LazyLock<[AtomicI32; SCALAR_COUNT]> = LazyLock::new(|| cells(&BAKED_SCALARS));
static AIR_CELLS: LazyLock<[AtomicI32; AIR_COUNT]> = LazyLock::new(|| cells(&BAKED_AIR));
static MOVE_CELLS: LazyLock<[AtomicI32; MOVE_COUNT]> = LazyLock::new(|| cells(&BAKED_MOVES));
static VIEW_CELLS: LazyLock<[AtomicI32; VIEW_COUNT]> = LazyLock::new(|| cells(&BAKED_VIEW));

pub fn view(k: ViewKnob) -> i32 {
    VIEW_CELLS[k as usize].load(Ordering::Relaxed)
}

pub fn set_view(k: ViewKnob, raw: i32) {
    VIEW_CELLS[k as usize].store(raw, Ordering::Relaxed);
    EDITS.fetch_add(1, Ordering::Relaxed);
}

/// Every species' knobs, one row per species id, seeded from each registered
/// species' own baked file. A row an unregistered id owns stays zero.
static SPECIES_CELLS: LazyLock<[[AtomicI32; MAX_SPECIES_KNOBS]; species::COUNT]> =
    LazyLock::new(|| {
        std::array::from_fn(|id| {
            std::array::from_fn(|i| AtomicI32::new(species_baked(SpeciesId(id as u8), i)))
        })
    });

/// One of a species' knobs, by its index in the species' store.
pub fn species_raw(id: SpeciesId, index: usize) -> i32 {
    SPECIES_CELLS[id.0 as usize][index].load(Ordering::Relaxed)
}

pub fn set_species_raw(id: SpeciesId, index: usize, raw: i32) {
    SPECIES_CELLS[id.0 as usize][index].store(raw, Ordering::Relaxed);
    EDITS.fetch_add(1, Ordering::Relaxed);
}

/// What a species' baked file holds for one of its knobs.
///
/// **A species that has never been baked starts somewhere sensible**: the
/// numbers every creature has are the Ridgeback's, and its own knobs and its
/// moves' fields start at the bottom of their ranges. That is what lets a new
/// species begin with an empty `tuned.rs` -- `pub const KNOBS: [i32; 0] = [];`
/// -- and have `bake_tuning` write the whole file the first time. See
/// `docs/design/species.md`.
fn species_baked(id: SpeciesId, index: usize) -> i32 {
    let Some(s) = species::lookup(id) else {
        return 0;
    };
    if let Some(v) = s.tuned.get(index) {
        return *v;
    }
    let common = species::Common::ALL.len();
    if index < common {
        return species::ridgeback::SPECIES
            .tuned
            .get(index)
            .copied()
            .unwrap_or(0);
    }
    if index < common + s.own.len() {
        return s.own[index - common].lo;
    }
    let pack = s.pack_base();
    if index < pack {
        let field = (index - common - s.own.len()) % MONSTER_FIELDS;
        return MonsterField::ALL.get(field).map_or(0, |f| f.range().0);
    }
    let fight = s.fight_base();
    if index < fight {
        let packs = crate::pack::PackKnob::DECLS;
        if index < pack + packs.len() {
            return packs[index - pack].lo;
        }
        let field = (index - pack - packs.len()) % crate::critter::CRITTER_FIELDS;
        return crate::critter::CritterField::ALL
            .get(field)
            .map_or(0, |f| f.range().0);
    }
    // What a species brings to the fight: the senses row, then a row per
    // hazard kind, then a row per objective -- each at the bottom of its range,
    // like everything else a species has never baked.
    let hazards = s.hazard_base();
    if index < hazards {
        return crate::species::FightField::ALL
            .get(index - fight)
            .map_or(0, |f| f.range().0);
    }
    let objectives = s.objective_base();
    if index < objectives {
        let field = (index - hazards) % crate::hazard::HAZARD_FIELDS;
        return crate::hazard::HazardField::ALL
            .get(field)
            .map_or(0, |f| f.neutral());
    }
    let climb = s.climb_base();
    if index >= climb {
        return crate::climb::ClimbField::ALL
            .get(index - climb)
            .map_or(0, |f| f.range().0);
    }
    let field = (index - objectives) % crate::objective::OBJECTIVE_FIELDS;
    crate::objective::ObjectiveField::ALL
        .get(field)
        .map_or(0, |f| f.neutral())
}

pub fn scalar(s: Scalar) -> i32 {
    SCALAR_CELLS[s as usize].load(Ordering::Relaxed)
}

pub fn set_scalar(s: Scalar, raw: i32) {
    SCALAR_CELLS[s as usize].store(raw, Ordering::Relaxed);
    EDITS.fetch_add(1, Ordering::Relaxed);
}

const fn air_index(class: Class, field: AirField) -> usize {
    class as usize * 4 + field as usize
}

pub fn air(class: Class, field: AirField) -> i32 {
    AIR_CELLS[air_index(class, field)].load(Ordering::Relaxed)
}

pub fn set_air(class: Class, field: AirField, raw: i32) {
    AIR_CELLS[air_index(class, field)].store(raw, Ordering::Relaxed);
    EDITS.fetch_add(1, Ordering::Relaxed);
}

const fn move_index(class: Class, slot: usize, field: MoveField) -> usize {
    (crate::moves::base_slot(class) + slot) * MOVE_FIELDS + field as usize
}

pub fn move_field(class: Class, slot: usize, field: MoveField) -> i32 {
    MOVE_CELLS[move_index(class, slot, field)].load(Ordering::Relaxed)
}

pub fn set_move_field(class: Class, slot: usize, field: MoveField, raw: i32) {
    MOVE_CELLS[move_index(class, slot, field)].store(raw, Ordering::Relaxed);
    EDITS.fetch_add(1, Ordering::Relaxed);
}

/// Put everything back to what is committed in `tuned.rs`.
pub fn reset_to_baked() {
    for (i, cell) in SCALAR_CELLS.iter().enumerate() {
        cell.store(BAKED_SCALARS[i], Ordering::Relaxed);
        EDITS.fetch_add(1, Ordering::Relaxed);
    }
    for (i, cell) in AIR_CELLS.iter().enumerate() {
        cell.store(BAKED_AIR[i], Ordering::Relaxed);
        EDITS.fetch_add(1, Ordering::Relaxed);
    }
    for (i, cell) in MOVE_CELLS.iter().enumerate() {
        cell.store(BAKED_MOVES[i], Ordering::Relaxed);
        EDITS.fetch_add(1, Ordering::Relaxed);
    }
    for (i, cell) in VIEW_CELLS.iter().enumerate() {
        cell.store(BAKED_VIEW[i], Ordering::Relaxed);
        EDITS.fetch_add(1, Ordering::Relaxed);
    }
    for (id, row) in SPECIES_CELLS.iter().enumerate() {
        for (i, cell) in row.iter().enumerate() {
            cell.store(species_baked(SpeciesId(id as u8), i), Ordering::Relaxed);
            EDITS.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// True when the live values differ from what is committed -- what the bake
/// button needs to know, and what stops an empty commit.
pub fn is_dirty() -> bool {
    SCALAR_CELLS
        .iter()
        .enumerate()
        .any(|(i, c)| c.load(Ordering::Relaxed) != BAKED_SCALARS[i])
        || AIR_CELLS
            .iter()
            .enumerate()
            .any(|(i, c)| c.load(Ordering::Relaxed) != BAKED_AIR[i])
        || MOVE_CELLS
            .iter()
            .enumerate()
            .any(|(i, c)| c.load(Ordering::Relaxed) != BAKED_MOVES[i])
        || VIEW_CELLS
            .iter()
            .enumerate()
            .any(|(i, c)| c.load(Ordering::Relaxed) != BAKED_VIEW[i])
        || SPECIES_CELLS.iter().enumerate().any(|(id, row)| {
            row.iter()
                .enumerate()
                .any(|(i, c)| c.load(Ordering::Relaxed) != species_baked(SpeciesId(id as u8), i))
        })
}

/// A hash of every live value.
///
/// Folded into `World::checksum` so that two peers tuned differently show up as
/// a desync on the first frame, rather than as a slow divergence that reads
/// like a netcode bug.
pub fn hash() -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for c in SCALAR_CELLS.iter() {
        h.write_i32(c.load(Ordering::Relaxed));
    }
    for c in AIR_CELLS.iter() {
        h.write_i32(c.load(Ordering::Relaxed));
    }
    for c in MOVE_CELLS.iter() {
        h.write_i32(c.load(Ordering::Relaxed));
    }
    for c in SPECIES_CELLS.iter().flatten() {
        h.write_i32(c.load(Ordering::Relaxed));
    }
    // `VIEW_CELLS` **is** folded in, and used not to be. The camera decides
    // where the eye is, the eye is where the aiming ray starts, and so the
    // camera decides where abilities land -- see `crate::aim`. Two peers framing
    // the fight differently would place a fire pillar in different spots and
    // neither would be wrong, which is exactly what this hash exists to make
    // loud rather than quiet.
    for c in VIEW_CELLS.iter() {
        h.write_i32(c.load(Ordering::Relaxed));
    }
    h.finish()
}

// ---------------------------------------------------------------------------
// A match's edits: the Oven, moved in a match, on every machine at once
// ---------------------------------------------------------------------------

/// Every knob's place in one flat numbering: the scalars, then the air, the
/// moves, the camera and every species' store. What an edit is named by on
/// the wire ([`crate::input::Tune`]) and in [`Edits`].
pub const CELLS: usize = SCALAR_COUNT + AIR_COUNT + MOVE_COUNT + VIEW_COUNT + SPECIES_CELL_COUNT;
const SPECIES_CELL_COUNT: usize = species::COUNT * MAX_SPECIES_KNOBS;
const _: () = assert!(CELLS < u16::MAX as usize, "a cell is named in sixteen bits");

/// The live store a cell is in, and its place there.
fn cell_of(cell: usize) -> (&'static AtomicI32, i32) {
    let mut i = cell;
    if i < SCALAR_COUNT {
        return (&SCALAR_CELLS[i], BAKED_SCALARS[i]);
    }
    i -= SCALAR_COUNT;
    if i < AIR_COUNT {
        return (&AIR_CELLS[i], BAKED_AIR[i]);
    }
    i -= AIR_COUNT;
    if i < MOVE_COUNT {
        return (&MOVE_CELLS[i], BAKED_MOVES[i]);
    }
    i -= MOVE_COUNT;
    if i < VIEW_COUNT {
        return (&VIEW_CELLS[i], BAKED_VIEW[i]);
    }
    i -= VIEW_COUNT;
    let (id, k) = (i / MAX_SPECIES_KNOBS, i % MAX_SPECIES_KNOBS);
    let id = id.min(species::COUNT - 1);
    (&SPECIES_CELLS[id][k], species_baked(SpeciesId(id as u8), k))
}

/// How many knobs a match can move: what [`Edits`] holds. A match is
/// played, not tuned from scratch -- a session of tuning is training's --
/// and every slot is eight bytes of the snapshot.
pub const MATCH_EDITS: usize = 32;

/// **The knobs moved in a match**, and to what: part of the world
/// (`World::edits`), so a rollback restores them with everything else and
/// every machine of a match runs the same rules on every frame.
///
/// They are kept as *changes*, not as a copy of the Oven, which would be
/// fifty kilobytes a snapshot: the rules a frame runs are the Oven as the
/// match began, which every peer agreed on to start it (`net::meet`'s
/// terms), with these over it ([`adopt`]). An edit is asked for on a
/// player's input ([`crate::input::Tune`]) and taken as the frame is made,
/// so it is the same edit on the same frame everywhere, predicted and
/// corrected like a button.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Edits {
    /// `(cell + 1, raw)`; nought is an empty slot.
    slots: [(u16, i32); MATCH_EDITS],
}

impl Default for Edits {
    fn default() -> Edits {
        Edits::NONE
    }
}

impl Edits {
    pub const NONE: Edits = Edits {
        slots: [(0, 0); MATCH_EDITS],
    };

    /// Set `cell` to `raw`: a knob already moved moves again, a new one takes
    /// a free slot. `false` when there is none: the match has moved as many
    /// knobs as it holds, and the edit is not taken anywhere.
    pub fn set(&mut self, cell: u16, raw: i32) -> bool {
        if cell as usize >= CELLS {
            return false;
        }
        let key = cell + 1;
        if let Some(slot) = self.slots.iter_mut().find(|(c, _)| *c == key) {
            slot.1 = raw;
            return true;
        }
        match self.slots.iter_mut().find(|(c, _)| *c == 0) {
            Some(slot) => {
                *slot = (key, raw);
                true
            }
            None => false,
        }
    }

    /// What `cell` was moved to in this match, if it was.
    pub fn get(&self, cell: u16) -> Option<i32> {
        self.slots
            .iter()
            .find(|(c, _)| *c == cell + 1)
            .map(|(_, raw)| *raw)
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(|(c, _)| *c == 0)
    }

    pub fn is_full(&self) -> bool {
        self.slots.iter().all(|(c, _)| *c != 0)
    }

    /// Every edit, as `(cell, raw)`.
    pub fn iter(&self) -> impl Iterator<Item = (u16, i32)> + '_ {
        self.slots
            .iter()
            .filter(|(c, _)| *c != 0)
            .map(|(c, raw)| (*c - 1, *raw))
    }
}

/// The edits the live store holds now, each with the value it covers: what
/// [`adopt`] puts back when an edit is no longer the world's. One world's
/// at a time -- the one last advanced -- since every frame is made from one.
struct Adopted {
    edits: Edits,
    under: [i32; MATCH_EDITS],
}

static ADOPTED: std::sync::Mutex<Adopted> = std::sync::Mutex::new(Adopted {
    edits: Edits::NONE,
    under: [0; MATCH_EDITS],
});
/// Whether anything is adopted: the fast way past [`adopt`] for every world
/// that has no edits, which is every world outside a match that moved one.
static ANY_ADOPTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// **Run the next frame on these rules**: the live store becomes the Oven
/// as it stood under the edits, with `edits` over it. Called by
/// `World::advance` before anything reads a knob, so a rollback to a frame
/// before an edit runs that frame on the rules it was first run on, and the
/// frames after it on the edit. Nothing at all when neither the world nor
/// the store has any edits.
pub fn adopt(edits: &Edits) {
    if edits.is_empty() && !ANY_ADOPTED.load(Ordering::Relaxed) {
        return;
    }
    let mut held = ADOPTED.lock().unwrap_or_else(|e| e.into_inner());
    if held.edits == *edits {
        return;
    }
    // Put back what the old edits covered, newest last so a cell in two
    // slots cannot happen and the order cannot matter.
    let Adopted { edits: old, under } = &mut *held;
    for (k, (c, _)) in old.slots.iter().enumerate() {
        if *c != 0 {
            cell_of(*c as usize - 1)
                .0
                .store(under[k], Ordering::Relaxed);
        }
    }
    for (k, (c, raw)) in edits.slots.iter().enumerate() {
        if *c != 0 {
            let cell = cell_of(*c as usize - 1).0;
            under[k] = cell.load(Ordering::Relaxed);
            cell.store(*raw, Ordering::Relaxed);
        }
    }
    *old = *edits;
    ANY_ADOPTED.store(!edits.is_empty(), Ordering::Relaxed);
    EDITS.fetch_add(1, Ordering::Relaxed);
}

/// A knob's cell, for a [`crate::input::Tune`].
impl Knob {
    pub fn cell(self) -> u16 {
        let i = match self {
            Knob::Scalar(s) => s as usize,
            Knob::Air(c, f) => SCALAR_COUNT + air_index(c, f),
            Knob::Move(c, slot, f) => SCALAR_COUNT + AIR_COUNT + move_index(c, slot, f),
            Knob::View(k) => SCALAR_COUNT + AIR_COUNT + MOVE_COUNT + k as usize,
            Knob::Species(id, t) => {
                SCALAR_COUNT
                    + AIR_COUNT
                    + MOVE_COUNT
                    + VIEW_COUNT
                    + id.0 as usize * MAX_SPECIES_KNOBS
                    + t.index(id.get())
            }
        };
        i as u16
    }
}

/// [`hash`], of the Oven **as it stands under a match's edits**: what two
/// machines of a match agreed on to start it and keep agreeing on however
/// many knobs it moves, the edits themselves being in the world's own hash.
/// What `World::checksum` folds in.
///
/// Kept until the Oven's next edit ([`EDITS`], counted after every write): it
/// reads every knob there is, which was more work than the frame whose
/// checksum it goes into, and online play takes one a frame.
pub fn base_hash() -> u64 {
    thread_local! {
        static KEPT: std::cell::Cell<Option<(u32, u64)>> = const { std::cell::Cell::new(None) };
    }
    let now = edits();
    if let Some((at, hash)) = KEPT.get()
        && at == now
    {
        return hash;
    }
    let hash = base_hash_now();
    KEPT.set((edits() == now).then_some((now, hash)));
    hash
}

/// [`base_hash`], worked out from every knob.
#[doc(hidden)]
pub fn base_hash_now() -> u64 {
    if !ANY_ADOPTED.load(Ordering::Relaxed) {
        return hash();
    }
    let held = ADOPTED.lock().unwrap_or_else(|e| e.into_inner());
    // Hashed in the same order as `hash`, every cell, with what each edit
    // covers in its place.
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let covered = |cell: usize| {
        held.edits
            .slots
            .iter()
            .position(|(c, _)| *c as usize == cell + 1)
            .map(|k| held.under[k])
    };
    let order = [
        (0, SCALAR_COUNT),
        (SCALAR_COUNT, AIR_COUNT),
        (SCALAR_COUNT + AIR_COUNT, MOVE_COUNT),
        (CELLS - SPECIES_CELL_COUNT, SPECIES_CELL_COUNT),
        (SCALAR_COUNT + AIR_COUNT + MOVE_COUNT, VIEW_COUNT),
    ];
    for (from, len) in order {
        for cell in from..from + len {
            let raw = covered(cell).unwrap_or_else(|| cell_of(cell).0.load(Ordering::Relaxed));
            h.write_i32(raw);
        }
    }
    h.finish()
}

/// What `cell` holds live, and what is baked for it: for showing a knob a
/// match moved.
pub fn cell_raw(cell: u16) -> (i32, i32) {
    let (live, baked) = cell_of(cell as usize);
    (live.load(Ordering::Relaxed), baked)
}

// ---------------------------------------------------------------------------
// The registry the palette reads
// ---------------------------------------------------------------------------

/// One editable value, with everything the palette needs to show it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Knob {
    Scalar(Scalar),
    Air(Class, AirField),
    Move(Class, usize, MoveField),
    /// One of a creature's knobs. Each species keeps its own store and bakes
    /// its own file, so two species never share a line of either.
    Species(SpeciesId, Tunable),
    View(ViewKnob),
}

impl Knob {
    /// The family a knob belongs to. Families are how three hundred numbers
    /// stay navigable without search; search is how you find one when they do
    /// not.
    pub fn family(self) -> String {
        match self {
            Knob::Scalar(s) => s.family().to_string(),
            Knob::View(_) => "Camera".to_string(),
            Knob::Air(c, _) => format!("Air · {}", c.name()),
            // No "unbound slot" heading any more: storage is packed to each
            // class's own count, so a slot a class does not have is a slot
            // with no knobs rather than a row of zeroes needing an excuse.
            Knob::Move(c, slot, _) => format!(
                "{} · {} [{}]",
                c.name(),
                crate::moves::get(c, slot as u8).name,
                crate::moves::binding(c, slot)
            ),
            Knob::Species(id, t) => {
                let s = id.get();
                match t {
                    Tunable::Move(slot, _) => {
                        format!("{} · {}", s.name, s.moves[slot as usize].name)
                    }
                    Tunable::Critter(kind, _) => {
                        format!("{} · {}", s.name, s.kind(kind).name)
                    }
                    Tunable::Hazard(kind, _) => {
                        format!("{} · {}", s.name, s.fight.hazards[kind as usize].name)
                    }
                    Tunable::Objective(i, _) => {
                        format!("{} · {}", s.name, s.fight.objectives[i as usize].name)
                    }
                    _ => species::common::family(s, &t.decl(s)),
                }
            }
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Knob::Scalar(s) => s.label(),
            Knob::View(k) => k.label(),
            Knob::Air(_, f) => f.label(),
            Knob::Move(_, _, f) => f.label(),
            Knob::Species(id, t) => t.decl(id.get()).label,
        }
    }

    /// A stable identifier. Used for search and for the comments in `tuned.rs`,
    /// which is what makes a baked diff readable.
    pub fn id(self) -> String {
        fn slug(s: &str) -> String {
            s.to_lowercase().replace(' ', "_")
        }
        match self {
            Knob::Scalar(s) => format!("{}.{}", slug(s.family()), slug(s.label())),
            Knob::View(k) => format!("camera.{}", slug(k.label())),
            Knob::Air(c, f) => format!("air.{}.{}", slug(c.name()), slug(f.label())),
            Knob::Move(c, slot, f) => format!(
                "move.{}.{}.{}",
                slug(c.name()),
                slug(crate::moves::get(c, slot as u8).name),
                slug(f.label())
            ),
            Knob::Species(id, t) => {
                let s = id.get();
                match t {
                    Tunable::Move(slot, f) => format!(
                        "{}.{}.{}",
                        slug(s.name),
                        slug(s.moves[slot as usize].name),
                        slug(f.label())
                    ),
                    Tunable::Critter(kind, f) => format!(
                        "{}.{}.{}",
                        slug(s.name),
                        slug(s.kind(kind).name),
                        slug(f.label())
                    ),
                    Tunable::Hazard(kind, f) => format!(
                        "{}.{}.{}",
                        slug(s.name),
                        slug(s.fight.hazards[kind as usize].name),
                        slug(f.label())
                    ),
                    Tunable::Objective(i, f) => format!(
                        "{}.{}.{}",
                        slug(s.name),
                        slug(s.fight.objectives[i as usize].name),
                        slug(f.label())
                    ),
                    _ => format!(
                        "{}.{}",
                        slug(&species::common::family(s, &t.decl(s))),
                        slug(t.decl(s).label)
                    ),
                }
            }
        }
    }

    pub fn unit(self) -> Unit {
        match self {
            Knob::Scalar(s) => s.unit(),
            Knob::View(k) => k.unit(),
            Knob::Air(_, _) => Unit::Fixed,
            Knob::Move(_, _, f) => f.unit(),
            Knob::Species(id, t) => t.decl(id.get()).unit,
        }
    }

    pub fn range(self) -> (i32, i32) {
        match self {
            Knob::Scalar(s) => s.range(),
            Knob::View(k) => k.range(),
            Knob::Air(_, f) => f.range(),
            Knob::Move(_, _, f) => f.range(),
            Knob::Species(id, t) => {
                let d = t.decl(id.get());
                (d.lo, d.hi)
            }
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            Knob::Scalar(s) => scalar(s),
            Knob::View(k) => view(k),
            Knob::Air(c, f) => air(c, f),
            Knob::Move(c, slot, f) => move_field(c, slot, f),
            Knob::Species(id, t) => species_raw(id, t.index(id.get())),
        }
    }

    pub fn set_raw(self, raw: i32) {
        match self {
            Knob::Scalar(s) => set_scalar(s, raw),
            Knob::View(k) => set_view(k, raw),
            Knob::Air(c, f) => set_air(c, f, raw),
            Knob::Move(c, slot, f) => set_move_field(c, slot, f, raw),
            Knob::Species(id, t) => set_species_raw(id, t.index(id.get()), raw),
        }
    }

    /// What is committed in `tuned.rs`, for showing how far a knob has drifted.
    pub fn baked_raw(self) -> i32 {
        match self {
            Knob::Scalar(s) => BAKED_SCALARS[s as usize],
            Knob::View(k) => BAKED_VIEW[k as usize],
            Knob::Air(c, f) => BAKED_AIR[air_index(c, f)],
            Knob::Move(c, slot, f) => BAKED_MOVES[move_index(c, slot, f)],
            Knob::Species(id, t) => species_baked(id, t.index(id.get())),
        }
    }

    pub fn is_dirty(self) -> bool {
        self.raw() != self.baked_raw()
    }
}

/// Knobs collected under their family, each family appearing once, in the order
/// families are first met.
///
/// Deliberately not "runs of adjacent knobs sharing a family". The registry's
/// order is the order they were declared in, and a knob often arrives away from
/// its relatives. The first version of the palette grouped by
/// adjacency and drew a second "Air" header the moment two air scalars were
/// appended, which egui flagged as a duplicate widget.
pub fn grouped(knobs: &[Knob]) -> Vec<(String, Vec<Knob>)> {
    let mut out: Vec<(String, Vec<Knob>)> = Vec::new();
    for knob in knobs {
        let family = knob.family();
        match out.iter_mut().find(|(name, _)| *name == family) {
            Some((_, members)) => members.push(*knob),
            None => out.push((family, vec![*knob])),
        }
    }
    out
}

/// Every knob, in a stable order: universal rules, then air, then move data.
pub fn all_knobs() -> Vec<Knob> {
    let mut out: Vec<Knob> = Scalar::ALL.iter().map(|s| Knob::Scalar(*s)).collect();
    for class in KITTED {
        for field in AirField::ALL {
            out.push(Knob::Air(class, *field));
        }
    }
    for class in KITTED {
        for slot in 0..crate::moves::slots(class) {
            for field in MoveField::ALL {
                out.push(Knob::Move(class, slot, *field));
            }
        }
    }
    for k in ViewKnob::ALL {
        out.push(Knob::View(*k));
    }
    // Every creature's, species by species. Each has its own store and its
    // own baked file, so these come last and in no particular relation to
    // `tuned.rs`'s indices.
    for s in species::all() {
        out.extend(species_knobs(s));
    }
    out
}

/// One species' knobs, in the order its store and its baked file keep them.
pub fn species_knobs(s: &Species) -> Vec<Knob> {
    let mut out: Vec<Knob> = species::Common::ALL
        .iter()
        .map(|c| Knob::Species(s.id, Tunable::Common(*c)))
        .collect();
    for k in 0..s.own.len() {
        out.push(Knob::Species(s.id, Tunable::Own(k as u16)));
    }
    for slot in 0..s.moves.len() {
        for field in MonsterField::ALL {
            out.push(Knob::Species(s.id, Tunable::Move(slot as u8, *field)));
        }
    }
    // A pack's: its own numbers, then a row per kind of critter.
    if let Some(pack) = s.pack {
        for k in 0..crate::pack::PackKnob::ALL.len() {
            out.push(Knob::Species(s.id, Tunable::Pack(k as u16)));
        }
        for kind in 0..pack.kinds.len() {
            for field in crate::critter::CritterField::ALL {
                out.push(Knob::Species(s.id, Tunable::Critter(kind as u8, *field)));
            }
        }
    }
    // What it brings to the fight: the senses row, a row per hazard kind, a
    // row per objective. Appended, so a species with none keeps its indices.
    if s.fight.row {
        for field in crate::species::FightField::ALL {
            out.push(Knob::Species(s.id, Tunable::Fight(*field)));
        }
    }
    for kind in 0..s.fight.hazards.len() {
        for field in crate::hazard::HazardField::ALL {
            out.push(Knob::Species(s.id, Tunable::Hazard(kind as u8, *field)));
        }
    }
    for i in 0..s.fight.objectives.len() {
        for field in crate::objective::ObjectiveField::ALL {
            out.push(Knob::Species(s.id, Tunable::Objective(i as u8, *field)));
        }
    }
    // How it gets up and down, last, for a species with a body.
    if s.has_body() {
        for field in crate::climb::ClimbField::ALL {
            out.push(Knob::Species(s.id, Tunable::Climb(*field)));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Baking
// ---------------------------------------------------------------------------

/// Emit the live values as the source of `crates/sim/src/tuned.rs`.
///
/// Generated Rust rather than a data file, for the same reasons the baked
/// animations are: no loader, no asset path, no runtime parsing, and a diff
/// that shows exactly which numbers a tuning session moved. Every entry carries
/// its identifier as a comment, which is what makes that diff readable by
/// someone who was not in the session.
pub fn emit() -> String {
    let mut out = String::new();
    out.push_str(
        "//! Baked tuning values. GENERATED -- do not edit by hand.\n\
         //!\n\
         //! Written by the Oven's bake button, or by `cargo run -p sim --bin bake_tuning`.\n\
         //! Edit these in the running game (F7) and bake; the palette is the editor.\n\
         //!\n\
         //! A line a knob, `(key, value)`: fixed-point values are raw 16.16 bits,\n\
         //! frame counts are frames. See `oven::Unit`. A line is found by its key\n\
         //! (`keyed`), so **its place means nothing**: to add a knob, add its line\n\
         //! anywhere in its list and bake. After a merge conflict here, keep both\n\
         //! sides' lines and bake.\n\n",
    );

    let knobs = all_knobs();
    // A block's lines in `keyed::order` of their keys, not in the knobs'.
    let write_block = |out: &mut String, name: &str, keys: &[Key], from: usize| {
        let mut lines: Vec<(&str, Knob)> = keys
            .iter()
            .map(Key::as_str)
            .zip(knobs.iter().skip(from).copied())
            .collect();
        lines.sort_by_key(|(key, _)| keyed::order(key));
        // `rustfmt::skip` so the file stays byte-identical to what `emit`
        // produces. Without it `cargo fmt` re-lays the lines, the generated
        // file stops matching its generator, and the test that catches a
        // stale bake has to be weakened to a fuzzy comparison.
        out.push_str(&format!(
            "#[rustfmt::skip]\npub const {name}: &[(&str, i32)] = &[\n"
        ));
        for (key, k) in lines {
            out.push_str(&format!(
                "    ({:?}, {}), // {} = {}\n",
                key,
                k.raw(),
                k.id(),
                k.unit().show(k.raw())
            ));
        }
        out.push_str("];\n\n");
    };

    write_block(&mut out, "SCALARS", &SCALAR_KEYS, 0);
    write_block(&mut out, "AIR", &AIR_KEYS, SCALAR_COUNT);
    write_block(&mut out, "MOVES", &MOVE_KEYS, SCALAR_COUNT + AIR_COUNT);
    write_block(
        &mut out,
        "VIEW",
        &VIEW_KEYS,
        SCALAR_COUNT + AIR_COUNT + MOVE_COUNT,
    );
    // Exactly one trailing newline: `cargo fmt` strips a blank line at the end
    // of a file, which would leave the generated file permanently one byte
    // different from its generator.
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

/// Emit one species' live values as the source of its own `tuned.rs`.
///
/// A file per species rather than a block in the shared one, so two species
/// built on two branches never bake into the same file.
pub fn emit_species(s: &Species) -> String {
    let mut out = format!(
        "//! The {name}'s baked tuning. GENERATED -- do not edit by hand.\n\
         //!\n\
         //! Written by the Oven's bake button, or by `cargo run -p sim --bin bake_tuning`.\n\
         //! Edit these in the running game (F7) and bake; the palette is the editor.\n\
         //!\n\
         //! The numbers every creature has come first (`species::Common`), then\n\
         //! the {name}'s own, then one row per move (`oven::MonsterField`).{pack}\n\n",
        name = s.name,
        pack = if s.pack.is_some() {
            "\n//! Then its pack's own (`pack::PackKnob`), and one row per kind of\n\
             //! critter (`critter::CritterField`)."
        } else {
            ""
        }
    );
    let knobs = species_knobs(s);
    out.push_str(&format!(
        "#[rustfmt::skip]\npub const KNOBS: [i32; {}] = [\n",
        knobs.len()
    ));
    for k in &knobs {
        out.push_str(&format!(
            "    {:>12}, // {} = {}\n",
            k.raw(),
            k.id(),
            k.unit().show(k.raw())
        ));
    }
    out.push_str("];\n");
    out
}

/// Every file the bake writes, as `(path from the repository root, contents)`:
/// `tuned.rs`, and each registered species' own.
pub fn baked_files() -> Vec<(&'static str, String)> {
    let mut out = vec![("crates/sim/src/tuned.rs", emit())];
    for s in species::all() {
        out.push((s.tuned_path, emit_species(s)));
    }
    out
}
