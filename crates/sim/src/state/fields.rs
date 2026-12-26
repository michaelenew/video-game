//! **Every field of the snapshot, and what is done with it.**
//!
//! A thing in the snapshot is saved with it (every field is: the `World` is
//! copied whole), and two more things have to be decided about it by hand:
//!
//! - **compared**: whether it goes into the checksum two machines compare
//!   (`World::digest` and the `hash_` function of its record). A field that
//!   does not is one they can disagree about without noticing.
//! - **moved**: whether it holds a place, and so is carried along when the
//!   world's origin moves (`World::shift`). One forgotten there is left behind
//!   at the first crossing.
//!
//! **A field that is not in its record's list below does not compile.** Add it
//! to the group it belongs to, and write the line in `digest` or `shift` the
//! group promises: `tests/snapshot_fields.rs` holds each group to that. What
//! is kept but not compared says why.

use super::{Player, World};

/// One record's fields, in groups. It makes no code: building a record from
/// itself, field by field, is what the compiler refuses by name when one is
/// missing.
macro_rules! fields {
    ($record:path { $($group:ident: $($field:ident)*;)* }) => {
        const _: fn($record) -> $record = |it| {
            $record { $($($field: it.$field,)*)* }
        };
    };
}

fields!(World {
    compared_and_moved:
        players effects ground bolts debris gusts monsters critters pack lore trail cart
        bred loose;
    compared:
        frame phase ground_held arena pods lifts heave course paused edits dummies ids
        valley away starting crowd meadow morphs hill front draft dev;
    // `seats` is read only as a fight is built; `living` is worked out from the
    // bodies; `picked` is emptied every frame.
    not_compared:
        seats living picked;
});

fields!(Player {
    compared_and_moved:
        pos haul_to wall wall_jumped ledge mechanic aim_path rise ball_at fall_over;
    compared:
        vel facing health grey action grounded jump_hold air_stall haul glide lit drawn
        drawn_of drawn_way haul_speed air_stalls carpets air_dodged wall_since wall_jumps
        wall_kick wall_press sliding slide_flip slide_run banked ledge_regrab hit_used class
        rounds_won crouching slowed slow_mul marks mark_clock mark_broke sentence
        sentence_by sentence_pool sentence_hp sentence_pop echo_share cashed cashed_for
        plunged plunged_for hasted thrown_at bound mechanic_held right_held shadow_queued
        held_by space_held space_ago leap_used blinked kit bleeding bled_by hauled_in slam
        slam_fall thrown taken stride air_frames since_landed parried spent_clicks
        crouched_for stun_total frozen frozen_bits aloft clear over mount local carry_yaw
        grip_vel grip_settle ride_clip beam_reach stoop charging_stone f_held r_held
        side_b_held earth_held tier vessel vessel_tier vessel_ready paid grey_rest fuel owed
        on_blood heart_meter swim string curse curse_clock breaking walk_log repeat_lock
        reactivate_lock channelled;
});

fields!(crate::effects::Effect {
    compared_and_moved:
        pos home;
    compared:
        kind owner class slot dir age life struck drank reach banked power;
});

fields!(crate::bolt::FireBolt {
    compared_and_moved:
        pos;
    compared:
        dir owner travelled;
});

fields!(crate::debris::Shard {
    compared_and_moved:
        pos;
    compared:
        dir owner travelled;
});

fields!(crate::gust::Gust {
    compared_and_moved:
        pos;
    compared:
        dir owner travelled gale lit pushed;
});

fields!(crate::monster::Monster {
    compared_and_moved:
        pos brain;
    compared:
        species temper yaw yaw_rate speed health poise strain breaks doing hit_used frozen
        stride beat slowed slow_mul rooted marks mark_clock bleeding bled_by curse
        curse_clock own pursuit;
});

fields!(crate::critter::Critter {
    compared_and_moved:
        pos;
    compared:
        vel yaw health timer clock kind state act flags role slot target mount perch seared
        swung struck_objectives;
});

fields!(crate::pack::Pack {
    compared_and_moved:
        home seen;
    compared:
        species temper mood owner leader boost mustered lost mood_left boost_left
        glance_left grace rest rng memo per;
    // The referee's book (`pack::watch`): it decides whether a bite counts, so a
    // disagreement here is seen only once somebody's health differs.
    not_compared:
        winding unseen marked;
});
