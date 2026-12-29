//! The herd's mind: where each wader stands, steps and runs, how tall its box
//! is as its head goes down and up, and what a blow does to the herd's mood.
//!
//! Everything here is a pure function of the critter, the pack's memo and the
//! frame number. What *changes* the memo -- who was seen, who was loud, the
//! clocks -- is [`super::rules`], which runs once a frame over the whole world.
//!
//! **No state of its own beyond the pack's.** The mood and its clock, the
//! startler's place and the bolt's end are memo words ([`word`]); a body's
//! head is its [`Critter::role`] and the frames left in its span its
//! `timer`, neither of which anything else reads for a body at its ease. Its
//! two high bits are its **duty** ([`Duty`]): the job a defence has given it.

use super::{ADULT, Knob, YOUNG, knob, knob_fx};
use crate::critter::{Body, Critter, CritterField, Critters, flag, is, stat_fx};
use crate::fixed::Fx;
use crate::math::V3;
use crate::pack::{Look, Pack, PackMind, Steer};

/// The pack's memo, word by word. Thirteen words.
pub mod word {
    /// Bytes: the mood ([`super::Mood`]); [`super::bits`]; the index of the
    /// body that was struck, for the rules to read once.
    pub const MOOD: usize = 0;
    /// Two clocks: frames left in the mood, and frames the herd has been
    /// left alone at a far home.
    pub const CLOCK: usize = 1;
    /// Where the herd mustered, raw fixed point: its near rim, which it
    /// comes back to when the lake has been quiet.
    pub const ORIGIN_X: usize = 2;
    pub const ORIGIN_Z: usize = 3;
    /// Where the startler was when the herd was startled.
    pub const SHOUT_X: usize = 4;
    pub const SHOUT_Z: usize = 5;
    /// Where the bolt ends, and the herd drinks next.
    pub const END_X: usize = 6;
    pub const END_Z: usize = 7;
    /// Two bearings, sixteen bits of a turn each: the way the herd faces,
    /// and the way it ran.
    pub const YAW: usize = 8;
    /// Where a Lakestilt fell, which the herd comes back to.
    pub const FALL_X: usize = 9;
    pub const FALL_Z: usize = 10;
    /// Two clocks: frames the herd has stood round the body, and frames the
    /// lake has been quiet round it.
    pub const MOURN: usize = 11;
    /// Two clocks: frames left in the answer to a threat on a young, and
    /// frames until the herd may start another attack.
    pub const DEFENCE: usize = 12;
}

/// Bits of the memo's second byte ([`word::MOOD`]).
pub mod bits {
    /// The herd has been laid out: origin, facing, and every head's first span.
    pub const LAID: u8 = 1;
    /// The Alert is the first sign of a bolt, not only an alarm.
    pub const BOLT: u8 = 2;
    /// A wader other than the sentinel was struck, or died: the rules turn
    /// it into a startle, with the nearest fighter as the startler.
    pub const STRUCK: u8 = 4;
    /// The sentinel was struck and lives, or died: an alarm, not a bolt.
    pub const SENTINEL: u8 = 8;
    /// A Lakestilt has died and the herd has not yet stood round it: the
    /// spot is in the memo.
    pub const FALLEN: u8 = 16;
    /// The fall is new this frame: the rules read it once.
    pub const NEWFALL: u8 = 32;
    /// A young was struck, or died: the adults answer.
    pub const YOUNGHIT: u8 = 64;
    /// **At ease**: the hunter is dead or lies hurt at its den
    /// (`rules::at_ease`), and the herd has stood down: settled, not uneasy,
    /// more heads down, a sentinel that watches less. Kept, because a hunter
    /// that fell and was cleared away still has not come back.
    pub const EASED: u8 = 128;
}

/// The herd's mood: calm and drinking, uneasy, alert, bolting, mourning.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    /// Standing, wading a slow step, heads going down in turns.
    Calm,
    /// Settled back and not trusting it: heads go down in turns, fewer at a
    /// time, the sentinel's still moving.
    Uneasy,
    /// Every head up, all turned toward the startler: the first sign. After
    /// a startle that was seen or heard, the legs ripple and it bolts.
    Alert,
    /// Running away from the startler, in the shape it stood in.
    Bolting,
    /// Back at a body, standing round it with heads low, for a while.
    Mourning,
}

impl Mood {
    pub const fn byte(self) -> u8 {
        match self {
            Mood::Calm => 0,
            Mood::Uneasy => 1,
            Mood::Alert => 2,
            Mood::Bolting => 3,
            Mood::Mourning => 4,
        }
    }

    pub const fn of(b: u8) -> Mood {
        match b {
            1 => Mood::Uneasy,
            2 => Mood::Alert,
            3 => Mood::Bolting,
            4 => Mood::Mourning,
            _ => Mood::Calm,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Mood::Calm => "calm",
            Mood::Uneasy => "uneasy",
            Mood::Alert => "alert",
            Mood::Bolting => "bolting",
            Mood::Mourning => "mourning",
        }
    }
}

pub struct Mind;

// ---------------------------------------------------------------------------
// The memo, as named things
// ---------------------------------------------------------------------------

fn byte(pack: &Pack, w: usize, k: u32) -> u8 {
    (pack.memo[w] as u32 >> (8 * k)) as u8
}

pub(super) fn set_byte(pack: &mut Pack, w: usize, k: u32, v: u8) {
    let kept = pack.memo[w] as u32 & !(0xFF << (8 * k));
    pack.memo[w] = (kept | ((v as u32) << (8 * k))) as i32;
}

pub(super) fn half(pack: &Pack, w: usize, k: u32) -> u16 {
    (pack.memo[w] as u32 >> (16 * k)) as u16
}

pub(super) fn set_half(pack: &mut Pack, w: usize, k: u32, v: u16) {
    let shift = 16 * k;
    let kept = pack.memo[w] as u32 & !(0xFFFF << shift);
    pack.memo[w] = (kept | ((v as u32) << shift)) as i32;
}

pub(super) fn point(pack: &Pack, x: usize, z: usize) -> V3 {
    V3::new(
        Fx::from_raw(pack.memo[x]),
        Fx::ZERO,
        Fx::from_raw(pack.memo[z]),
    )
}

pub(super) fn set_point(pack: &mut Pack, x: usize, z: usize, p: V3) {
    pack.memo[x] = p.x.raw();
    pack.memo[z] = p.z.raw();
}

pub(super) fn has_bit(pack: &Pack, bit: u8) -> bool {
    byte(pack, word::MOOD, 1) & bit != 0
}

pub(super) fn set_bit(pack: &mut Pack, bit: u8, on: bool) {
    let b = byte(pack, word::MOOD, 1);
    set_byte(pack, word::MOOD, 1, if on { b | bit } else { b & !bit });
}

/// The herd's mood.
pub fn mood(pack: &Pack) -> Mood {
    Mood::of(byte(pack, word::MOOD, 0))
}

pub(super) fn set_mood(pack: &mut Pack, m: Mood) {
    set_byte(pack, word::MOOD, 0, m.byte());
}

/// Where whoever startled the herd stood.
pub fn startler(pack: &Pack) -> V3 {
    point(pack, word::SHOUT_X, word::SHOUT_Z)
}

// ---------------------------------------------------------------------------
// A head, as a body's role byte
// ---------------------------------------------------------------------------

/// Bit 0 of a body's role: the head is down (or dropping to it).
const DOWN: u8 = 1;
/// Bits 1..=4: frames left in a rise or a drop; zero is settled.
const LEFT: u8 = 0x1E;
/// Bits 5..=6: the body's duty.
const DUTY: u8 = 0x60;

/// **A job a defence has given a body**, read off its role: it is closing on
/// a fighter instead of standing its post, until it has thrown its move or
/// the fighter has been let go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Duty {
    None,
    /// An adult mobbing a threat to a young: closes, then jabs.
    Mob,
    /// The sentinel at a fighter who stays near the young: closes, then charges.
    Charge,
}

/// What a body is on duty for.
pub fn duty(c: &Critter) -> Duty {
    match (c.role & DUTY) >> 5 {
        1 => Duty::Mob,
        2 => Duty::Charge,
        _ => Duty::None,
    }
}

pub(super) fn set_duty(c: &mut Critter, d: Duty) {
    let v = match d {
        Duty::None => 0,
        Duty::Mob => 1,
        Duty::Charge => 2,
    };
    c.role = (c.role & !DUTY) | (v << 5);
}

/// Is this body's head down, or on its way?
pub fn head_is_down(c: &Critter) -> bool {
    c.role & DOWN != 0
}

/// Frames a rise or a drop takes, kept to what four bits hold.
pub(super) fn head_frames() -> u8 {
    knob(Knob::HeadFrames).clamp(1, 15) as u8
}

fn left(c: &Critter) -> u8 {
    (c.role & LEFT) >> 1
}

/// Put the head down or up: a rise or a drop begins.
pub(super) fn set_head(c: &mut Critter, down: bool) {
    c.role = (c.role & !(DOWN | LEFT)) | (head_frames() << 1) | down as u8;
}

/// Put the head down or up at once, settled: the first frame, and a body
/// that was never drawn doing otherwise.
pub(super) fn settle_head(c: &mut Critter, down: bool) {
    c.role = (c.role & !(DOWN | LEFT)) | down as u8;
}

/// One frame of a rise or a drop.
pub(super) fn tick_head(c: &mut Critter) {
    let l = left(c);
    if l > 0 {
        c.role = (c.role & !LEFT) | ((l - 1) << 1);
    }
}

/// **The top of the box, as the head has it this frame.** The crown stands
/// at the kind's height with the head up (the sentinel a little taller), at
/// the head-down height with it down, and a rise or a drop is a straight line
/// between them over [`Knob::HeadFrames`]. `up` is the box's own height.
pub fn head_height(c: &Critter, up: Fx) -> Fx {
    let leads = c.has(flag::LEADER) && c.kind == ADULT;
    let up = if leads {
        up.add(knob_fx(Knob::SentinelExtra))
    } else {
        up
    };
    let down = match c.kind {
        YOUNG => knob_fx(Knob::DownYoung),
        _ => knob_fx(Knob::DownAdult),
    }
    .min(up);
    let span = head_frames() as i32;
    // How much of the move is still to go: one at the start, nought settled.
    let to_go = Fx::from_int(left(c) as i32).div(Fx::from_int(span));
    let (from, to) = if head_is_down(c) {
        (up, down)
    } else {
        (down, up)
    };
    to.add(from.sub(to).mul(to_go))
}

// ---------------------------------------------------------------------------
// Where a body stands
// ---------------------------------------------------------------------------

/// A body's offset from the herd's middle, for a herd facing `yaw`: the
/// sentinel apart behind, the young in a small ring, the adults round them in
/// an arc open to the back. Pure in the slot, so a herd that bolts runs in
/// the shape it stood in.
fn offset(i: usize, c: &Critter, yaw: u16) -> V3 {
    let facing = |turns: i32| V3::from_turns(Fx::from_raw(yaw as i32 + turns));
    if c.has(flag::LEADER) && c.kind == ADULT {
        return facing(1 << 15).scale(knob_fx(Knob::SentinelBack));
    }
    let whole: i32 = 1 << 16;
    if c.kind == YOUNG {
        let j = (i % 3) as i32;
        return facing(j * (whole / 3)).scale(knob_fx(Knob::YoungRing));
    }
    // Six places over five-sixths of a turn, the back left open.
    let k = (i.wrapping_sub(1) % 6) as i32;
    let step = whole / 6;
    let first = -(whole * 5 / 12);
    facing(first + k * step).scale(knob_fx(Knob::AdultRing))
}

/// A cheap mix of a slot and a count into a small number: what the slow step
/// of each body is drawn from, so it is a function of the frame and nothing
/// kept.
fn mix(i: usize, k: u32) -> u32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x
}

/// The slow step a body is wading toward this stretch: a point within
/// `WanderRange` of its post, which changes every `WanderEvery` frames, each
/// body on its own beat.
fn wade(i: usize, frame: u32) -> V3 {
    let every = knob(Knob::WanderEvery).max(1) as u32;
    let k = (frame + (i as u32).wrapping_mul(97)) / every;
    let h = mix(i, k);
    let range = knob_fx(Knob::WanderRange);
    // Two numbers in [-1, 1], from the hash's bytes.
    let unit = |b: u32| Fx::from_raw(((b & 0xFF) as i32 - 128) << 9);
    V3::new(unit(h).mul(range), Fx::ZERO, unit(h >> 8).mul(range))
}

/// **Slowing to stop where it is going**: the speed from which the body's own
/// acceleration brings it to rest at `to`, at most `top`. The pack's drive
/// goes full speed until it is a frame away, which on a long run overshoots
/// and comes back; a herd that bolts into a shape has to stop in it.
fn arriving(sp: &crate::species::Species, c: &Critter, to: V3, top: Fx) -> Fx {
    let gap = to.sub(c.pos).flat_len();
    let brake = stat_fx(sp, c.kind, CritterField::Accel);
    top.min(gap.add(gap).mul(brake).sqrt())
}

impl PackMind for Mind {
    fn steer(&self, look: &Look, i: usize, want: Steer) -> Steer {
        let c = &look.critters[i];
        if !c.alive() || c.state != is::PROWL {
            return want;
        }
        let pack = look.pack;
        let sp = look.sp;
        let yaws = pack.memo[word::YAW] as u32;
        let (face_yaw, bolt_yaw) = (yaws as u16, (yaws >> 16) as u16);
        let kind = c.kind;
        // A body with a job closes on its fighter whatever the herd is doing.
        match duty(c) {
            Duty::Mob => return close_on(look, c, knob_fx(Knob::MobSpeed), knob_fx(Knob::MobHold)),
            Duty::Charge => {
                return close_on(
                    look,
                    c,
                    knob_fx(Knob::ChargeSpeed),
                    knob_fx(Knob::ChargeHold),
                );
            }
            Duty::None => {}
        }
        match mood(pack) {
            // Every head up and every body still, turned the way the trouble is.
            Mood::Alert => Steer {
                to: c.pos,
                speed: Fx::ZERO,
                face: Some(startler(pack)),
            },
            // Away, in the shape it stood in, at a run.
            Mood::Bolting => {
                let to = point(pack, word::END_X, word::END_Z).add(offset(i, c, bolt_yaw));
                Steer {
                    to,
                    speed: arriving(sp, c, to, stat_fx(sp, kind, CritterField::Run)),
                    face: None,
                }
            }
            // The lake birds stop before the bank rises. Do not interrupt
            // a flight from a predator or the defence of a calf.
            Mood::Calm | Mood::Uneasy if look.arena.heave.pit_rumble() > Fx::ZERO => Steer {
                to: c.pos,
                speed: Fx::ZERO,
                face: Some(
                    crate::heave::along(crate::heave::PIT_LINE, Fx::from_int(45))
                        .0
                        .sub(look.arena.origin()),
                ),
            },
            Mood::Calm | Mood::Uneasy | Mood::Mourning => {
                let post = pack
                    .home
                    .add(offset(i, c, face_yaw))
                    .add(wade(i, look.frame));
                let ahead = c.pos.add(
                    V3::from_turns(Fx::from_raw(face_yaw as i32)).scale(knob_fx(Knob::YoungRing)),
                );
                // Mourning, it looks at what it came back to.
                let ahead = if mood(pack) == Mood::Mourning {
                    point(pack, word::FALL_X, word::FALL_Z)
                } else {
                    ahead
                };
                // A head down is a body standing still in the water.
                if head_is_down(c) {
                    return Steer {
                        to: c.pos,
                        speed: Fx::ZERO,
                        face: Some(ahead),
                    };
                }
                let gap = post.sub(c.pos).flat_len();
                let top = if gap.raw() > knob_fx(Knob::ReturnFar).raw() {
                    knob_fx(Knob::ReturnSpeed)
                } else {
                    stat_fx(sp, kind, CritterField::Walk)
                };
                Steer {
                    to: post,
                    speed: arriving(sp, c, post, top),
                    face: Some(ahead),
                }
            }
        }
    }

    /// **The box's top is the head**: the crown is where the head is this
    /// frame. The one description of the body, so the hit test, the aiming
    /// ray, the overlay and the renderer all read the same head.
    fn body(&self, c: &Critter, plain: Body) -> Body {
        if !c.alive() {
            return plain;
        }
        Body {
            height: head_height(c, plain.height),
            ..plain
        }
    }

    /// A blow on a wader: the rules turn it into the herd's mood. The sentinel
    /// is apart, so a blow on it is an alarm and not a bolt.
    fn hurt(&self, pack: &mut Pack, critters: &mut Critters, i: usize, _dealt: i32) {
        note_blow(pack, critters, i);
    }

    fn died(&self, pack: &mut Pack, critters: &mut Critters, i: usize) {
        note_blow(pack, critters, i);
        // Where it fell, for the herd to come back to.
        set_point(pack, word::FALL_X, word::FALL_Z, critters[i].pos);
        set_bit(pack, bits::FALLEN, true);
        set_bit(pack, bits::NEWFALL, true);
    }
}

/// **Close on the fighter it is after**: toward the pack's reckoning of where
/// they will be, and stopping `hold` short of it; looking at them all the way.
fn close_on(look: &Look, c: &Critter, speed: Fx, hold: Fx) -> Steer {
    let at = look.lead(c.target as usize);
    let d = at.sub(c.pos);
    let gap = V3::new(d.x, Fx::ZERO, d.z).flat_len();
    if gap.raw() <= hold.raw() {
        return Steer {
            to: c.pos,
            speed: Fx::ZERO,
            face: Some(at),
        };
    }
    let dir = V3::new(d.x, Fx::ZERO, d.z).normalized();
    let to = at.sub(dir.scale(hold));
    Steer {
        to,
        // Slowing to stop there, not running past it onto the fighter.
        speed: arriving(look.sp, c, to, speed),
        face: Some(at),
    }
}

/// Where the herd is standing round a body, if it is mourning.
pub fn mourning_at(pack: &Pack) -> Option<V3> {
    (mood(pack) == Mood::Mourning).then(|| point(pack, word::FALL_X, word::FALL_Z))
}

fn note_blow(pack: &mut Pack, critters: &Critters, i: usize) {
    if critters[i].kind == YOUNG {
        set_bit(pack, bits::YOUNGHIT, true);
    }
    let sentinel = critters[i].has(flag::LEADER) && critters[i].kind == ADULT;
    set_bit(
        pack,
        if sentinel {
            bits::SENTINEL
        } else {
            bits::STRUCK
        },
        true,
    );
    set_byte(pack, word::MOOD, 2, i as u8);
}

/// Where the formation puts critter `i` of the herd, for the rules' arrival
/// test: its post round the herd's middle for the given bearing.
pub(super) fn post_of(i: usize, c: &Critter, centre: V3, yaw: u16) -> V3 {
    centre.add(offset(i, c, yaw))
}

/// **Has the herd bolted, or is it about to**: the legs rippling before the
/// run, or the run. What the hunter's stalk is called off by.
pub fn bolting(pack: &Pack) -> bool {
    match mood(pack) {
        Mood::Bolting => true,
        Mood::Alert => has_bit(pack, bits::BOLT),
        _ => false,
    }
}

/// Is the herd where it lives, the near rim, rather than off at the far water?
pub fn at_rim(pack: &Pack) -> bool {
    let origin = point(pack, word::ORIGIN_X, word::ORIGIN_Z);
    pack.home.sub(origin).flat_len().raw() <= knob_fx(Knob::BoltArrive).raw()
}

/// The sentinel's slot, if it is alive: the first adult, the pack's leader.
pub fn sentinel(critters: &Critters) -> Option<usize> {
    critters
        .iter()
        .position(|c| c.alive() && c.kind == ADULT && c.has(flag::LEADER))
}

/// **The fallen one has been moved** (dragged): where the herd comes back to
/// stand round it is where it lies now.
pub fn note_body_at(pack: &mut Pack, at: V3) {
    if has_bit(pack, bits::FALLEN) {
        set_point(pack, word::FALL_X, word::FALL_Z, at);
    }
}
