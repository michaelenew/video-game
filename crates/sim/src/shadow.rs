//! The Reaver's second body.
//!
//! **The shadow is never absent.** It is attending her — a translucent copy a
//! step behind, repeating what she does a beat late — or it is out on the
//! field. Everything the class has is a function of the line between the two,
//! and a line needs both ends: the old design let the shadow be *nowhere*, so
//! half a match was spent with the class's whole vocabulary greyed out, and
//! every ability that read the mechanic carried a branch for the case where it
//! did not exist.
//!
//! ## What lives here
//!
//! Where the shadow is, what it is doing, and what it copies. What it *hits* is
//! [`crate::state`]'s, because landing a blow needs both fighters and the
//! creature — see `World::step_shadows`.
//!
//! ## Three rules worth knowing
//!
//! **The flight out is a function of age.** `Ghost::Casting` stores where it
//! left, where it is going and how many frames ago it started, and the position
//! is worked out from those every frame. Same rule as [`crate::effects`], same
//! reason: a rollback landing in the middle of a flight reproduces it exactly
//! rather than re-integrating it and finishing somewhere near.
//!
//! **The way home is a speed, not a curve.** The return chases her, and she
//! moves, so there is no fixed distance to be a fraction of. It is still pure —
//! the position it starts from is in the snapshot and every step is the same
//! arithmetic — but it is written as a chase because that is what it is.
//!
//! **The echo is two numbers.** Which move she threw, and how many frames ago.
//! The shadow's own startup, active and recovery are *derived* from those
//! against the same move table she used, so there is no second state machine to
//! disagree with hers and nothing to restore on a rollback beyond a `u8` and a
//! `u16`.

use crate::DT;
use crate::aim;
use crate::class::{Class, Ghost, Mechanic, NO_ECHO, Shadow};
use crate::fixed::Fx;
use crate::input::Input;
use crate::math::{self, V3};
use crate::moves;
use crate::state::{Action, Player};
use crate::tuning as t;

/// This fighter's shadow, if this fighter is the one that has one.
pub fn of(p: &Player) -> Option<Shadow> {
    match p.mechanic {
        Mechanic::Shadow(shadow) => Some(shadow),
        _ => None,
    }
}

fn put(p: &mut Player, shadow: Shadow) {
    p.mechanic = Mechanic::Shadow(shadow);
}

/// Where the attending shadow wants to stand: behind her, at her shoulder.
///
/// Behind rather than on top of her so that the two bodies can be told apart at
/// a glance, which matters more than it sounds — the copy swings too, and a
/// player has to be able to see which of the two threats is which.
fn heel(p: &Player) -> V3 {
    p.pos
        .sub(V3::new(p.facing.x, Fx::ZERO, p.facing.z).scale(t::shadow_trail()))
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// Move the shadow, age its echo, and run its clock home.
///
/// Called from `state::step_mechanic`, which is the one place per-frame
/// mechanic upkeep happens for every class.
pub fn step(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    shadow.refused = shadow.refused.saturating_sub(1);
    shadow.rest = shadow.rest.saturating_sub(1);
    shadow.fan_clock = shadow.fan_clock.saturating_sub(1);
    if shadow.fan_clock == 0 {
        shadow.fans = 0;
    }

    // It turns the way she turns. It is her shadow: it does what she does, and
    // that includes which way it is pointed, which is what makes its copy of a
    // swing come out along the same line hers did.
    //
    // **Except out on the field, in the middle of a copy.** There it has turned
    // to whoever is in reach -- see `copy_needs_a_target` -- and it holds that
    // until the copy is over. Eased back towards her mid-swing, the arc would
    // bend round to point wherever her shoulders are, which is the miss the
    // turn exists to fix.
    if !fighting_out_there(shadow) {
        shadow.facing = ease_to(shadow.facing, p.facing).normalized();
    }

    match shadow.doing {
        Ghost::Attending => {
            // Eased rather than pinned, so it swings out wide behind her when
            // she turns and drifts back in when she stops. A shadow welded to a
            // fixed offset reads as a decal on the floor.
            shadow.pos = ease_to(shadow.pos, heel(p));
        }
        Ghost::Casting { from, to, age } => {
            let span = t::shadow_send_frames();
            // The frame it *will* be on, not the one it was: a flight whose
            // first step is a no-op reads as a hitch before the throw.
            let next = age.saturating_add(1);
            let through = Fx::ratio(next.min(span) as i32, span.max(1) as i32);
            shadow.pos = math::lerp3(from, to, math::ease_out(through));
            // Out fast, and then it simply stops. The pause at the end of the
            // throw is the whole point of the ability: what the rest of the kit
            // is aimed at is a second body standing still somewhere useful.
            shadow.doing = if next >= span {
                shadow.pos = to;
                Ghost::Waiting
            } else {
                Ghost::Casting {
                    from,
                    to,
                    age: next,
                }
            };
        }
        Ghost::Waiting => {
            // **On a clock** (2026-10-12): every send puts the shadow on
            // `tuning::shadow_return`, and when it runs out the shadow comes
            // home through whatever is between, cutting. Another send starts
            // it over. It replaced the leash; the owner's brief: "Every
            // send-the-shadow move I need to be on a 3ish second timer to
            // bring the shadow back".
            if shadow.hang > 0 {
                shadow.hang -= 1;
                if shadow.hang == 0 {
                    shadow.doing = Ghost::Returning {
                        struck: crate::bits::Bits::EMPTY,
                    };
                }
            }
            // **And she can simply go and stand on it**: within
            // `tuning::shadow_collect_within`, it is hers again -- and that
            // is a collection, so it bursts. Not while it is still flying,
            // or every send would be collected at her heel as it left.
            // Nor mid-dash: the dash's own arrival collects it, on the shadow,
            // with the carry the dash jump leaves from.
            if shadow.pos.sub(p.pos).len().raw() <= t::shadow_collect_within().raw()
                && matches!(shadow.doing, Ghost::Waiting)
                && shadow.dash == 0
            {
                shadow.doing = Ghost::Attending;
                shadow.hang = 0;
                shadow.collected = true;
            }
        }
        Ghost::Returning { struck } => {
            let home = heel(p);
            let gap = home.sub(shadow.pos);
            let step = t::shadow_home_speed().mul(DT);
            if gap.len().raw() <= step.raw() {
                shadow.pos = home;
                shadow.doing = Ghost::Attending;
            } else {
                shadow.pos = shadow.pos.add(gap.normalized().scale(step));
                shadow.doing = Ghost::Returning { struck };
            }
        }
    }

    shadow.flip = shadow.flip.saturating_sub(1);
    age_the_echo(p, &mut shadow);
    put(p, shadow);
    step_her_dash(p);
}

/// Out on the field and copying a swing: the one time the shadow is pointed by
/// something other than her.
fn fighting_out_there(shadow: Shadow) -> bool {
    matches!(shadow.doing, Ghost::Waiting) && shadow.echo != NO_ECHO
}

/// A step of the ease every following thing here uses.
fn ease_to(from: V3, to: V3) -> V3 {
    from.add(to.sub(from).scale(t::shadow_follow()))
}

// ---------------------------------------------------------------------------
// The echo
// ---------------------------------------------------------------------------

/// She threw a move; the shadow throws the same one, `shadow_lag` frames later.
///
/// **Swings only.** The other two things she can throw are already the
/// shadow's: the Guillotine erupts *at* it and the mechanic move *is* it, and a
/// copy of either would be the same ability fired twice from the same place.
pub fn begin_echo(p: &mut Player, kind: u8) {
    let Some(mut shadow) = of(p) else { return };
    let m = moves::get(p.class, kind);
    // A move that puts nothing out of her body has nothing to copy.
    if m.aim() != aim::Kind::Swing || m.damage == 0 || !m.shape.strikes() {
        return;
    }
    shadow.echo = kind;
    shadow.echo_age = 0;
    shadow.echo_used = false;
    put(p, shadow);
}

/// Where the shadow is in the move it is copying, or `None` when it is copying
/// nothing.
///
/// Derived rather than stored. The three phases come out of the same move table
/// hers do, so retuning a startup in the Oven moves both bodies at once and
/// there is no second machine to fall out of step.
pub fn echo_action(class: Class, shadow: Shadow) -> Option<Action> {
    if shadow.echo == NO_ECHO {
        return None;
    }
    let elapsed = shadow.echo_age.checked_sub(t::shadow_lag())?;
    let m = moves::get(class, shadow.echo);
    let kind = shadow.echo;
    let active_ends = m.startup + m.active;
    if elapsed < m.startup {
        Some(Action::Startup {
            kind,
            left: m.startup - elapsed,
        })
    } else if elapsed < active_ends {
        Some(Action::Active {
            kind,
            left: active_ends - elapsed,
        })
    } else if elapsed < active_ends + m.recovery {
        Some(Action::Recovery {
            kind,
            left: active_ends + m.recovery - elapsed,
        })
    } else {
        None
    }
}

fn age_the_echo(p: &Player, shadow: &mut Shadow) {
    if shadow.echo == NO_ECHO {
        return;
    }
    shadow.echo_age = shadow.echo_age.saturating_add(1);
    // Still waiting to begin. `echo_action` says "nothing out" both before the
    // copy starts and after it finishes, and only the second of those means the
    // echo is over -- reading the first as the end cancelled every copy on the
    // frame after it was scheduled.
    if shadow.echo_age < t::shadow_lag() {
        return;
    }
    // The copy is a swing, and a swing lands once. The flag is cleared on the
    // frame the volume appears rather than when the move starts, so a shadow
    // that caught somebody during a previous copy does not carry that over.
    match echo_action(p.class, *shadow) {
        Some(Action::Active { left, .. }) if left == moves::get(p.class, shadow.echo).active => {
            shadow.echo_used = false;
        }
        None => {
            shadow.echo = NO_ECHO;
            shadow.echo_age = 0;
        }
        _ => {}
    }
}

/// The shadow as a body, for the one frame's worth of questions that need one.
///
/// A whole `Player` rather than a bespoke shape, and that is the point: the hit
/// test, the debug overlay and the renderer all ask *the same* functions about
/// it that they ask about her — `state::hitbox` above all, which is the one
/// description of an attack's volume. A second, smaller struct would mean a
/// second description of the same swing, and the two would disagree the first
/// time either was touched.
///
/// Her aim path is **carried over** to the shadow rather than recomputed: the
/// copy is her swing thrown from somewhere else, so it keeps her line -- the
/// pitch she committed to, the shape, the frames. At her heel it keeps her yaw
/// too, and is a plain translation. **Out on the field it keeps the yaw the
/// shadow turned to**, which is whoever was in reach when the copy wound up --
/// see [`aim::shadow_faces`] and [`aim::copied_swing`].
pub fn echo_body(p: &Player) -> Option<Player> {
    let shadow = of(p)?;
    let action = echo_action(p.class, shadow)?;
    if p.health <= 0 {
        return None;
    }
    let yaw = if matches!(shadow.doing, Ghost::Waiting) {
        shadow.facing
    } else {
        p.facing
    };
    Some(Player {
        pos: shadow.pos,
        vel: V3::ZERO,
        facing: shadow.facing,
        action,
        hit_used: shadow.echo_used,
        grounded: true,
        crouching: false,
        aim_path: aim::copied_swing(p.aim_path, p.pos, p.facing, shadow.pos, yaw),
        ..*p
    })
}

/// If the shadow is out on the field and winding up a copy, where it is and how
/// far the copy reaches -- the two things [`aim::shadow_faces`] needs to pick a
/// target. `None` the rest of the time.
///
/// Through the wind-up rather than on one frame of it, so a target that steps
/// across it during the startup is followed the way she would follow them
/// herself. The moment the copy is out it holds, because a swing that turned
/// to track somebody mid-arc would be homing.
pub fn copy_needs_a_target(p: &Player) -> Option<(V3, Fx)> {
    let shadow = of(p)?;
    if !fighting_out_there(shadow) || p.health <= 0 {
        return None;
    }
    match echo_action(p.class, shadow)? {
        Action::Startup { kind, .. } => Some((shadow.pos, moves::get(p.class, kind).reach)),
        _ => None,
    }
}

/// Point the shadow. Called with whatever [`aim::shadow_faces`] answered, or her
/// own facing when it answered nothing.
pub fn turn_to(p: &mut Player, facing: V3) {
    let Some(mut shadow) = of(p) else { return };
    shadow.facing = facing;
    put(p, shadow);
}

/// Mark the copy as having connected, so it lands once.
pub fn echo_landed(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    shadow.echo_used = true;
    put(p, shadow);
}

// ---------------------------------------------------------------------------
// The press that orders it
// ---------------------------------------------------------------------------
//
// Right click is the one button in this kit that is not an attack, and it is
// read differently from the rest for that reason. Two rules, and both were
// paid for:
//
// **It is a press, not a held button.** Held, it used to re-fire every time she
// came free -- send, recall, send -- so the mechanic's position became a
// function of how long a finger stayed down. That is the same bug `E` had on
// every class before it grew an edge, and it came back the day the Reaver's
// mechanic moved onto the mouse, because a click has no edge of its own here.
//
// **The press outlives the frame it happened on.** An attack that lands on a
// busy frame is correctly eaten -- the game is telling you that you were busy.
// The shadow is not an attack: it is where the second body stands, which is
// the class's escape from both the ordinary limits on where she can be and the
// ordinary limits on what she can reach. A press that only answers on the one
// frame in twenty when she happens to be free is a timing test standing in
// front of the mechanic. So it is remembered, briefly -- see
// `tuning::shadow_buffer` -- and spent on the first frame she can take it.

/// Read the right click, and remember it for a few frames if she cannot act on
/// it yet.
///
/// Called once per fighter per frame, from both input paths. The edge lives on
/// the fighter rather than in a renderer-side "just pressed" for the reason
/// every other edge here does: rollback re-runs these frames, so an edge
/// remembered outside the snapshot is an edge that disappears the first time a
/// frame is replayed.
pub fn queue_order(p: &mut Player, input: Input) {
    let pressed = input.has(Input::RIGHT) && !p.right_held;
    p.right_held = input.has(Input::RIGHT);
    // **Being hit throws the press away.** The memory exists so that her own
    // kit cannot eat the mechanic; a stun is not her own kit, it is the
    // opponent's reward and the one thing in the game that is meant to take the
    // controls off you. Kept, a press from before the hit would fire the moment
    // she recovered -- sending the second body away on the frame she is most
    // likely to want it, and doing it on an input she gave in a situation that
    // no longer exists.
    if p.action.stunned() {
        p.shadow_queued = 0;
        return;
    }
    // Armed only for the fighter who has a shadow to order about. The edge
    // above is read for everybody, so that picking the class mid-match starts
    // from a button that is down rather than from a press that never happened.
    if pressed && of(p).is_some() {
        p.shadow_queued = t::shadow_buffer();
    } else {
        p.shadow_queued = p.shadow_queued.saturating_sub(1);
    }
}

/// Is there a right click waiting to be spent?
pub fn order_queued(p: &Player) -> bool {
    p.shadow_queued > 0
}

/// Spend it, on the frame Send shadow actually comes out.
///
/// A no-op for every other move and every other class. It has to be spent
/// rather than left to expire: the memory is several frames long and Send
/// shadow's own startup is shorter than that, so a press left armed would
/// order the shadow again the moment the send could be cancelled -- which is
/// the held-button bug with extra steps.
pub fn spend_order(p: &mut Player, kind: u8) {
    if moves::reaver::places_the_shadow(kind) && of(p).is_some() {
        p.shadow_queued = 0;
    }
}

// ---------------------------------------------------------------------------
// Sending it, and getting it back
// ---------------------------------------------------------------------------

/// What a press of right click did, given where the shadow already was.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    /// It was with her, and now it is going out.
    Sent,
    /// It was out, and now it is going somewhere else -- from where it was,
    /// not from her (2026-10-10). Taking a lotus with it.
    Moved,
    /// It was pointed at nowhere it could go: it stays where it is, and the
    /// refusal shows. See `aim::walk_toward`.
    Refused,
}

/// Throw the shadow at `to`, from wherever it is now.
///
/// **Pressed again, the send moves it** rather than calling it home
/// (2026-10-10, from play: "limiting and annoying to have to keep bringing
/// the shadow back"). Home is the dash or walking onto it, which collect it,
/// or its clock (2026-10-12; the leash until then).
/// `to` is `None` when the send was aimed at nowhere she could walk to: the
/// shadow stays where it is, with her or out, and the refusal shows.
pub fn order(p: &mut Player, to: Option<V3>) -> Option<Order> {
    let shadow = of(p)?;
    let Some(to) = to else {
        let mut shadow = shadow;
        shadow.refused = t::shadow_refused_show();
        put(p, shadow);
        return Some(Order::Refused);
    };
    let was_out = shadow.is_out();
    throw(p, to, t::shadow_return());
    Some(if was_out { Order::Moved } else { Order::Sent })
}

/// Send the shadow flying from where it is to `to`, and say how long it will
/// wait there before it comes home on its own (`hang`; zero waits). The one
/// way the shadow is ever put anywhere: the send, the Whirl and Gallows all
/// come through here.
pub fn throw(p: &mut Player, to: V3, hang: u16) {
    let Some(mut shadow) = of(p) else { return };
    shadow.doing = Ghost::Casting {
        from: shadow.pos,
        to,
        age: 0,
    };
    shadow.hang = hang;
    put(p, shadow);
}

/// Was the shadow collected this frame? Answers once: the burst is spent by
/// asking. See `state::World::burst_the_collected`.
pub fn take_collected(p: &mut Player) -> bool {
    let Some(mut shadow) = of(p) else {
        return false;
    };
    let was = shadow.collected;
    shadow.collected = false;
    put(p, shadow);
    was
}

/// Has the return already caught this fighter?
pub fn already_cut(shadow: Shadow, victim: usize) -> bool {
    match shadow.doing {
        Ghost::Returning { struck } => struck.has(victim),
        _ => false,
    }
}

/// Remember that the return caught this fighter, so it cuts them once.
pub fn mark_cut(p: &mut Player, victim: usize) {
    let Some(mut shadow) = of(p) else { return };
    if let Ghost::Returning { mut struck } = shadow.doing {
        struck.set(victim);
        shadow.doing = Ghost::Returning { struck };
        put(p, shadow);
    }
}

// ---------------------------------------------------------------------------
// Her dash to it
// ---------------------------------------------------------------------------

/// Should a dodge thrown *now* be a dash to the shadow instead?
///
/// Forward, the crosshair on the shadow, and a way through to it. The first two
/// are what make it a decision: forward is what keeps the other three dodges as
/// dodges, and the crosshair is what stops the dash happening to her whenever
/// the shadow is roughly ahead. The third is the world's answer rather than
/// hers -- see [`aim::clear_between`], and note how blunt it is. Nothing
/// *partial* stops a dash. A ledge, a lip, a stone she would have to go round:
/// she goes over or past all of them, because the dash is a straight line to
/// wherever the second body is standing and the only thing that can refuse it
/// is having no line at all.
///
/// Both questions are asked of [`crate::aim`] rather than answered here, which
/// is the standing rule about who decides where something goes. The angle
/// worked out beside the dodge, and the flat distance measured beside it, are
/// the same mistake twice.
///
/// Refused, she gets the ordinary dodge. The class's mobility and the universal
/// defensive option are the same button on purpose, so the failure case is the
/// other half of the button rather than a dead press.
pub fn dash_is_asked_for(
    p: &Player,
    who: usize,
    input: crate::input::Input,
    forward: bool,
    scene: &aim::Scene,
) -> bool {
    let Some(shadow) = of(p) else { return false };
    // **Still in flight, the crosshair does not have to be on it**
    // (2026-10-10): she threw it where she was looking a moment ago, so a
    // forward dodge while it is going is her following it -- and it cancels
    // what is left of the throw. See `state::follow_the_shadow`.
    let flying = matches!(shadow.doing, Ghost::Casting { .. });
    // **Only a dash that can arrive is offered** (2026-10-12): it is the
    // dodge, aimed, and does not outlive it, so a shadow further than one
    // dodge's worth of dash leaves her the ordinary dodge. There used to be a
    // leash that kept the shadow inside that; the return clock replaced it.
    let reach = t::shadow_dash_speed()
        .mul(DT)
        .mul(Fx::from_int(dash_frames() as i32));
    forward
        && shadow.is_out()
        && shadow.pos.sub(p.pos).len().raw() <= reach.raw()
        && (flying || aim::pointing_at(who, input, shadow.pos, t::shadow_lock_cone(), scene))
        && aim::clear_between(p.pos, shadow.pos, scene)
}

/// Start the dash. It rides along with `Action::Dodge`, which is where the
/// invulnerability comes from.
pub fn begin_dash(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    shadow.dash = dash_frames();
    put(p, shadow);
}

/// How long a dash lasts at most: its own knob, inside the dodge it rides.
fn dash_frames() -> u16 {
    t::shadow_dash_frames().min(t::dodge_frames())
}

/// The velocity her dash is driving this frame, or `None` if she is not on one.
///
/// A constant speed rather than a decaying shove, unlike every other dodge.
/// The dash has somewhere to *be*, and a dodge that decays covers a distance
/// that depends on the tuning of the decay -- so a dash built out of one either
/// falls short of the shadow or overshoots it, and which of those it does
/// changes every time somebody drags a slider.
///
/// **All three axes.** The dash goes to where the shadow *is*, not to the patch
/// of floor underneath it: a shadow standing on a dais is up there, and a dash
/// that drove only `x` and `z` walked her into the side of it and stopped. The
/// caller turns gravity and the arena off for the duration -- see
/// `state::step_player` -- so the line she flies is the line this returns.
pub fn dash_drive(p: &Player) -> Option<V3> {
    let shadow = of(p)?;
    if shadow.dash == 0 {
        return None;
    }
    Some(
        shadow
            .pos
            .sub(p.pos)
            .normalized()
            .scale(t::shadow_dash_speed()),
    )
}

/// Is the carry live: has a dash just arrived, with its speed still under her?
///
/// The window a jump can be thrown into. See [`Shadow::carry`].
pub fn carrying_a_dash(p: &Player) -> bool {
    of(p).is_some_and(|shadow| shadow.carry > 0)
}

/// Is she asking to swing out of the carry?
///
/// **A strike on arrival.** The dash leaves her sliding at the speed she
/// crossed at, a few metres past the shadow, and a swing that had to wait for
/// the dodge's tail to run out came out that far from anybody standing beside
/// it: the pattern -- send, mark, cross, cash -- missed at the last step, every
/// time, in `tally`. So a swing pressed inside the carry cuts the tail short
/// the way a jump does, and comes out with her still on the shadow.
///
/// **The jump keeps the slide and the swing spends it.** The jump out of the
/// carry is for going somewhere, so it takes the speed up with her; the swing
/// is for striking *here*, so she plants -- and turns to the crosshair, the way
/// any fighter free to act does, since the dodge she is cutting short had her
/// facing fixed along the dash.
///
/// It buys no safety. The tail it cuts is traded for the swing's own frames,
/// and a blocked Slash is still minus five.
pub fn swing_out_of_the_carry(p: &mut Player, input: Input) -> bool {
    let swings = input.has(Input::LEFT) || input.has(Input::MIDDLE) || input.has(Input::MECHANIC);
    if !(carrying_a_dash(p) && swings) {
        return false;
    }
    p.action = Action::Free;
    p.vel = V3::new(Fx::ZERO, p.vel.y, Fx::ZERO);
    p.facing = V3::from_turns(input.aim_turns());
    spend_carry(p);
    true
}

/// Spend the carry on a jump, so it pays for one takeoff and not two.
pub fn spend_carry(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    shadow.carry = 0;
    shadow.lunge = V3::ZERO;
    shadow.jump_banked = false;
    put(p, shadow);
}

/// A jump pressed while the dash is still crossing: kept for the arrival if
/// she is within `tuning::dash_jump_buffer` frames of the shadow, and thrown
/// the frame she lands on it. Earlier than that it is dropped, as before.
pub fn bank_dash_jump(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    if shadow.dash == 0 {
        return;
    }
    let reach = t::shadow_dash_speed()
        .mul(DT)
        .mul(Fx::from_int(t::dash_jump_buffer()));
    if shadow.pos.sub(p.pos).len().raw() <= reach.raw() {
        shadow.jump_banked = true;
        put(p, shadow);
    }
}

/// Is the shift that threw the last dash still down? A held shift is not a
/// fresh dodge until it has come up once. Called every frame with whether
/// shift is down; answers whether a dodge must wait.
pub fn shift_spent(p: &mut Player, shift_down: bool) -> bool {
    let Some(mut shadow) = of(p) else {
        return false;
    };
    if !shift_down && shadow.shift_spent {
        shadow.shift_spent = false;
        put(p, shadow);
    }
    shadow.shift_spent
}

/// Is a jump waiting from the last frames of the dash?
pub fn dash_jump_banked(p: &Player) -> bool {
    of(p).is_some_and(|shadow| shadow.jump_banked)
}

/// Start the forward flip of a dash jump: the renderer turns her over by it.
pub fn begin_flip(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    shadow.flip = t::dash_flip().min(u8::MAX as u16) as u8;
    put(p, shadow);
}

/// How far through the dash jump's forward flip she is, nought to one, or
/// `None` when she is not flipping. For the renderer.
pub fn flip_through(p: &Player) -> Option<Fx> {
    let shadow = of(p)?;
    if shadow.flip == 0 {
        return None;
    }
    let span = t::dash_flip().clamp(1, u8::MAX as u16) as i32;
    Some(Fx::ratio(span - shadow.flip as i32, span))
}

/// What a jump out of the carry takes with it: the share of the dash banked
/// on arrival. Zero if there is no carry to jump out of.
pub fn lunge(p: &Player) -> V3 {
    of(p).map_or(V3::ZERO, |shadow| shadow.lunge)
}

/// Being hit ends the dash and the carry both.
///
/// The same rule the Champion's Rush has, and for the same reason: a commitment
/// you can be hit out of and keep is a commitment with invulnerability attached.
pub fn broken_by_a_hit(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    shadow.dash = 0;
    shadow.carry = 0;
    shadow.jump_banked = false;
    shadow.rising = 0;
    put(p, shadow);
}

/// Is the shadow still resting from the dash that collected it? While it is,
/// nothing on right click sends it. See [`Shadow::rest`].
pub fn resting(p: &Player) -> bool {
    of(p).is_some_and(|shadow| shadow.rest > 0)
}

/// **Gallows' drive** (2026-10-18): along `dir` for `frames` frames, covering
/// `length` -- `tuning::gallows_drive`, or less when it ends on a body
/// (2026-12-16) -- then the speed is cut to `tuning::gallows_kept` of itself.
/// Which way and how far is `aim::rise_to`'s.
pub fn begin_rise(p: &mut Player, dir: V3, length: Fx, frames: u16) {
    let Some(mut shadow) = of(p) else { return };
    let frames = frames.clamp(1, u8::MAX as u16 - 1);
    let speed = length.div(DT.mul(Fx::from_int(frames as i32)));
    shadow.rise = dir.scale(speed);
    // One more than the drive: the last is the frame its speed is cut.
    shadow.rising = frames as u8 + 1;
    put(p, shadow);
}

/// The velocity Gallows' drive holds this frame, if it is driving -- and run
/// its clock. The frame it ends on, her speed is cut to what she keeps of it
/// and the ordinary air takes her back.
pub fn rise_drive(p: &mut Player) -> Option<V3> {
    let mut shadow = of(p)?;
    if shadow.rising == 0 {
        return None;
    }
    shadow.rising -= 1;
    let drive = shadow.rise;
    put(p, shadow);
    if shadow.rising == 0 {
        p.vel = drive.scale(t::gallows_kept());
        return None;
    }
    Some(drive)
}

/// How long this Fan hangs her, out of its own `full`: worth
/// `tuning::fan_falloff` of the one before for every Fan in the run, and the
/// run goes on until she has gone `tuning::fan_forget` frames without one
/// (2026-10-18, from play: "the shuriken air stall needs to diminish the
/// more often it's used consecutively"). Landing does not forget it, or a
/// hop between throws would be a fresh hang every time. Counts this one.
pub fn fan_hang(p: &mut Player, full: Fx) -> Fx {
    let Some(mut shadow) = of(p) else { return full };
    let mut worth = full;
    for _ in 0..shadow.fans {
        worth = worth.mul(t::fan_falloff());
    }
    shadow.fans = shadow.fans.saturating_add(1);
    shadow.fan_clock = t::fan_forget();
    put(p, shadow);
    worth
}

/// Count the dash down, and end it on arrival.
///
/// Arriving **collects** the shadow. Going and getting it is the other half of
/// throwing it out: the loop the class plays is send, act off the line, dash
/// back onto it, send again -- and a dash that left the shadow standing where
/// she now is would leave the pair of them in the same place with the line
/// between them gone and no way to say so.
fn step_her_dash(p: &mut Player) {
    let Some(mut shadow) = of(p) else { return };
    // The carry runs down whether or not a dash is still going: it is what a
    // dash leaves behind, and the frame it was opened on is one of its own.
    shadow.carry = shadow.carry.saturating_sub(1);
    // The banked speed bleeds as the old slide did, so the earlier the jump
    // the further it goes: the tech has a gradient rather than a pass mark.
    if shadow.carry > 0 {
        shadow.lunge = V3::new(
            shadow.lunge.x.mul(t::dodge_decay()),
            Fx::ZERO,
            shadow.lunge.z.mul(t::dodge_decay()),
        );
    }
    if shadow.dash == 0 {
        put(p, shadow);
        return;
    }
    shadow.dash -= 1;
    // Within a body, or within one frame's worth of travel -- whichever is
    // larger. A tolerance smaller than the step would let her cross the shadow
    // and turn round to come back at it. Measured in three dimensions now that
    // the dash flies in three: a flat gap reads a shadow a storey up as
    // arrived at, from the floor below it.
    let close = t::body_radius().max(t::shadow_dash_speed().mul(DT));
    let arrived = shadow.pos.sub(p.pos).len().raw() <= close.raw();
    // Ends on arrival, and ends anyway the moment the dodge does -- getting
    // hit out of it, or simply running out of frames. The dash is the dodge; it
    // does not outlive it.
    if arrived || !matches!(p.action, Action::Dodge { .. }) {
        shadow.dash = 0;
    }
    if !arrived && shadow.dash == 0 {
        // Ran out of dodge short of the shadow: no carry, nothing to jump out of.
        shadow.jump_banked = false;
    }
    if arrived {
        // **She lands on it, not near it.** The tolerance above is half a metre
        // wide and the shadow is standing somewhere she can stand, so closing
        // the last of the gap outright is both the honest reading of "the dash
        // brings her to the shadow" and what makes arriving on a dais put her
        // on the deck rather than half a metre short of the lip, where the
        // arena would push her off again.
        p.pos = shadow.pos;
        // **And she stops there.** The line is over, so the world takes her
        // back -- the rise that carried her up would keep carrying her off the
        // top of it -- and so does the floor: the dash used to leave her
        // sliding at the speed she crossed at, four or five metres past the
        // shadow, which made arriving anywhere precise impossible. The speed
        // is banked for a jump out of the carry, and only for that -- all of
        // it, since 2026-10-04. See `tuning::dash_jump_keep`.
        let flat = V3::new(p.vel.x, Fx::ZERO, p.vel.z);
        shadow.lunge = flat.scale(t::dash_jump_keep());
        p.vel = V3::ZERO;
        // **And she is hers again on the frame she lands** (2026-10-04, from
        // play: "regain movement control instantly after a shadow dash"). The
        // dodge's tail is cut, so a stick held keeps walking and a button
        // pressed is a move. The carry is this one frame: the dash jump
        // fires on it if its press came during the dash
        // (`bank_dash_jump`), at the dash's whole speed, with no pause on the
        // shadow -- a press after landing is an ordinary jump.
        p.action = Action::Free;
        shadow.carry = 1;
        shadow.shift_spent = true;
        if shadow.is_out() {
            shadow.doing = Ghost::Attending;
            shadow.hang = 0;
            shadow.collected = true;
            // **And it is not sent again at once** (2026-10-18, from play:
            // "after a player dashes and collects the shadow, I need there to
            // be a 1 second cooldown until they can send the shadow again").
            // See `resting`.
            shadow.rest = t::send_after_dash();
        }
    }
    put(p, shadow);
}

// ---------------------------------------------------------------------------
// The tally, and cashing it
// ---------------------------------------------------------------------------
//
// v2 of the damage pattern, 2026-09-23 -- `docs/design/shadow-reaver-v2.md`.
// The shadow already paid movement, damage and a thin slice of utility. This
// makes it pay **burst**: every hit it lands from the field is counted on the
// victim, and any hit of her own that lands on him spends the count. Nothing new is put in the world to get it; the
// marks are a count of what the shadow already does, and the cash-in is a
// multiplier on a swing she already has.

/// Put one mark on a fighter the shadow has just hit from the field.
///
/// Once per victim per *event* -- a copy, a lotus pass, a recall -- and the
/// callers are what make it once: each already remembers whom it has cut.
/// A new mark restarts the fade, so a victim the shadow is still working does
/// not lose the count it is building. **The fifth buys a longer hold**
/// (`mark_full_hold`, 2026-12-15): a full tally is the thing she is working
/// toward, so it stays long enough to be cashed.
pub fn mark(victim: &mut Player) {
    add_mark(&mut victim.marks, &mut victim.mark_clock);
}

/// How long the clock runs with `marks` on a body: one fade, or the full
/// tally's hold.
///
/// **A mark lands and the clock ticks on the same frame**, so a clock set to
/// the hold would show five for one frame less than the hold says
/// (`reavercheck` R2: 239 frames against the promised 240). The full tally's
/// is set one over it, so that "holds for 240 frames" is 240 frames on screen.
pub fn clock_for(marks: u8) -> u16 {
    if full_tally(marks) {
        t::mark_full_hold().saturating_add(1)
    } else {
        t::mark_fade()
    }
}

/// Is this fighter in the middle of a finisher -- the wind-up or the blow of
/// anything that cashes the tally (`moves::reaver::cashes`)?
///
/// **The clock stands still on whoever she is cashing** (2026-12-16, `R3` of
/// the promise card): the Reave takes six frames to land and the Plunge
/// takes as long as the fall, and a tally that faded in between spent the
/// press on fewer marks than were there when she pressed. From play: "the
/// stacks feel like they are always slipping away right before I cash in".
pub fn is_cashing(p: &Player) -> bool {
    p.class == Class::ShadowReaver
        && matches!(
            p.action,
            Action::Startup { kind, .. } | Action::Active { kind, .. }
                if moves::reaver::cashes(kind)
        )
}

/// Run a fighter's marks down: one every `mark_fade` frames since the last
/// mark or the last fade -- **except a full tally, which holds and then goes
/// all five at once** (2026-12-15), so the picture is one thing breaking and
/// not five slipping away one at a time. `cashed` is that somebody is in the
/// middle of a finisher on this body ([`is_cashing`]): nothing fades then.
pub fn fade_mark(p: &mut Player, cashed: bool) {
    p.mark_broke = p.mark_broke.saturating_sub(1);
    p.cashed_for = p.cashed_for.saturating_sub(1);
    p.plunged_for = p.plunged_for.saturating_sub(1);
    if cashed && p.marks > 0 {
        return;
    }
    if fade(&mut p.marks, &mut p.mark_clock) {
        p.mark_broke = BROKEN_FOR;
    }
}

/// How many frames the picture of a full tally breaking is kept: presentation
/// only, in the snapshot because a clock the renderer kept would pop on a
/// rollback.
pub const BROKEN_FOR: u8 = 24;

/// How many frames the pictures of a cash-in and of a Plunge's shock are kept
/// (2026-12-16, the art pass): presentation only, in the snapshot for the
/// same reason as [`BROKEN_FOR`].
pub const PICTURE_FOR: u8 = 28;

/// **The Sentence lands** (2026-12-15): lay the death mark on `victim`, whose
/// health after the blow is `health`. A second Sentence on the same body runs
/// the clock again and keeps what is banked. Health is read after the blow, so
/// the Sentence's own damage is not echoed.
pub fn sentence(victim: &mut Player, by: u8) {
    if victim.sentence == 0 {
        victim.sentence_pool = 0;
    }
    victim.sentence = t::sentence_for();
    victim.sentence_by = by;
    victim.sentence_hp = victim.health;
}

/// Run a sentence a frame: bank what the body has lost since the last look and
/// say whether it just ran out and should be echoed. A body that has died, or
/// whose sentencer has, is let go.
pub fn run_sentence(victim: &mut Player, sentencer_alive: bool) -> bool {
    victim.sentence_pop = victim.sentence_pop.saturating_sub(1);
    if victim.sentence == 0 {
        return false;
    }
    if victim.health <= 0 || !sentencer_alive {
        victim.sentence = 0;
        victim.sentence_pool = 0;
        return false;
    }
    let lost = victim.sentence_hp - victim.health;
    if lost > 0 {
        victim.sentence_pool += lost;
    }
    victim.sentence_hp = victim.health;
    victim.sentence -= 1;
    victim.sentence == 0
}

/// What the echo deals: the pool's share, and no more than
/// `tuning::sentence_echo_cap` of his full bar. Spent when read.
pub fn echo_of(victim: &mut Player) -> i32 {
    let most = victim.full_health() * t::sentence_echo_cap() / 100;
    let echo = (victim.sentence_pool * t::sentence_echo() / 100).min(most);
    victim.sentence_pool = 0;
    victim.sentence_pop = t::sentence_pop();
    victim.echo_share = (echo * 100 / victim.full_health().max(1)).clamp(1, 100) as u8;
    echo
}

/// **What the mark `n` of a cash-in adds**, counted from one: a small fixed
/// number, the same whatever spends it, and more for the fifth (2026-12-26,
/// the owner: "Go with 14, truly small"). No share of the blow.
pub fn mark_adds(n: u8) -> i32 {
    if full_tally(n) {
        t::mark_fifth()
    } else {
        t::mark_worth()
    }
}

/// **A body's `cashed`**: how many marks the cash-in spent, in the low half,
/// and whose it is, in the high, so that it costs the snapshot nothing.
pub fn cashed(spent: u8, by: usize) -> u8 {
    spent.min(15) | (by as u8) << 4
}

/// How many marks were spent, and the Reaver's seat.
pub fn spent(cashed: u8) -> u8 {
    cashed & 15
}

pub fn cashed_by(cashed: u8) -> u8 {
    cashed >> 4
}

/// **The spent mark that goes off on this frame**, counted from one: one
/// every `tuning::mark_gap` frames after a cash-in, while its `cashed_for`
/// runs down from [`PICTURE_FOR`].
pub fn going_off(cashed: u8, cashed_for: u8) -> Option<u8> {
    let gap = t::mark_gap();
    let since = PICTURE_FOR.saturating_sub(cashed_for);
    (cashed_for > 0 && since > 0 && since % gap == 0)
        .then(|| since / gap)
        .filter(|mark| *mark <= spent(cashed))
}

/// What a cash-in of `marks` comes to, over its finisher's own damage.
pub fn cash_bonus(marks: u8) -> i32 {
    (1..=marks).map(mark_adds).sum()
}

/// Is this a full tally -- the one that also staggers?
pub fn full_tally(marks: u8) -> bool {
    marks >= t::mark_cap()
}

/// The same marks on pack and generated bodies, kept on the body so a
/// replacement in its slot never inherits marks or a pending cash-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Tally {
    // The Oven allows 12 marks and a 901-frame hold. Four bits for
    // the marks and twelve for the clock keep each body to four bytes
    // extra (the generated pool has a 1 KiB rollback budget).
    stack: u16,
    pub cashed: u8,
    pub cashed_for: u8,
}

impl Tally {
    pub const EMPTY: Self = Self {
        stack: 0,
        cashed: 0,
        cashed_for: 0,
    };

    pub(crate) fn word(self) -> u64 {
        self.stack as u64 | (self.cashed as u64) << 16 | (self.cashed_for as u64) << 24
    }

    pub fn marks(self) -> u8 {
        (self.stack & 15) as u8
    }

    pub fn clock(self) -> u16 {
        self.stack >> 4
    }

    fn set(&mut self, marks: u8, clock: u16) {
        debug_assert!(marks < 16 && clock < 4096);
        self.stack = (clock << 4) | marks as u16;
    }

    pub(crate) fn mark(&mut self) {
        let (mut marks, mut clock) = (self.marks(), self.clock());
        add_mark(&mut marks, &mut clock);
        self.set(marks, clock);
    }

    pub(crate) fn struck(&mut self, by: usize, class: crate::Class, kind: u8) {
        if class != crate::Class::ShadowReaver || !moves::reaver::cashes(kind) {
            return;
        }
        let left = kept(self.marks(), kind);
        let spent = self.marks() - left;
        if spent > 0 {
            self.set(left, if left == 0 { 0 } else { clock_for(left) });
            self.cashed = cashed(spent, by);
            self.cashed_for = PICTURE_FOR;
        }
    }

    pub(crate) fn tick(&mut self) -> Option<(u8, i32)> {
        if self.stack != 0 {
            let (mut marks, mut clock) = (self.marks(), self.clock());
            fade(&mut marks, &mut clock);
            self.set(marks, clock);
        }
        self.cashed_for = self.cashed_for.checked_sub(1)?;
        if self.cashed_for == 0 {
            self.cashed = 0;
        }
        going_off(self.cashed, self.cashed_for).map(|n| {
            (
                cashed_by(self.cashed),
                crate::tuning::creature_worth(crate::Class::ShadowReaver, mark_adds(n)),
            )
        })
    }
}

pub(crate) fn kept(had: u8, kind: u8) -> u8 {
    if kind == moves::reaver::GALLOWS {
        (had as i32 * t::gallows_keeps() / 100) as u8
    } else {
        0
    }
}

pub(crate) fn add_mark(marks: &mut u8, clock: &mut u16) {
    *marks = marks.saturating_add(1).min(t::mark_cap());
    *clock = clock_for(*marks);
}

/// Returns true when a full tally broke all at once.
pub(crate) fn fade(marks: &mut u8, clock: &mut u16) -> bool {
    if *marks == 0 {
        *clock = 0;
        return false;
    }
    *clock = clock.saturating_sub(1);
    if *clock == 0 {
        if full_tally(*marks) {
            *marks = 0;
            return true;
        }
        *marks -= 1;
        if *marks > 0 {
            *clock = t::mark_fade();
        }
    }
    false
}
