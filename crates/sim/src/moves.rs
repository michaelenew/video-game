//! Move tables.
//!
//! This is the tuning surface for combat. Frame counts here decide the entire
//! neutral game, so the derived numbers below -- on-block and on-hit advantage
//! -- matter more than the raw ones. A move that is plus on block beats a move
//! that is minus, regardless of how the damage compares.
//!
//! `cargo run -p sim --bin frametable` prints all of it.

use crate::class::Class;
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::{SLOT_COMMITTED, SLOT_MECHANIC, SLOT_POKE, SLOT_SPECIAL};

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub name: &'static str,
    /// Frames before the hitbox exists. Under about 15 this is unreactable and
    /// must be *anticipated*; above that it can be answered on sight.
    pub startup: u16,
    /// Frames the hitbox is live.
    pub active: u16,
    /// Frames after, during which you cannot act. This is the cost.
    pub recovery: u16,
    pub damage: i32,
    pub reach: Fx,
    pub radius: Fx,
    pub hitstun: u16,
    pub blockstun: u16,
    pub knockback: Fx,
    /// Goes through guard. The answer to a turtle.
    pub unblockable: bool,
    /// False means an overhead: a crouching opponent ducks it.
    pub hits_crouching: bool,
    /// Requires the class mechanic to be in a particular state -- shield in
    /// hand, shadow placed, meter deep enough. Enforced per class.
    pub needs_mechanic: bool,
    /// Frames this move suspends your fall when thrown in the air.
    ///
    /// Per move rather than universal, because the hang *is* the move's air
    /// identity: a rising strike that holds you up for a beat plays completely
    /// differently from one that drops you through it, and both are worth
    /// having. Zero means gravity never stops.
    pub air_stall: u16,
    /// Vertical speed given to whoever this hits. Positive takes them off the
    /// ground with an uppercut; **negative spikes them into it**, which is the
    /// Champion's aerial hammer and the reason this number is signed.
    pub launch: Fx,
    /// Upward speed the *attacker* gains when the move starts. A leaping move
    /// commits you to the air along with your victim.
    pub self_lift: Fx,
    /// On hit, hold the victim for this many frames at arm's length. Zero is a
    /// normal hit; anything else is a grab.
    pub grabs: u16,
    /// Which persistent effect this move leaves behind, if any.
    /// See `effects::EffectKind::from_code`.
    pub effect: u8,
    /// Which of the three lines of effect this move uses, as
    /// [`crate::aim::Kind`]'s own numbering.
    ///
    /// **Declared, not inferred.** It used to be worked out from what the move
    /// leaves behind, which answered for the two abilities that plant something
    /// and quietly called everything else a swing -- so Fissure, which the kit
    /// describes as racing along the ground to a point, came out as a bubble
    /// seven metres in front of the body. Every move states its own.
    pub aim_code: u8,
    /// Percent of walking speed you keep while the move runs.
    ///
    /// A poke slows you; a committed move slows you to a crawl. **Nothing is
    /// zero.** Zero roots you, and rooting was what commitment used to mean --
    /// but a character who ignores the stick reads as the game snatching the
    /// controls away, which was the complaint that took it off the pokes first
    /// and off the heavies after. What commitment means is that you cannot
    /// jump, dodge, guard or throw anything else until the move is finished,
    /// and none of that is this number: see `crate::state::Action::actionable`.
    ///
    /// See [`tuning::poke_mobility`] and [`tuning::committed_mobility`] for the
    /// two reference speeds, and `docs/design/controls.md` for the table they
    /// sit in. The palette can still set this to zero; the feel harness is what
    /// says it should not be.
    ///
    /// [`tuning::poke_mobility`]: crate::tuning::poke_mobility
    /// [`tuning::committed_mobility`]: crate::tuning::committed_mobility
    pub mobility: u8,
    /// How far a swing travels, in turns, and **which way**.
    ///
    /// Signed: a positive arc runs from the `+` end of its span to the `-` end,
    /// and a negative one reverses -- which is what makes a rising cut a rising
    /// cut rather than a falling one from the same two numbers. Zero is a move
    /// whose shape does not sweep.
    ///
    /// Which way the `+` end *is* depends on the plane, and it is worth being
    /// exact about because the answer is not the same for both:
    ///
    /// * [`Plane::Upright`] and [`Plane::Diagonal`]: positive **comes down**.
    ///   The head starts at the top of the arc and finishes at the bottom.
    /// * [`Plane::Flat`]: positive starts on the fighter's **left** and sweeps
    ///   across to the right, and the arithmetic in [`turned`] is written to
    ///   make that true rather than left to fall out of the axes. It has been
    ///   got wrong twice, both times because the body was being drawn in a frame
    ///   nobody had checked against the world: the clip swept one way and the
    ///   volume the other. `view/tests/kinematics.rs` found it both times and is
    ///   what keeps it honest.
    pub arc: Fx,
    /// Frames between one connection and the next for a move that keeps
    /// hitting. Zero is the normal rule: a swing lands once.
    ///
    /// It exists for exactly one move -- the Champion's Rush slash, which is
    /// meant to be run *through* a crowd -- and it is the one place where the
    /// on-hit arithmetic below stops meaning anything, because the move is
    /// still in its active frames when the next cut lands.
    pub rehit: u16,
    /// Frames this move can be wound up for while its button is held. Zero is
    /// the normal rule: a press throws the move.
    ///
    /// What the hold *buys* is the move's business. The Grasp -- the only one
    /// that channels -- buys reach with it, walking from [`channel_from`] out
    /// to [`reach`], so a player who wants the arms to close ten metres away
    /// has to stand still and hold the button while they do.
    ///
    /// [`channel_from`]: Move::channel_from
    /// [`reach`]: Move::reach
    pub channel: u16,
    /// Where a channelled move reaches on a hold of nothing at all -- the near
    /// end of the slider `reach` is the far end of. Meaningless when
    /// [`channel`](Move::channel) is zero.
    pub channel_from: Fx,
    /// Health the caster pays the moment the move starts, **as a percentage
    /// of her current health**.
    ///
    /// Zero on almost everything. It is the Blood mage's whole economy -- see
    /// `docs/design/kits/blood-mage.md` -- and it is a move field rather than a
    /// class rule because the *spread* is the design: an auto you can throw all
    /// day costs a trickle, and the committed casts cost real blood. A share of
    /// what she has rather than a flat number, so casting at full health opens
    /// a big wound (which is reach) and casting at low health opens a small
    /// one: she is never burning herself to death trying to get back in. See
    /// `state::Player::cost_of`.
    ///
    /// **It can never kill you.** Self-damage clamps at one, the same rule the
    /// Dual mage's meter burn already follows: dying to your own button is not
    /// a decision anybody made.
    pub cost: i32,
    /// Percent of the damage this move deals that comes back as health.
    ///
    /// **Not the Blood mage's any more.** It was the other half of her
    /// economy -- cost on the press, a share of the damage back wherever the
    /// hit landed -- and it is zero on every move of hers now, because a heal
    /// that pays out wherever the hit happens gives the player nothing to *go
    /// to*; her heal is [`drink`](Move::drink), a place on the floor. The
    /// column stays because the Dual mage's dark arm reads it: her dark auto
    /// and her tether drain, and this is what they return.
    pub leech: u8,
    /// Percent of an essence pool this move **drinks** when it lands over one.
    ///
    /// The Blood mage's heal, and it is a place rather than a percentage of
    /// the damage: the cost is paid on the press, the hit spills the target
    /// onto the floor, and the health comes back only when a move is put
    /// *through* the blood that is already there -- see
    /// `docs/design/blood-mage.md` §"Double duty" and `state::World::drink`.
    /// Zero on everything that is not hers, and zero on the abilities of hers
    /// that read a pool for something other than healing.
    pub drink: u8,
    /// This move's share of the shared repeat lockout, as a percentage.
    ///
    /// 100 on everything until somebody plays it and finds otherwise, which is
    /// the point of it being a column rather than a constant: the shared number
    /// is the rule and this is where a move argues with it. Zero exempts a move
    /// from the rule outright.
    ///
    /// The frames themselves are [`Move::repeat_lock`]; this is only the
    /// multiplier, because the number it multiplies is tuned in one place for
    /// the whole roster.
    pub repeat_mul: u8,
    /// The shortest gap between one activation of this ability and the next,
    /// for the ones that are used more than once per cast.
    ///
    /// Zero on everything, including the two that have a second activation:
    /// today neither of them is gated and the number is here to be found by
    /// playing rather than guessed at a desk. Meaningless on a move whose own
    /// button does not reactivate it -- see [`reactivates`].
    pub reactivate: u16,
    /// How far the move itself carries the body forward, in metres.
    ///
    /// **A step is not mobility.** [`mobility`] is how much of your own walk
    /// you keep while a move runs -- you steering, slowly. This is the move
    /// steering you: a distance it covers along the facing it locked, whether
    /// or not the stick is touched, spent over the frames that end with the
    /// last active one so that the body arrives with the weapon. The two add,
    /// which is what lets a cut thrown while strafing come out diagonally
    /// instead of snapping to the front.
    ///
    /// Zero on almost everything, and that is the point of it being a column:
    /// a move that does not step says so, and a move that does says how far.
    /// Signed, so a swing can also give ground -- nothing does yet.
    ///
    /// **It is the distance covered by the time the weapon lands**, which is the
    /// number that decides spacing. The window is [`tuning::step_lead`] frames of
    /// run-up and then the frame the hitbox appears on, shared across the whole
    /// roster, so the *shape* of a step is a rule and only its size is a per-move
    /// decision: a long distance over that fixed window is a dash and a short one
    /// is a step, which is why one number covers both.
    ///
    /// The body keeps travelling after that, because the momentum is still under
    /// it and the hindrance ramp spends it over a few frames. That is the
    /// follow-through rather than the step, and it is what stops a lunge ending
    /// like a wall.
    ///
    /// [`mobility`]: Move::mobility
    /// [`tuning::step_lead`]: crate::tuning::step_lead
    pub step: Fx,
    /// Frames both bodies hold still for when this move connects: the impact
    /// freeze, which fighting games call hitstop.
    ///
    /// **Most of what makes a blow read as heavy is this number**, and not
    /// the damage. A swing that passes through a body at full speed reads as
    /// a swing through air, whatever it took off the bar; one that *stops* for
    /// a beat on contact reads as having hit something. The length is the
    /// weight: the sword's cuts barely catch, the hammer sticks, and the
    /// hammer's finisher holds long enough that both players see it land.
    ///
    /// Both the attacker and the victim freeze, together, so it moves no
    /// frame-advantage number -- on hit and on block are what the frame table
    /// prints. Buttons pressed during it are kept and delivered on the first
    /// frame after, so a freeze never eats an input. A blocked blow freezes
    /// for [`tuning::freeze_on_block`] of this. See `state::World::advance`.
    ///
    /// [`tuning::freeze_on_block`]: crate::tuning::freeze_on_block
    pub hitstop: u16,
    /// The volume this move puts in the world. See [`Shape`].
    pub shape: Shape,
    /// Which arm it comes out of. See [`crate::aim::Hand`].
    pub hand: crate::aim::Hand,
    /// Whether the grey on the caster's bar lengthens this move's reach and
    /// scales its damage. Code, like [`shape`] and [`hand`]: it is what the
    /// scythe *is*, and a knob that could switch it on for a thrown blade
    /// would be a way to make the blade you see and the volume that hits
    /// disagree. See [`blood::scythe`].
    pub grey_scaled: bool,
}

/// What an attack's hit volume looks like.
///
/// Until the Champion was rebuilt every move in the game was a `Cylinder`: a
/// disc at arm's length, live for its whole active window, with no vertical
/// extent and nothing to distinguish a spear thrust from a hammer swing but
/// two numbers. That is still the rule for every class that has not been given
/// shapes yet, and it is stated here as a shape rather than left implicit so
/// that "this move has not been looked at" is visible in the table.
///
/// The others are **capsules**: a line from the hand to the head of the
/// weapon, with `Move::radius` as its thickness, moving over the active frames
/// the way the weapon does. A capsule is the smallest thing that can tell a
/// sweep from a thrust, and -- unlike the disc -- it has a top and a bottom, so
/// an attack thrown from the air can miss someone standing under it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// No hit volume at all. A move that is pure movement -- the pole vault --
    /// rather than one that happens to miss.
    None,
    /// The original rule: a disc of `radius` at `reach` along the facing,
    /// tested flat, with no top and no bottom.
    Cylinder,
    /// A swing. The weapon is a line from the body out to `reach`, and its head
    /// travels through `arc` turns over the active window.
    Swing(Plane),
    /// A thrust. The weapon is a line along the aim that extends to `reach`
    /// over the active window and does not travel sideways.
    Thrust,
    /// **A ball on a curved flight** (2026-10-13): the Dual mage's autos. It
    /// leaves from a little outside and behind the punching shoulder, bows
    /// out a little, and comes back in to finish dead in front of her chest
    /// at `reach` -- the sweet spot, the last active frame, a bubble of
    /// `orb, sweet spot radius` worth `orb, sweet spot damage`. Each frame
    /// before that its volume is the stretch of the flight it covered, `radius`
    /// thick. The flight is [`orb_at`].
    ///
    /// It replaced the **wing**, a section of a ring swept round her, which
    /// read as a sweep however its numbers were set: the owner asked for a
    /// thing thrown forward rather than a blade brought round.
    Orb,
    /// **A cascade of blows** (2026-10-13): the Dual mage's Flurry dash. Her
    /// autos thrown down one line, one after the next, each reaching on from
    /// where the last one struck -- a fifth of the way each, for five -- from
    /// her chest where she stood to a disk where the line ends (see
    /// [`flurry_line`]). Every `rehit` frames the next blow is out; its volume
    /// is its stretch of the line, `radius` thick. The last `flurry dash,
    /// pauses` frames of the active window are the disk standing there, struck,
    /// before she goes to it.
    Cascade,
}

impl Shape {
    /// Whether this move can connect with anybody at all.
    pub const fn strikes(self) -> bool {
        !matches!(self, Shape::None)
    }

    /// Whether the old flat rule applies -- no vertical extent, and the
    /// defender's height is not consulted.
    pub const fn flat(self) -> bool {
        matches!(self, Shape::Cylinder)
    }
}

/// Which way a swing sweeps.
///
/// All three are the same rotation about a different axis, and every axis is
/// square to the aim -- so the head of the weapon always travels through the
/// aim, and what the plane chooses is *which way round it goes*. [`Flat`] turns
/// about the vertical and [`Upright`] about the horizontal; [`Diagonal`] is the
/// continuum between them, stopped at one tilt.
///
/// [`Flat`]: Plane::Flat
/// [`Upright`]: Plane::Upright
/// [`Diagonal`]: Plane::Diagonal
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plane {
    /// Across the body, turning about the vertical. A cut that catches
    /// everything in front of you and nothing above or below it.
    Flat,
    /// Down the body, turning in the vertical plane that contains the aim. A
    /// slam, a rising cut, and everything the Champion does in the air.
    Upright,
    /// **Corner to corner**: the upright plane rolled off the vertical by
    /// [`tuning::cut_roll`], so the head starts high over one shoulder and
    /// finishes low past the other hip.
    ///
    /// ```text
    ///     Diagonal(Right)        Diagonal(Left)          Upright
    ///        \                        /                     |
    ///         \      o               /    o                  |  o
    ///          \    /|\             /    /|\                 | /|\
    ///           \                  /                         |
    /// ```
    ///
    /// The [`Hand`] is **which shoulder it starts over**, and that is the whole
    /// of its sign: one tuned tilt serves both of the sword's mirrored cuts,
    /// exactly the way one tuned span serves the Dual mage's two wings. See
    /// [`crate::aim::Hand::outward`].
    ///
    /// It is a different question from [`Move::hand`], which is the shoulder the
    /// volume *leaves from*. A two-handed sword is gripped at the sternum and
    /// still swung from over the right shoulder, so the two are a centre-line
    /// origin and a right-handed plane, and collapsing them would be a lie about
    /// one or the other.
    ///
    /// Why it exists at all: a cut that is either level or vertical has to pick
    /// between owning the width of the front and owning the height of a body,
    /// and a real sword cut owns both because it is thrown across the diagonal
    /// of the target. The flat version passes over anything crouched and the
    /// upright version misses anything that stepped aside; this one is what a
    /// swordsman actually does.
    ///
    /// [`tuning::cut_roll`]: crate::tuning::cut_roll
    /// [`Hand`]: crate::aim::Hand
    Diagonal(crate::aim::Hand),
}

impl Move {
    /// Which of the three kinds of aiming this move uses.
    ///
    /// Every move has an answer, and the answer is here rather than at each
    /// call site -- a caller that decided for itself is how the crosshair and
    /// the ability came to disagree in the first place. See [`crate::aim`],
    /// which is the only place allowed to act on it.
    pub fn aim(&self) -> crate::aim::Kind {
        crate::aim::Kind::from_code(self.aim_code)
    }

    /// Frames the attacker is still busy after the first active frame connects.
    pub const fn busy_after_contact(&self) -> i32 {
        (self.active as i32 - 1) + self.recovery as i32
    }

    /// Frame advantage on block. **Negative is punishable**, which most moves
    /// should be -- that is what makes blocking worth doing.
    pub const fn on_block(&self) -> i32 {
        self.blockstun as i32 - self.busy_after_contact()
    }

    /// Frame advantage on hit. Positive means you keep the initiative.
    ///
    /// Meaningless for a move that re-hits: the arithmetic assumes the
    /// exchange is over once it connects, and a move that connects again four
    /// frames later has not finished the exchange.
    pub const fn on_hit(&self) -> i32 {
        self.hitstun as i32 - self.busy_after_contact()
    }

    /// How far a clean hit moves somebody standing on the floor, in metres.
    /// Negative is a pull.
    ///
    /// **Knockback is a speed, and this is the distance**, which is the number
    /// anybody playing actually sees. The speed is set once and then spent by
    /// [`tuning::stun_decay`] a frame for as long as the stun lasts, so what
    /// it carries somebody is a geometric series cut off at the hitstun --
    /// worked out here the way the simulation spends it, so that the frame
    /// table and the feel tests can say "a metre" rather than "six".
    ///
    /// Not the airborne distance: a body in the air goes further, by
    /// `tuning::air_hit_knockback`, and then falls. Not a launch either.
    ///
    /// [`tuning::stun_decay`]: crate::tuning::stun_decay
    pub fn shove(&self) -> Fx {
        let decay = crate::tuning::stun_decay();
        let mut speed = self.knockback;
        let mut travelled = Fx::ZERO;
        for _ in 0..self.hitstun {
            speed = speed.mul(decay);
            travelled = travelled.add(speed.mul(crate::DT));
        }
        travelled
    }

    /// Total commitment if it whiffs entirely.
    pub const fn whiff_cost(&self) -> u16 {
        self.startup + self.active + self.recovery
    }

    /// How long after throwing this move you may not throw *it* again.
    ///
    /// The shared number from [`tuning::repeat_lockout`] scaled by this move's
    /// own [`repeat_mul`]. See that function for why this is not a cooldown.
    ///
    /// [`tuning::repeat_lockout`]: crate::tuning::repeat_lockout
    /// [`repeat_mul`]: Move::repeat_mul
    pub fn repeat_lock(&self) -> u16 {
        (crate::tuning::repeat_lockout() as u32 * self.repeat_mul as u32 / 100).min(u16::MAX as u32)
            as u16
    }

    /// Frames the lockout keeps you waiting *beyond* the move itself.
    ///
    /// The number that says whether the rule touches this move at all. A move
    /// that commits you for longer than its own lockout comes out of recovery
    /// with the lockout already expired, so this is zero and the rule is
    /// invisible on it -- which is every committed heavy in the game. What is
    /// left is the autos and the fast pokes, which is the set the rule is for.
    pub fn repeat_idle(&self) -> u16 {
        self.repeat_lock().saturating_sub(self.whiff_cost())
    }

    /// Whether this move strikes on its own, or only places something -- or
    /// nothing at all.
    ///
    /// Two ways to answer no, and they are different sentences.
    ///
    /// A radius of zero is not a tiny hitbox, it is *no* hitbox: the move is a
    /// gesture that puts something into the world and the thing it put there
    /// does all of the hitting. The Blood mage's auto and her Grasp are both
    /// that shape -- the blade and the arms carry the damage, and the caster's
    /// own body never touches anybody.
    ///
    /// [`Shape::None`] is the other: a move that puts nothing in the world
    /// either, because it is pure movement. The Champion's pole vault is the
    /// only one.
    pub const fn strikes(&self) -> bool {
        self.shape.strikes() && self.radius.raw() > 0
    }

    /// Is this move wound up while its button is held?
    pub const fn channels(&self) -> bool {
        self.channel > 0
    }

    /// How far out this move reaches after being held for `held` frames.
    ///
    /// Between this move's near knob and its own `reach`, linearly, so the two
    /// are the ends of one slider and the hold is what walks between them. A
    /// move that does not channel is always at its full reach, which is what
    /// makes this safe to ask of any move.
    ///
    /// **The hold is the whole of the answer.** It does not ask what the
    /// crosshair is pointed at: the aim picks a *direction* and this picks a
    /// *distance*, and keeping the two apart is what makes the wind-up mean one
    /// thing. A Grasp held to full range at a wall six metres away reaches ten
    /// metres, through the wall -- the wall is not a shorter Grasp.
    pub fn reach_after(&self, held: u16) -> Fx {
        if !self.channels() {
            return self.reach;
        }
        let near = self.channel_from.min(self.reach);
        let at = Fx::ratio(held.min(self.channel) as i32, self.channel as i32);
        near.add(self.reach.sub(near).mul(at))
    }

    /// Health returned for `dealt` damage, rounded down.
    pub const fn leeched(&self, dealt: i32) -> i32 {
        if self.leech == 0 || dealt <= 0 {
            return 0;
        }
        (dealt * self.leech as i32) / 100
    }

    /// How much of a pool of `volume` this move takes, rounded down.
    pub const fn drinks(&self, volume: i32) -> i32 {
        if self.drink == 0 || volume <= 0 {
            return 0;
        }
        (volume * self.drink as i32) / 100
    }

    /// Does this move's reach and damage grow with the grey on the caster's
    /// bar? The Blood mage's scythe, and nothing else -- see [`blood`].
    pub fn rides_the_grey(&self) -> bool {
        self.grey_scaled
    }
}

// ---------------------------------------------------------------------------
// The roster
// ---------------------------------------------------------------------------
//
// Names and prose only. **The numbers live in the Oven** (`crates/sim/oven.rs`,
// baked to `tuned.rs`), because they are edited in the running game and written
// back from there -- keeping a second copy here would guarantee the two drift,
// and a move table that disagrees with the game is worse than no table.
//
// `cargo run -p sim --bin frametable` prints the current values.

/// Every class's moves, in slot order: poke, committed, special, and then
/// whatever else that class has.
///
/// **The list is a different length for each class, and that is the design.**
/// Three is the shared vocabulary. The Blood mage has a fourth on `E`, because
/// her mechanic is *health* -- not a thing you press a button to change -- so
/// the key is free for an ability, and an ability needs a startup, a reach and
/// a cost like any other; and a fifth, her auto, appended when the scythe
/// arrived (see [`blood`]). The Champion has nineteen, because its three mouse
/// buttons are three weapons, each of them chains three hits deep, and each of
/// them behaves differently on foot, in the air, mid-Rush and on the way off
/// the floor: see [`champion`].
///
/// Storage is packed to these counts, so a class that does not have a slot does
/// not have knobs for one either -- see [`slots`] and [`bound`].
pub(crate) const NAMES: [&[&str]; 6] = [
    // Bulwark -- committed, not slow. Wins by denying space.
    //   Bash: fast poke, slightly minus on block so it is not a free mash.
    //   Slam: the overhead. Heavily punishable if read, heavily rewarding if not.
    //   Grapple: beats guard outright, loses badly to dodge.
    //   And on three clicks (2026-10-10): Rebound, Battering ram, Unload and
    //   Shield step -- see `bulwark`.
    &[
        "Bash",
        "Slam",
        "Grapple",
        "Rebound",
        "Battering ram",
        "Unload",
        "Shield step",
    ],
    // Champion -- three weapons on three buttons, and the row of the grid is
    // the situation your feet are in. Nineteen moves: see `champion`.
    //
    // The first nine are the **chain**, three hits deep, and every hit is a
    // free choice of weapon -- that is the class fantasy stated as a move list.
    // Reading them as three rows of three rather than as three combos is the
    // point: hit one is any of the first three, hit two is any of the second
    // three, hit three is any of the last, and nothing says the three have to
    // be the same weapon.
    &[
        "Sword",
        "Hammer",
        "Spear",
        "Backcut",
        "Uproot",
        "Skewer",
        "Upcut",
        "Earthbreaker",
        "Whirl",
        "Air sword",
        "Air hammer",
        "Air spear",
        "Rush slash",
        "Rush sweep",
        "Rush stab",
        "Rising cut",
        "Uppercut",
        "Pole drive",
        "Pole vault",
        // The full charges (exploration 0015): a link held to full, the first
        // two links' and then the third's -- the grand finishers.
        "Crescent",
        "Shockwave",
        "Repel",
        "Thousand Cuts",
        "Meteor",
        "Heaven-piercer",
        // His ability, on no button: `moves::ability`.
        "Bear",
    ],
    // Shadow Reaver -- two bodies. Options are a function of the line between
    // them, and the line always exists: the shadow is never nowhere.
    //
    // The two buttons are swapped against every other class, and the reason is
    // the sixth sentence of the grammar rather than an exception to it: **the
    // mouse means where.** Sending the shadow is the one thing in this kit the
    // crosshair aims, so it is on the mouse; Executioner is a swing off the
    // body and does not care, so it is on the key.
    //   Reave: the grounded finisher, on left click -- a short dash and a
    //     sweet spot at the blade's tip.
    //   Executioner: the committed melee, on `E`.
    //   Guillotine: twelve blades erupt from the shadow and come back to it, so it
    //     is aimed at the mechanic and the mechanic does all the hitting.
    //   Send shadow: on right click, and a real move rather than a state flip.
    //     It throws the second body out fast and, pressed again, dashes it home
    //     through anybody in the way.
    //
    // **On three clicks**, since 2026-10-10 (the second pass): left is the
    // finishers, middle the neutral blades, right the shadow, each on the
    // floor, in the air and with space; `E` is Executioner. See [`reaver`].
    &[
        "Reave",
        "Sentence",
        "Guillotine",
        "Send shadow",
        "Plunge",
        "Fan",
        "Whirl",
        "Gallows",
        "Tumble",
        "Rising whirl",
        "Shuriken",
        // Her ability, on no button: `moves::ability`.
        "Lever",
    ],
    // Elementalist -- terrain author. Ranged, and creates its own targets.
    // Seven: four on the ground, and a whole row of three off it. See
    // [`elementalist`].
    //   Bolt: the game's one *skillshot* -- an instant line from her hand to
    //   whatever the crosshair is on, so its `reach` is the max-range sphere
    //   and its `radius` is the line's thickness. Resolved where it is fired
    //   rather than by the hitbox loop, and its hitstun and knockback are zero
    //   on purpose: it takes the charge off whoever it catches and gives them
    //   their frames straight back. See `crate::bolt`.
    //   Cataclysm: the heavy, on right click. A long wind-up and then the same
    //   kind of instant line Bolt throws, resolved the same way and for the
    //   same reason -- what it does depends on what it meets first, and none
    //   of that fits a hitbox that lives for a few frames in front of her body.
    //   A structure in the way is destroyed outright rather than kicked, and
    //   breaks into thrown debris (see `crate::debris`); a fire pillar in the
    //   way is not charged, it is torn loose into a travelling fire tornado
    //   (see `crate::effects::EffectKind::FireTornado`).
    //   Air bolt, Gale, Landfall: the same three buttons with her feet off the
    //   floor. Both shots *travel*, unlike anything she throws standing up --
    //   see `crate::gust` -- and neither has a hitbox of its own, which is
    //   what `Shape::None` in [`shape`] says. Landfall does: a disc on the
    //   floor where she arrives.
    //   Cinder spray: middle click, **both rows**. A thrown ember that bursts
    //   at its range sphere or on the first thing it meets into a hanging
    //   cloud of sparks -- fire in the air for her own shots to fly through.
    //   See `crate::gust::Gale::Ember` and `crate::effects::EffectKind::Embers`.
    &[
        "Bolt",
        "Fissure",
        "Fire pillar",
        "Cataclysm",
        "Air bolt",
        "Gale",
        "Landfall",
        "Cinder spray",
        "Updraft",
        "Downdraft",
        "Quake",
        "Tremor",
        "Air ball",
        "Fire carpet",
        "Fire fountain",
        "Earth jump",
        // Her ability, on no button: `moves::ability`.
        "Vise",
    ],
    // Blood mage -- the world bleeds (2026-11-04). Whatever she cuts bleeds,
    // and where blood falls something grows: the scythe sows, the spike
    // grows a plant out of a pool, the scythe reaps it. In storage order
    // rather than button order: the rows were retuned as the new moves
    // rather than renumbered. See [`blood`] and
    // `docs/design/exploration/0038_blood_mage_the_world_bleeds.md`.
    &[
        "Cast",
        "Rend",
        "Red claw",
        "Black spike",
        "Sweep",
        "Heart",
        "Rising rend",
        "Rising spike",
        "Reaped thorns",
        "Coagulate",
        "Rising reap",
        "Plant lash",
        "Rip",
        "Impaled",
        // Her ability, on no button: `moves::ability`.
        "Thorns",
    ],
    // Dual mage -- her spellbook (2026-10-12). Left is dark, cast on *them*:
    // curses. Right is light, cast on *the ground*: sigils. Middle is
    // twilight, cast on *herself*. On foot she fights, in the air she moves,
    // leaving the floor she defends. In storage order: the eleven slots of
    // the kit before it, re-cast in place, and four spells appended (the
    // links of the litanies she had for an afternoon: the Grasp and the Halo
    // are unbound since, the Devour on `F` and the Smite on `R`). See
    // [`dual`], `docs/design/exploration/0015_dual_mage_spellbook.md` and
    // `0016_dual_mage_controls.md`.
    &[
        "Dark auto",
        "Chain",
        "Judgement",
        "Abyss",
        "Light auto",
        "Annihilation",
        "Descent",
        "Yank",
        "Veil",
        "Sanctuary",
        "Equinox",
        "Grasping shade",
        "Devour",
        "Halo",
        "Smite",
        "Storm",
        "Lance",
        "Flurry dash",
        // Her ability, on no button: `moves::ability`.
        "Twin lance",
    ],
];

/// The slots every class has: poke, committed, special. Two classes have more.
pub const SLOTS: usize = 3;

// ---------------------------------------------------------------------------
// The Champion's nineteen
// ---------------------------------------------------------------------------

/// The Champion's move list, as a **grid**: a row per situation, a column per
/// weapon, and the first three rows are one three-hit chain rather than three.
///
/// This is the whole of the class's input scheme and it is worth reading as a
/// table rather than as a list of nineteen moves:
///
/// ```text
///                     left click      middle click    right click
///   on foot, hit 1    Sword           Hammer          Spear
///   on foot, hit 2    Backcut         Uproot          Skewer
///   on foot, hit 3    Upcut           Earthbreaker    Whirl
///   in the air        Air sword       Air hammer      Air spear
///   rushing           Rush slash      Rush sweep      Rush stab
///   leaving the floor Rising cut      Uppercut        Pole drive
///   (rushing, aimed at the floor: Pole vault)
/// ```
///
/// The button is the **weapon** and never changes meaning; the row is the
/// situation. That is the entire thing a new player has to learn, and it is why
/// the Champion can carry nineteen moves on three buttons without a single
/// modifier: you never choose a move, you choose a weapon, and the situation
/// chooses the move.
///
/// **The first three rows are one chain.** Connect with any of the first row
/// and the same three buttons throw the second row; connect again and they
/// throw the third. Which weapon each hit is thrown with is a free choice every
/// time, so sword into spear into hammer is an ordinary thing to do and is the
/// class fantasy -- one haft, three heads, chosen a hit at a time. See
/// [`link_of`] and `state::champion_move`.
///
/// The last row is the **takeoff**: a weapon thrown on the same press as jump,
/// which is how this class leaves the ground with something already swinging.
///
/// The nineteenth is the Pole vault, which shares right click with the Rush
/// stab and is separated by where you are pointing: a spear planted in the
/// ground vaults, a spear levelled at someone stabs.
pub mod champion {
    /// Weapons, in button order. The column of the grid.
    pub const SWORD: u8 = 0;
    pub const HAMMER: u8 = 1;
    pub const SPEAR: u8 = 2;

    /// Rows. The situation, as a base to add a weapon to.
    ///
    /// The first three are the chain, in order, which is what lets the stage a
    /// player has reached be a number rather than a table: the move is
    /// `LINKS[stage] + weapon`.
    pub const FIRST: u8 = 0;
    pub const SECOND: u8 = 3;
    pub const THIRD: u8 = 6;
    pub const IN_THE_AIR: u8 = 9;
    pub const RUSHING: u8 = 12;
    pub const TAKEOFF: u8 = 15;

    /// The three rows of the chain, deepest last.
    pub const LINKS: [u8; 3] = [FIRST, SECOND, THIRD];
    /// How many hits deep the chain goes.
    pub const DEPTH: u8 = LINKS.len() as u8;

    pub const SWORD_GROUND: u8 = FIRST + SWORD;
    pub const HAMMER_GROUND: u8 = FIRST + HAMMER;
    pub const SPEAR_GROUND: u8 = FIRST + SPEAR;
    pub const BACKCUT: u8 = SECOND + SWORD;
    pub const UPROOT: u8 = SECOND + HAMMER;
    pub const SKEWER: u8 = SECOND + SPEAR;
    pub const UPCUT: u8 = THIRD + SWORD;
    pub const EARTHBREAKER: u8 = THIRD + HAMMER;
    pub const WHIRL: u8 = THIRD + SPEAR;
    pub const AIR_SWORD: u8 = IN_THE_AIR + SWORD;
    pub const AIR_HAMMER: u8 = IN_THE_AIR + HAMMER;
    pub const AIR_SPEAR: u8 = IN_THE_AIR + SPEAR;
    pub const RUSH_SLASH: u8 = RUSHING + SWORD;
    pub const RUSH_SWEEP: u8 = RUSHING + HAMMER;
    pub const RUSH_STAB: u8 = RUSHING + SPEAR;
    pub const RISING_CUT: u8 = TAKEOFF + SWORD;
    pub const UPPERCUT: u8 = TAKEOFF + HAMMER;
    pub const POLE_DRIVE: u8 = TAKEOFF + SPEAR;
    /// The odd one out: right click during a Rush, aimed at the floor.
    pub const POLE_VAULT: u8 = 18;

    /// **The full charges** (exploration 0015, C5): what a link held to full
    /// becomes. Two rows, weapon by weapon like every other row: the first
    /// two links' full charge, and the third's, which is the strongest -- the
    /// grand finisher. Nothing throws them but a full hold, or momentum's top
    /// tier on a tap.
    pub const FULL: u8 = 19;
    pub const GRAND: u8 = 22;
    pub const CRESCENT: u8 = FULL + SWORD;
    pub const SHOCKWAVE: u8 = FULL + HAMMER;
    pub const REPEL: u8 = FULL + SPEAR;
    pub const THOUSAND_CUTS: u8 = GRAND + SWORD;
    pub const METEOR: u8 = GRAND + HAMMER;
    pub const HEAVEN_PIERCER: u8 = GRAND + SPEAR;

    /// **The Bear**, his ability (`moves::ability`): a slow overhead with the
    /// hammer, and a bear of pale light that swings with him. Past the full
    /// charges and not one of them: no button throws it.
    pub const BEAR: u8 = GRAND + 3;

    pub const COUNT: usize = 26;

    /// Which weapon a move is thrown with. The column of the grid, except for
    /// the vault, which is planted with the spear like everything else on
    /// right click.
    pub const fn weapon(kind: u8) -> u8 {
        if kind == BEAR {
            HAMMER
        } else if kind >= FULL {
            (kind - FULL) % 3
        } else if kind == POLE_VAULT {
            SPEAR
        } else {
            kind % 3
        }
    }

    /// Is this one of the six full charges?
    pub const fn is_full(kind: u8) -> bool {
        kind >= FULL && kind < BEAR
    }

    /// Is this a grand finisher -- a third link's full charge?
    pub const fn is_grand(kind: u8) -> bool {
        kind >= GRAND && kind < BEAR
    }

    /// How many hits into the chain this move is, if it is one of the nine.
    ///
    /// `Some(0)` is an opener, `Some(2)` a finisher, `None` a move that is not
    /// part of the chain at all -- an aerial, a Rush move, a takeoff. Asked
    /// rather than inferred from the index anywhere else, because "is this
    /// thing a chain link" is the question three separate rules need answered
    /// and each of them getting it from arithmetic is how one of them ends up
    /// disagreeing.
    pub const fn link_of(kind: u8) -> Option<u8> {
        if kind < IN_THE_AIR {
            Some(kind / 3)
        } else {
            None
        }
    }

    /// The move a given weapon throws at a given depth into the chain.
    ///
    /// Clamped rather than wrapped: a fourth press is the finisher again in
    /// arithmetic and a fresh opener in play, and it is the caller -- which
    /// knows whether the chain is still alive -- that decides which. Clamping
    /// keeps a bad stage from indexing off the end of the table.
    pub const fn link(stage: u8, weapon: u8) -> u8 {
        let stage = if stage >= DEPTH { DEPTH - 1 } else { stage };
        LINKS[stage as usize] + weapon
    }

    /// Is this move thrown as the feet leave the floor?
    pub const fn is_takeoff(kind: u8) -> bool {
        kind >= TAKEOFF && kind < POLE_VAULT
    }

    /// Is this an aerial -- a weapon clicked in the air, not leaving the
    /// floor?
    pub const fn is_aerial(kind: u8) -> bool {
        kind >= IN_THE_AIR && kind < RUSHING
    }

    /// **Does this move count in the string?** (2026-10-13, from play) The
    /// nine links, and the aerials and takeoffs: ground, jump, third is
    /// three hits, counted in rhythm, wherever the feet are. Where in the
    /// string an aerial or a takeoff stands is how many hits were behind it,
    /// so only the links can be asked their place ([`link_of`]); the rest is
    /// the fighter's to remember.
    pub const fn in_string(kind: u8) -> bool {
        kind < RUSHING || is_takeoff(kind)
    }

    /// **Can this move be held to a finisher?** The links, and the aerials
    /// (2026-10-13, from play): the sword's Crescent off a jump, the hammer
    /// slammed back to the floor, the spear's Repel in the air. Not a
    /// takeoff: it is already going somewhere.
    pub const fn holdable(kind: u8) -> bool {
        link_of(kind).is_some() || is_aerial(kind)
    }

    /// **The finisher** (exploration 0015, C5) a weapon's held move becomes
    /// at a place in the string: the first two places share one, and the
    /// third's is the grand finisher.
    pub const fn finisher(weapon: u8, place: u8) -> u8 {
        if place + 1 >= DEPTH {
            GRAND + weapon
        } else {
            FULL + weapon
        }
    }

    /// The finisher a link held becomes, at its own place. `None` for
    /// anything that is not a link: an aerial's place is the fighter's.
    pub const fn full_charge(kind: u8) -> Option<u8> {
        match link_of(kind) {
            Some(place) => Some(finisher(weapon(kind), place)),
            None => None,
        }
    }
}

// ---------------------------------------------------------------------------
// The Shadow Reaver's eleven
// ---------------------------------------------------------------------------

/// The Shadow Reaver on three clicks, third pass (2026-10-12):
///
/// ```text
///                     left: finishers   middle: thrown blades  right: the shadow
///   on foot           Reave             Shuriken (and the      Send (moves it)
///                                       shadow throws one too)
///   in the air        Plunge            Fan                    Whirl
///   leaving the floor Gallows           Tumble                 Rising whirl
///
///   Q  Guillotine lotus               E  Sentence
/// ```
///
/// Gallows and the Tumble are also space and their click **in the air**, once
/// a trip off the ground. **Only the finishers cash the tally**; everything the
/// shadow's blades do -- the throws, the whirl, the copies, the lotus, the
/// burst when she collects the shadow -- puts marks on. See
/// `docs/design/exploration/0014_shadow_reaver_marks_and_throws.md`.
pub mod reaver {
    /// Left click on the floor: a short dash forward, and the blade's tip is
    /// a sweet spot. A finisher: it cashes the tally.
    pub const REAVE: u8 = 0;
    /// `E`: the Sentence (2026-12-15, 0040): a quick cut that, landing, puts a
    /// death mark on the body for a few seconds. Everything she deals it
    /// meanwhile is dealt again in part when the mark goes off. It was the
    /// Executioner, the big overhead that did not cash the marks; the slot
    /// is the same one and the overhead is retired.
    pub const SENTENCE: u8 = 1;
    pub const LOTUS: u8 = 2;
    /// Right click on the floor: the shadow to the crosshair -- from wherever
    /// it is, so pressed again it moves rather than coming home.
    pub const SEND: u8 = 3;
    /// Left click in the air: a dive along the crosshair, held inside a cone
    /// round straight down, and a ring of shadow out from where she lands. A
    /// finisher.
    pub const PLUNGE: u8 = 4;
    /// Middle click in the air: a level fan of thrown blades, and a moment's
    /// stall in the air.
    pub const FAN: u8 = 5;
    /// Right click in the air: the shadow sent to the crosshair, where it
    /// whirls, cutting. One set of blades: pressed again it moves them and
    /// starts their clock again.
    pub const WHIRL: u8 = 6;
    /// Space and left click, off the floor or once in the air: a drive up,
    /// at an angle with the crosshair level or low and straight at it when
    /// it is higher, cutting at the top (2026-10-18). A finisher.
    pub const GALLOWS: u8 = 7;
    /// Space and middle click, off the floor or once in the air: a tumbling
    /// double jump, throwing a fan of blades forward and down.
    pub const TUMBLE: u8 = 8;
    /// Space and right click: the Whirl, with a jump.
    pub const RISING_WHIRL: u8 = 9;
    /// Middle click on the floor: a blade thrown to the crosshair, and the
    /// shadow throws one to the same point from wherever it is.
    pub const SHURIKEN: u8 = 10;
    /// Her ability, on no button ([`super::ability`]): **the Lever**. Her
    /// shadow goes out flat along the ground to the body under the
    /// crosshair, she crosses by it and stands up out of it on that body with
    /// the blade in, wrenches the wound wider, and is back off it
    /// (`crate::aim::lever_to`). Not a finisher: it cashes no tally.
    pub const LEVER: u8 = 11;

    pub const COUNT: usize = 12;

    /// Which button is which.
    pub mod keys {
        use crate::input::Input;
        /// Left click: the finishers.
        pub const FINISHER: u16 = Input::LEFT;
        /// Middle click: the thrown blades.
        pub const NEUTRAL: u16 = Input::MIDDLE;
        /// Right click: the shadow.
        pub const SHADOW: u16 = Input::RIGHT;
        /// `Q`: the lotus.
        pub const LOTUS: u16 = Input::SPECIAL;
        /// `E`: the Sentence.
        pub const SENTENCE: u16 = Input::MECHANIC;
    }

    /// Is this move thrown as the feet leave the floor?
    pub const fn is_takeoff(kind: u8) -> bool {
        matches!(kind, GALLOWS | TUMBLE | RISING_WHIRL)
    }

    /// Does this move put the shadow somewhere? The three on right click.
    /// Gallows sent it up to be followed until 2026-10-18; it is a drive of
    /// her own now.
    pub const fn places_the_shadow(kind: u8) -> bool {
        matches!(kind, SEND | WHIRL | RISING_WHIRL)
    }

    /// Does this move spend the marks on what it hits? The three finishers on
    /// left click, and nothing else: the pokes build the tally and the
    /// finishers cash it (2026-10-12).
    pub const fn cashes(kind: u8) -> bool {
        matches!(kind, REAVE | PLUNGE | GALLOWS)
    }

    /// How many blades a throw is: one for the Shuriken, three for the
    /// Tumble's fan and five for the Fan's. A count rather than a knob, the
    /// lotus's reason: it is what the move is.
    pub const fn blades(kind: u8) -> usize {
        match kind {
            TUMBLE => 3,
            FAN => 5,
            _ => 1,
        }
    }

    /// The most blades any throw has: what the effect's hit mask is sized for.
    pub const MOST_BLADES: usize = 5;
}

// ---------------------------------------------------------------------------
// The Bulwark's seven
// ---------------------------------------------------------------------------

/// **The Bulwark on three clicks** (2026-10-10): the strike, the weight and
/// the guard -- left, middle, right -- on the floor, in the air, and off the
/// floor with space.
///
/// ```text
///                 left: the strike    middle: the weight   right: the guard
///   on foot       Bash                Slam                 Guard / parry
///   in the air    Rebound             Slam (waits for      Sail (the guard,
///                                     the floor)           held)
///   space+click   Battering ram       Unload               Shield step
///
///   Q  Grapple                        E  throw / recall / leap, as built
/// ```
///
/// The first three rows are the three he had, in their slots; the four after
/// them were appended. See
/// `docs/design/exploration/0012_bulwark_on_three_clicks.md`.
pub mod bulwark {
    pub const BASH: u8 = 0;
    pub const SLAM: u8 = 1;
    pub const GRAPPLE: u8 = 2;
    /// Left click in the air: a Bash that throws him back off what it meets.
    pub const REBOUND: u8 = 3;
    /// Space and left click: a low leap forward, carrying whoever it meets.
    pub const RAM: u8 = 4;
    /// Space and middle click: the weight, spent on height.
    pub const UNLOAD: u8 = 5;
    /// Space and right click: the shield planted, and a spring off its top.
    pub const SHIELD_STEP: u8 = 6;

    pub const COUNT: usize = 7;

    /// Which button is which.
    pub mod keys {
        use crate::input::Input;
        /// Left click: the strike.
        pub const STRIKE: u16 = Input::LEFT;
        /// Middle click: the weight.
        pub const WEIGHT: u16 = Input::MIDDLE;
        /// Right click: the guard.
        pub const GUARD: u16 = Input::RIGHT;
    }

    /// Is this move thrown as the feet leave the floor?
    pub const fn is_takeoff(kind: u8) -> bool {
        matches!(kind, RAM | UNLOAD | SHIELD_STEP)
    }
}

// ---------------------------------------------------------------------------
// The Dual mage's eighteen
// ---------------------------------------------------------------------------

/// The Dual mage's move list, since the second pass of 2026-10-12: **the bare
/// clicks are her autos again, and they carry her.**
///
/// ```text
///   left click    Dark auto      tapped: a ball of dark off the left arm, a curse
///                 held:          Chain lightning
///   right click   Light auto     tapped: a ball of light off the right, a purge
///                 held:          Disk ray
///                 -- each ball, on the floor or in the air, then a short hop
///                    the way she is holding, lifted more the fuller she is
///   middle click  Binary (floor) / Phase (air), tapped
///                 held:          Flurry dash
///   space+click   Veil / Equinox / Sanctuary (from the floor)
///   F             Devour         R             Smite
///   Q             Abyss          E             Judgement
///   (no button)   Grasping shade, Halo, Shadowstep, Descent
/// ```
///
/// **The clicks fill, `F` and `R` vent, majors spend** (2026-10-13): see
/// [`crate::dual::steer`].
///
/// **Dark curses bodies** and **light writes on the ground and purges**, as in
/// the spellbook of earlier that day; see [`crate::dual`] for the curse and the
/// purge. The autos are the wing-shaped blades of the kit before it, a great
/// deal bigger, and after each one she hops: Kalista's step, in the direction
/// held. See `docs/design/exploration/0016_dual_mage_controls.md`.
///
/// **Storage order is not button order.** The slots kept their places through
/// every pass; the four after the eleven are the spellbook's, and the three
/// after those the long holds.
pub mod dual {
    /// Left click, on the floor or in the air: a wing of dark off the left
    /// arm, and a hop the way she is holding. One curse.
    pub const DARK_AUTO: u8 = 0;
    /// Middle click, tapped, on the floor or in the air (2026-11-04): **the
    /// chain**. Both forces linked, flung at her from behind; she lets it go
    /// by and it flies on along the crosshair's line, binding the first body
    /// it meets. Held, she catches its tail instead: [`FLURRY_DASH`]. Was
    /// Binary's row.
    pub const CHAIN: u8 = 1;
    /// `E`: the light major. Columns of light, more the fuller her Light, and
    /// a great sigil.
    pub const JUDGEMENT: u8 = 2;
    /// `Q`: the dark major. A black sun that pins, curses, and collapses.
    pub const ABYSS: u8 = 3;
    /// Right click, on the floor or in the air: a wing of light off the right
    /// arm, and a hop. Purges.
    pub const LIGHT_AUTO: u8 = 4;
    /// Left and right click together (2026-11-04): **annihilation**. Both
    /// beings lunge at her at once; she springs clear -- up, or the way she
    /// holds -- and they meet where she was standing. Was the Shadowstep's
    /// row. See `docs/design/exploration/0037_dual_mage_the_razor_edge.md`.
    pub const ANNIHILATION: u8 = 5;
    /// No button since the autos took the air: down onto the ground as a
    /// smite, and a sigil.
    pub const DESCENT: u8 = 6;
    /// Middle click tapped again while the chain is still out on somebody
    /// (2026-11-06): **the yank**, dragging them to her. Was Phase's row.
    pub const YANK: u8 = 7;
    /// Space and left click: she rises as shadow, untouchable.
    pub const VEIL: u8 = 8;
    /// Space and right click: a sigil at her feet, a pulse, and a hop.
    pub const SANCTUARY: u8 = 9;
    /// Space and middle click: her bars levelled, and a jump as high as the
    /// lower one is full.
    pub const EQUINOX: u8 = 10;
    /// No button since the wing autos came back: hands out of the floor that
    /// root.
    pub const GRASPING_SHADE: u8 = 11;
    /// `F`: a maw that snaps shut where she points. Two curses, and some of it
    /// drained back to her.
    pub const DEVOUR: u8 = 12;
    /// No button since the wing autos came back: a ring of light all round her.
    pub const HALO: u8 = 13;
    /// `R`: a column out of the sky where she points, and a sigil.
    pub const SMITE: u8 = 14;
    /// Left click held (2026-11-04): **the storm hunts her**. For its active
    /// window black lightning strikes where she was a beat ago and leaps from
    /// there to the bodies nearest it; she keeps moving and drags it through
    /// them. Was Chain lightning, out of a cloud at the crosshair.
    pub const STORM: u8 = 15;
    /// Right click held (2026-11-04): **the lance**. One great beam of light
    /// from behind her, through where she stood, to the crosshair's point
    /// (`aim::Kind::Behind`); she lunges clear as it comes. Was the Disk ray,
    /// from a disk over her head.
    pub const LANCE: u8 = 16;
    /// Middle click held: **the chain ride**. Her blows cascading down the
    /// line, and then she runs it, untouchable, to its far end -- the chain
    /// she caught by the tail. A middle click let go before the hold is the
    /// [`CHAIN`] itself.
    pub const FLURRY_DASH: u8 = 17;
    /// Her ability, on no button ([`super::ability`]): **the Twin lance**.
    /// Gold gathers over her right shoulder and dark over her left, the two
    /// wind into one long lance, and one thrust goes through everything on
    /// the line up to the first wall. Aimed as the lance is
    /// (`aim::Kind::Behind`, `aim::twin_lance_path`). It is both forces and
    /// reads and moves neither bar.
    pub const TWIN_LANCE: u8 = 18;

    pub const COUNT: usize = 19;

    /// Which button is which force. Every test and bot presses through these.
    pub mod keys {
        use crate::input::Input;
        /// Left click: dark, on them.
        pub const DARK: u16 = Input::LEFT;
        /// Middle click: twilight, on herself.
        pub const TWILIGHT: u16 = Input::MIDDLE;
        /// Right click: light, on the ground.
        pub const LIGHT: u16 = Input::RIGHT;
        /// `Q`: Abyss, the dark major.
        pub const DARK_MAJOR: u16 = Input::SPECIAL;
        /// `E`: Judgement, the light major.
        pub const LIGHT_MAJOR: u16 = Input::MECHANIC;
        /// `F`: the Devour.
        pub const DARK_SPELL: u16 = Input::KEY_F;
        /// `R`: the Smite.
        pub const LIGHT_SPELL: u16 = Input::KEY_R;
    }

    /// Which force this move is made of: dark for the left column and `Q`,
    /// light for the right column and `E`, and `None` for twilight -- the
    /// middle column, which is both.
    pub const fn force(kind: u8) -> Option<crate::class::Force> {
        use crate::class::Force;
        match kind {
            DARK_AUTO | GRASPING_SHADE | DEVOUR | VEIL | ABYSS | STORM => Some(Force::Dark),
            LIGHT_AUTO | HALO | SMITE | DESCENT | SANCTUARY | JUDGEMENT | LANCE => {
                Some(Force::Light)
            }
            _ => None,
        }
    }

    /// Is this a twilight move -- the middle column, both forces at once?
    pub const fn twilight(kind: u8) -> bool {
        matches!(kind, CHAIN | YANK | EQUINOX | FLURRY_DASH | ANNIHILATION)
    }

    /// Is this one of the three long holds? They fill `meter, a long hold
    /// fills` of the bar they are made of (both bars, for the twilight one).
    /// See `crate::dual::steer`.
    pub const fn is_a_long_hold(kind: u8) -> bool {
        matches!(kind, STORM | LANCE | FLURRY_DASH)
    }

    /// Is this one of the two autos -- the wings on the bare clicks, thrown
    /// every second? They goad a bar by the least, and they hop.
    pub const fn is_an_auto(kind: u8) -> bool {
        matches!(kind, DARK_AUTO | LIGHT_AUTO)
    }

    /// Is this one of the two majors? They spend the whole of their bar --
    /// `tuning::meter_finisher_push` -- and grow along a steeper curve than
    /// anything else (`crate::dual::major_size`).
    pub const fn is_the_finisher(kind: u8) -> bool {
        matches!(kind, JUDGEMENT | ABYSS)
    }

    /// Is this move thrown as the feet leave the floor?
    pub const fn is_takeoff(kind: u8) -> bool {
        matches!(kind, VEIL | SANCTUARY | EQUINOX)
    }

    /// How many curse stacks a dark spell lays on a body it lands on. The
    /// Abyss lays its own, a stack every `abyss, curses every`, and is not
    /// counted here.
    ///
    /// **None, since 2026-11-04**: the curse and the purge were a habit --
    /// left, then right, then left -- rather than a decision (the owner), and
    /// went with the kit they belonged to. The Devour, the Grasp and the Veil,
    /// which have no button, keep theirs.
    pub const fn curses_laid(kind: u8) -> u8 {
        match kind {
            DEVOUR => 2,
            GRASPING_SHADE | VEIL => 1,
            _ => 0,
        }
    }

    /// Does this move bind the body it lands on -- the root the Grasp has?
    pub const fn binds(kind: u8) -> bool {
        matches!(kind, GRASPING_SHADE | CHAIN)
    }

    /// Does this spell write a sigil where it lands?
    pub const fn writes_a_sigil(kind: u8) -> bool {
        matches!(kind, SMITE | DESCENT | SANCTUARY)
    }
}

// ---------------------------------------------------------------------------
// The Blood mage's fourteen
// ---------------------------------------------------------------------------

/// The Blood mage's move list, and **which button throws each**: the Red
/// Hand, the spike and the scythe -- the world bleeds, since 2026-11-04.
///
/// ```text
///                 left: the Red Hand  middle: the spike     right: the scythe
///   tap           Rend, strung to 3   Black spike, from a   Sweep, strung to 3
///   hold          Seize               pool only             Cast (the zip on a
///                                                           second press)
///   in the air    Rend / Seize        Black spike           Sweep / Cast
///   space+click   Rising rend         Rising spike          Rising reap
///   (floor, or once a jump in the air)
///   Q  Coagulate    E  Heart    shift: on her ground, the swim; otherwise a
///   dodge
/// ```
///
/// Whatever she cuts bleeds: a fighter, a creature, the floor. The spike
/// raises only a pool, and what it raises stands as a plant that lashes; the
/// scythe through a plant reaps it. See
/// `docs/design/exploration/0038_blood_mage_the_world_bleeds.md`.
///
/// **Storage order is not button order.** The Oven's move store is packed in
/// class order, so a slot appended to this class shifts every Dual mage index
/// in `tuned.rs` and a slot *renumbered* silently rewrites every number on the
/// class. So rows are **retuned** as new moves rather than renumbered: the
/// Reap's row is the Cast, the Thorn lash's Rend, the Bramble's Seize,
/// Thornfall's the Rising rend, the Upheaval's the Rising spike, the Stake's
/// the reaped thorns, the vines' a plant's lash, the cascade's and the
/// Harvest's the Seize's two endings.
pub mod blood {
    /// Right click held past the Champion's window (`tuning::hold_from`):
    /// **the Cast**. The scythe's head flies out on its chain along the
    /// crosshair and embeds in what it meets; pressed again while it holds,
    /// the zip. Was the Reap's row.
    pub const CAST: u8 = 0;
    /// Left click, tapped -- on the floor and in the air: **Rend**. The Red
    /// Hand's claws, fast and short, strung to three. Was the Thorn lash.
    pub const REND: u8 = 1;
    /// Left click held past the Champion's window: **the Red claw**
    /// (2026-11-07). A charge: the longer it is held, the further out along
    /// the floor toward the crosshair the claw lands and the bigger it is --
    /// held too long, it lands past them -- and what it rakes is slowed. Was
    /// Seize, and the Bramble before that; the grab went to the chain.
    pub const CLAW: u8 = 2;
    /// Middle click: **the Black spike**, raised out of a pool of hers under
    /// the crosshair -- on bare ground, out of her own blood, which costs her
    /// what a pool would have paid. It launches what is over it, her too, and
    /// stands as a plant.
    pub const BLACK_SPIKE: u8 = 3;
    /// Right click, tapped: **the Sweep**. The scythe across her front; tapped
    /// again inside its recovery, a string of up to three, the second coming
    /// back the other way and the third heavier. On the floor it cuts the
    /// floor, which bleeds. Was Command's row.
    pub const SWEEP: u8 = 4;
    /// `E`: **a Heart**, planted at the crosshair's floor. It holds ground
    /// round itself and sends out a thrall every few seconds. Was the Summon.
    pub const HEART: u8 = 5;
    /// Space and left click: **the Rising rend**, a jumping claw. Was
    /// Thornfall.
    pub const RISING_REND: u8 = 6;
    /// Space and middle click: **the Rising spike**, raised out of a pool at
    /// her own feet -- or her own blood -- launching her. Was the Upheaval.
    pub const RISING_SPIKE: u8 = 7;
    /// **The thorns of a reaped plant**: no button. The scythe through a
    /// plant breaks it into a cone of thorns along the blade; this row is
    /// what each thorn's blow stuns and shoves by. Was the Stake.
    pub const THORNS: u8 = 8;
    /// `Q`: **Coagulate**. Every stain of hers in reach slides to the
    /// crosshair's spot on the floor and merges. Was the chain's row.
    pub const COAGULATE: u8 = 9;
    /// Space and right click: **the Rising reap**. The scythe cut up out of
    /// the floor as she leaves it, which bleeds under her. Was the leap's row.
    pub const RISING_REAP: u8 = 10;
    /// **A plant's lash**: no button. What one of her standing plants does on
    /// its own to an enemy near it. Was the Black vines.
    pub const LASH: u8 = 11;
    /// **The rip** (2026-11-07): no button of its own. Left click let go
    /// part-way through its hold, with the scythe's head in a fighter: it is
    /// torn out of them. Was Seize's slam, and the cascade before that.
    pub const RIP: u8 = 12;
    /// **The shrike** (2026-11-07): no button. A body reeled or knocked into
    /// one of her plants is impaled on it; this row is the blow. Was Seize's
    /// impaling, and the Harvest before that.
    pub const IMPALE: u8 = 13;

    /// Her ability, on no button ([`super::ability`]): **the Thorns**.
    /// Threads lift off the body she points at to her hand, and grow back
    /// into it as thorns. See `crate::thorns`. (`THORNS` above is a reaped
    /// plant's.)
    pub const OF_THORNS: u8 = 14;

    pub const COUNT: usize = 15;

    /// **Which button is which of her verbs**, in one place.
    pub mod keys {
        use crate::input::Input;
        /// Left click: the Red Hand -- Rend, Seize held, the Rising rend with
        /// space.
        pub const HAND: u16 = Input::LEFT;
        /// Middle click: the Black spike, the Rising spike with space.
        pub const SPIKES: u16 = Input::MIDDLE;
        /// Right click: the Sweep, the Cast held, the Rising reap with space;
        /// pressed again while the head holds, the zip.
        pub const SCYTHE: u16 = Input::RIGHT;
        /// `Q`: Coagulate.
        pub const GATHER: u16 = Input::SPECIAL;
        /// `E`: a Heart.
        pub const PLANT: u16 = Input::MECHANIC;
    }

    /// Which click throws this move -- what holds its hold open.
    pub const fn click_of(kind: u8) -> u16 {
        match kind {
            REND | CLAW | RISING_REND => keys::HAND,
            BLACK_SPIKE | RISING_SPIKE => keys::SPIKES,
            _ => keys::SCYTHE,
        }
    }

    /// **Is this one charged in tiers?** None of hers since 2026-11-04: the
    /// spike raises the one pool it is aimed at.
    pub const fn tiered(_kind: u8) -> bool {
        false
    }

    /// **Is this held as a field?** None of hers since 2026-11-04.
    pub const fn fielded(_kind: u8) -> bool {
        false
    }

    /// Which held move a tapped move becomes when its click is held past its
    /// startup or the Champion's window (`tuning::hold_from`), whichever is
    /// longer: Rend becomes Seize, the Sweep the Cast.
    pub const fn held_into(kind: u8) -> Option<u8> {
        match kind {
            REND => Some(CLAW),
            SWEEP => Some(CAST),
            // **The charge-jump** (2026-11-07): the Rising rend held is
            // itself, further and higher for the hold.
            RISING_REND => Some(RISING_REND),
            _ => None,
        }
    }

    /// Does this move's crosshair find her pools by their standing column
    /// (`aim::column_on_sight`)? The spike, which raises one.
    pub const fn seeks_pools(kind: u8) -> bool {
        matches!(kind, BLACK_SPIKE)
    }

    /// **Is this thrown by a button?** Everything but the four rows that are
    /// what her plants and her grab do: the reaped thorns, a plant's lash and
    /// Seize's two endings. Those are never begun by a press, so they are
    /// never paid for and never locked out, and their frames are only the
    /// lengths of the clips drawn for the rows before them (`view::clips`).
    pub const fn thrown(kind: u8) -> bool {
        !matches!(kind, THORNS | LASH | RIP | IMPALE)
    }

    /// Is this a spike, which raises a pool -- and on bare ground, her own
    /// blood, paid for in full (2026-11-06)?
    pub const fn raises_a_pool(kind: u8) -> bool {
        matches!(kind, BLACK_SPIKE | RISING_SPIKE)
    }

    /// Which finisher this held move becomes, held to its end. None since
    /// 2026-11-04: the finishers were cut with the moves they finished.
    pub const fn finisher_of(_kind: u8) -> Option<u8> {
        None
    }

    /// Is this one of her finishers? None since 2026-11-04.
    pub const fn finisher(_kind: u8) -> bool {
        false
    }

    /// Is this a move that is strung, up to three, by a press inside its
    /// recovery -- the Sweep, and Rend?
    pub const fn strung(kind: u8) -> bool {
        matches!(kind, SWEEP | REND)
    }

    /// Is this the scythe -- a move whose reach, width and damage grow with
    /// the grey on her bar?
    ///
    /// Declared rather than inferred from the shape, because a swing on this
    /// class has to say which it is. The weapon is drawn at one size and the
    /// growth is drawn as essence around it; `view::scythe` reads this to
    /// know which move to draw the volume for.
    pub const fn scythe(kind: u8) -> bool {
        matches!(kind, SWEEP | RISING_REAP)
    }

    /// Does this move lay her ground where it touches -- the floor it lands
    /// on, the body it cuts? Everything she throws but the movement and the
    /// planting: Coagulate drags ground rather than laying it, and a heart
    /// holds its own.
    pub const fn lays_ground(kind: u8) -> bool {
        !matches!(kind, COAGULATE | HEART)
    }
}

// ---------------------------------------------------------------------------
// The Elementalist's seven
// ---------------------------------------------------------------------------

/// The Elementalist's move list, as **two rows**: what the three buttons do
/// with her feet on the floor, and what they do off it.
///
/// ```text
///                 left click      right click     E
///   standing      Bolt            Cataclysm       Raise -- the mechanic,
///                 (shift: Fissure, Q: Fire pillar)  an instant, no frames
///   in the air    Air bolt        Gale            Landfall
/// ```
///
/// The row is the situation and the button never changes meaning, which is the
/// Champion's grid read one class further: left click is the cheap shot you
/// throw constantly, right click is the committed one, `E` is earth. That is
/// the answer `docs/design/README.md` left open under **Aerials** -- airborne
/// attacks are *variants of their grounded counterparts* rather than a
/// separate move list -- given to the second class.
///
/// **Why air.** Earth is what she is standing on, and off the floor she is not
/// standing on it: the two shots are the element she can reach in the air, and
/// the way back to earth is to go and hit it. That is Landfall, and it is the
/// only one of the three that leaves a structure behind.
///
/// Shift does not modify the air row. There is no airborne Fissure -- a crack
/// racing along the ground is a thing thrown *from* the ground -- so shift plus
/// left click in the air is the Air bolt rather than a move that does not
/// exist.
pub mod elementalist {
    /// Left click, airborne. A bolt of air with a real speed, thrown along the
    /// crosshair -- see `crate::gust`.
    pub const AIR_BOLT: u8 = 4;
    /// Right click, airborne. A disc of air that **grows as it travels**, and
    /// hits harder the bigger it has got: the same inverted spacing Flame
    /// spitter is written around, as a projectile.
    pub const GALE: u8 = 5;
    /// `E`, airborne. The plunge: a long, readable descent that ends in a
    /// stagger on the floor and a slab of rock thrown up at an angle in front
    /// of her. On the ground `E` is still the mechanic and still an instant --
    /// see `moves::on_e`, which answers for the key without knowing where her
    /// feet are, and `state::keyed_move`, which is what does know.
    pub const LANDFALL: u8 = 6;
    /// Middle click, on the floor and off it alike. A thrown ember with a
    /// speed, like the two air shots, that **bursts** where its range runs out
    /// or on the first thing it meets -- a firework rather than a shot, so it
    /// needs nothing for the crosshair to rest on. What it leaves is a cloud
    /// of embers (`crate::effects::EffectKind::Embers`): fire in the air, or a
    /// low burning patch when it pops on the floor. An Air bolt or a Gale
    /// flown through it comes out **lit**. See `docs/design/elementalist-v2.md`.
    pub const CINDER: u8 = 7;
    /// `F`, standing. A column of air on her own body: everything in it goes
    /// up, her included, each by their own gravity. Not aimed -- a column on
    /// her needs no crosshair. See `crate::effects::EffectKind::Updraft`.
    pub const UPDRAFT: u8 = 8;
    /// `F`, airborne. The same column drawn falling, under her: she and
    /// everything in it are driven down, and if she lands while it is still
    /// blowing the air breaks outward from her feet -- or, into fire, the fire
    /// goes out and a ring of it races outward. See
    /// `crate::effects::EffectKind::Downdraft`.
    pub const DOWNDRAFT: u8 = 9;
    /// The second side button, aimed at the floor. A patch shakes through a
    /// slow wind-up -- anyone *moving* through it staggers, anyone standing
    /// still is fine -- then erupts, and leaves a stone at its centre. See
    /// `crate::effects::EffectKind::Quake`.
    pub const QUAKE: u8 = 10;
    /// `R`, standing: Quake centred on her own feet. The same effect; the
    /// stone comes up **under her** and takes her with it -- the structure
    /// jump with a telegraph attached.
    pub const TREMOR: u8 = 11;
    /// Right click, standing. **The Air ball**: a ball of spinning air raised
    /// where the crosshair meets the floor, grown while the button is held,
    /// and sent flat along the floor toward where the crosshair meets it on
    /// the release. It shrinks at a steady rate as it goes, so how far it gets
    /// is a function of how big it was let go -- and everything inside it,
    /// her included, goes with it. See `crate::effects::EffectKind::AirBall`
    /// and `docs/design/exploration/0008_elementalist_on_three_clicks.md`.
    pub const AIR_BALL: u8 = 12;
    /// Middle click, airborne. **The Fire carpet**: a strip of fire laid out
    /// in front of her along her look, hanging where she put it. A shot flown
    /// down it comes out lit, and an Updraft whose column reaches it is a
    /// Thermal that throws her up *and along it*. See
    /// `crate::effects::EffectKind::FireCarpet`.
    pub const FIRE_CARPET: u8 = 13;
    /// Space and middle click, from the floor. **The Fire fountain**: a burst
    /// at her feet that hits all round her as she leaves the floor, and a wash
    /// of fire left standing where she took off. See
    /// `crate::effects::EffectKind::Fountain`.
    pub const FIRE_FOUNTAIN: u8 = 14;
    /// Space and left click, from the floor. **The earth jump**: an ordinary
    /// jump that brings a stone up with her, a little slower than she is, so a
    /// straight jump lands her on it in the air. Off a resting stone the stone
    /// shatters and the jump is bigger; off a stone in the air the stone is
    /// driven back into the ground, where it shatters. See
    /// `state::World::earth_jump`.
    pub const EARTH_JUMP: u8 = 15;
    /// Her ability, on no button ([`super::ability`]): **the Vise**. A ridge
    /// of broken stone tears along the ground to the crosshair's place on the
    /// floor, and there stone fingers rear up and close on it, holding what
    /// is inside. See `crate::vise`.
    pub const VISE: u8 = 16;

    pub const COUNT: usize = 17;

    /// **Which button is which of her verbs**, in one place.
    ///
    /// The three clicks are what she makes -- earth, fire, wind -- and `Q`
    /// and `E` are what she does to it, a weak push and a strong one. The
    /// bindings moved once already (2026-10-09, when the clicks became the
    /// class) and every test, bot and rehearsal that presses her buttons
    /// presses them through these names, so the next move is one edit here
    /// rather than a hunt through forty files for `Input::MECHANIC`.
    pub mod keys {
        use crate::input::Input;
        /// Left click: Raise on a tap, Fissure held, Landfall in the air,
        /// the earth jump with space.
        pub const EARTH: u16 = Input::LEFT;
        /// Middle click: the Fire pillar on a tap, the Strike held, the Fire
        /// carpet in the air, the Fire fountain with space.
        pub const FIRE: u16 = Input::MIDDLE;
        /// Right click: the Air ball, the Gale in the air, the Updraft with
        /// space.
        pub const WIND: u16 = Input::RIGHT;
        /// `Q`: the Bolt, and the Air bolt in the air. The weak push.
        pub const WEAK_PUSH: u16 = Input::SPECIAL;
        /// `E`: Cataclysm, on the floor and off it. The strong push.
        pub const STRONG_PUSH: u16 = Input::MECHANIC;
    }

    // **No `is_airborne` here, deliberately.** "Which move is this button" is
    // answered once, in `state::elementalist_move` and `state::keyed_move`, and
    // "does this move throw a travelling shot" is answered once, by
    // `gust::Gale::thrown_by`. A third predicate saying the same thing in a
    // third shape is not a declaration, it is a second answer waiting to
    // disagree with the first.
}

/// **What one button is**, for the words on its tile: the move a standing
/// tap of it throws (`None` for an instant with no frames, as Raise is, or a
/// guard), the name, and at most two words for what it does. Kept here, beside
/// each class's `keys`, and held to what the buttons throw by
/// `state::tests::a_tile_names_what_its_button_throws`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Click {
    pub kind: Option<u8>,
    pub name: &'static str,
    pub does: &'static str,
}

const fn thrown(class: Class, kind: u8, does: &'static str) -> Click {
    Click {
        kind: Some(kind),
        name: NAMES[class as usize][kind as usize],
        does,
    }
}

const fn instant(name: &'static str, does: &'static str) -> Click {
    Click {
        kind: None,
        name,
        does,
    }
}

/// **A class's clicks as a set**: the three, as the mouse lies under the
/// hand. What a graduate has been given (`crate::salvage::Carry::clicks`).
pub const CLICK_LEFT: u8 = 1;
pub const CLICK_MIDDLE: u8 = 2;
pub const CLICK_RIGHT: u8 = 4;
pub const ALL_CLICKS: u8 = CLICK_LEFT | CLICK_MIDDLE | CLICK_RIGHT;

/// **Which clicks a class is given first, and which second**: one line a
/// class, each gift a set (one click, or two at once). The third gift is
/// whatever is left over.
///
/// **A proposal; feel is the owner's** (asked in
/// `docs/world/first-hour/plan.md`). The first must win a small fight alone
/// and the second do what the first cannot; measured in
/// `docs/world/first-hour/one-click.md`. The Bulwark is never taken at the
/// top of the climb; his line is here so the table is every class.
///
/// **The Dual mage waits on the owner** between two lines, measured in the
/// same file:
///
/// * `C::DualMage => [L, R],` -- one hand, then the other. Her one bar stops
///   short of the burn until she has both (`crate::dual`). The default.
/// * `C::DualMage => [L | R, M],` -- both hands at once under her whole
///   rules, then the chain.
pub const fn click_order(class: Class) -> [u8; 2] {
    use Class as C;
    const L: u8 = CLICK_LEFT;
    const M: u8 = CLICK_MIDDLE;
    const R: u8 = CLICK_RIGHT;
    match class {
        C::Champion => [L, R],     // sword, then spear
        C::ShadowReaver => [L, M], // Reave, then shuriken
        C::Elementalist => [M, L], // fire pillar, then raise
        C::BloodMage => [L, M],    // Rend, then black spike
        C::DualMage => [L, R],     // dark, then light (or `[L | R, M]`)
        C::Bulwark => [L, M],      // Bash, then Slam
    }
}

/// **The first `nth` clicks of a class**, as a set: none, one, two or all.
pub const fn first_clicks(class: Class, nth: usize) -> u8 {
    let [first, second] = click_order(class);
    match nth {
        0 => 0,
        1 => first,
        2 => first | second,
        _ => ALL_CLICKS,
    }
}

/// The three clicks as the mouse lies under the hand: left, middle, right.
pub const fn clicks(class: Class) -> [Click; 3] {
    use Class as C;
    match class {
        C::Champion => [
            thrown(class, champion::SWORD, "wide cut"),
            thrown(class, champion::HAMMER, "heavy slam"),
            thrown(class, champion::SPEAR, "long thrust"),
        ],
        C::ShadowReaver => [
            thrown(class, reaver::REAVE, "dash cut"),
            thrown(class, reaver::SHURIKEN, "thrown blades"),
            thrown(class, SLOT_MECHANIC, "places shadow"),
        ],
        C::Elementalist => [
            instant("Raise", "stone pillar"),
            thrown(class, SLOT_SPECIAL, "burning ground"),
            thrown(class, elementalist::AIR_BALL, "rolling wind"),
        ],
        C::BloodMage => [
            thrown(class, blood::REND, "quick rake"),
            thrown(class, blood::BLACK_SPIKE, "raises spikes"),
            thrown(class, blood::SWEEP, "scythe sweep"),
        ],
        C::DualMage => [
            thrown(class, dual::DARK_AUTO, "on them"),
            thrown(class, dual::CHAIN, "on self"),
            thrown(class, dual::LIGHT_AUTO, "on ground"),
        ],
        C::Bulwark => [
            thrown(class, SLOT_POKE, "quick poke"),
            thrown(class, SLOT_COMMITTED, "spends weight"),
            instant("Guard", "block, parry"),
        ],
    }
}

/// The mechanic key's tile, for the one class that must be told when its key
/// is ready: the Champion's Rush.
pub const fn key_click(class: Class) -> Option<Click> {
    match class {
        Class::Champion => Some(instant("Rush", "fast dash")),
        _ => None,
    }
}

/// **The move a class's ability is**, begun by the word `Travel::ABILITY`
/// (`Destination::Ability`) and by no button. `None` for a class that has none
/// yet, and for the Bulwark for good.
pub const fn ability(class: Class) -> Option<u8> {
    match class {
        Class::Champion => Some(champion::BEAR),
        Class::ShadowReaver => Some(reaver::LEVER),
        Class::DualMage => Some(dual::TWIN_LANCE),
        Class::Elementalist => Some(elementalist::VISE),
        Class::BloodMage => Some(blood::OF_THORNS),
        _ => None,
    }
}

/// How many moves a class has.
///
/// Per class rather than a single constant because the Champion legitimately
/// grew: its three mouse buttons are three weapons, the ground chain is three
/// hits deep, and a weapon behaves differently in the air, mid-Rush and on the
/// frame the feet leave the floor -- eighteen moves plus the vault. Every other
/// class still has the original three, and the storage in the Oven is packed to
/// these counts so the five that did not grow cost nothing.
pub const fn slots(class: Class) -> usize {
    match class {
        Class::Champion => champion::COUNT,
        // Seven: the four she throws standing up -- the fourth being
        // Cataclysm on right click, otherwise dead weight on a class with no
        // shield -- and a row of three more for the same buttons with her feet
        // off the floor. See [`elementalist`] and `state::clicked_move`.
        Class::Elementalist => elementalist::COUNT,
        // Five: the three shared slots, Black spike on `E`, and the auto
        // appended last. See [`blood`].
        Class::BloodMage => blood::COUNT,
        // And Send shadow, on `E`. The Reaver's mechanic *is* a state change,
        // unlike the Blood mage's -- but throwing a second body out across the
        // arena and dashing it back through somebody is not an instant, and a
        // move with a flight, a damage number and a slow needs the same table
        // every other move is in.
        Class::ShadowReaver => reaver::COUNT,
        // Seven: his three, and the air's strike and the three takeoffs. See
        // [`bulwark`].
        Class::Bulwark => bulwark::COUNT,
        // Fifteen: the wing autos, three takeoffs, Binary and Phase, the two
        // spells on `F` and `R`, the two majors, and four with no button.
        // See [`dual`].
        Class::DualMage => dual::COUNT,
    }
}

/// Which move the `E` key throws, if the class puts one there.
///
/// `E` is the class mechanic, and for three of the six that is an instant
/// change of state -- throw the shield, Rush, raise a structure -- with no
/// frames of its own and nothing to tune. The Blood mage's mechanic is
/// *health*, which is not a thing you press a button to change, so her `E` is
/// free to be an ability instead, and an ability needs a startup, a reach and a
/// cost like any other. Two more classes arrive at the same place by their own
/// routes, below, and the Elementalist is an instant standing up and an ability
/// off the floor -- which is `state::keyed_move`'s business rather than this
/// function's.
///
/// A function rather than a fixed slot index, because "the fourth slot" stopped
/// meaning "the `E` key" the moment a class had nineteen of them: the
/// Champion's fourth is the second link of its sword chain.
pub const fn on_e(class: Class) -> Option<u8> {
    match class {
        Class::BloodMage => Some(blood::HEART),
        // The Dual mage for the same reason, arrived at from the other
        // direction: her mechanic is a *meter*, and it is steered by which
        // button attacks rather than by a key. There is nothing for `E` to
        // toggle either, so it carries the light major, Judgement.
        Class::DualMage => Some(dual::JUDGEMENT),
        // The Reaver is the odd one, and the only class where `E` carries a
        // move that is **not** the mechanic. Her mechanic is on right click,
        // because it is the half of her kit the crosshair aims; what is left
        // for the key is the swing, which does not care where it is thrown
        // from -- Executioner, back on `E` since 2026-10-10. See the note in
        // [`NAMES`].
        Class::ShadowReaver => Some(reaver::SENTENCE),
        _ => None,
    }
}

/// Total move slots across the roster. The size of the Oven's move store.
pub const TOTAL_SLOTS: usize = {
    let mut n = 0;
    let mut i = 0;
    while i < crate::class::ALL_CLASSES.len() {
        n += slots(crate::class::ALL_CLASSES[i]);
        i += 1;
    }
    n
};

/// The most slots any one class has -- the Champion's nineteen.
///
/// Counted rather than written down, for the same reason [`TOTAL_SLOTS`] is: a
/// literal is a second statement of the same fact, and the two disagree the
/// first time somebody gives a class another move. It is the width of the
/// per-move storage a *fighter* carries, which today is the repeat lockout.
pub const MAX_SLOTS: usize = {
    let mut n = 0;
    let mut i = 0;
    while i < crate::class::ALL_CLASSES.len() {
        let s = slots(crate::class::ALL_CLASSES[i]);
        if s > n {
            n = s;
        }
        i += 1;
    }
    n
};

/// How many slots a fighter keeps a **lockout** for: every class's every
/// slot, but for the Champion's six full charges (exploration 0015), which
/// are past the end and keep none. A full charge is paid for with a hold, or
/// with momentum, and a repeat lockout on top would be a second price for
/// the same thing. Kept apart from [`MAX_SLOTS`] because the two lockout
/// tables are in the snapshot, and the snapshot has a cap.
pub const LOCKED_SLOTS: usize = champion::FULL as usize;

const _: () = {
    let mut i = 0;
    while i < crate::class::ALL_CLASSES.len() {
        let class = crate::class::ALL_CLASSES[i];
        assert!(matches!(class, Class::Champion) || slots(class) <= LOCKED_SLOTS);
        i += 1;
    }
};

/// Where a class's slots begin in that store.
pub const fn base_slot(class: Class) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < crate::class::ALL_CLASSES.len() {
        if crate::class::ALL_CLASSES[i] as usize == class as usize {
            return n;
        }
        n += slots(crate::class::ALL_CLASSES[i]);
        i += 1;
    }
    n
}

/// The keys that throw a given slot's move.
///
/// Kept next to the move table so the Oven can print it beside the numbers: the
/// first question anyone asks about a knob is "which button is this", and
/// answering it in the same header removes a lookup from every tuning pass.
/// The bindings themselves are read by `crates/game` and documented in
/// `crates/manual`; this is the label, not the binding.
pub const fn binding(class: Class, slot: usize) -> &'static str {
    match class {
        // The grid in `champion`: the button is the weapon, the row is the
        // situation -- and the first three rows are one chain.
        Class::Champion => match slot {
            0 => "LMB",
            1 => "MMB",
            2 => "RMB",
            3 => "LMB, 2nd",
            4 => "MMB, 2nd",
            5 => "RMB, 2nd",
            6 => "LMB, 3rd",
            7 => "MMB, 3rd",
            8 => "RMB, 3rd",
            9 => "LMB air",
            10 => "MMB air",
            11 => "RMB air",
            12 => "LMB rush",
            13 => "MMB rush",
            14 => "RMB rush",
            15 => "Space+LMB",
            16 => "Space+MMB",
            17 => "Space+RMB",
            18 => "RMB rush, low",
            19 => "LMB held, 1st/2nd",
            20 => "MMB held, 1st/2nd",
            21 => "RMB held, 1st/2nd",
            22 => "LMB held, 3rd",
            23 => "MMB held, 3rd",
            24 => "RMB held, 3rd",
            // His ability, on no button: the word `Travel::ABILITY`.
            25 => "ability (word)",
            _ => "RMB held, 3rd",
        },
        // Finishers, neutral, the shadow: left, middle, right (2026-10-10).
        Class::ShadowReaver => match slot {
            0 => "LMB",
            1 => "E",
            2 => "Q",
            3 => "RMB",
            4 => "LMB air",
            5 => "MMB air",
            6 => "RMB air",
            7 => "Space+LMB",
            8 => "Space+MMB",
            9 => "Space+RMB",
            10 => "MMB",
            // Her ability, on no button: the word `Travel::ABILITY`.
            _ => "ability (word)",
        },
        // The bare clicks are the two autos, on the floor and in the air, and
        // the dark and light spells are on `F` and `R`. See [`dual`].
        Class::DualMage => match slot {
            0 => "LMB",
            1 => "MMB",
            2 => "E",
            3 => "Q",
            4 => "RMB",
            5 => "unbound",
            6 => "unbound",
            7 => "MMB air",
            8 => "Space+LMB",
            9 => "Space+RMB",
            10 => "Space+MMB",
            11 => "unbound",
            12 => "F",
            13 => "unbound",
            14 => "R",
            15 => "LMB long hold",
            16 => "RMB long hold",
            _ => "MMB long hold",
        },
        // **The three clicks are the class**, since 2026-10-09: left is earth,
        // middle is fire, right is wind, each a tap and a hold on the floor,
        // and the row is where her feet are. `Q` and `E` are the two pushes,
        // weak and strong. See `elementalist::keys` and
        // `docs/design/exploration/0008_elementalist_on_three_clicks.md`.
        Class::Elementalist => match slot {
            0 => "Q, floor and air",
            // Raise is left click, an instant; held past the stone's rise it
            // is Fissure. See [`Charge::Crack`].
            1 => "LMB held",
            2 => "MMB",
            3 => "E",
            // `Q` is the Bolt in the air too, since the second playtest: the
            // Air bolt has no button for now.
            4 => "unbound",
            5 => "RMB air",
            6 => "LMB air",
            // Off the clicks: the fire is the pillar's and the carpet's now,
            // and the spray kept the key the Updraft left.
            7 => "F",
            8 => "Space+RMB",
            9 => "F air",
            10 => "Side B",
            11 => "R",
            12 => "RMB",
            13 => "MMB air",
            14 => "Space+MMB",
            // Her ability, on no button: the word `Travel::ABILITY`.
            16 => "ability (word)",
            _ => "Space+LMB",
        },
        // Three clicks, three moves, and the auto on the last row: see
        // [`blood`] for why the button order and the storage order differ.
        // **My blood, your blood, the scythe**, since 2026-10-09: left,
        // middle and right, each on the floor, in the air and with space. See
        // `blood::keys`.
        // The blaster, since 2026-10-12: the three clicks held on the floor
        // in tiers, the air row quick, space a takeoff. See [`blood`].
        // The world bleeds, since 2026-11-04: the Red Hand, the spike and
        // the scythe, the same on the floor and in the air; three rows no
        // button throws -- what her plants and her grab do.
        Class::BloodMage => match slot {
            0 => "RMB held",
            1 => "LMB",
            2 => "LMB held",
            3 => "MMB",
            4 => "RMB",
            5 => "E",
            6 => "Space+LMB",
            7 => "Space+MMB",
            8 => "a reaped plant",
            9 => "Q",
            10 => "Space+RMB",
            11 => "a plant",
            12 => "LMB, head in them",
            13 => "a plant, shrike",
            _ => "ability (word)",
        },
        // Slam on the third click, since 2026-09-23: it spends the shield's
        // weight, and the button was free. See `bulwark-v2.md`.
        Class::Bulwark => match slot {
            0 => "LMB",
            1 => "MMB, floor or air",
            2 => "Q",
            3 => "LMB air",
            4 => "Space+LMB",
            5 => "Space+MMB",
            _ => "Space+RMB",
        },
    }
}

/// The volume a move puts in the world.
///
/// Code rather than a knob, and deliberately: the *span* of a swing is a
/// number somebody should be able to drag (it is `Move::arc`), but whether a
/// weapon sweeps or thrusts is what the move **is**. A slider that could turn
/// the spear into a hammer would not be a tuning knob, it would be a second,
/// worse way of writing the move list.
pub const fn shape(class: Class, kind: u8) -> Shape {
    use crate::aim::Hand;
    use champion as c;
    match class {
        // **A weapon owns a piece of space, and every one of its moves works
        // that piece.** The sword cuts corner to corner, the hammer travels up
        // or down the vertical plane the aim lies in, the spear is a line --
        // through all three links of the chain, in the air and out of a Rush.
        // That is what "each weapon has an identity" means when it is written as
        // code rather than as prose: a player who has learnt that the hammer
        // owns the ground under it has learnt something that is true of every
        // hammer move there is. `crates/sim/tests/feel.rs` pins the half of that
        // which is a design decision -- no two weapons ever put out the same
        // volume, so the shape on the screen always names the weapon.
        //
        // Three moves leave their weapon's usual plane, and each of them has the
        // same excuse: the situation took the plane away. Off the ground there is
        // no floor to cut across, so the sword rolls its arc into the vertical
        // and the spear sweeps its fan flat around the aim; and a Rush slash is
        // thrown at a line of people you are running through, which is a
        // horizontal cut by definition.
        Class::Champion => match kind {
            // **Corner to corner, and the two openers mirror each other.** The
            // sword owns the diagonal: down from the right shoulder, back down
            // from the left, and the finisher up the same line the first one
            // came down. A cut rolled off the vertical owns the width of the
            // front and the height of a body at once, which is why the sword is
            // the weapon you throw when you do not know where they will be.
            c::SWORD_GROUND => Shape::Swing(Plane::Diagonal(Hand::Right)),
            // And the second and third both hang off the other shoulder, which
            // is what makes the three of them one continuous form rather than
            // three swings: the first comes down to the left, so the second
            // starts from the left, and the third rises out of where the second
            // finished. Three strokes of a triangle, and the blade never has to
            // be carried back to a chamber.
            c::BACKCUT | c::UPCUT => Shape::Swing(Plane::Diagonal(Hand::Left)),
            // Across the front at chest height, which is what running through a
            // line of people looks like.
            c::RUSH_SLASH => Shape::Swing(Plane::Flat),
            // Up and down the vertical plane the aim lies in. The hammer owns
            // the line under it: overhead to the floor, torn back out of it,
            // and driven through it.
            c::HAMMER_GROUND | c::UPROOT | c::EARTHBREAKER | c::RUSH_SWEEP | c::BEAR => {
                Shape::Swing(Plane::Upright)
            }
            // Straight out along the aim. The spear owns the distance -- and its
            // finisher spends that length the other way round, swept flat all
            // the way round the body, which is the one thing a three-metre pole
            // can do that nothing else in the game can. It is still a line; it
            // is the circle the line draws that is new.
            c::SPEAR_GROUND | c::SKEWER | c::RUSH_STAB => Shape::Thrust,
            c::WHIRL => Shape::Swing(Plane::Flat),
            // The air: a sword cut you bring down on somebody, a hammer you
            // drop on them, and a fan the spear sweeps around wherever you are
            // pointing.
            c::AIR_SWORD | c::AIR_HAMMER => Shape::Swing(Plane::Upright),
            c::AIR_SPEAR => Shape::Swing(Plane::Flat),
            // The takeoffs are all vertical, because all three of them are the
            // weapon going the way the body is about to: the sword and the
            // hammer rise through the arc and the spear drives the other end of
            // itself into the floor.
            c::RISING_CUT | c::UPPERCUT | c::POLE_DRIVE => Shape::Swing(Plane::Upright),
            // **The full charges**, each its weapon's own plane, because a
            // full charge is still the weapon: the sword's cut that leaves a
            // crescent, the hammer's overhead driven into the floor, the
            // spear levelled. Thousand Cuts is the drawn sword run through a
            // line of them, which is a cut across, as the Rush slash is.
            c::CRESCENT => Shape::Swing(Plane::Diagonal(Hand::Right)),
            c::SHOCKWAVE | c::METEOR => Shape::Swing(Plane::Upright),
            // The spear's first finisher is the pole swung flat all the way
            // round him, to put room between him and everything near: a
            // shove, not a kill (2026-10-13, from play).
            c::REPEL => Shape::Swing(Plane::Flat),
            c::THOUSAND_CUTS => Shape::Swing(Plane::Flat),
            // The spear leaves his hands: the javelin does the hitting.
            c::HEAVEN_PIERCER => Shape::None,
            // Movement, not an attack. A vault that also hit people would be
            // strictly better than the stab it shares a button with.
            _ => Shape::None,
        },
        // Her two air shots put a thing in the world and let it do the
        // hitting, so the body itself has no volume at all -- the same shape
        // the Champion's vault is, arrived at from the other direction. The
        // Blood mage's blade says the same thing with a radius of zero; these
        // cannot, because a travelling shot needs a thickness and `radius` is
        // where it is written. See `Move::strikes` for the two sentences.
        //
        // Everything else she has is still the original disc: three of the
        // four grounded moves land on the floor where they were aimed, the
        // fourth is a beam drawn from the line it flew, and Landfall is a disc
        // on the floor at her own feet.
        // The Reaver's second pass (2026-10-10): the two that come down out
        // of the sky are vertical cuts, the two neutral spins are thin discs
        // round her own body, and the shadow's three and the Tumble put
        // nothing out of her body -- the shadow, and the blades it throws, do
        // the hitting.
        Class::ShadowReaver => match kind {
            reaver::PLUNGE | reaver::GALLOWS => Shape::Swing(Plane::Upright),
            reaver::WHIRL
            | reaver::RISING_WHIRL
            | reaver::TUMBLE
            | reaver::FAN
            | reaver::SHURIKEN
            // The Lever's two blows are its effect's (`Effect::lever_blow`).
            | reaver::LEVER => Shape::None,
            _ => Shape::Cylinder,
        },
        Class::Elementalist => match kind {
            elementalist::AIR_BOLT | elementalist::GALE | elementalist::CINDER => Shape::None,
            // The Vise does its own striking (`crate::vise`).
            elementalist::VISE => Shape::None,
            // The four of 2026-10-09 put a thing in the world -- a ball, a
            // carpet, a wash of fire, a stone -- and let it do whatever is
            // done. The fountain's burst is the wash's first frames, not a
            // volume on her body.
            elementalist::AIR_BALL
            | elementalist::FIRE_CARPET
            | elementalist::FIRE_FOUNTAIN
            | elementalist::EARTH_JUMP => Shape::None,
            // Fissure, since v2: the crack does the hitting, racing from the
            // stone she held churning to the first body it meets -- see
            // `state::World::advance`. Her own body puts out nothing. Nor
            // does it for the two Quakes, whose patch is the whole move.
            crate::state::SLOT_COMMITTED | elementalist::QUAKE | elementalist::TREMOR => {
                Shape::None
            }
            _ => Shape::Cylinder,
        },
        // Her spellbook (2026-10-12). Her spells' blows are her body's own,
        // so they are blocked, parried and drawn like anybody's: the autos
        // are wings; the Grasp, the Devour, the Smite and Judgement's middle
        // column a disc
        // where she pointed on the floor; the Halo, the Sanctuary's pulse,
        // the Veil's puff and the Descent's landing a disc round her own
        // feet (a reach of nought). The rest put something in the world -- the
        // stars, the black sun, the burst she arrives in from a Shadowstep --
        // or move her and strike nobody.
        Class::DualMage => match kind {
            // The autos are the wings again (2026-10-12, second pass): a thin
            // curved blade off one arm, a great deal bigger than it was.
            dual::DARK_AUTO | dual::LIGHT_AUTO => Shape::Orb,
            dual::GRASPING_SHADE
            | dual::DEVOUR
            | dual::SMITE
            | dual::JUDGEMENT
            | dual::HALO
            | dual::SANCTUARY
            | dual::VEIL
            | dual::DESCENT => Shape::Cylinder,
            // The lance and the chain are lines from behind her, through
            // where she stood, to the crosshair's point (`aim::Kind::Behind`),
            // whatever this says; a cylinder only so that they strike. The
            // flurry is a line of blows thrust along her look, again and again.
            dual::LANCE | dual::CHAIN => Shape::Cylinder,
            dual::FLURRY_DASH => Shape::Cascade,
            _ => Shape::None,
        },
        // The scythe. The sweep is a cut across the front, and the one swing
        // in the kit. Everything else she has puts something in the world and
        // lets it do the hitting, or lands on the floor where it was aimed.
        // The blaster (2026-10-12): the scythe's two swings, the spike's and
        // the Upheaval's disc where they were aimed, and everything else puts
        // a thing in the world -- a bolt, a cloud, a ring, a burst, a stake, a
        // chain -- and lets it do the hitting.
        // Since 2026-10-18 the scythe is three real swings again: the Sweep
        // and the Reap across her front, and the Harvest all the way round.
        // Since 2026-11-04 the scythe and the Red Hand are swings -- the
        // Sweep, the Rising reap, Rend, the Rising rend and Seize -- the
        // spike is its disc where the pool was, and the Cast is its head.
        Class::BloodMage => match kind {
            blood::BLACK_SPIKE => Shape::Cylinder,
            blood::SWEEP | blood::RISING_REAP | blood::REND | blood::RISING_REND => {
                Shape::Swing(Plane::Flat)
            }
            _ => Shape::None,
        },
        // The Shield step puts the shield in the world as a wall and nothing
        // of his body's; the rest come off the shield's face.
        Class::Bulwark => match kind {
            bulwark::SHIELD_STEP => Shape::None,
            _ => Shape::Cylinder,
        },
    }
}

/// Which arm a move comes out of.
///
/// Code rather than a knob, and for the same reason [`shape`] is: which hand
/// throws a punch is what the move **is**. A slider that moved a hitbox from one
/// arm to the other would be a way of making the animation and the hit test
/// disagree, which is the one thing they may never do.
///
/// [`crate::aim::Hand::Centre`] for all but two moves in the game, which is the
/// body's own line and is where every volume sat before the Dual mage needed to
/// tell her two arms apart.
pub const fn hand(class: Class, kind: u8) -> crate::aim::Hand {
    use crate::aim::Hand;
    match class {
        // Left is dark, right is light. The class in one line: see
        // `docs/design/dual-mage.md`. Every spell of a column leaves that
        // column's hand (2026-10-09), and twilight -- both at once -- leaves
        // the body's own line.
        Class::DualMage => match dual::force(kind) {
            Some(crate::class::Force::Dark) => Hand::Left,
            Some(crate::class::Force::Light) => Hand::Right,
            None => Hand::Centre,
        },
        // The spear's opener is the one attack in the class thrown with one
        // arm: a jab off the leading hand, with the butt of the shaft still
        // tucked at the hip. Everything else the Champion throws is on the haft
        // with both hands, so the grip is the body's own centre line -- and the
        // jab coming out of a shoulder instead is most of why it reads as a
        // poke rather than as a short version of the lunge it replaced.
        Class::Champion if kind == champion::SPEAR_GROUND => Hand::Right,
        _ => Hand::Centre,
    }
}

/// What holding a move's button buys, for the moves that charge.
///
/// **Declared, not inferred**, like [`shape`] and [`lingers`]: the move
/// table's `channel` column says *how long* a button may be held, and this
/// says *what the hold is*. Every answer but one deforms a move along one axis
/// and never selects a different one (see `docs/design/elementalist-v2.md`);
/// the Champion's [`Charge::Heft`] is the exception, and the reason is in its
/// own note.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Charge {
    /// The Elementalist's fire pillar, held: the hold comes **after** the
    /// startup and buys **concentration**. A tap is the pillar as built; a
    /// full hold is the pillar's whole burn arriving as one Strike and
    /// nothing left standing; in between, a flash and a shorter pillar. The
    /// startup is the tap window, so a tap costs nothing it did not already.
    Strike,
    /// The Elementalist's Raise, held: the stone she raised is held
    /// **churning** rather than erupting, and the hold buys **distance** --
    /// how far the crack of Fissure races from that stone along her look
    /// before the stone erupts at its end. The rise is the tap window.
    Crack,
    /// The Elementalist's Air ball: the hold is **before** the release, like
    /// the Grasp's, and buys **size** -- the ball grows where it was raised
    /// for as long as the button is down, and a bigger ball goes faster and
    /// lasts longer. The press raises it; the release sends it.
    Gather,
    /// The Blood mage's three charges (2026-10-12): the hold is **before** the
    /// move and buys a **tier** -- one on a tap, two and three at
    /// `tuning::tier_two` and `tuning::tier_three` -- each tier paid in her
    /// red as it is reached. A jump or a dodge out of the hold stores it in
    /// her vessel, to be let go later with the same click. See
    /// `docs/design/exploration/0015_blood_mage_blaster.md`.
    Tier,
    /// The Blood mage's Carpet and Summon (2026-10-13): the hold is before
    /// the move, opened by holding the click past the tap's startup, and is
    /// the move happening -- the carpet spreading, the stains rising. Held on
    /// past its end it becomes the click's finisher.
    Field,
    /// **The Champion's hold** (exploration 0015, C3), on all nine links of
    /// the chain: the hold comes **after** the startup, at the top of the
    /// wind-up, as the Strike's does, and it is a charged attack in the Smash
    /// sense -- a press regretted and kept, a threat held over a gap, a link
    /// delayed. A part charge is the move harder and further. **A full one
    /// selects a different move**: the weapon's full charge for that place in
    /// the string ([`champion::full_charge`]), and the one rule in this enum
    /// that is not a deformation. It is the class's one kind of big hit.
    Heft,
    /// The Dual mage's clicks (2026-10-13): the press opens a hold that is
    /// **neither move yet**. Held for the long hold's whole `channel`, the
    /// spell comes out on its own; let go sooner and the tap does -- the wing,
    /// or Binary or Phase for the middle click -- on the frame it is let go.
    /// Never both, and nothing of either before it is decided. See
    /// `state::step_channel`.
    TapOrHold,
}

/// Which charge a move has, if any.
pub const fn charge(class: Class, kind: u8) -> Option<Charge> {
    match class {
        Class::BloodMage if blood::tiered(kind) => Some(Charge::Tier),
        Class::BloodMage if blood::fielded(kind) => Some(Charge::Field),
        Class::Elementalist if kind == crate::state::SLOT_SPECIAL => Some(Charge::Strike),
        Class::Elementalist if kind == crate::state::SLOT_COMMITTED => Some(Charge::Crack),
        Class::Elementalist if kind == elementalist::AIR_BALL => Some(Charge::Gather),
        Class::DualMage if dual::is_a_long_hold(kind) => Some(Charge::TapOrHold),
        Class::Champion if champion::holdable(kind) => Some(Charge::Heft),
        _ => None,
    }
}

/// Does this ability stay **out in the world** after the cast, so that its
/// repeat lockout has to wait for it?
///
/// Three abilities do. Two are the Reaver's: the shadow stands where it was
/// sent until it is called back, and the lotus hangs its blades until a recall
/// drags them home. The third is the Elementalist's **fire pillar**, since
/// 2026-09-25: one of hers on the field at a time, and pressing it again while
/// one burns does nothing at all. Stacking them was a free win -- a wall of
/// fire that cost a button press each. An ability is not *used* until it is spent, so their
/// lockouts are parked at full for as long as any of it is still out there --
/// otherwise leaving the shadow parked in a corner would quietly serve the
/// lockout for the next send while it waited.
///
/// **Declared here, and what it declares is the question rather than the
/// answer.** Whether the thing is still out is a fact about the world and lives
/// in `state::Player::abilities_out`, which is the only place that knows how to
/// look -- the shadow is the class mechanic and the blades are an entry in the
/// effect table, and nothing but that function knows both. This says which
/// slots it is worth asking about, which is what lets the frame table say
/// "waits until it is home" where it would otherwise print a frame count that
/// is only true for an ability that finishes when its recovery does.
///
/// An ability that lingers but has no answer in `abilities_out` simply gets the
/// ordinary rule, which is the safe direction to be wrong in: its lockout
/// starts at the cast rather than never starting at all.
pub const fn lingers(class: Class, kind: u8) -> bool {
    match class {
        Class::ShadowReaver => matches!(
            kind,
            crate::state::SLOT_MECHANIC | crate::state::SLOT_SPECIAL
        ),
        Class::Elementalist => kind == crate::state::SLOT_SPECIAL,
        _ => false,
    }
}

/// Does this slot's own button, pressed again, **reactivate** what the first
/// press put out there -- rather than throwing a second copy of it?
///
/// **Declared, not inferred**, the same way [`shape`] and [`hand`] are, and for
/// a sharper reason than either: the repeat lockout reads this to decide
/// whether a press is a new use of the ability or the rest of the one already
/// paid for, and getting that backwards either eats the recall or makes the
/// ability free to spam. Inferring it from "does this class leave something in
/// the world" answers yes for the fire pillar and the black spike, neither of
/// which can be pressed again at all.
///
/// One move in the game says yes. **Send shadow** is one button with two
/// meanings decided by where the second body is -- out, or home -- so the press
/// that brings it back is the second half of the send rather than another send.
///
/// The **Guillotine lotus** is the near miss that shows why this is a question
/// about the *button* and not about the ability. It has a second activation --
/// recalling the shadow drags the hanging blades home, which is the combination
/// the whole kit is built around -- but that activation is on *right click*,
/// not on the lotus's own key. Pressing `Q` again would be a fresh lotus while
/// the first one is still hanging, so its answer is no.
pub const fn reactivates(class: Class, kind: u8) -> bool {
    matches!(class, Class::ShadowReaver) && kind == crate::state::SLOT_MECHANIC
}

/// What a move puts in the world that **the world places itself**, rather
/// than at its aimed point through the row's `leaves_behind` column: the
/// Reaver's Whirl and Shadow arc set the shadow cutting wherever it goes, the
/// Tumble's fan leaves her hand, and the Plunge's ring runs out from where
/// her feet arrive. Declared, so the frame table can say these hit rather
/// than calling them movement. See `state::World::reaver_comes_out`.
pub const fn puts_out(class: Class, kind: u8) -> Option<crate::effects::EffectKind> {
    use crate::effects::EffectKind as E;
    match class {
        Class::ShadowReaver => match kind {
            reaver::WHIRL | reaver::RISING_WHIRL => Some(E::ShadowWhirl),
            reaver::TUMBLE | reaver::FAN | reaver::SHURIKEN => Some(E::ShadowFan),
            reaver::PLUNGE => Some(E::ShadowRing),
            reaver::LEVER => Some(E::Lever),
            _ => None,
        },
        // The full charges' second halves: the crescent leaving the blade,
        // the ground breaking round the hammer, the cuts left hanging along
        // the line he ran, the javelin. See `state::World::champion_comes_out`.
        // The Rising spike raises the pool at her feet (2026-11-04), which no
        // row column places. See `state::World::blood_comes_out`.
        Class::BloodMage => match kind {
            blood::RISING_SPIKE => Some(E::BlackSpike),
            blood::OF_THORNS => Some(E::Thorns),
            _ => None,
        },
        Class::Champion => match kind {
            champion::CRESCENT => Some(E::Crescent),
            champion::SHOCKWAVE | champion::METEOR => Some(E::Shockwave),
            champion::THOUSAND_CUTS => Some(E::Cuts),
            champion::HEAVEN_PIERCER => Some(E::Javelin),
            champion::BEAR => Some(E::Bear),
            _ => None,
        },
        Class::Elementalist if kind == elementalist::VISE => Some(E::Vise),
        Class::DualMage => match kind {
            dual::TWIN_LANCE => Some(E::TwinLance),
            _ => None,
        },
        _ => None,
    }
}

/// Does this class use this slot at all?
///
/// Storage is **packed** to each class's own count, so this is now simply
/// "is the slot in range" -- there is no hole in the table to step over, and a
/// class that does not have a slot does not have knobs for one either. It
/// stays as a named predicate because the callers are asking a question about
/// the design rather than about an array bound: a move with all its numbers set
/// to zero is plus on block and kills in no hits, and would fail every property
/// in `feel.rs` for reasons that have nothing to do with the game.
pub fn bound(class: Class, slot: usize) -> bool {
    slot < slots(class)
}

/// Build a move from the live tuning store.
///
/// By value rather than by reference: the numbers can change between frames, so
/// there is no `'static` to borrow from any more. A `Move` is small and copied
/// a handful of times a frame.
pub fn get(class: Class, kind: u8) -> Move {
    use crate::oven::{self, MoveField as F};
    let slot = (kind as usize).min(slots(class) - 1);
    let raw = |f: F| oven::move_field(class, slot, f);
    Move {
        name: NAMES[class as usize][slot],
        startup: raw(F::Startup) as u16,
        active: raw(F::Active) as u16,
        recovery: raw(F::Recovery) as u16,
        damage: raw(F::Damage),
        reach: Fx::from_raw(raw(F::Reach)),
        radius: Fx::from_raw(raw(F::Radius)),
        hitstun: raw(F::Hitstun) as u16,
        blockstun: raw(F::Blockstun) as u16,
        knockback: Fx::from_raw(raw(F::Knockback)),
        unblockable: raw(F::Unblockable) != 0,
        hits_crouching: raw(F::HitsCrouching) != 0,
        needs_mechanic: raw(F::NeedsMechanic) != 0,
        mobility: raw(F::Mobility) as u8,
        air_stall: raw(F::AirStall) as u16,
        launch: Fx::from_raw(raw(F::Launch)),
        self_lift: Fx::from_raw(raw(F::SelfLift)),
        grabs: raw(F::Grabs) as u16,
        effect: raw(F::Effect) as u8,
        cost: raw(F::Cost),
        leech: raw(F::Leech) as u8,
        drink: raw(F::Drink).clamp(0, 100) as u8,
        aim_code: raw(F::Aim) as u8,
        arc: Fx::from_raw(raw(F::Arc)),
        rehit: raw(F::Rehit) as u16,
        channel: raw(F::Channel) as u16,
        channel_from: Fx::from_raw(raw(F::ChannelFrom)),
        repeat_mul: raw(F::RepeatMul).clamp(0, 255) as u8,
        reactivate: raw(F::Reactivate).max(0) as u16,
        step: Fx::from_raw(raw(F::Step)),
        hitstop: raw(F::Hitstop).clamp(0, 60) as u16,
        shape: shape(class, slot as u8),
        hand: hand(class, slot as u8),
        grey_scaled: class == Class::BloodMage && blood::scythe(slot as u8),
    }
}

/// Every move a class actually has, live.
///
/// A `Vec` rather than an array because the count is not the same for
/// everybody: three for most of the roster, five for the Blood mage, nineteen
/// for the Champion. The callers are the frame table and the feel tests, neither of
/// which runs inside a frame, so the allocation buys readability for nothing.
pub fn table(class: Class) -> Vec<Move> {
    (0..slots(class)).map(|i| get(class, i as u8)).collect()
}

/// Frame data for a move, for debug overlays and documents.
pub fn frames(class: Class, kind: u8) -> (u16, u16, u16) {
    let m = get(class, kind);
    (m.startup, m.active, m.recovery)
}

// ---------------------------------------------------------------------------
// Where the weapon is this frame
// ---------------------------------------------------------------------------

/// The point a weapon is swung from, given where the fighter stands.
///
/// A swing in the vertical plane starts from the chest, because that is where
/// an overhead begins and where a rising cut is aimed from. A cut **across** the
/// body starts lower -- see `tuning::sweep_height`. A one-armed move starts a
/// shoulder's width to that side of both, which is `crate::aim::hand_origin`'s
/// business rather than this function's: where along the *body* a weapon hinges
/// is a question about the weapon, and which *side* it hinges on is a question
/// about the fighter.
pub fn swing_hub(pos: V3, facing: V3, plane: Plane, hand: crate::aim::Hand) -> V3 {
    let chest = crate::aim::hand_origin(pos, facing, hand);
    match plane {
        // Both hang off the hands where they are. A diagonal cut is an upright
        // one rolled over; the grip has not moved.
        Plane::Upright | Plane::Diagonal(_) => chest,
        Plane::Flat => V3::new(
            chest.x,
            pos.y
                .add(chest.y.sub(pos.y).mul(crate::tuning::sweep_height())),
            chest.z,
        ),
    }
}

/// The line a swing is measured from, before its own arc is applied.
pub fn swing_base(facing: V3, aim_dir: V3, plane: Plane, grounded: bool) -> V3 {
    match plane {
        // Across the body: level with the shoulders, along the facing,
        // whatever the camera is doing -- a cut does not go where you look, it
        // goes where your shoulders are. Dipped, because it is a low cut.
        Plane::Flat if grounded => turned(facing, crate::tuning::sweep_dip().neg(), Plane::Upright),
        // In the air the fan is thrown *around* the aim, so the climb comes
        // with it and a spear swept at the floor stays at the floor.
        Plane::Flat => aim_dir,
        // Down the body, in the plane the aim already lies in -- and across the
        // diagonal of it, which is the same plane rolled.
        Plane::Upright | Plane::Diagonal(_) => aim_dir,
    }
}

/// **Where the Dual mage's auto is, `t` of the way along its flight**
/// (2026-10-13, from the owner: a ball, not a sweep).
///
/// ```text
///                                          * <- the sweet spot: `reach` out,
///                                         /     dead in front of her chest
///                                       /
///                                    .'
///                                 .'        it bows out a little on its way
///                              .'           (`orb, bows out`), then comes
///                            (              back in to her centre line
///                             '.
///       o -- shoulder           ' .
///       |      * <- it starts `orb, starts out` outside that shoulder and
///     the mage     `orb, starts behind` behind her
/// ```
///
/// Forward is `dir`, and the whole flight is `drop` below her chest: see
/// [`orb_line`]. Out is
/// flat, toward the punching arm (`aim::across`). Forward runs straight from
/// behind her to `reach`; out is `(1 - t)(L + A t)`, which starts at `L` (the
/// shoulder's own offset and the start's), returns to nought exactly at the
/// end, and peaks `orb, bows out` further out than `L`, about a third of the
/// way along -- `A` is solved for that. The hit test and the drawing both read
/// this one function, so the trail on the screen is the path that hit.
pub fn orb_at(pos: V3, facing: V3, (dir, drop): (V3, Fx), m: &Move, t: Fx) -> V3 {
    use crate::tuning as tu;
    let t = t.clamp(Fx::ZERO, Fx::ONE);
    let start = tu::hand_offset().add(tu::orb_out());
    let bow = tu::orb_bows_out();
    // max over t of (1 - t)(L + A t) is (A + L)^2 / 4A; setting that to
    // L + B gives A = L + 2B + 2 sqrt(B (L + B)).
    let root = bow.mul(start.add(bow)).sqrt();
    let a = start.add(bow).add(bow).add(root).add(root);
    let out = Fx::ONE.sub(t).mul(start.add(a.mul(t)));
    let back = tu::orb_back();
    let ahead = back.neg().add(m.reach.add(back).mul(t));
    crate::aim::origin(pos)
        .add(V3::new(Fx::ZERO, drop, Fx::ZERO))
        .add(dir.scale(ahead))
        .add(crate::aim::across(facing, m.hand).scale(out))
}

/// Which way the auto's ball flies and how far below her chest: the line
/// [`orb_at`] is laid along. Standing, it is level -- or tilted up by a look
/// above the horizon -- and the whole flight comes down by the swing's stoop
/// (`aim::stoop`, a drop in metres, nought among fighters), so a knee-high
/// body under the crosshair is met at its own height all the way out rather
/// than by a line that only reaches the floor at full reach. In the air it is
/// the look exactly. The wing it replaced lay the same way.
pub fn orb_line(facing: V3, aim_dir: V3, grounded: bool, stoop: Fx) -> (V3, Fx) {
    if !grounded {
        return (aim_dir, Fx::ZERO);
    }
    if aim_dir.y.raw() > 0 {
        (aim_dir, Fx::ZERO)
    } else {
        (facing, stoop.min(Fx::ZERO))
    }
}

/// **The Flurry dash's line**: from her chest where she stood when it was
/// thrown (`start`, her feet then -- the grounded aim's own start, locked
/// with it, so nothing else has to remember it) to the middle of the disk -- half a body
/// over the point on the ground the crosshair picked (`end`, a grounded aim,
/// so a wall or the range brings it down to the floor there). The blows
/// cascade along it and she dashes to the disk at its end.
///
/// **A skillshot since 2026-11-06** (the owner: "it forces me to the ground
/// when I want to use it to go upwards or laterally in the air"): the path is
/// already from her chest to the point the crosshair is on -- a body's middle
/// over the floor, or a point in the air -- so the line is the path itself.
pub fn flurry_line(start: V3, end: V3) -> (V3, V3) {
    (start, end)
}

/// How many blows a Flurry dash throws, and which one is out `left` frames
/// before the end of its active window: `None` once they are all out and the
/// disk stands. Each takes `rehit` frames; the window is the blows and then
/// `flurry dash, pauses`.
pub fn flurry_blow(m: &Move, left: u16) -> (u16, Option<u16>) {
    let every = m.rehit.max(1);
    let blows = (m.active.saturating_sub(crate::tuning::flurry_pause()) / every).max(1);
    let elapsed = m.active.saturating_sub(left);
    let blow = elapsed / every;
    (blows, (blow < blows).then_some(blow))
}

/// How far along its flight the auto's ball is on this frame of its active
/// window, and how far it was the frame before: `(from, to)`, so the frame's
/// volume is the stretch it covered and a ball that crosses metres a frame
/// cannot step over a body. `left` is the active frames remaining, counting
/// down; on the last, `left == 0`, the ball has arrived and the volume is the
/// sweet spot instead -- see `state::hitbox`.
///
/// The flight before the sweet spot stops two steps short of the end, so the
/// end itself -- full reach, dead ahead -- is met by the sweet spot and by
/// nothing else: a body standing exactly a reach away was being struck by the
/// ball's last stretch a frame before the sweet spot arrived. The sweet spot's
/// own bubble covers the stretch between.
pub fn orb_progress(m: &Move, left: u16) -> (Fx, Fx) {
    let n = m.active.max(1) as i32 + 2;
    let elapsed = m.active.saturating_sub(left) as i32;
    (
        Fx::ratio(elapsed.min(n), n),
        Fx::ratio((elapsed + 1).min(n), n),
    )
}

/// Turn a direction by `by` turns, in one of the two planes a weapon swings
/// in.
///
/// Exact integer trigonometry either way: `Flat` is a rotation of the
/// horizontal components about the vertical axis with the climb left alone,
/// and `Upright` rotates the climb against the horizontal length in the plane
/// the direction already lies in. Neither needs an inverse trig function, which
/// is the only reason this is cheap enough to do inside the hit test.
pub fn turned(base: V3, by: Fx, plane: Plane) -> V3 {
    let (c, s) = (crate::fixed::cos_turns(by), crate::fixed::sin_turns(by));
    match plane {
        // **A positive angle turns toward the body's left**, which is the
        // negative rotation about the world's vertical: the body's left is `up`
        // crossed with the facing. The sign was the other way round until
        // 2026-09-16, when the frame the body is drawn in was corrected -- a
        // flat swing had been sweeping the way opposite to the clip that drew
        // it, and `the_champion_swings_the_weapon_the_player_can_see` is what
        // found it, again. See `view::hand_joint` and `Move::arc`.
        Plane::Flat => V3::new(
            base.x.mul(c).add(base.z.mul(s)),
            base.y,
            base.z.mul(c).sub(base.x.mul(s)),
        ),
        Plane::Upright => {
            let flat = V3::new(base.x, Fx::ZERO, base.z);
            let run = flat.flat_len();
            let along = flat.normalized();
            // A rotation in the (run, climb) plane, with the sign chosen so
            // that a positive angle lifts the head of the weapon. Swings are
            // written with a positive `arc` meaning "comes down", and the
            // sweep below starts at `+arc/2`, which is therefore up.
            let run2 = run.mul(c).sub(base.y.mul(s));
            let climb = base.y.mul(c).add(run.mul(s));
            V3::new(along.x.mul(run2), climb, along.z.mul(run2))
        }
        // The same rotation as `Upright`, about an axis rolled off the
        // horizontal -- so the head travels corner to corner instead of
        // straight down. Written as "which way is up for this swing" rather
        // than as an axis, because that is the one line of it worth reading:
        // the aim is the middle of the arc either way, and all the plane
        // decides is where the far end of it starts.
        Plane::Diagonal(hand) => {
            let aim = base.normalized();
            let (side, up) = crate::math::frame_about(aim);
            // `frame_about`'s sideways axis is the strafe-right one, which is
            // what `aim::across` hands out for the **right** hand, so the roll
            // takes the sign of the hand directly and a `Diagonal(Right)` cut
            // starts over the right shoulder. One tuned tilt, two mirrored
            // cuts. (It said "left" here until 2026-09-16, and was arithmetically
            // right while being about the mirrored body -- see
            // `view/src/skeleton.rs`.)
            let roll = crate::tuning::cut_roll().mul(Fx::from_int(hand.outward()));
            let high = up
                .scale(crate::fixed::cos_turns(roll))
                .add(side.scale(crate::fixed::sin_turns(roll)));
            aim.scale(c).add(high.scale(s))
        }
    }
}
