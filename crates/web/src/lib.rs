//! WebAssembly bindings for the browser sandbox.
//!
//! Raw C ABI, no wasm-bindgen. Every getter returns raw 16.16 fixed point;
//! JavaScript divides by 65536 for rendering. Float conversion happens on the
//! far side of the boundary so the simulation stays integer-only.

use core::cell::UnsafeCell;
use sim::state::{MAX_PLAYERS, move_frames};
use sim::{Input, World};

struct Cell(UnsafeCell<Option<World>>);
// Single-threaded by construction: wasm32-unknown-unknown without threads.
unsafe impl Sync for Cell {}
static WORLD: Cell = Cell(UnsafeCell::new(None));

#[allow(clippy::mut_from_ref)]
fn world() -> &'static mut World {
    // Safety: wasm is single threaded here and every entry point is called
    // from the same JS task.
    unsafe { (*WORLD.0.get()).get_or_insert_with(World::new) }
}

#[unsafe(no_mangle)]
pub extern "C" fn sim_reset() {
    *world() = World::new();
}

#[unsafe(no_mangle)]
pub extern "C" fn sim_advance(a: u32, b: u32) {
    world().advance([a, b].map(sandbox_input));
}

fn sandbox_input(bits: u32) -> Input {
    Input::new(bits as u16).player_controls()
}

#[unsafe(no_mangle)]
pub extern "C" fn sim_frame() -> u32 {
    world().frame
}

#[unsafe(no_mangle)]
pub extern "C" fn sim_checksum_lo() -> u32 {
    world().checksum() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn sim_checksum_hi() -> u32 {
    (world().checksum() >> 32) as u32
}

fn p(i: u32) -> &'static sim::state::Player {
    &world().players[(i as usize).min(MAX_PLAYERS - 1)]
}

#[unsafe(no_mangle)]
pub extern "C" fn p_x(i: u32) -> i32 {
    p(i).pos.x.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn p_y(i: u32) -> i32 {
    p(i).pos.y.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn p_z(i: u32) -> i32 {
    p(i).pos.z.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn p_fx(i: u32) -> i32 {
    p(i).facing.x.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn p_fz(i: u32) -> i32 {
    p(i).facing.z.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn p_health(i: u32) -> i32 {
    p(i).health
}
#[unsafe(no_mangle)]
pub extern "C" fn p_grounded(i: u32) -> u32 {
    p(i).grounded as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn p_action(i: u32) -> u32 {
    p(i).action.tag()
}
#[unsafe(no_mangle)]
pub extern "C" fn p_left(i: u32) -> u32 {
    p(i).action.frames_left() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn p_kind(i: u32) -> u32 {
    p(i).action.attack_kind().map_or(u32::MAX, u32::from)
}

/// The live attack volume during active frames, in raw fixed point: a capsule
/// between two points, of `hit_r`. Radius is zero when nothing is active, which
/// is how JS tests for a hitbox.
///
/// Two ends rather than one centre, because one of the six attacks is a line:
/// the Elementalist's auto is a beam along the crosshair. A swing is the case
/// where both ends are the same point.
#[unsafe(no_mangle)]
pub extern "C" fn hit_x(i: u32) -> i32 {
    hitbox(i).map(|b| b.from.x.raw()).unwrap_or(0)
}
#[unsafe(no_mangle)]
pub extern "C" fn hit_z(i: u32) -> i32 {
    hitbox(i).map(|b| b.from.z.raw()).unwrap_or(0)
}
#[unsafe(no_mangle)]
pub extern "C" fn hit_x2(i: u32) -> i32 {
    hitbox(i).map(|b| b.to.x.raw()).unwrap_or(0)
}
#[unsafe(no_mangle)]
pub extern "C" fn hit_z2(i: u32) -> i32 {
    hitbox(i).map(|b| b.to.z.raw()).unwrap_or(0)
}
#[unsafe(no_mangle)]
pub extern "C" fn hit_r(i: u32) -> i32 {
    hitbox(i).map(|b| b.radius.raw()).unwrap_or(0)
}

/// Straight from the simulation, so the browser tool cannot drift from the
/// game the way a reconstruction from the move table did -- it drew every
/// attack a fixed reach ahead of the body, which has not been true of an aimed
/// move for a while and was never true of a beam or of a weapon that sweeps.
fn hitbox(i: u32) -> Option<sim::state::Hitbox> {
    sim::state::hitbox(p(i))
}

/// Frame data for the debug overlay: startup, active, recovery.
#[unsafe(no_mangle)]
pub extern "C" fn move_startup(kind: u32) -> u32 {
    move_frames(world().players[0].class, kind as u8).0 as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn move_active(kind: u32) -> u32 {
    move_frames(world().players[0].class, kind as u8).1 as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn move_recovery(kind: u32) -> u32 {
    move_frames(world().players[0].class, kind as u8).2 as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn parry_window() -> u32 {
    sim::state::parry_window() as u32
}

/// The arena's bounds, so the sandbox draws the floor the simulation is
/// using rather than a number of its own. Raw 16.16, like everything else.
#[unsafe(no_mangle)]
pub extern "C" fn arena_lo_x() -> i32 {
    world().arena().bounds.lo_x.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn arena_hi_x() -> i32 {
    world().arena().bounds.hi_x.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn arena_lo_z() -> i32 {
    world().arena().bounds.lo_z.raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn arena_hi_z() -> i32 {
    world().arena().bounds.hi_z.raw()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_keeps_all_clicks_and_cannot_cast_withheld_powers() {
        let page = include_str!("../sandbox/index.html");
        assert!(page.contains(&format!("M:{}", Input::MIDDLE)));
        let clicks = Input::LEFT | Input::MIDDLE | Input::RIGHT;
        let extra = Input::SPECIAL
            | Input::MECHANIC
            | Input::KEY_F
            | Input::KEY_R
            | Input::SIDE_A
            | Input::SIDE_B;
        assert_eq!(sandbox_input(extra.into()).bits, 0);
        assert_eq!(sandbox_input((clicks | extra).into()).bits, clicks);
    }
}
