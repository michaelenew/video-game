//! The list of animations the game knows how to play.
//!
//! This file is a **contract, not content**. It names every clip, says how long
//! it is, which family it belongs to and what it is supposed to communicate;
//! the poses that fill it live in `crates/anim/src/clips/`. Keeping the two
//! apart is what lets the animation for a dozen unrelated moves be worked on at
//! the same time without anybody colliding: the names are fixed here first, and
//! the bake refuses to run if any of them is missing.
//!
//! It is also the answer to "what is missing". A clip with no recipe is a
//! compile-time error rather than a character who silently T-poses in a corner
//! of a match nobody was watching.
//!
//! ## Lengths
//!
//! Attack clips take their length from the **move table**, not from a number
//! typed here, so retuning a move's startup in the Oven and re-baking moves the
//! animation with it. Everything else is a fixed count chosen for the motion.

use sim::Class;

/// Which broad thing an animation is for. Families group the hub's clip list
/// and decide which file a clip is authored in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Locomotion,
    Turns,
    Air,
    Dodge,
    Defence,
    Reactions,
    Moves,
}

impl Family {
    pub const fn name(self) -> &'static str {
        match self {
            Family::Locomotion => "locomotion",
            Family::Turns => "turns and crouch",
            Family::Air => "air",
            Family::Dodge => "dodge",
            Family::Defence => "defence",
            Family::Reactions => "reactions",
            Family::Moves => "moves",
        }
    }
}

macro_rules! clips {
    ($($variant:ident, $name:literal, $family:ident, $file:literal, $len:expr, $loops:literal, $what:literal;)*) => {
        /// Every animation in the game, by name.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Clip { $($variant,)* }

        pub const ALL: &[Clip] = &[$(Clip::$variant,)*];
        pub const CLIP_COUNT: usize = ALL.len();

        impl Clip {
            /// Snake case, and the same string the recipe uses. The bake pairs
            /// them up by this.
            pub const fn name(self) -> &'static str {
                match self { $(Clip::$variant => $name,)* }
            }

            pub const fn family(self) -> Family {
                match self { $(Clip::$variant => Family::$family,)* }
            }

            /// Which file in `crates/anim/src/clips/` holds the recipe. The hub
            /// writes edits back to it.
            pub const fn file(self) -> &'static str {
                match self { $(Clip::$variant => $file,)* }
            }

            pub const fn looping(self) -> bool {
                match self { $(Clip::$variant => $loops,)* }
            }

            /// What this clip has to communicate, in one line. Read by whoever
            /// authors it, and shown in the hub beside the timeline -- an
            /// animation that does not say what it is for gets tuned into
            /// something pretty that reads wrong.
            pub const fn what(self) -> &'static str {
                match self { $(Clip::$variant => $what,)* }
            }

            fn length_spec(self) -> Length {
                match self { $(Clip::$variant => $len,)* }
            }
        }
    };
}

/// Where a clip's frame count comes from.
#[derive(Clone, Copy, Debug)]
pub enum Length {
    Fixed(u16),
    /// Startup plus active plus recovery of one class's move, live from the
    /// Oven. An attack animation that disagrees with its own frame data is
    /// worse than no animation: it teaches the opponent the wrong timing.
    Move(Class, u8),
    Dodge,
    AirDodge,
    /// The Reaver's shadow, in flight. The throw is a simulation clock, so a
    /// clip of any other length would either be cut off or hold its last frame
    /// while the body kept travelling.
    ShadowFlight,
    /// The climb up from a ledge: a simulation clock, `tuning::ledge_climb`,
    /// and the body is carried along the climb's path frame by frame, so the
    /// clip has to be exactly as long.
    LedgeClimb,
}

clips! {
    // -- Locomotion ---------------------------------------------------------
    Idle,            "idle",            Locomotion, "locomotion", Length::Fixed(120), true,
        "Standing, alive, not doing anything. Breathing and a slow weight shift -- the pose a player stares at most.";
    WalkForward,     "walk_forward",    Locomotion, "locomotion", Length::Fixed(34), true,
        "A measured advance. Contact, weight over the foot, push off; arms counter-swing.";
    WalkBack,        "walk_back",       Locomotion, "locomotion", Length::Fixed(38), true,
        "Giving ground without turning. Weight stays back, steps are shorter, and the guard side leads.";
    WalkLeft,        "walk_left",       Locomotion, "locomotion", Length::Fixed(34), true,
        "Sidestep left, facing forward. Feet cross under, never over -- crossing over reads as losing balance.";
    WalkRight,       "walk_right",      Locomotion, "locomotion", Length::Fixed(34), true,
        "Sidestep right, facing forward.";
    RunForward,      "run_forward",     Locomotion, "locomotion", Length::Fixed(22), true,
        "Committed sprint. Longer stride, deeper lean, a flight phase where neither foot is down.";
    RunBack,         "run_back",        Locomotion, "locomotion", Length::Fixed(26), true,
        "Backpedal at speed. Reads as retreating, not as a walk played backwards.";
    RunLeft,         "run_left",        Locomotion, "locomotion", Length::Fixed(24), true,
        "Hard sidestep left, shoulders squared to the front.";
    RunRight,        "run_right",       Locomotion, "locomotion", Length::Fixed(24), true,
        "Hard sidestep right.";

    // -- Turning and crouching ---------------------------------------------
    TurnLeftSlow,    "turn_left_slow",  Turns, "turns", Length::Fixed(24), false,
        "Pivoting left while the mouse turns gently. Lean into the turn, feet shuffle under the hips.";
    TurnRightSlow,   "turn_right_slow", Turns, "turns", Length::Fixed(24), false,
        "The same to the right.";
    TurnLeftFast,    "turn_left_fast",  Turns, "turns", Length::Fixed(14), false,
        "A whipped turn: the head leads, the shoulders follow, the feet cross and plant.";
    TurnRightFast,   "turn_right_fast", Turns, "turns", Length::Fixed(14), false,
        "The same to the right.";
    CrouchIn,        "crouch_in",       Turns, "turns", Length::Fixed(8), false,
        "Dropping into a crouch. Has to read instantly -- the attacker needs to know their overhead will whiff.";
    CrouchIdle,      "crouch_idle",     Turns, "turns", Length::Fixed(96), true,
        "Held low. Compact, coiled, unmistakably shorter than standing.";
    CrouchWalk,      "crouch_walk",     Turns, "turns", Length::Fixed(44), true,
        "Shuffling while crouched. Slow and deliberate; the head must not bob back up.";

    // -- Air ---------------------------------------------------------------
    JumpTakeoff,     "jump_takeoff",    Air, "air", Length::Fixed(6), false,
        "The coil and push. Six frames to sell the whole jump, so the crouch is deep and the extension snaps.";
    JumpRise,        "jump_rise",       Air, "air", Length::Fixed(18), true,
        "Going up. Legs trail, arms up, body long. Held for as long as the rise lasts.";
    JumpApex,        "jump_apex",       Air, "air", Length::Fixed(14), false,
        "The turn at the top. The one place in a jump where a player can read how much height they got.";
    JumpFall,        "jump_fall",       Air, "air", Length::Fixed(20), true,
        "Descending, legs gathering under for the landing.";
    LandSoft,        "land_soft",       Air, "air", Length::Fixed(12), false,
        "Absorbing a short drop. Knees give a little and recover.";
    LandHeavy,       "land_heavy",      Air, "air", Length::Fixed(20), false,
        "Absorbing a real fall. Deep, with a hand down and a slow recovery.";

    // -- On a ledge (2026-10-16, `sim::state::hang_on`) -----------------------
    LedgeHang,       "ledge_hang",      Air, "ledge", Length::Fixed(90), true,
        "Hanging by both hands from an edge, facing the wall. Still, heavy, the legs dangling -- held, not resting.";
    LedgeShuffle,    "ledge_shuffle",   Air, "ledge", Length::Fixed(16), true,
        "Hand over hand along the edge, moving to her right; played backwards to go left. The hands meet and part; the planted one stays on the edge.";
    LedgeClimb,      "ledge_climb",     Air, "ledge", Length::LedgeClimb, false,
        "The slow way up: a pull-up, a press to straight arms with a knee brought up on to the top, a crouch on the lip, and standing. As long as the climb is.";

    // -- On a wall (2026-10-20, `sim::state::Player::sliding`) ----------------
    WallSlide,       "wall_slide",      Air, "wall", Length::Fixed(12), true,
        "Sliding down a wall on her left, side-on with her back turned to it: the near hand and foot pressed flat on the face and dragging, the far leg braced under her. The hand and foot stick and slip -- a judder, so it reads as friction and not as falling. Mirrored for a wall on her right.";
    WallKick,        "wall_kick",       Air, "wall", Length::Fixed(14), false,
        "Kicking off a wall on her left: coiled against it, both legs driving out from the face, then gathered and turned away into the flight. Indexed by how far off the face she has got, not by time.";

    // -- Dodging -----------------------------------------------------------
    // Every class's grounded dodge is a **dive roll** (2026-10-21): the clip is
    // what the body does inside the roll, and `view::dodge` turns the whole
    // body over on top of it. These four are the Champion's, and the five sets
    // after them are the other classes' own.
    DodgeForward,    "dodge_forward",   Dodge, "dodge", Length::Dodge, false,
        "A roll forward: a hop, chin and knees to the chest, one turn along the floor, up in a low crouch. Tucked while invulnerable, opening the frame it ends.";
    DodgeBack,       "dodge_back",      Dodge, "dodge", Length::Dodge, false,
        "A backward roll: sat back, tucked, over the shoulders and up facing the same way.";
    DodgeLeft,       "dodge_left",      Dodge, "dodge", Length::Dodge, false,
        "To the left: turned to face the travel, the forward roll over the left shoulder, turned back as it rises.";
    DodgeRight,      "dodge_right",     Dodge, "dodge", Length::Dodge, false,
        "To the right: the same over the right shoulder.";
    BulwarkDodgeForward, "bulwark_dodge_forward", Dodge, "dodge", Length::Dodge, false,
        "The shared roll, heavier: later over and up, the shield arm across the ball, up behind the shield.";
    BulwarkDodgeBack, "bulwark_dodge_back", Dodge, "dodge", Length::Dodge, false,
        "The Bulwark's roll, backward.";
    BulwarkDodgeLeft, "bulwark_dodge_left", Dodge, "dodge", Length::Dodge, false,
        "The Bulwark's roll to the left: turned to the travel, rolled forward, turned back.";
    BulwarkDodgeRight, "bulwark_dodge_right", Dodge, "dodge", Length::Dodge, false,
        "The Bulwark's roll to the right.";
    ReaverDodgeForward, "reaver_dodge_forward", Dodge, "dodge", Length::Dodge, false,
        "The shared roll, quickest: blades swept back off the hop, up light with them out low.";
    ReaverDodgeBack, "reaver_dodge_back", Dodge, "dodge", Length::Dodge, false,
        "The Reaver's roll, backward.";
    ReaverDodgeLeft, "reaver_dodge_left", Dodge, "dodge", Length::Dodge, false,
        "The Reaver's roll to the left: turned to the travel, rolled forward, turned back.";
    ReaverDodgeRight, "reaver_dodge_right", Dodge, "dodge", Length::Dodge, false,
        "The Reaver's roll to the right.";
    ElementalistDodgeForward, "elementalist_dodge_forward", Dodge, "dodge", Length::Dodge, false,
        "The shared roll, sliding on out of it low with a hand dragged along the floor.";
    ElementalistDodgeBack, "elementalist_dodge_back", Dodge, "dodge", Length::Dodge, false,
        "The Elementalist's roll, backward.";
    ElementalistDodgeLeft, "elementalist_dodge_left", Dodge, "dodge", Length::Dodge, false,
        "The Elementalist's roll to the left: turned to the travel, rolled forward, turned back.";
    ElementalistDodgeRight, "elementalist_dodge_right", Dodge, "dodge", Length::Dodge, false,
        "The Elementalist's roll to the right.";
    BloodDodgeForward, "blood_dodge_forward", Dodge, "dodge", Length::Dodge, false,
        "The shared roll, last over: unfurling low with the scythe arm thrown out wide.";
    BloodDodgeBack, "blood_dodge_back", Dodge, "dodge", Length::Dodge, false,
        "The Blood mage's roll, backward.";
    BloodDodgeLeft, "blood_dodge_left", Dodge, "dodge", Length::Dodge, false,
        "The Blood mage's roll to the left: turned to the travel, rolled forward, turned back.";
    BloodDodgeRight, "blood_dodge_right", Dodge, "dodge", Length::Dodge, false,
        "The Blood mage's roll to the right.";
    DualDodgeForward, "dual_dodge_forward", Dodge, "dodge", Length::Dodge, false,
        "The shared roll, slowest and lightest: up with her arms opening wide.";
    DualDodgeBack, "dual_dodge_back", Dodge, "dodge", Length::Dodge, false,
        "The Dual mage's roll, backward.";
    DualDodgeLeft, "dual_dodge_left", Dodge, "dodge", Length::Dodge, false,
        "The Dual mage's roll to the left: turned to the travel, rolled forward, turned back.";
    DualDodgeRight, "dual_dodge_right", Dodge, "dodge", Length::Dodge, false,
        "The Dual mage's roll to the right.";
    AirDodge,        "air_dodge",       Dodge, "dodge", Length::AirDodge, false,
        "A sideways commitment in mid-air, once per jump. Should read as a decision, not as flight.";

    // -- Defence -----------------------------------------------------------
    GuardIn,         "guard_in",        Defence, "defence", Length::Fixed(8), false,
        "Coming up to guard. Deliberate and quick: the parry window is the first four frames.";
    GuardIdle,       "guard_idle",      Defence, "defence", Length::Fixed(96), true,
        "Held guard. Side-on, weight even, small live adjustments -- not a statue.";
    GuardOut,        "guard_out",       Defence, "defence", Length::Fixed(8), false,
        "Dropping guard back to neutral.";
    Parry,           "parry",           Defence, "defence", Length::Fixed(14), false,
        "The guard that caught it. A sharp deflecting turn -- the defender earned this and should see it.";
    BlockStun,       "block_stun",      Defence, "defence", Length::Fixed(14), false,
        "Absorbing a blocked hit. Shoved back on the heels, guard intact.";

    // -- Getting hit -------------------------------------------------------
    HitLight,        "hit_light",       Reactions, "reactions", Length::Fixed(16), false,
        "A quick hit. Head snaps, torso folds a little, recovers fast.";
    HitHeavy,        "hit_heavy",       Reactions, "reactions", Length::Fixed(26), false,
        "A committed hit landing. Nothing about this should look controlled.";
    Stagger,         "stagger",         Reactions, "reactions", Length::Fixed(34), false,
        "Off balance and open. The punish window, and it should look like one.";
    Launched,        "launched",        Reactions, "reactions", Length::Fixed(24), true,
        "Airborne against your will, after an uppercut. Limbs trailing, no control.";
    Grabbed,         "grabbed",         Reactions, "reactions", Length::Fixed(30), true,
        "Held at arm's length by someone else. Continuous and struggling, never relaxing.";
    Defeat,          "defeat",          Reactions, "reactions", Length::Fixed(52), false,
        "Out of health. Collapse, and stay down.";

    // -- The Bulwark: Bash, Slam, Grapple ----------------------------------
    BulwarkPoke,     "bulwark_poke",      Moves, "bulwark", Length::Move(Class::Bulwark, 0), false,
        "Bash: a short shield punch. Fast, minus on block, thrown constantly -- it must not root the silhouette.";
    BulwarkCommitted,"bulwark_committed", Moves, "bulwark", Length::Move(Class::Bulwark, 1), false,
        "Slam: the overhead. Heavy, telegraphed on purpose, and the telegraph has to be legible from frame two.";
    BulwarkSpecial,  "bulwark_special",   Moves, "bulwark", Length::Move(Class::Bulwark, 2), false,
        "Grapple: beats guard outright, loses to dodge. A committed forward reach that ends holding someone.";
    BulwarkRebound, "bulwark_rebound", Moves, "bulwark", Length::Move(Class::Bulwark, 3), false,
        "Rebound: the Bash in the air, and the body thrown back off whatever the shield's face meets.";
    BulwarkRam, "bulwark_ram", Moves, "bulwark", Length::Move(Class::Bulwark, 4), false,
        "Battering ram: a low leap forward, shield first, carrying whoever it meets.";
    BulwarkUnload, "bulwark_unload", Moves, "bulwark", Length::Move(Class::Bulwark, 5), false,
        "Unload: the stored weight driven out of the shield in one heave, from the air.";
    BulwarkShieldStep, "bulwark_shield_step", Moves, "bulwark", Length::Move(Class::Bulwark, 6), false,
        "Shield step: the shield planted in the floor as a wall, and the body pushing off it.";

    // -- The Champion: three weapons on three buttons -----------------------
    //
    // Nineteen clips, laid out the way the move list is: a row per situation
    // and a column per weapon. Read down a column and it is one weapon in six
    // situations, so the grip and the weight have to stay recognisable. Read
    // across a row and it is three weapons in one situation, so the shape has
    // to differ completely. Both readings have to hold in the silhouette, which
    // is what these are for.
    //
    // The first three rows are **one chain**, three hits deep, and every hit is
    // a free choice of all three weapons -- so a clip's job is doubled. It has
    // to say which weapon, and it has to say how deep into a string you are,
    // because the opponent's read is "can I still block the next one" and the
    // answer is written in the body rather than on the HUD. The openers leave
    // the guard and come back to it; the second hits carry the follow-through
    // of whatever came before straight into the next swing; the finishers
    // commit the feet.
    ChampionSword,    "champion_sword",     Moves, "champion", Length::Move(Class::Champion, 0), false,
        "Sword, first hit: a descending diagonal off the right shoulder, thrown on a step. Corner to corner, not across the front.";
    ChampionHammer,   "champion_hammer",    Moves, "champion", Length::Move(Class::Champion, 1), false,
        "Hammer, first hit: overhead to the floor. All of the weight above the head, then all of it on the ground.";
    ChampionSpear,    "champion_spear",     Moves, "champion", Length::Move(Class::Champion, 2), false,
        "Spear, first hit: a one-armed jab off the leading hand, butt of the shaft still at the hip. Feet still.";
    ChampionBackcut,  "champion_backcut",   Moves, "champion", Length::Move(Class::Champion, 3), false,
        "Sword, second hit: the same diagonal off the other shoulder, a hand higher. Never opens from guard -- it starts where the first cut ended.";
    ChampionUproot,   "champion_uproot",    Moves, "champion", Length::Move(Class::Champion, 4), false,
        "Hammer, second hit: the head torn back out of the floor and up through them. Rising, and it has to read as the reverse of the slam.";
    ChampionSkewer,   "champion_skewer",    Moves, "champion", Length::Move(Class::Champion, 5), false,
        "Spear, second hit: both hands on the haft, a long wind-up, then a dash behind the point. The heaviest stagger in the kit.";
    ChampionUpcut,    "champion_upcut",     Moves, "champion", Length::Move(Class::Champion, 6), false,
        "Sword, finisher: a rising cut out of a short dash, up the line the second one came down. The feet leave, which is the tell.";
    ChampionEarthbreaker,"champion_earthbreaker",Moves,"champion",Length::Move(Class::Champion, 7), false,
        "Hammer, finisher: a dash, the whole body over the head, and into the floor. The guard break, and it throws them up -- press jump and you go with them.";
    ChampionWhirl,    "champion_whirl",     Moves, "champion", Length::Move(Class::Champion, 8), false,
        "Spear, finisher: the shaft swept flat all the way round the body, low. The one move that clears the ring.";
    ChampionAirSword, "champion_air_sword", Moves, "champion", Length::Move(Class::Champion, 9), false,
        "Air sword: the same cut rolled into the vertical -- down across the body, not across the front of it.";
    ChampionAirHammer,"champion_air_hammer",Moves, "champion", Length::Move(Class::Champion, 10), false,
        "Air hammer: a long wind-up overhead and a smash straight down. The startup is the move; it has to read from across the arena.";
    ChampionAirSpear, "champion_air_spear", Moves, "champion", Length::Move(Class::Champion, 11), false,
        "Air spear: a wide fan swept around the aim, left to right, one-handed and light.";
    ChampionRushSlash,"champion_rush_slash",Moves, "champion", Length::Move(Class::Champion, 12), false,
        "Rush slash: cutting as you run past. Repeating figure-of-eight, the body never stopping.";
    ChampionRushSweep,"champion_rush_sweep",Moves, "champion", Length::Move(Class::Champion, 13), false,
        "Rush sweep: the hammer dragged down through the floor as you run past, low enough to take the legs. The run never stops.";
    ChampionRushStab, "champion_rush_stab", Moves, "champion", Length::Move(Class::Champion, 14), false,
        "Rush stab: the dash stopped dead and put into the point. Braced, both feet planted, everything forward.";
    ChampionRisingCut,"champion_rising_cut",Moves, "champion", Length::Move(Class::Champion, 15), false,
        "Rising cut: an angled slash up and forward that takes you off the floor with it. One line from the back foot to the point, and no hand free.";
    ChampionUppercut, "champion_uppercut",  Moves, "champion", Length::Move(Class::Champion, 16), false,
        "Uppercut: leaps, and takes whoever it catches into the air. Rising, and it leaves the ground.";
    ChampionPoleDrive,"champion_pole_drive",Moves, "champion", Length::Move(Class::Champion, 17), false,
        "Pole drive: the butt of the spear cracked into the floor at your own feet, and the ground throws you off it. A launch, not a swing.";
    ChampionVault,    "champion_vault",     Moves, "champion", Length::Move(Class::Champion, 18), false,
        "Pole vault: the spear planted in the floor and the body swung up over it. No strike in it at all.";
    ChampionCrescent, "champion_crescent", Moves, "champion", Length::Move(Class::Champion, 19), false,
        "Crescent: the sword's full charge -- a huge diagonal cut whose blade of light leaves it and flies.";
    ChampionShockwave, "champion_shockwave", Moves, "champion", Length::Move(Class::Champion, 20), false,
        "Shockwave: the hammer's full charge -- brought down from overhead into the floor so hard the ground breaks in a ring.";
    ChampionRepel, "champion_repel", Moves, "champion", Length::Move(Class::Champion, 21), false,
        "Repel: a full spin with the weapon held wide, throwing everything round him away.";
    ChampionThousandCuts, "champion_thousand_cuts", Moves, "champion", Length::Move(Class::Champion, 22), false,
        "Thousand Cuts: a run straight through, the blade left hanging behind him in cuts that land after.";
    ChampionMeteor, "champion_meteor", Moves, "champion", Length::Move(Class::Champion, 23), false,
        "Meteor: from the air, the whole body driven down behind the hammer into a crater.";
    ChampionHeavenPiercer, "champion_heaven_piercer", Moves, "champion", Length::Move(Class::Champion, 24), false,
        "Heaven-piercer: the spear drawn all the way back and thrown, the body following through after it.";

    // -- The Shadow Reaver: Slash, Executioner, Guillotine ------------------
    ReaverPoke,      "reaver_poke",       Moves, "reaver", Length::Move(Class::ShadowReaver, 0), false,
        "Slash: a fast diagonal cut from a light, mobile stance.";
    ReaverCommitted, "reaver_committed",  Moves, "reaver", Length::Move(Class::ShadowReaver, 1), false,
        "Executioner: a two-handed descending cut with the whole body dropped behind it.";
    ReaverSpecial,   "reaver_special",    Moves, "reaver", Length::Move(Class::ShadowReaver, 2), false,
        "Guillotine: blades erupt from the placed shadow. The caster points and commits; the violence is elsewhere.";
    ReaverMechanic,  "reaver_mechanic",   Moves, "reaver", Length::Move(Class::ShadowReaver, 3), false,
        "Send shadow: an open-handed throw that puts the second body somewhere else. Nothing leaves her hand -- what leaves is her.";
    ReaverPlunge, "reaver_plunge", Moves, "reaver", Length::Move(Class::ShadowReaver, 4), false,
        "Plunge: from the air, both blades down, the body diving after them into the floor.";
    ReaverFan, "reaver_fan", Moves, "reaver", Length::Move(Class::ShadowReaver, 5), false,
        "Fan: blades thrown out in a spread from the hand, a flick across the front.";
    ReaverWhirl, "reaver_whirl", Moves, "reaver", Length::Move(Class::ShadowReaver, 6), false,
        "Whirl: a flat spin on the spot, both blades held out, cutting all round her.";
    ReaverGallows, "reaver_gallows", Moves, "reaver", Length::Move(Class::ShadowReaver, 7), false,
        "Gallows: the shadow hurled forward and up, and the body coming down on whatever it hangs over.";
    ReaverTumble, "reaver_tumble", Moves, "reaver", Length::Move(Class::ShadowReaver, 8), false,
        "Tumble: a forward roll through the air, the blades thrown out of it as she turns over.";
    ReaverRisingWhirl, "reaver_rising_whirl", Moves, "reaver", Length::Move(Class::ShadowReaver, 9), false,
        "Rising whirl: the spin carried upward, a corkscrew off the floor.";
    ReaverShuriken, "reaver_shuriken", Moves, "reaver", Length::Move(Class::ShadowReaver, 10), false,
        "Shuriken: a blade thrown flat and hard from behind the ear, straight down the line.";

    // -- The Reaver's shadow, which is a body of its own --------------------
    //
    // Not moves: these two are what the *shadow* does with itself, and they
    // play on the second skeleton rather than on hers. Everything else it does
    // is her own animation, replayed a few frames late.
    ShadowDash,      "shadow_dash",       Moves, "reaver", Length::ShadowFlight, false,
        "The shadow travelling: thrown forward, right leg trailing at forty-five degrees, left knee up and folded, left elbow across the face, right arm streaming behind.";
    ShadowReady,     "shadow_ready",      Moves, "reaver", Length::Fixed(90), true,
        "The shadow arrived: a low bladed guard, weight back, both hands up. Waiting, and plainly still a threat.";

    // -- The Elementalist: Bolt, Fissure, Fire pillar, Cataclysm ------------
    //
    // Four rather than three: right click is otherwise dead weight on a class
    // with no shield, so Cataclysm takes it. See `moves::NAMES`.
    ElementalistPoke,     "elementalist_poke",      Moves, "elementalist", Length::Move(Class::Elementalist, 0), false,
        "Bolt: a flicked ranged jab. Quick, from the wrist and forearm.";
    ElementalistCommitted,"elementalist_committed", Moves, "elementalist", Length::Move(Class::Elementalist, 1), false,
        "Fissure: both hands driven into the ground. The power goes down, not out.";
    ElementalistSpecial,  "elementalist_special",   Moves, "elementalist", Length::Move(Class::Elementalist, 2), false,
        "Fire pillar: a rising two-handed gesture that pulls a column up out of the floor.";
    ElementalistHeavy,    "elementalist_heavy",     Moves, "elementalist", Length::Move(Class::Elementalist, 3), false,
        "Cataclysm: both hands wound up wide and thrown forward together, then let fall.";
    ElementalistCinder,   "elementalist_cinder",    Moves, "elementalist", Length::Move(Class::Elementalist, 7), false,
        "Cinder spray: one hand scoops low across the body and flings up and out, scattering coals; the off arm swings back to balance it. The only one-armed throw she has.";
    ElementalistUpdraft,  "elementalist_updraft",   Moves, "elementalist", Length::Move(Class::Elementalist, 8), false,
        "Updraft: both arms spread wide and low, palms up, then swept up to the shoulders as the body rises on to its toes -- a conductor lifting the whole room. Nothing goes over the head, which is what tells it from the pillar's haul.";
    ElementalistDowndraft,"elementalist_downdraft", Moves, "elementalist", Length::Move(Class::Elementalist, 9), false,
        "Downdraft, in the air: both palms turned down and driven from the chest to full reach below the hips, knees drawn up as the arms come down -- pressing the air under her. The torso stays upright, which is what tells it from Landfall's fold.";
    ElementalistQuake,    "elementalist_quake",     Moves, "elementalist", Length::Move(Class::Elementalist, 10), false,
        "Quake: the left foot lifted and stamped down, and both hands pushed out low toward the patch, palms down, as if pressing the shake into the floor over there. The stamp is the tell.";
    ElementalistTremor,   "elementalist_tremor",    Moves, "elementalist", Length::Move(Class::Elementalist, 11), false,
        "Tremor: the same stamp, and both arms driven straight down at her sides as the body drops into a deep crouch -- the shake pressed into the floor under her own feet. Down and narrow, where Quake is forward.";
    ElementalistAirBolt, "elementalist_air_bolt", Moves, "elementalist", Length::Move(Class::Elementalist, 4), false,
        "Air bolt: the Bolt's flick thrown from the air, the body hanging behind it.";
    ElementalistGale, "elementalist_gale", Moves, "elementalist", Length::Move(Class::Elementalist, 5), false,
        "Gale: from the air, both hands thrown out together, a gust pushed out ahead of her.";
    ElementalistLandfall, "elementalist_landfall", Moves, "elementalist", Length::Move(Class::Elementalist, 6), false,
        "Landfall: coming down out of the air with both hands driven into the floor as she lands, the slab rising ahead.";
    ElementalistAirBall, "elementalist_air_ball", Moves, "elementalist", Length::Move(Class::Elementalist, 12), false,
        "Air ball: both hands cupped round a ball of air that grows while she holds it, then rolled away.";
    ElementalistFireCarpet, "elementalist_fire_carpet", Moves, "elementalist", Length::Move(Class::Elementalist, 13), false,
        "Fire carpet: one arm swept low and out along the floor, laying a strip of fire ahead.";
    ElementalistFireFountain, "elementalist_fire_fountain", Moves, "elementalist", Length::Move(Class::Elementalist, 14), false,
        "Fire fountain: both arms flung up as fire bursts from the floor under her and throws her up.";
    ElementalistEarthJump, "elementalist_earth_jump", Moves, "elementalist", Length::Move(Class::Elementalist, 15), false,
        "Earth jump: a crouch and a spring as a stone comes up under her feet and launches her.";

    // Her ability, on no button (`moves::ability`).
    ElementalistVise, "elementalist_vise", Moves, "elementalist", Length::Move(Class::Elementalist, 16), false,
        "The Vise: a foot planted, both arms low and hauling the ground up, spread wide and wrenched together as the stone closes.";
    // The Blood mage's, the same.
    BloodThorns, "blood_thorns", Moves, "blood", Length::Move(Class::BloodMage, 14), false,
        "The Thorns: the left hand out at them, up over her head as the threads wind round the arm, shut and held still, rolled over and driven back; then down on a knee.";

    // -- The Blood mage: thralls, stains and grey (2026-10-13) ---------------
    //
    // A clip per move. The five that were here before keep their names and
    // play the moves now on their rows: the poke is Command, the committed
    // the Haemorrhage, the special the Hemoplague, the mechanic the Black
    // spike and the sweep the Rising reap. See `moves::blood`. The scythe
    // itself is not in any clip -- `crate::scythe` hangs the blade off the
    // grip when the Rising reap has the hands on a haft.
    BloodCommitted, "blood_committed", Moves, "blood", Length::Move(Class::BloodMage, 1), false,
        "Rend: the red hand drawn high behind the shoulder and raked across and down with a step in.";
    BloodSpecial, "blood_special", Moves, "blood", Length::Move(Class::BloodMage, 2), false,
        "Red claw: the red hand drawn far back and low while she holds, then flung forward and down, the claw tearing out across the floor ahead.";
    BloodMechanic, "blood_mechanic", Moves, "blood", Length::Move(Class::BloodMage, 3), false,
        "Black spike: a downward stabbing gesture that plants something in the ground.";
    BloodSweep, "blood_sweep", Moves, "blood", Length::Move(Class::BloodMage, 10), false,
        "Rising reap: both hands on the haft, swept up and out from low across the front.";
    BloodSummon, "blood_summon", Moves, "blood", Length::Move(Class::BloodMage, 5), false,
        "Summon: both arms swept up from low, palms up, calling what lies on the floor to stand.";
    BloodWings, "blood_wings", Moves, "blood", Length::Move(Class::BloodMage, 6), false,
        "Blood wings: the arms flung back like wings as the body bursts away along her aim.";
    BloodUpheaval, "blood_upheaval", Moves, "blood", Length::Move(Class::BloodMage, 7), false,
        "Upheaval: one hand ripped upward from the floor, and the hop that comes with it.";
    BloodStake, "blood_stake", Moves, "blood", Length::Move(Class::BloodMage, 8), false,
        "Stake: from the air, a spear of blood hurled down with both hands from overhead.";
    BloodCoagulate, "blood_coagulate", Moves, "blood", Length::Move(Class::BloodMage, 9), false,
        "Coagulate: both hands reaching out and drawing in, gathering the stains to one point.";
    BloodVines, "blood_vines", Moves, "blood", Length::Move(Class::BloodMage, 11), false,
        "Black vines: both fists driven down into the floor and wrenched apart, the vines tearing outward.";
    BloodCascade, "blood_cascade", Moves, "blood", Length::Move(Class::BloodMage, 12), false,
        "Crimson cascade: a heavy two-handed stab into the floor and the body thrown back as the eruptions roll out.";
    BloodThrow, "blood_throw", Moves, "blood", Length::Move(Class::BloodMage, 0), false,
        "The Cast: the haft swung back over the right shoulder and cast forward like a rod, the head flying off its end on the chain.";

    // -- The Dual mage: two autos, two Lances, Judgement, Sweep -------------
    //
    // Six, and they are three pairs and a finisher. The two autos are the same
    // punch on opposite arms: left is dark, right is light, and which one just
    // landed is how the class steers its meter. They are two clips rather than
    // one played twice because a mirrored pose is a mirrored *pose* -- see
    // `Pose::mirrored` -- and the bake wants a recipe per clip.
    //
    // The two Lances are one input -- middle click -- and the force she is
    // carrying decides which comes out. **They are two clips because the whole
    // point is that they do not look alike**: a person standing opposite has
    // to be able to tell a burst they should get out from under from a tether
    // they should break, and the only place that can be read is the wind-up.
    DualDark,      "dual_dark",       Moves, "dual", Length::Move(Class::DualMage, 0), false,
        "Dark auto, left arm: a straight punch that opens into a wing behind the fist.";
    DualLightLance,"dual_light_lance",Moves, "dual", Length::Move(Class::DualMage, 1), false,
        "Light lance: the right arm cocked high and thrown through, a long line aimed past them to burst behind.";
    // Timed to the lance since 2026-11-08: Judgement became a dash out on
    // the press, fourteen frames in, which this clip's arc cannot fit.
    DualSpecial,   "dual_special",    Moves, "dual", Length::Move(Class::DualMage, 16), false,
        "The raised special: squared up, both forces at once -- the lance's wind-up.";
    DualSweep,     "dual_sweep",      Moves, "dual", Length::Move(Class::DualMage, 3), false,
        "Sweep: both arms thrown across the whole front at once, round past both shoulders. Close, wide, and it moves people.";
    DualLight,     "dual_light",      Moves, "dual", Length::Move(Class::DualMage, 4), false,
        "Light auto, right arm: the dark punch mirrored, and it has to read as the other side.";
    DualDarkLance, "dual_dark_lance", Moves, "dual", Length::Move(Class::DualMage, 5), false,
        "Dark lance: the left arm hauled low and back, a slow reach that ends holding on rather than letting go.";
    DualPhase, "dual_phase", Moves, "dual", Length::Move(Class::DualMage, 7), false,
        "Phase: both hands pushed out together, the light thrust that carries her through.";
    DualEquinox, "dual_equinox", Moves, "dual", Length::Move(Class::DualMage, 10), false,
        "Equinox: both forces at once from the air, arms crossed and thrown apart.";

    // Her ability, on no button (`moves::ability`).
    DualTwinLance, "dual_twin_lance", Moves, "dual", Length::Move(Class::DualMage, 18), false,
        "The Twin lance: both arms drawn back wide, a force over each shoulder, then driven forward together into one thrust.";

    // The Reaver's ability, on no button.
    ReaverLever, "reaver_lever", Moves, "reaver", Length::Move(Class::ShadowReaver, 11), false,
        "The Lever: sunk into her shadow, up on the body with both blades driven in, the weight on them, the haul that wrenches it wider, and off.";

    // -- The Dual mage, off the floor ---------------------------------------
    //
    // **Two locomotion clips that only one class ever plays.** Deep on her own
    // bar, or ascended, her feet leave the ground -- `sim::state::floating` --
    // and these replace the idle and the walk for as long as that holds. They
    // are in the `dual` file rather than in `locomotion` because they are hers:
    // the walk cycles are the whole roster's and these two are one class's
    // reward for riding the edge of its own mechanic.
    //
    // They **loop**, unlike every other clip in this file, because they are a
    // stance rather than a move: there is no startup to line up against and no
    // last frame to hand back to the idle. See `play::grounded`.
    DualFloat,     "dual_float",      Locomotion, "dual", Length::Fixed(140), true,
        "Deep or ascended, holding still: feet pointed, knees soft, hips carried a little high. A renaissance angel rather than a fighter at rest.";
    DualDrift,     "dual_drift",      Locomotion, "dual", Length::Fixed(96), true,
        "The same body travelling. She does not step -- the legs trail and the torso leads, and the only cycle in it is the wings.";
}

impl Clip {
    /// How many frames this clip is. Attack clips follow their move's live
    /// frame data; everything else is the count declared above.
    pub fn length(self) -> u16 {
        match self.length_spec() {
            Length::Fixed(n) => n,
            Length::Move(class, slot) => {
                let (s, a, r) = sim::moves::frames(class, slot);
                (s + a + r).max(2)
            }
            Length::Dodge => sim::tuning::dodge_frames().max(2),
            Length::AirDodge => sim::tuning::air_dodge_frames().max(2),
            Length::ShadowFlight => sim::tuning::shadow_send_frames().max(2),
            Length::LedgeClimb => (sim::tuning::ledge_climb() as u16).max(2),
        }
    }

    /// The move this clip animates, if it animates one.
    pub fn move_slot(self) -> Option<(Class, u8)> {
        match self.length_spec() {
            Length::Move(c, s) => Some((c, s)),
            _ => None,
        }
    }

    /// The three phase boundaries of an attack clip, in frames: the last
    /// startup frame, the first active frame, and the first recovery frame.
    ///
    /// Authoring against these rather than against typed-in frame numbers is
    /// what keeps the contact pose on the frame the hitbox actually appears.
    pub fn phases(self) -> Option<(u16, u16, u16)> {
        let (class, slot) = self.move_slot()?;
        let (s, a, _) = sim::moves::frames(class, slot);
        Some((s.saturating_sub(1), s, s + a))
    }

    pub fn index(self) -> usize {
        ALL.iter().position(|c| *c == self).unwrap_or(0)
    }

    /// Look a clip up by the name its recipe uses.
    pub fn by_name(name: &str) -> Option<Clip> {
        ALL.iter().copied().find(|c| c.name() == name)
    }

    /// The frames, from the baked table.
    pub fn frames(self) -> &'static [crate::pose::Pose] {
        crate::baked::TABLE[self.index()]
    }

    /// The pose at a frame, clamped or wrapped depending on whether the clip
    /// loops. Playback is a lookup, which is what keeps it a pure function of
    /// simulation state.
    pub fn at(self, frame: u32) -> crate::pose::Pose {
        let frames = self.frames();
        if frames.is_empty() {
            return crate::pose::Pose::rest();
        }
        let i = if self.looping() {
            (frame as usize) % frames.len()
        } else {
            (frame as usize).min(frames.len() - 1)
        };
        frames[i]
    }

    /// Sample at a fractional frame, blending between neighbours. Locomotion
    /// clips are played at a rate that depends on speed, so they land between
    /// frames constantly and a nearest-frame lookup visibly stutters.
    pub fn at_fractional(self, frame: f32) -> crate::pose::Pose {
        let frames = self.frames();
        if frames.is_empty() {
            return crate::pose::Pose::rest();
        }
        let n = frames.len();
        if self.looping() {
            let f = frame.rem_euclid(n as f32);
            let i = f.floor() as usize % n;
            let k = f - f.floor();
            frames[i].blend(&frames[(i + 1) % n], k)
        } else {
            let f = frame.clamp(0.0, (n - 1) as f32);
            let i = f.floor() as usize;
            let k = f - f.floor();
            if i + 1 >= n {
                frames[n - 1]
            } else {
                frames[i].blend(&frames[i + 1], k)
            }
        }
    }
}

/// Every clip a given class can be asked to play: the shared vocabulary plus
/// its own three moves. Used by the hub's list and by a test that checks the
/// class has no gaps.
pub fn for_class(class: Class) -> Vec<Clip> {
    ALL.iter()
        .copied()
        .filter(|c| match c.owner() {
            Some(owner) => owner == class,
            None => true,
        })
        .collect()
}

impl Clip {
    /// The one class that plays this clip, if only one does: a move's, or a
    /// class's own dodge (`crate::dodge::clip`).
    pub fn owner(self) -> Option<Class> {
        if let Some((class, _)) = self.move_slot() {
            return Some(class);
        }
        sim::class::ALL_CLASSES.into_iter().find(|&class| {
            crate::dodge::WAYS
                .iter()
                .any(|&way| crate::dodge::clip(class, way) == self)
        })
    }
}
