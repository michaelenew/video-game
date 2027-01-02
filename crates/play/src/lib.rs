//! **Protocol A of the playtest rig: terse and token-cheap.**
//!
//! A [`Session`] holds a `World` and speaks lines of text: one short command
//! in, a few compact lines out. An agent thinks in seconds while the game
//! runs at sixty frames a second, so time only passes when the agent says so
//! -- a `step`, a `raw` stretch of buttons, or a `do` intent that the reflex
//! layer plays until something *happens* (a hit taken, a wind-up begun, a new
//! body on the screen...) and wakes the agent.
//!
//! Nothing here decides anything about the game. What the agent sees is
//! asked of the simulation's own tests (`aim::in_view` for the screen, the
//! sound crate's cue table for what is heard); what the reflex layer does is
//! `hunt`'s hands and plans, and every aim is `aim::look_onto_closely`.
//! Every frame goes onto a `sim::replay::Tape` fed from the region books
//! (`regions::Ledger::for_tape`), so `save` writes a file the hunter's judge
//! (`cargo run -p hunt --bin replay`) reproduces bit for bit.

mod bot;
mod hand;
mod hop;
mod intent;
mod jump;
mod loot_c;
mod lures;
mod morph;
#[doc(hidden)]
pub use lures::set_test_cues;
mod observe;
mod passing;
mod path;
#[doc(hidden)]
pub mod pose;
mod reach;
mod round;
mod screen;
mod seam;
mod seen;
mod strip;
pub use strip::KEEP as STRIP_KEEP;

use std::path::PathBuf;

use hunt::hand::Governor;
use intent::Intent;
use sim::fixed::Fx;
use sim::replay::{Start, Tape};
use sim::state::{MAX_PLAYERS, Phase, QUARRY};
use sim::tutorial::Progress;
use sim::{Class, Input, V3, World};

pub use hand::Skill;
pub use observe::{Ent, Landmark, View, bred_name, set_test_landmarks, underfall_landmarks};
pub use path::{HOP_REACH, rehearsed_frames};
pub use screen::Early;

/// The text of `help`: the whole protocol.
pub const HELP: &str = "\
play: one command per line (`;` joins several). Time passes ONLY in step/raw/do/watch.
SETUP   list | start <scn> [class] | start hunt <species id|name> <arena> [class]
        start harrowgate [class]: arrive at camp after the first job. `take` or `use` in reach.
        start underfall_walk [class]: the Underfall after the Brackenmaw has fed (it is at its den, calm)
        start shelf [class]: the Underfall with the Shelf's lures, at the climb-out (-24, 574) on the roof, facing west
        start underfall recruit: the Underfall as a Novice (NOVICE below; `recruit-c` also works)
        start underfall top recruit: the same Novice, on the last stone of the climb up the fall
        start underfall recruit morph: a Recruit alone near the wreck (BOTH below)
        kit | save <path> | score | help | knob <id> <raw> (try an Oven number; ids are in tuned.rs)
        skill <0-100> [seed <n>]: how clumsy the bot's hand is (go, climb, get away): 100 is perfect, lower
        mistimes jumps and drifts; the same seed plays the same. Also `start <scn> skill 50 seed 3`.
§n       gear | take [name] | use    (the Novice)
§z       bag | feed <n|name> | take [name] | morph   (the morph)
SEE     obs (o) | eye [WxH] | task (hall only)
TIME    step <n|2s> [wake]        wait, no buttons
        raw <keys> <n|2s> [wake]  hold keys, e.g. raw w+lmb 30 ; raw w+dodge 6
        do <intent> [target] [5s] reflex layer, wakes on events (below)
        watch <N>s [every <k>s]   stand idle N seconds; a picture every k seconds;
                                  a log of what each visible creature did
LOOK    look <yaw> [pitch] (deg; yaw 0=+x, 90=+z, clockwise from above; pitch<0 = down)
        look +20 (turn right 20) | look -20 | look at <id|near>
        look at <landmark> | look at <x> <z>: a name from the `landmarks:` line, or a place
        (level if you have not seen its ground)
        look round (any sight mode): turn all the way round, eight bearings, and
        say what dominates each; it takes the time the turning takes
        a look is WANTED; a hand turns at most 30 deg a frame, so it arrives
        over the next frames (an attack in `raw` waits for it). keys are relative to the look: w=forward a=left s=back d=right
KEYS    w a s d jump dodge(shift) crouch lmb rmb mmb; `-` = none
        Every button and look goes through a hand governor (hunt::hand): a tap is
        held at least 2 frames, presses are spaced, rates are capped; one that
        would break a cap waits (or, if it waits over 10 frames, is dropped).
INTENTS auto (scripted hunter plan for the creature) | approach | attack |
        circle-left | circle-right | retreat | wait | dodge [l|r|b|f] |
        next | prev (hall rooms) | goto <x> <z>
        target: id from obs (c3, m0, d1) or `near` (default). cap: `8s` (default 8s).
        goto <x> <z> [cap]: walk to that place (the numbers after @ in obs), down and
        across the level's ledges and gaps as a player would: a drop of 9 m or less is
        free, a gap is run and jumped, a longer fall is only taken if nothing else is
        left. Default cap 60s. Wakes: arrived, stuck (with why), hit, new. `approach`
        from over 25 m goes the same way, with the look level on the way.
        approach/attack/auto never walk off a drop goto would refuse (over 13 m or 120
        health): approach and attack take goto's path round it, auto stands. When the
        target leaves view, approach goes to where it was last seen; when they stop
        they say why (`stuck: ...`). A body come back into view wakes an intent only
        if it is the one named; a creature never seen before still wakes; the rest
        are listed in the reply.
HOP     hop [at <x> <z>] [run 3m|0.5s] [hold 0.6s] [left|right|back] [air <dir> [after 0.3s]] [dodge [0.3s]]
        you make one jump yourself, toward the look (`at`: the look goes to a place on your screen first).
        A run-up that comes to an edge jumps there. Left out: no run-up, the jump held all the way, the same key held in the air, no dodge.
        `hold 0.1s` is a tap: lower and shorter than one held all the way. `air` takes forward back left right none. The look stays yours. It ends when you land, hang by your
        hands or are afloat, and says how it went against what the crosshair was on at take-off.
        hops: the jumps you have made and how each went.
BOT     go <target> [swim] [30s] | climb <target> [30s] | get away [from <id>] [10s] | fight <id|near> [8s]
        You say what; a bot plays the stick. target: a creature id (c3), a name from the `landmarks:`
        line, `down` (the last lower place you stood), or <x> <z> (the numbers after @). It routes over land (dry ground first), hops what your
        class can hop, and goes only over ground that has been on your screen (a picture, `obs`): where
        the way would cross ground you have not looked at, it stops and says so (look round first).
        `climb` takes the stones and steps up toward the target as far as they go. `get away` runs from
        the nearest creature (or `from <id>`), keeping to ground you have seen, out of its sight where it can.
        It swims only if told (`swim`) or when water is the only way, and then it says so first. It stops
        and tells you, with a picture: woke: hurt (hp lost), new (something not seen before), dropped (a
        fall, how far), slow (no headway for 10 s), arrived or done (finished), cannot (why, in sizes),
        unseen (ground not looked at). A creature over 100 m off, standing or grazing, of a kind that
        has already stopped a walk and has not been seen attacking, is listed and does not stop one.
        With `wake new=off` new does not stop a walk; the reply lists
        what came into view. `fight` is `do attack`. Default caps: go 90s, climb 60s, get away 20s.
        `go on [30s]`: carry on with the last go, climb, get away, do or fight that was cut short
        before it finished, with the time it had left.
WAKE    wake                 show; wake +hit -windup new=on; wake windup=10 (metres)
        events: hit windup new seen kill dead task (done/cap/won always wake); `dealt` (your blows landing,
        with what the body has left) is listed in every reply but wakes only if you `wake +dealt`
        `cost` is health spent on your own magic. Only `wake +cost` stops for it.
        seen: what a creature ON THE SCREEN does to another body (a lunge, a kill, a herd
        bolting), `ev f612 the brackenmaw lunges at a lakestilt 64 m ahead`; on by default,
        and every `do` reply lists the ones seen on the way (the last six), woken by them or not
        a windup or kill off the screen is only a sound: `ev heard <sound> d<m> <bearing>`
        a target (`look at`, `do approach near`, c3) must be in view or remembered (last seen place)
REPLY   a line of events (`ev +<frame> <kind> <text>`), then ONE observation at the
        end of the line (not after each `;` step), then, after any time passed:
        `woke: <reason> t=<frame> ran=<n>f hp=<h>/<max> [foes=<n> nearest=<id>@<m>m] [why=..] [ev=..]`
        (foes/nearest count only what is on the screen)
        reasons: time cap done arrived hit cost windup new kill fell dead won task stuck
        (the BOT verbs add hurt dropped slow cannot unseen)
        errors: `error <code>: <message> -- <hint>`
OBS     `c3 gnawer d6.1 R25 hp30 prowl`: id name distance(m) bearing from look
        (R/L degrees, 180=behind) hp doing. Only what is on screen and not behind
        a rock is listed (aim::in_view). snd: heard cues, by distance and bearing.
        wall: solid ground ahead f/fr/fl (the screen's width) of the look, and where
        the ground ahead changes: `f ledge 9m in 3m` (a drop, nothing at this level
        beyond), `fl gap 4m in 5m` (a drop with the same level across it), `fr climb
        2m in 6m` (it steps up).
        sign blood d12 R30 @-10.0,116.0: a mark a hurt creature left on the ground
        (blood, drag), on the screen, nearest first: distance, bearing, and the
        place to `do goto`. They lead the way it went.
        ev hit -25 from <bearing|underfoot> <sound>: what a blow sounded like; a fall
        is `underfoot, a hard landing`. ev fell -- put back at x,z: a fall the game undid.
EYE     eye writes a PNG from the look the hand has SENT into --shots <dir>
        (default ./shots), numbered, and prints `eye: <absolute path>`.
SAVE    save <path> writes a tape; cargo run -p hunt --bin replay -- <path> scores it.
STDIN   each reply ends with a line `.` .  CLI: play --log FILE 'cmd; cmd'  keeps a
        session across calls (the log is replayed silently; the game is deterministic).
§nNOVICE  start underfall recruit: a Novice (lmb, dodge, jump) and a wreck near you (at that start only); the wake
§n        says where. `obs` lists `wreck ...` (the wagon, heard from afar) and `loot <thing> d<m> <bearing> @x,z`,
§n        with what each piece does; walk within 3 m and `take` (or `take <name>` to choose: it steps up to
§n        that piece if another is nearer, and takes no other; a full slot is set down, and it says so); `gear` shows what is held and what is left of it; `use` takes a salve
§n        (mends once; pots are carried, none lapse).
§zMORPH  start underfall morph: a little morph at your heel from the first second, and parts lying about the wreck at the hulk, far ahead; walk to parts to take them up;
§zMORPH  what you carry is `bag`; `feed <n>` or `feed <name>` (`feed talon`) gives the morph that item (within {reach} m of the morph; from up to 30 m off `feed` walks you there first); `morph`.
§zMORPH  the morph stays close at peace, tucks in behind you when a creature is near, and hides when something is after you (`ev pet` says each change; it wakes nothing).
§zMORPH  `take [name]` goes for the nearest part you can see (a part is taken within 3 m of it); each part you feed it changes its body.
§bBOTH   start underfall recruit morph: an optional creature waits at the wreck. Use `take` beside it.
§bBOTH   Once it follows, `obs` lists `loot` (pieces) and `part` lines. `take [name]` picks the NEAREST thing
§bBOTH   whose name holds every word, piece or part: a piece in reach is taken; anything further, or a part, is
§bBOTH   walked to, and taken on arrival (a part or a piece: one `take <name>` walks and takes). `gear`/`use` are the Novice's,
§bBOTH   `bag`/`feed <n|name>`/`morph` the morph's; they work together. In the game: X take, Z salve, F feed.
STRIP   strip [run]: each reply that ended time, numbered: `  7  02:10  arrived  why`
        note <n> <text>: your words on picture n.  shot <n>: picture n again, from its moment
        fork <n> [then <command>]: a new run (r1.1) from picture n, the game as it was there,
        and what the screen had shown; then carries on with the command. It says what was in hand
        then (`go on` carries it on; `fork 7 then go on`). runs: each run and
        where it forks. A picture is `r1:7` to name a run's own; the last 200 of a run are kept.
FLAGS   --shots <dir>  --log <file>  --start <scn> [class]";

/// Help where the jumps are the tester's own: nothing that jumps for them.
fn hands_help(help: &str) -> String {
    let climbs = "`climb` takes the stones and steps up toward the target as far as they go. ";
    help.replace("climb <target> [30s] | ", "")
        .replace(climbs, "")
        .replace("go, climb, get away", "go, get away")
        .replace("climb 60s, ", "")
        .replace(
            "hops what your\n        class can hop, and goes",
            "walks and never jumps (the jumps are yours, with `hop`), and goes",
        )
        + "\nJUMPS   in this session every jump is your own (`hop`, or `raw`): there is no `climb`, and `go`\n        stops where a jump comes in."
}

/// The help text. `cut` is `Some('n')` for a Novice session, so a
/// tester sees only the commands that work; `None` shows all.
pub fn help_for(cut: Option<char>) -> String {
    let mut out = String::new();
    // How near the cage `feed` must be is the sim's own reach.
    let reach = format!("{:.0}", sim::tuning::morph_reach().to_f32_for_render());
    for line in HELP.lines() {
        let line = line.replace("{reach}", &reach);
        match line.strip_prefix('§') {
            Some(rest) => {
                let (tag, text) = rest.split_at(1);
                let tag = tag.chars().next();
                // `b`: a Novice with the morph, so the Novice's lines, the
                // morph's, and the lines for both.
                if cut.is_none() || cut == tag || cut == Some('b') && matches!(tag, Some('n' | 'z'))
                {
                    out.push_str(text);
                    out.push('\n');
                }
            }
            None => {
                out.push_str(&line);
                out.push('\n');
            }
        }
    }
    out.pop();
    out
}

/// What wakes the agent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Hit,
    Windup,
    /// A sound from off the screen: what a windup is when it cannot be seen.
    Heard,
    New,
    /// What a creature in view does to another body: a rush at it, a blow, a
    /// kill, a herd bolting. Said as the screen shows it, with the frame.
    Seen,
    /// A blow of the fighter's that landed: who took it, and what is left.
    Dealt,
    Kill,
    Dead,
    /// A fall the game undid: stood back up where the fighter came in.
    Fell,
    Won,
    Task,
    /// A find taken, put down, lent or spent.
    Loot,
    Done,
    Stuck,
    Cap,
    /// The morph's mood changing: told, never a wake.
    Pet,
    /// Somebody spoke to her: the dying hunter's orders. Told, never a wake.
    Says,
    /// What is stood on starting or ceasing to move. Told, never a wake.
    Ground,
    /// Health spent on your own magic. Only wakes on request.
    Cost,
}

impl Kind {
    const ALL: [(Kind, &'static str); 19] = [
        (Kind::Hit, "hit"),
        (Kind::Windup, "windup"),
        (Kind::Heard, "heard"),
        (Kind::New, "new"),
        (Kind::Seen, "seen"),
        (Kind::Dealt, "dealt"),
        (Kind::Kill, "kill"),
        (Kind::Dead, "dead"),
        (Kind::Fell, "fell"),
        (Kind::Won, "won"),
        (Kind::Task, "task"),
        (Kind::Loot, "loot"),
        (Kind::Done, "done"),
        (Kind::Stuck, "stuck"),
        (Kind::Cap, "cap"),
        (Kind::Pet, "pet"),
        (Kind::Says, "says"),
        (Kind::Ground, "ground"),
        (Kind::Cost, "cost"),
    ];

    fn name(self) -> &'static str {
        Kind::ALL.iter().find(|(k, _)| *k == self).unwrap().1
    }

    fn bit(self) -> u32 {
        1 << Kind::ALL.iter().position(|(k, _)| *k == self).unwrap()
    }
}

/// One thing that happened, and when (frames into the command).
#[derive(Clone, Debug)]
pub struct Ev {
    pub kind: Kind,
    pub at: u32,
    pub text: String,
}

/// What one line of commands has done: whether time ran, how the last
/// stretch of it ended, and whether the agent is owed a picture of the end.
#[derive(Default)]
struct Chain {
    woke: Option<String>,
    need_obs: bool,
    /// The last stretch's kick-out: its reason, and what it said of it.
    settled: Option<(String, String)>,
    /// The event and the reason in words the last stretch was settled with.
    why: (Option<Ev>, Option<String>),
}

/// An error line, the one shape every refusal takes.
/// An error line's trailing hint ("-- `start underfall novice`") names a scenario of
/// this tool: taken off, for a screen-only tester, who has only the game's own words.
fn without_scenarios(text: String) -> String {
    if !text.contains(" -- `start ") {
        return text;
    }
    text.lines()
        .map(|l| match l.find(" -- `start ") {
            Some(at) if l.starts_with("error ") => &l[..at],
            _ => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn err(code: &str, msg: impl std::fmt::Display, hint: &str) -> String {
    format!("error {code}: {msg} -- {hint}")
}

/// A sound heard since the last look.
#[derive(Clone, Debug)]
struct Heard {
    frame: u32,
    name: String,
    at: [f32; 3],
    /// It was made where the fighter stood that frame: their own, however far
    /// they have gone since.
    own: bool,
}

/// What a scenario is.
#[derive(Clone, Copy, Debug)]
pub struct Scenario {
    pub start: Start,
}

/// The creatures the scripted hunter has a plan for, with their tier.
const TIERS: [(&str, u8); 12] = [
    ("gnawers", 1),
    ("hornback", 1),
    ("sandmaw", 2),
    ("mireback", 2),
    ("ridgeback", 3),
    ("pair", 3),
    ("broodmother", 3),
    ("galewing", 4),
    ("veilstalker", 4),
    ("mantis", 5),
    ("siegeshell", 5),
    ("warden", 0),
];

/// How long the agent remembers where it last saw a body, frames (10 s).
pub(crate) const MEMORY: u32 = 600;

const BUILD: &str = "play-a";

/// The Oven-free constants of the reflex layer.
const DEFAULT_CAP: u32 = 8 * 60;
/// A `goto` crosses a level: a minute unless told.
const GOTO_CAP: u32 = 60 * 60;

/// One fall, in map metres: left from, aimed at, landed at.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub from: [f32; 3],
    pub aim: Option<[f32; 3]>,
    pub landed: [f32; 3],
}

/// A session: the world, the tape of it, and everything the agent has set.
pub struct Session {
    pub(crate) w: World,
    pub(crate) tape: Tape,
    books: regions::Ledger,
    pub(crate) class: Class,
    pub(crate) scn: String,
    started: bool,
    /// The crosshair the world has been SENT: yaw as the wire's sixteen
    /// bits, and pitch. What the screen shows, and what `eye` draws.
    pub(crate) aim: u16,
    pub(crate) pitch: i16,
    /// The look the agent WANTS (`look`, an intent's aim): the governor
    /// slews the sent look toward it at a hand's speed.
    pub(crate) want: (u16, i16),
    /// One hand governor per seat: everything that reaches the world, raw
    /// buttons and intents alike, goes through its seat's.
    gov: [Governor; 2],
    /// Frames governed since the last `start`.
    governed: u32,
    /// Where `eye` and `watch` put their pictures.
    shots: PathBuf,
    /// `--sight picture`: replies that end a run of time carry a quick-eye
    /// picture of the view, and the text observation is shorter.
    pub(crate) picture: bool,
    /// Silent replay of a log: no pictures are written.
    replaying: bool,
    /// A long walk's reply says what was passed on the way (`passing.rs`).
    passing: bool,
    /// `--sight scene`: obs says what fills the view, in neutral words
    /// (`eye::words`), and the cost of the last one, in milliseconds.
    scene_words: bool,
    pub scene_ms: f32,
    /// Every fall a walk ended on (round 12, ease): where the feet left the ground, where the leg in
    /// hand was going (map metres, `x y z`), and where they came down.
    pub fall_log: Vec<Fall>,
    /// What the line being run has done so far.
    chain: Chain,
    progress: Progress,
    /// Which events wake an intent, as [`Kind::bit`]s.
    pub(crate) wake: u32,
    /// The fighter's hp at the first frame of the command now running.
    pub(crate) hp0: i32,
    /// How near a creature's wind-up has to be to wake the agent, metres.
    pub(crate) windup_within: f32,
    heard: Vec<Heard>,
    /// Whether most of the far herds on the screen were running at the last look.
    pub(crate) bolted: bool,
    /// The kinds of creature, by the name shown, that have stopped a bot's
    /// walk since `start`.
    pub(crate) stopped_kinds: Vec<String>,
    /// The kinds shown winding up or striking, or that struck the walker.
    pub(crate) hostile_kinds: Vec<String>,
    /// For each creature (by label) the last frame it was on the screen.
    last_seen: Vec<(Ent, u32, V3)>,
    /// The Underfall's lures already told this session (`lures.rs`).
    lure_reached: Vec<&'static str>,
    lure_seen: Vec<&'static str>,
    lure_points: Vec<(&'static str, [f32; 3])>,
    /// `--sight round`: the opening reply and `look round` describe the whole
    /// surroundings in eight bearings (`round.rs`).
    sight_round: bool,
    /// `--sight screen` (`screen.rs`), and what it remembers.
    pub(crate) screen: Option<screen::Screen>,
    /// Lines for the side channel only (`take_side`): never in a reply.
    side: Vec<String>,
    /// Who came into view this frame, and whether it was the first time.
    newcomers: Vec<(Ent, bool)>,
    /// Creature health at the start, for "hp 300/900".
    pub(crate) max_hp: Vec<(Ent, i32)>,
    pub(crate) intent: Option<Intent>,
    /// The intent in hand (`strip::Held`): cut short and not finished.
    pub(crate) held: Option<strip::Held>,
    /// What the intent just run leaves in hand; a refused one says nothing.
    /// Taken only by the tester's own `go`, `do` and the like, so a walk a
    /// verb makes for itself (`feed`, `take`) is never in hand.
    pub(crate) did: Option<Option<strip::Held>>,
    /// What has been on the tester's screen (`seen.rs`): the bot's whole world.
    pub(crate) mem: seen::Memory,
    /// The last bot run ended in the air (a cap caught it mid-jump).
    pub(crate) bot_air: bool,
    /// Places in or beside water the bot gave a climb up from (map metres):
    /// it does not swim back to one.
    pub(crate) bot_spent: Vec<V3>,
    /// The swim out in hand: its goal (map metres), the nearest it has come and when.
    pub(crate) bot_swim: Option<(V3, f32, u32)>,
    /// The place the last `go` set off for over deep water, its only way.
    bot_across: Option<String>,
    /// How clumsy the bot's hand is (`skill`), and the run in hand's mistakes.
    pub(crate) skill: hand::Skill,
    pub(crate) clumsy: hand::Clumsy,
    /// Frames the bot has walked in water over the ankles, and frames walked.
    pub(crate) bot_wet: (u32, u32),
    /// A `goto` a wake cut short: the frame it stopped on, and the walk in
    /// hand (`intent::Intent::park`). The same `goto` on that very frame
    /// carries on with it, rather than replanning from wherever a wake caught
    /// the body -- in the air, mid-jump, there is nothing to plan from.
    pub(crate) parked: Option<(u32, V3, path::Path)>,
    /// The creature's scripted hunter, kept watching every frame so that
    /// `do auto` picks up with its memory of the last quarter second.
    pub(crate) hunter: Option<hunt::Hunter>,
    over: Option<String>,
    /// The Novice's carry and the wreck (`start underfall novice`).
    pub(crate) camp: Option<loot_c::Camp>,
    /// The morph in the wreck (`start .. morph`).
    pub(crate) morph: Option<morph::Play>,
    /// Frames this command has run, for event offsets.
    ran: u32,
    /// The harness's own climber for `climb course` (`seam.rs`). **Never a
    /// tester's**: it knows the climb's table, so it shows the way.
    pub(crate) pilot: bool,
    /// The jumps are the tester's own: no `climb`, and `go` only walks.
    pub(crate) hands: bool,
    /// The jumps made by `hop` since `start`.
    pub(crate) hops: Vec<hop::Rec>,
    pub(crate) riding: hop::Riding,
    /// The review strip: every run's pictures (`strip.rs`).
    pub(crate) strip: strip::Strip,
    /// Frames stepped since the session began, for knowing whether a line ran time.
    pub(crate) stepped: u64,
}

impl Default for Session {
    fn default() -> Session {
        Session::new()
    }
}

/// Where `start shelf` stands the fighter: the climb-out, map metres (x, y, z).
const SHELF_AT: (f32, f32, f32) = (-24.0, 190.0, 574.0);

/// Where `start underfall_lake` floats the fighter, and where the Brackenmaw
/// wades in after them, 11 m off: `x`, `z` of the map, the deep of the lake.
const LAKE_AT: (f32, f32) = (0.0, 396.0);
const LAKE_MAW: (f32, f32) = (0.0, 385.0);
/// The same, twenty-six metres off (`start underfall_range`): there is water
/// to throw a shot across before it arrives.
const RANGE_MAW: (f32, f32) = (0.0, 370.0);
/// Where `start underfall_deep` floats the fighter, and the three bred
/// swimmers it puts some twenty metres off: kind, `x`, `z`.
const DEEP_AT: (f32, f32) = (0.0, 420.0);
const DEEP_THREE: [(usize, f32, f32); 3] = [(4, -9.0, 440.0), (5, 1.0, 443.0), (20, 11.0, 440.0)];
/// The hung stone `start underfall_stones` stands them on (`x`, `z`), read from
/// the course so that it follows the stone: of the floating stands over the
/// plunge pool's deep water, the highest under the lookout.
fn stone_over_the_pool(w: &World) -> (f32, f32) {
    use sim::underfall::course::{Sort, course};
    let (o, ground) = (w.map_origin(), w.terrain());
    let deep = |at: (i32, i32)| {
        let (x, z) = (Fx::ratio(at.0, 100).sub(o.x), Fx::ratio(at.1, 100).sub(o.z));
        ground
            .water_depth_at(sim::atlas::lower_land(x, z))
            .is_some_and(|d| d.raw() >= sim::tuning::water_swim_from().raw())
    };
    let c = course();
    // The one-minute climb's stones are low until its first slab.
    let low = if sim::underfall::seam::LAID { 400 } else { 900 };
    c.stands
        .iter()
        .filter(|s| matches!(s.sort, Sort::Float) && (low..2300).contains(&s.top) && deep(s.at))
        .max_by_key(|s| s.top)
        .map_or((0.0, 0.0), |s| {
            (s.at.0 as f32 / 100.0, s.at.1 as f32 / 100.0)
        })
}
/// Within this of a body, in metres, `look at` it looks as a swing does
/// ([`Session::close_look`]), not down at the floor under it.
const CLOSE_LOOK: f32 = 4.0;

/// The longest `raw` waits for the hand to finish turning before an attack,
/// frames: half a turn, and a little.
const TURN_FIRST: u32 = 10;

/// `start underfall_climb` asks for the ground from under this height, m.
const APRON_UNDER: f32 = 4.0;
/// Where `start underfall_shore` stands them on dry land, and the Brackenmaw
/// comes at them from, 26 m off.
const SHORE_AT: (f32, f32) = (-6.0, 260.0);
const SHORE_MAW: (f32, f32) = (-6.0, 234.0);
/// Where `start underfall_plain` stands them: on the turf, two or three bred
/// creatures of the land 20 to 30 m ahead, where they live.
const PLAIN_AT: (f32, f32) = (-46.0, 181.0);
/// Where `start underfall_hill` stands them: the last step of the builder's
/// hill's front way (`spray::WAYS`), facing the hilltop.
const HILL_AT: (f32, f32) = (-162.3, 398.7);
/// The same with the low hill (`layout::CRAG_LAID` off): the last and highest
/// of the builder's set stones (`perch::SET`), facing the standing stone.
const LOW_HILL_AT: (f32, f32) = (-193.0, 352.0);
/// Where `start underfall_root` stands them: the low end of the great trunk's long root,
/// clear of the water, facing the trunk (`sim::underfall::root::ROOTS`).
const ROOT_AT: (f32, f32) = (-112.0, 637.6);

/// The most frames `start underfall_walk` lets the first take take (it takes
/// about 9,000: two and a half minutes).
const WALK_CAP: u32 = 20_000;

impl Session {
    pub fn new() -> Session {
        let start = Start {
            classes: [Class::Champion; MAX_PLAYERS],
            hunt: None,
            arena: None,
            temper: 0,
            seats: 1,
            draft: false,
            dev: false,
            scene: None,
        };
        let w = start.world();
        let tape = Tape::begin(&w, BUILD);
        let books = regions::Ledger::for_tape(&tape, &w, false);
        Session {
            w,
            tape,
            books,
            class: Class::Champion,
            scn: String::new(),
            started: false,
            aim: 0,
            pitch: 0,
            want: (0, 0),
            gov: [Governor::new(); 2],
            governed: 0,
            shots: PathBuf::from("shots"),
            picture: false,
            replaying: false,
            scene_words: false,
            passing: true,
            scene_ms: 0.0,
            fall_log: Vec::new(),
            chain: Chain::default(),
            progress: Progress::default(),
            hp0: 0,
            wake: Kind::Hit.bit()
                | Kind::Windup.bit()
                | Kind::Heard.bit()
                | Kind::New.bit()
                | Kind::Seen.bit()
                | Kind::Kill.bit()
                | Kind::Dead.bit()
                | Kind::Fell.bit()
                | Kind::Won.bit()
                | Kind::Task.bit()
                | Kind::Loot.bit()
                | Kind::Done.bit()
                | Kind::Stuck.bit()
                | Kind::Cap.bit(),
            windup_within: 10.0,
            pilot: false,
            hands: false,
            hops: Vec::new(),
            riding: hop::Riding::default(),
            heard: Vec::new(),
            bolted: false,
            stopped_kinds: Vec::new(),
            hostile_kinds: Vec::new(),
            last_seen: Vec::new(),
            lure_reached: Vec::new(),
            lure_seen: Vec::new(),
            lure_points: Vec::new(),
            sight_round: false,
            screen: None,
            side: Vec::new(),
            newcomers: Vec::new(),
            max_hp: Vec::new(),
            intent: None,
            held: None,
            did: None,
            mem: Default::default(),
            bot_air: false,
            bot_spent: Vec::new(),
            bot_swim: None,
            bot_across: None,
            skill: hand::Skill::default(),
            clumsy: hand::Clumsy::default(),
            bot_wet: (0, 0),
            parked: None,
            hunter: None,
            over: None,
            camp: None,
            morph: None,
            ran: 0,
            strip: Default::default(),
            stepped: 0,
        }
    }

    /// The world, to read.
    /// Is this point on the screen now, and not behind anything: the
    /// simulation's own `aim::in_view` from the look the hand has sent.
    pub fn sees(&self, point: V3) -> bool {
        self.visible(point)
    }

    /// Stand the fighter's feet on a map point (metres), for tests of what
    /// the tool tells of a place: the world is changed, the tape is not.
    #[doc(hidden)]
    pub fn stand_at(&mut self, x: f32, y: f32, z: f32) {
        let o = self.w.map_origin();
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        self.w.players[0].pos = V3::new(f(x), f(y), f(z)).sub(o);
    }

    /// Switch the harness's climber on (`seam.rs`): tests and
    /// `examples/skill_course.rs` only. No command of a tester's does this.
    #[doc(hidden)]
    pub fn pilot(&mut self, on: bool) {
        self.pilot = on;
    }

    /// `--hands`: the jumps are the tester's own.
    pub fn set_hands(&mut self, on: bool) {
        self.hands = on;
    }

    /// The text of `help` for this session.
    pub fn help(&self) -> String {
        let cut = match self.morph.as_ref() {
            Some(p) => Some(if self.camp.is_some() { 'b' } else { p.tag() }),
            None => self.camp.is_some().then_some('n'),
        };
        let help = help_for(cut);
        if self.screen_on() {
            return self.screen_help(&help, &help_for(Some(' ')));
        }
        if self.hands { hands_help(&help) } else { help }
    }

    pub fn world(&self) -> &World {
        &self.w
    }

    /// The world, to change, for tests that need an end the fight would take
    /// minutes to reach (a creature at zero, a fighter down). The tape is not
    /// told.
    #[doc(hidden)]
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.w
    }

    /// The Meadow, to read: the distant herds the quick eye and `obs` list
    /// (`sim::meadow`; confirmed every frame here).
    pub fn meadow(&self) -> &sim::meadow::Meadow {
        self.books.meadow()
    }

    /// Where every animal of the place is, in the map's metres, with the id
    /// `obs` calls it: bodies in the world and records in the Meadow alike.
    /// For tests and tools that ask the truth the listing is held to.
    pub fn animals(&self) -> Vec<(usize, (f32, f32))> {
        let (w, m) = (&self.w, self.meadow());
        let o = w.map_origin();
        let f = |x: sim::fixed::Fx| x.to_f32_for_render();
        let sp = w.critters.sp();
        let mut out: Vec<(usize, (f32, f32))> = Vec::new();
        for (i, c) in w.critters.iter().enumerate() {
            if c.present() && c.alive() {
                let p = c.body(sp).middle();
                out.push((
                    eye::id_of_critter(w, m, i),
                    (f(p.x) + f(o.x), f(p.z) + f(o.z)),
                ));
            }
        }
        for (i, r) in m.animals[..m.n].iter().enumerate() {
            if m.is_record(r, w.frame) {
                let (x, z) = m.drawn(i, w.frame);
                out.push((r.id as usize, (x as f32 / 100.0, z as f32 / 100.0)));
            }
        }
        out
    }

    /// The tape so far, finished on the frame the world is at.
    pub fn tape(&self) -> Tape {
        let mut t = self.tape.clone();
        t.finish(&self.w);
        t
    }

    // ------------------------------------------------------------------
    // Scenarios
    // ------------------------------------------------------------------

    fn list(&self) -> String {
        let mut out = String::from("fights (tier): ");
        let fights: Vec<String> = TIERS
            .iter()
            .filter(|(n, _)| sim::species::named(n).is_some())
            .map(|(n, t)| {
                if *t == 0 {
                    n.to_string()
                } else {
                    format!("{n}({t})")
                }
            })
            .collect();
        out.push_str(&fights.join(" "));
        // No scripted hunter plays in `--sight screen`.
        let screen = self.screen_on();
        out.push_str(if screen {
            "\nspecies (id name): "
        } else {
            "\nspecies (id name, * = has a hunter plan for `do auto`): "
        });
        let species: Vec<String> = sim::species::all()
            .map(|s| {
                format!(
                    "{} {}{}",
                    s.id.0,
                    s.slug(),
                    if !screen && hunt::plans::card(s.id).is_some() {
                        "*"
                    } else {
                        ""
                    }
                )
            })
            .collect();
        out.push_str(&species.join(", "));
        out.push_str("\narenas: ");
        let arenas: Vec<String> = sim::arena::all().map(|a| a.slug()).collect();
        out.push_str(&arenas.join(" "));
        out.push_str("\nhall: <class>'s tutorial (start hall champion)\nclasses: ");
        let classes: Vec<String> = sim::class::ALL_CLASSES
            .iter()
            .map(|c| sim::replay::class_slug(*c))
            .collect();
        out.push_str(&classes.join(" "));
        out.push_str(
            "\nstart gnawers champion  = the tier-one pack fight\nstart hunt <species id|name> <arena> [class]  = any species in any arena\nstart underfall <class>  = the Underfall with the hunt already under way\nstart underfall novice  = the Underfall as a Novice with a wreck to loot: `take`, `gear`, `use`\nstart underfall top novice  = the same, on the last stone of the climb up the fall: walk to the relief captain, hear him out, `take`\nstart underfall morph  = the Underfall with a morph at heel and parts in the wreck: `bag`, `feed <n>`, `morph`\nstart underfall novice morph  = a Recruit at the wreck\nstart shelf <class>  = the Underfall with the Shelf's lures, standing at the climb-out facing west\nstart harrowgate <class>  = arrive in camp with a class already taken\nstart underfall_walk <class>  = the same place and spawn after the Brackenmaw has fed: it rests at its den, the herd grazes\nstart underfall_lake <class>  = the Underfall, swimming in its lake\nstart underfall_range <class>  = the Underfall, swimming in its lake, elsewhere\nstart underfall_deep <class>  = the Underfall, swimming further out in its lake\nstart underfall_climb <class>  = the Underfall, on dry land\nstart underfall_stones novice  = the Underfall, on a stone by the fall\nstart underfall_hill novice  = the Underfall, on a hillside\nstart underfall_root novice  = the Underfall, at the edge of its lake\nstart underfall_shore <class>  = the Underfall, on the open ground\nstart underfall_plain <class>  = the Underfall, on the open ground, elsewhere",
        );
        out
    }

    /// `skill [<0-100>] [seed <n>]`: how clumsy the bot's hand is (`hand.rs`); alone, what it is.
    fn skill_cmd(&mut self, args: &[&str]) -> String {
        match hand::Skill::parse(args) {
            Ok((level, seed)) => {
                if let Some(l) = level {
                    self.skill.level = l;
                }
                if let Some(s) = seed {
                    self.skill.seed = s;
                }
                format!(
                    "skill {} seed {}: the bot's hand ({})",
                    self.skill.level,
                    self.skill.seed,
                    if self.skill.level >= 100 {
                        "perfect"
                    } else {
                        "it mistimes jumps, drifts, loses a run-up, as a person does; the same seed plays the same"
                    }
                )
            }
            Err(e) => err("usage", e, "skill <0-100> [seed <n>]"),
        }
    }

    fn start(&mut self, args: &[&str]) -> String {
        // `skill <n>` and `seed <n>` among a start's words are the setting, not the scenario.
        let mut rest: Vec<&str> = Vec::new();
        let mut set: Vec<&str> = Vec::new();
        let mut i = 0;
        while i < args.len() {
            if matches!(args[i], "skill" | "seed") && i + 1 < args.len() {
                set.extend(&args[i..i + 2]);
                i += 2;
            } else {
                rest.push(args[i]);
                i += 1;
            }
        }
        if !set.is_empty() {
            let mut words: Vec<&str> = Vec::new();
            for w in &set {
                if *w != "skill" {
                    words.push(w);
                }
            }
            if let Err(e) = hand::Skill::parse(&words).map(|(l, s)| {
                if let Some(l) = l {
                    self.skill.level = l;
                }
                if let Some(s) = s {
                    self.skill.seed = s;
                }
            }) {
                return err("usage", e, "start <scn> [class] [skill <0-100>] [seed <n>]");
            }
        }
        let args = &rest[..];
        let usage = "start <scn> [class] | start hunt <species id|name> <arena> [class]";
        // The Recruit start is a Story setup, outside the six wire classes.
        // Preserve the old novice spellings for recorded walks.
        // `start underfall morph` (`morph-y` the name of the cut it came from).
        let recruit_word = |word: &str| {
            matches!(word, "novice" | "novice-c")
                || (args.first() == Some(&"underfall") && matches!(word, "recruit" | "recruit-c"))
                || (matches!(
                    args.first(),
                    Some(
                        &("recruit_camp"
                            | "recruit_arrival"
                            | "recruit_plate"
                            | "recruit_hunt"
                            | "recruit_hunt_half"
                            | "recruit_hunt_quarter"
                            | "recruit_hunt_tenth"
                            | "recruit_hunt_bare")
                    )
                ) && word == "recruit")
        };
        let recruit = args.iter().any(|word| recruit_word(word));
        let morph_on = args.contains(&"morph") || args.contains(&"morph-y");
        // `start underfall top novice`: at the last stone of the climb.
        let top = args.contains(&"top");
        let args: Vec<&str> = args
            .iter()
            .copied()
            .filter(|a| !recruit_word(a) && !matches!(*a, "morph" | "morph-y" | "top"))
            .collect();
        let args = &args[..];
        let Some(&scn) = args.first() else {
            return err("usage", "start what?", usage);
        };
        let class_at = |at: usize| -> Result<Class, String> {
            match args.get(at) {
                Some(c) => sim::replay::class_named(c)
                    .ok_or_else(|| err("no_class", format!("no class `{c}`"), "`list` names them")),
                None => Ok(Class::Champion),
            }
        };
        let mut start = Start {
            classes: [Class::Champion; MAX_PLAYERS],
            hunt: None,
            arena: None,
            temper: 0,
            seats: 1,
            draft: false,
            dev: false,
            scene: None,
        };
        let class;
        let mut walk = false;
        let mut shelf = false;
        let mut lake = None;
        let mut deep = false;
        let mut stones = false;
        let mut hill = false;
        let mut root = false;
        let mut shore = false;
        let mut plain = false;
        let mut apron = false;
        let label = if scn == "hall" {
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            let Some(t) = sim::tutorial::for_class(class) else {
                return err(
                    "no_hall",
                    format!("{} has no tutorial hall", class.name()),
                    "try champion, reaver, elementalist, blood, dual",
                );
            };
            start.arena = Some(t.arena);
            "hall".to_string()
        } else if scn == "hunt" {
            let (Some(&sp), Some(&place)) = (args.get(1), args.get(2)) else {
                return err("usage", "hunt wants a species and an arena", usage);
            };
            let species = match sp.parse::<u32>() {
                Ok(n) if n > 127 => {
                    return err(
                        "no_species",
                        format!("id {n} is out of range"),
                        "ids run 0-127; `list` shows the ones the sim knows",
                    );
                }
                Ok(n) => match sim::species::lookup(sim::species::SpeciesId(n as u8)) {
                    Some(s) => s,
                    None => {
                        return err(
                            "no_species",
                            format!("the sim has no species {n}"),
                            "`list` shows the ones it knows",
                        );
                    }
                },
                Err(_) => match sim::species::named(sp) {
                    Some(s) => s,
                    None => {
                        return err(
                            "no_species",
                            format!("no species `{sp}`"),
                            "a name or an id; `list` shows both",
                        );
                    }
                },
            };
            let Some(arena) = sim::arena::named(place) else {
                return err(
                    "no_arena",
                    format!("no arena `{place}`"),
                    "`list` names them",
                );
            };
            class = match class_at(3) {
                Ok(c) => c,
                Err(e) => return e,
            };
            start.hunt = Some(species.id);
            start.arena = Some(arena.id);
            format!("hunt {} {}", species.slug(), arena.slug())
        } else if scn == "harrowgate" || scn == "harrowgate_hunt" {
            if recruit || top || morph_on || args.len() > 2 {
                return err(
                    "usage",
                    "camp starts after the first job",
                    "start harrowgate [class]",
                );
            }
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            let Some(camp) = hunt::bred::harrowgate(class) else {
                return err(
                    "no_class",
                    "choose a first job",
                    "start harrowgate champion",
                );
            };
            start = camp;
            "place harrowgate".to_string()
        } else if matches!(
            scn,
            "recruit_hunt" | "recruit_hunt_half" | "recruit_hunt_quarter" | "recruit_hunt_tenth"
        ) {
            // The Recruit as the owner plays them: from the wreck, the spear
            // taken there, up at the captain and away with the column
            // (`road_to_camp`), then beside the roadside hunter.
            if top || morph_on || args.len() > 1 {
                return err("usage", "a Recruit's camp start takes no more", usage);
            }
            class = Class::Recruit;
            start.arena = Some(sim::arena::ArenaId::UNDERFALL);
            "the Recruit at the roadside hunter".to_string()
        } else if matches!(
            scn,
            "recruit_camp"
                | "recruit_arrival"
                | "recruit_hunt_bare"
                | "recruit_hunter"
                | "recruit_plate"
        ) {
            // The Recruit in Harrowgate as the summit leaves it, or on a camp
            // hunter's mark with the plate (`sim::harrow::start`). Since the
            // camp line carries the kit, `recruit_camp` holds the spear;
            // `recruit_hunt_bare` keeps the empty hands it always had.
            let hunter = scn == "recruit_hunter";
            // `recruit_plate`: the plate already in hand, standing on the herd's ground where
            // the hunt was won, for the walk back (the way back is what it measures).
            let plate = scn == "recruit_plate";
            if top || morph_on || args.len() > 1 + usize::from(hunter) {
                return err("usage", "a Recruit's camp start takes no more", usage);
            }
            class = Class::Recruit;
            start = if hunter {
                match class_at(1) {
                    Ok(c) if args.len() == 2 && sim::harrow::camp::hunter_of(c).is_some() => {
                        sim::harrow::start::recruit_with_plate_start(c)
                    }
                    Ok(_) => {
                        return err(
                            "no_class",
                            "choose whose mark the Recruit stands on",
                            "start recruit_hunter champion",
                        );
                    }
                    Err(e) => return e,
                }
            } else if plate {
                sim::harrow::start::recruit_with_plate_start(Class::Champion)
            } else if scn == "recruit_arrival" {
                sim::harrow::start::recruit_arrival_start()
            } else if scn == "recruit_hunt_bare" {
                sim::harrow::start::recruit_camp_start_bare()
            } else {
                sim::harrow::start::recruit_camp_start()
            };
            match scn {
                "recruit_hunter" => "the Recruit at the hunter with the plate",
                "recruit_plate" => "the Recruit with the plate, on the herd's ground",
                "recruit_arrival" => "the Recruit on the east rise, a first crossing's arrival",
                "recruit_hunt_bare" => "the Recruit at the roadside hunter, bare-handed",
                _ => "the Recruit in camp",
            }
            .to_string()
        } else if scn == "underfall_walk" {
            // The Underfall as a second visit: the same place and spawn, the
            // Brackenmaw's first take already over (`after_the_take`).
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            let Some(arena) = sim::arena::named("underfall") else {
                return err("no_arena", "no arena `underfall`", "`list` names them");
            };
            start.arena = Some(arena.id);
            walk = true;
            "place underfall_walk".to_string()
        } else if matches!(
            scn,
            "underfall_lake"
                | "underfall_range"
                | "underfall_deep"
                | "underfall_stones"
                | "underfall_climb"
                | "underfall_hill"
                | "underfall_root"
                | "underfall_shore"
                | "underfall_plain"
        ) {
            // The Underfall from the middle of its water, or from a stone
            // over it: what a walk from the spawn seldom gets to.
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            let Some(arena) = sim::arena::named("underfall") else {
                return err("no_arena", "no arena `underfall`", "`list` names them");
            };
            start.arena = Some(arena.id);
            lake = match scn {
                "underfall_lake" => Some(LAKE_MAW),
                "underfall_range" => Some(RANGE_MAW),
                _ => None,
            };
            deep = scn == "underfall_deep";
            stones = scn == "underfall_stones";
            hill = scn == "underfall_hill";
            root = scn == "underfall_root";
            shore = scn == "underfall_shore";
            plain = scn == "underfall_plain";
            apron = scn == "underfall_climb";
            // Its own name says what is ahead; the reply does not.
            if apron {
                "place underfall".to_string()
            } else {
                format!("place {scn}")
            }
        } else if scn == "shelf" {
            // The Underfall with the Shelf's lures on top, the fighter at the
            // climb-out, on the roof, looking west at the mountain.
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            let Some(arena) = sim::arena::named("underfall") else {
                return err("no_arena", "no arena `underfall`", "`list` names them");
            };
            start.arena = Some(arena.id);
            shelf = true;
            "place shelf".to_string()
        } else if sim::species::named(scn).is_none()
            && let Some(arena) = sim::arena::named(scn)
        {
            // A place on its own, with whatever lives there: `start underfall`.
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            start.arena = Some(arena.id);
            format!("place {}", arena.slug())
        } else {
            let Some(sp) = sim::species::named(scn) else {
                return err(
                    "no_scenario",
                    format!("no scenario `{scn}`"),
                    "`list`; or `start hunt <species> <arena>`",
                );
            };
            class = match class_at(1) {
                Ok(c) => c,
                Err(e) => return e,
            };
            start.hunt = Some(sp.id);
            scn.to_string()
        };
        if top && !start.arena.is_some_and(sim::underfall::is) {
            return err("usage", "only the Underfall has a `top` start", usage);
        }
        let in_camp = start.scene.is_some();
        let armed = matches!(
            scn,
            "recruit_hunt" | "recruit_hunt_half" | "recruit_hunt_quarter" | "recruit_hunt_tenth"
        );
        let recruit = recruit || armed || in_camp && class == Class::Recruit;
        if !in_camp {
            start.classes = [class; MAX_PLAYERS];
        }
        // Match Story even in the frame before the Novice word lays the gear.
        if recruit && start.arena == Some(sim::arena::ArenaId::UNDERFALL) {
            start.classes[0] = Class::Recruit;
        }
        let start = start.tidied();
        self.w = start.world();
        self.tape = Tape::begin(&self.w, BUILD);
        if in_camp {
            // A Yard alone reopens a lesson. Keep the actual camp arrival
            // (class, companion and hunt) for both replay and region books.
            self.tape.start = start;
        }
        self.books = regions::Ledger::for_tape(&self.tape, &self.w, false);
        if top {
            self.stand_at_the_top();
        }
        if walk && !self.after_the_take() {
            return err(
                "no_walk",
                "the Brackenmaw never fed and came home",
                "`start underfall` is the place with the hunt under way",
            );
        }
        // From here the armed start is in camp too, by the road.
        let travelled = if armed {
            match self.road_to_camp() {
                Ok(camp) => Some(camp),
                Err(why) => return err("no_road", why, "`start recruit_hunt_bare`"),
            }
        } else {
            None
        };
        let in_camp = in_camp || armed;
        let mut label = if armed {
            format!(
                "{label}, {} in hand",
                loot_c::weapon_word(self.w.players[0].kit)
            )
        } else {
            label
        };
        let by_the_hunter = matches!(
            scn,
            "harrowgate_hunt"
                | "recruit_hunt"
                | "recruit_hunt_half"
                | "recruit_hunt_quarter"
                | "recruit_hunt_tenth"
                | "recruit_hunt_bare"
        );
        if by_the_hunter {
            // A placed start: the camp's world untouched, the fighter beside
            // the roadside hunter (2 m east of the witness, so the marker
            // and the line are in range), facing west over the rise.
            let at = self.w.harrow_witness().add(self.w.map_origin());
            self.stand_facing_in(
                (at.x.to_f32_for_render() + 2.0, at.z.to_f32_for_render()),
                at.y.to_f32_for_render() + 3.0,
                [-65536, 0],
            );
            // What is left of the bar: one part in this many.
            let left = match scn {
                "recruit_hunt_half" => Some((2, "half")),
                "recruit_hunt_quarter" => Some((4, "a quarter")),
                "recruit_hunt_tenth" => Some((10, "a tenth")),
                _ => None,
            };
            if let Some((part, word)) = left {
                if let Err(why) = self.fall_to(part) {
                    return err("no_road", why, "`start recruit_hunt`");
                }
                label.push_str(&format!(", at {word} health"));
            }
        }
        if shelf {
            // Not on the tape (a placed start): the climb-out, feet at 190.0 (the roof; 0.2 over it the planner finds no landing on the first frame),
            // facing west (-x), so the mountain is ahead.
            self.stand_at(SHELF_AT.0, SHELF_AT.1, SHELF_AT.2);
            let p = &mut self.w.players[0];
            p.facing = V3::new(Fx::from_raw(-65536), Fx::ZERO, Fx::ZERO);
            p.vel = V3::new(Fx::ZERO, Fx::ZERO, Fx::ZERO);
            // Standing, not dropped: the planner will not plan from the air.
            p.grounded = true;
        }
        if let Some(from) = lake {
            self.stand_in_the_lake(from);
        }
        if shore {
            self.stand_facing_in(SHORE_AT, 60.0, [0, -65536]);
            self.bring_the_maw(SHORE_MAW);
        }
        if plain {
            self.stand_facing_in(PLAIN_AT, 60.0, [0, 65536]);
        }
        if deep && !self.stand_in_the_deep() {
            return err(
                "no_deep",
                "the lake's three swimmers did not wake",
                "`start underfall_lake`",
            );
        }
        if apron {
            // The dry land at the fall's foot, facing the way somebody
            // arrives across the pit.
            let a = sim::underfall::layout::APRON;
            let at = (a.x as f32 / 100.0, a.z as f32 / 100.0);
            self.stand_facing_in(at, APRON_UNDER, [0, 65536]);
        }
        if stones {
            let at = stone_over_the_pool(&self.w);
            self.stand_facing_in(at, 23.5, [0, 65536]);
        }
        if hill && sim::underfall::layout::CRAG_LAID {
            self.stand_facing_in(HILL_AT, 82.0, [65536, 0]);
        } else if hill {
            self.stand_facing_in(LOW_HILL_AT, 46.0, [0, 65536]);
        }
        if root {
            self.stand_facing_in(ROOT_AT, 8.0, [-65536, 0]);
        }
        self.class = self.w.players[0].class;
        self.camp = travelled.or_else(|| {
            if !recruit {
                return None;
            }
            let mut camp = loot_c::Camp::wake(&self.w);
            if in_camp {
                // Awake already, and the wreck is two days behind.
                camp.word();
            }
            Some(camp)
        });
        self.morph = (morph_on || in_camp && self.w.morphs[0].has).then(|| {
            if in_camp {
                morph::Play::at_camp(&self.w)
            } else if recruit {
                morph::Play::waiting(&self.w, true)
            } else {
                morph::Play::wake(&self.w, true)
            }
        });
        self.scn = label.clone();
        self.started = true;
        self.progress = Progress::default();
        self.heard.clear();
        self.bolted = false;
        self.stopped_kinds.clear();
        self.hostile_kinds.clear();
        self.last_seen.clear();
        self.mem = Default::default();
        self.bot_air = false;
        self.bot_spent.clear();
        self.bot_swim = None;
        self.bot_across = None;
        self.bot_wet = (0, 0);
        self.lure_reached.clear();
        self.lure_seen.clear();
        if self.screen_on() {
            self.set_screen(true);
        }
        self.intent = None;
        self.held = None;
        self.did = None;
        self.gov = [Governor::new(); 2];
        self.governed = 0;
        self.hunter = self.fresh_hunter();
        self.begin_strip();
        self.over = None;
        self.ran = 0;
        // The opening look is the game's: along the fighter's facing, level
        // (`Look::default` in the game's main.rs turns to nothing -- not to the
        // creature, which may be behind a rock or off to a side).
        self.face_arrival();
        if scn == "recruit_plate" {
            // Where the hunt was won (the plate lies at about -183,64), looking back at
            // the fallen animal's ground, west.
            let at = self.w.harrow_witness().add(self.w.map_origin());
            self.stand_facing_in((-185.0, 62.0), at.y.to_f32_for_render() + 3.0, [-65536, 0]);
            self.aim = 0x8000;
            self.want = (self.aim, 0);
        }
        if by_the_hunter {
            // West over the rise, as it was stood: `face_arrival` turns an
            // arrival to the teacher, whose back this start is to.
            self.aim = 0x8000;
            self.want = (self.aim, 0);
        }
        self.max_hp = self
            .w
            .monsters
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.map(|m| (Ent::Monster(i), m.health)))
            .collect();
        // A hall's dummy is stood up by the first frame. **And a top start
        // plays one**: asked to `go` before any frame had been played, the bot
        // walked off round the plateau instead of to the place named (seen
        // 2026-12-22); one frame of standing there cures it, and wakes the
        // Novice.
        if scn == "hall" || top || stones || hill || root {
            self.raw(0, 2, false, None);
            self.ran = 0;
            self.heard.clear();
        }
        self.chain.need_obs = true;
        // With a picture the reply's obs follows and carries the words itself.
        let scene = if self.picture {
            String::new()
        } else {
            self.scene_text()
        };
        // The dying hunter's first words are said as the eyes open.
        let first_order = self
            .camp
            .as_mut()
            .and_then(|c| c.hear(&self.w))
            .map_or(String::new(), |said| {
                format!("\n{}: \"{}\"", said.who, said.says)
            });
        let opening = format!(
            "started {label}{} (frame {}). Time is stopped until step/raw/do/watch.{}{}{}{scene}",
            if in_camp && recruit {
                // The label says who it is.
                String::new()
            } else if recruit {
                format!(" {}", Class::Recruit.name())
            } else {
                format!(" {}", class.name())
            },
            if armed { self.w.frame } else { 0 },
            // Walkers took the blue figure in front of the camera for a pillar,
            // a creature, or whatever stood behind it (2026-12-23).
            if self.picture {
                " In the pictures the blue figure is you, seen from behind."
            } else {
                ""
            },
            self.camp_waking(),
            first_order,
        );
        if self.sight_round {
            let round = self.round_lines();
            return format!("{opening}\n{round}");
        }
        opening
    }

    /// **Stand the player on the last stone of the climb, facing the rock**
    /// (`start underfall top`), so the top can be tried without the climb. On
    /// the tape as an event, so a saved tape replays.
    fn stand_at_the_top(&mut self) {
        let exit = sim::underfall::course::course().exit.solid();
        let o = self.w.map_origin();
        let mid = |a: Fx, b: Fx| Fx::from_raw((a.raw() + b.raw()) / 2);
        let at = V3::new(
            mid(exit.min.x, exit.max.x),
            exit.max.y,
            mid(exit.min.z, exit.max.z),
        )
        .sub(o);
        let to = sim::underfall::camp::at(sim::underfall::camp::FIRE)
            .sub(o)
            .sub(at);
        let flat = V3::new(to.x, Fx::ZERO, to.z).normalized();
        let stand = sim::replay::Event::Stand {
            seat: 0,
            at: [at.x.raw(), at.y.raw(), at.z.raw()],
            facing: [flat.x.raw(), flat.z.raw()],
        };
        self.tape.note(self.w.frame, stand);
        stand.apply(&mut self.w);
    }

    /// **Float the player in the lake with the Brackenmaw wading in after
    /// them** (`start underfall_lake`, and from further off `underfall_range`). Not on the tape, as `shelf` is not: it
    /// sets the creature. It is struck and its chase cooling, which is the one
    /// way it comes this far from its den (`tests/maw_swims.rs`).
    fn stand_in_the_lake(&mut self, from: (f32, f32)) {
        self.float_at(LAKE_AT, -1);
        self.bring_the_maw(from);
    }

    /// The Brackenmaw at a place of the map, hunting: struck, and its chase
    /// not yet run out.
    fn bring_the_maw(&mut self, from: (f32, f32)) {
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        let o = self.w.map_origin();
        let (x, z) = (f(from.0).sub(o.x), f(from.1).sub(o.z));
        let y = self
            .w
            .terrain()
            .ground_under(V3::new(x, Fx::from_int(60), z));
        if let Some(m) = self.w.monsters[0].as_mut() {
            m.pos = V3::new(x, y, z);
            m.yaw = Fx::ratio(1, 4);
            m.health -= 1;
            m.pursuit.cool = 36000;
        }
    }

    /// Float the player at a map point of the lake, facing up it (`way` 1, to
    /// the fall) or down it (-1).
    fn float_at(&mut self, (x, z): (f32, f32), way: i32) {
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        let o = self.w.map_origin();
        let (x, z) = (f(x).sub(o.x), f(z).sub(o.z));
        if let Some((surface, _)) =
            sim::water::column(&self.w.terrain(), sim::atlas::lower_land(x, z))
        {
            let p = &mut self.w.players[0];
            p.pos = V3::new(x, surface.sub(sim::tuning::water_float()), z);
            p.vel = V3::ZERO;
            p.grounded = false;
            p.fall_over = p.pos.y;
            p.facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(way));
        }
    }

    /// **Float the player in the deep with three bred swimmers twenty metres
    /// off** (`start underfall_deep`): a fight a shot can be thrown at range
    /// in, which nothing in the lake's middle offers by itself. The three are
    /// woken by their homes and brought. Not on the tape, as `shelf` is not.
    fn stand_in_the_deep(&mut self) -> bool {
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        let o = self.w.map_origin();
        let me = self.w.players[0];
        // Each is woken at its own lair, wherever that is, and put in the deep
        // as it woke.
        let mut three = [sim::breed::world::Live::EMPTY; 3];
        for ((kind, x, z), l) in DEEP_THREE.into_iter().zip(&mut three) {
            let (hx, hz) = sim::breed::homes::home(kind);
            let (hx, hz) = (Fx::from_int(hx).sub(o.x), Fx::from_int(hz).sub(o.z));
            let y = self.w.terrain().ground_under(V3::new(hx, me.pos.y, hz));
            self.w.players[0].pos = V3::new(hx, y, hz);
            for _ in 0..3 {
                self.w.advance([Input::default(); 2]);
            }
            let Some(slot) = self.w.bred.slot_of(kind) else {
                return false;
            };
            *l = self.w.bred.live[slot];
            let (x, z) = (f(x).sub(o.x), f(z).sub(o.z));
            let y = sim::water::column(&self.w.terrain(), sim::atlas::lower_land(x, z))
                .map_or(Fx::ZERO, |(top, _)| top);
            (l.x, l.y, l.z) = (x.raw(), y.sub(Fx::ONE).raw(), z.raw());
        }
        let live = &mut self.w.bred.live;
        *live = [sim::breed::world::Live::EMPTY; sim::breed::world::LIVE];
        live[..3].copy_from_slice(&three);
        self.w.players[0] = me;
        self.float_at(DEEP_AT, 1);
        true
    }

    /// **Stand the player at a place of the map**, on the highest thing under
    /// `under`, facing the way given: the fall from the stones, the next step
    /// from the hillside (`start underfall_stones`, `underfall_hill`). On the
    /// tape as an event.
    fn stand_facing_in(&mut self, at: (f32, f32), under: f32, facing: [i32; 2]) {
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        let o = self.w.map_origin();
        let (x, z) = (f(at.0).sub(o.x), f(at.1).sub(o.z));
        // The stones ask from under the lookout's top (24 m), so it is the
        // stone and nothing over it.
        let y = self
            .w
            .terrain()
            .ground_under(V3::new(x, f(under).sub(o.y), z));
        let stand = sim::replay::Event::Stand {
            seat: 0,
            at: [x.raw(), y.raw(), z.raw()],
            facing,
        };
        self.tape.note(self.w.frame, stand);
        stand.apply(&mut self.w);
    }

    /// **The Recruit's road to Harrowgate, with the spear**: awake at the
    /// wreck, the spear taken from what the wagon threw, the captain heard out
    /// at the top and left with (`wreck::Camp`: the words a player's `X` sends),
    /// so what arrives is what `Travel` makes of a real Recruit. Only the walks
    /// between are skipped, each by a `Stand` on the tape; every frame is on
    /// the tape too, from the ordinary `underfall` start, so it replays. The
    /// world is left in Harrowgate on the road in.
    fn road_to_camp(&mut self) -> Result<loot_c::Camp, String> {
        use sim::salvage::{Piece, Weapon};
        use sim::underfall::camp;
        let mut talk = loot_c::Camp::wake(&self.w);
        self.road_frame(&mut talk);
        let spear = Piece::Weapon(Weapon::Spear);
        let (_, at) = sim::wreck::ground(&self.w)
            .into_iter()
            .find(|(p, _)| *p == spear)
            .ok_or("no spear lies at the wreck")?;
        self.stand_on_road(at);
        match talk.take_nearest(&self.w) {
            Ok((p, None)) if p == spear => {}
            other => return Err(format!("the spear was not there to take: {other:?}")),
        }
        self.road_frame(&mut talk);
        let captain = camp::at(camp::CAPTAIN.at).sub(self.w.map_origin());
        self.stand_on_road(captain);
        for _ in 0..camp::BREATH + camp::DONE + 60 {
            if talk.leave(&self.w) {
                self.road_frame(&mut talk);
                break;
            }
            self.road_frame(&mut talk);
        }
        let p = &self.w.players[0];
        if !self.w.harrow_hunt_laid() {
            return Err("the captain never let the Recruit go".into());
        }
        if p.health != p.full_health() || p.kit.weapon() != Some(Weapon::Spear) {
            return Err("the Recruit did not arrive whole with the spear".into());
        }
        Ok(talk)
    }

    /// One idle frame of that road, carrying the word queued, recorded as any.
    fn road_frame(&mut self, talk: &mut loot_c::Camp) {
        self.record_frame(Input::default().travelling(talk.word()));
        talk.hear(&self.w);
    }

    /// One frame before the first reply, on the tape like any other.
    fn record_frame(&mut self, input: Input) {
        let inputs = [input, Input::default()];
        self.tape.record(self.w.frame, inputs);
        let mut all = [Input::default(); MAX_PLAYERS];
        all[0] = inputs[0];
        self.books.record(&self.w, all);
        self.books.advance(&mut self.w, inputs);
        self.books.confirm_through(self.w.frame, &self.w);
    }

    /// **All but one part in `part` of the bar gone, as the game takes it**: dropped where the fighter
    /// stands from the height whose fall is worth the rest, and waited out to
    /// its feet. A number written into the world would not be on the tape, and
    /// `tell exchange --tape` would read a fighter who lived through a blow that
    /// felled the tester; a `Stand` is, and the fall is the game's own rule.
    fn fall_to(&mut self, part: i32) -> Result<(), String> {
        use sim::state::Action;
        let (full, at) = {
            let p = &self.w.players[0];
            (p.full_health(), p.pos)
        };
        let lost = full - full / part;
        let past = Fx::from_raw(Fx::from_int(lost).raw() / sim::tuning::fall_per_metre().max(1));
        let high = sim::tuning::fall_free().add(past);
        let stand = sim::replay::Event::Stand {
            seat: 0,
            at: [at.x.raw(), at.y.add(high).raw(), at.z.raw()],
            facing: [-65536, 0],
        };
        self.tape.note(self.w.frame, stand);
        stand.apply(&mut self.w);
        for _ in 0..600 {
            self.record_frame(Input::looking_at(0, 0x8000, 0));
            let p = &self.w.players[0];
            let down = p.health < full && p.grounded && matches!(p.action, Action::Free);
            if down && p.impact_recovery() == sim::state::ImpactRecovery::None {
                let left = p.health;
                // A second on its feet: the camera and the legs are done with it.
                for _ in 0..60 {
                    self.record_frame(Input::looking_at(0, 0x8000, 0));
                }
                return match left {
                    h if (h - full / part).abs() <= 1 => Ok(()),
                    h => Err(format!("the fall left {h} of {full}")),
                };
            }
        }
        Err("the fall never landed".into())
    }

    /// Stand where the road goes next, on the tape.
    fn stand_on_road(&mut self, at: V3) {
        let p = at.add(self.w.map_origin());
        self.stand_facing_in(
            (p.x.to_f32_for_render(), p.z.to_f32_for_render()),
            p.y.to_f32_for_render() + 1.0,
            [-65536, 0],
        );
    }

    /// **Let the Brackenmaw's first take happen, with nobody near it**, and
    /// stop the frame it is back at its den, fed and calm: what
    /// `start underfall_walk` hands over. It is the real hunt (nothing is set
    /// on the creature: a tape could not replay that), played out by a
    /// fighter standing idle at the spawn, 100 m off. The idle frames are
    /// recorded on the tape from frame 0 like any other, so a saved tape
    /// replays from the ordinary `underfall` start. False if it never got
    /// there (a sim change), with the world as it then stands.
    fn after_the_take(&mut self) -> bool {
        use sim::species::brackenmaw::{TakePhase, take_phase};
        let (hx, hz) = sim::underfall::HERD_HOME;
        let den = (hx + sim::underfall::DEN.0, hz + sim::underfall::DEN.1);
        let mut fed = false;
        for _ in 0..WALK_CAP {
            let idle = [Input::default(); 2];
            self.tape.record(self.w.frame, idle);
            let mut all = [Input::default(); MAX_PLAYERS];
            all[..2].copy_from_slice(&idle);
            self.books.record(&self.w, all);
            self.books.advance(&mut self.w, idle);
            self.books.confirm_through(self.w.frame, &self.w);
            let o = self.w.map_origin();
            let Some(m) = self.w.monsters[0].as_ref() else {
                return false;
            };
            match take_phase(m) {
                TakePhase::Feed => fed = true,
                TakePhase::None if fed => {
                    let dx = m.pos.x.add(o.x).to_f32_for_render() - den.0 as f32;
                    let dz = m.pos.z.add(o.z).to_f32_for_render() - den.1 as f32;
                    if dx * dx + dz * dz <= 16.0 {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn kit(&self) -> String {
        if self.screen_on() {
            let mut out = format!("{} buttons:", self.class.name());
            for (button, click) in ["lmb", "mmb", "rmb"]
                .into_iter()
                .zip(sim::moves::clicks(self.class))
                .filter(|(_, c)| !c.name.is_empty())
            {
                out.push_str(&format!(
                    "\n  {button:<3} {:<20} {}",
                    click.name, click.does
                ));
            }
            out.push_str("\n  dodge=shift (+w/a/s/d direction)  jump=space  crouch");
            return out;
        }
        let mut out = format!(
            "{} buttons (startup/active/recovery frames, dmg, reach m):",
            self.class.name()
        );
        // Use the same click declarations as the HUD. A duel probe can
        // rehearse moves a player has not earned.
        for (button, click) in ["lmb", "mmb", "rmb"]
            .into_iter()
            .zip(sim::moves::clicks(self.class))
        {
            let Some(kind) = click.kind else {
                if !click.name.is_empty() {
                    out.push_str(&format!(
                        "\n  {button:<3} {:<20} {}",
                        click.name, click.does
                    ));
                }
                continue;
            };
            let m = sim::moves::get(self.class, kind);
            out.push_str(&format!(
                "\n  {button:<3} {:<20} {}/{}/{} dmg{} reach{:.1} {}",
                click.name,
                m.startup,
                m.active,
                m.recovery,
                m.damage,
                m.reach.to_f32_for_render(),
                click.does
            ));
        }
        out.push_str("\n  dodge=shift (+w/a/s/d direction)  jump=space  crouch");
        out
    }

    // ------------------------------------------------------------------
    // Time
    // ------------------------------------------------------------------

    /// **The game's opening look, along the lit way** (`game::camp::guidance::
    /// way_yaw`, a copy): the bearing to the third light of the way to the
    /// hunt, turned up to 0.60 rad toward the middle of the camp's hunters.
    /// `None` when nothing is lit (then the look is the teacher's board).
    fn way_facing(&self) -> Option<V3> {
        let w = &self.w;
        let at = w.harrow_hunt_way(0).into_iter().flatten().take(3).last()?;
        let me = w.players[0].pos;
        let d = at.sub(me);
        let way = d.z.to_f32_for_render().atan2(d.x.to_f32_for_render());
        let hunters = sim::harrow::camp::HUNTERS;
        let n = hunters.len() as i32;
        let (cx, cz) = hunters
            .iter()
            .fold((0, 0), |(x, z), h| (x + h.mark.x, z + h.mark.z));
        let centre =
            V3::new(sim::arena::cm(cx / n), Fx::ZERO, sim::arena::cm(cz / n)).sub(w.map_origin());
        let c = centre.sub(me);
        let camp = c.z.to_f32_for_render().atan2(c.x.to_f32_for_render());
        let tau = std::f32::consts::TAU;
        let off = (camp - way + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
        let yaw = way + off.clamp(-0.60, 0.60);
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        Some(V3::new(f(yaw.cos()), Fx::ZERO, f(yaw.sin())))
    }

    fn face_arrival(&mut self) {
        // On the east rise the game's first view looks down over the camp
        // (`game::camp::guidance::opening_yaw` and `RISE_PITCH`, a copy): toward the
        // camp's middle (map -10 m, -12 m), 0.22 rad down.
        let at = self.w.players[0].pos.add(self.w.map_origin());
        if sim::harrow::is(self.w.arena) && self.w.harrow_hunt_laid() && at.x > sim::arena::cm(5200)
        {
            let (dx, dz) = (
                -10.0 - at.x.to_f32_for_render(),
                -12.0 - at.z.to_f32_for_render(),
            );
            let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
            let len = dx.hypot(dz).max(0.01);
            let facing = V3::new(f(dx / len), Fx::ZERO, f(dz / len));
            self.aim = (sim::math::atan2_turns(facing.z, facing.x).raw() & 0xFFFF) as u16;
            self.pitch = (-0.22_f32 / std::f32::consts::TAU * 65536.0).round() as i16;
            self.want = (self.aim, self.pitch);
            return;
        }
        let facing = if let Some(way) = self.way_facing() {
            way
        } else if self.w.harrow_hunt_laid() && self.w.standing_course().is_none() {
            self.teacher().sub(self.w.players[0].pos)
        } else {
            self.w.players[0].facing
        };
        self.aim = (sim::math::atan2_turns(facing.z, facing.x).raw() & 0xFFFF) as u16;
        self.pitch = 0;
        self.want = (self.aim, 0);
    }

    /// **One frame**, wanting these buttons and this look. The want goes
    /// through the seat's [`Governor`] -- every input, whatever made it --
    /// and what it sends is what is recorded on the tape and fed the way the
    /// game feeds it. Returns what happened in it.
    pub(crate) fn frame(&mut self, want: Input) -> Vec<Ev> {
        self.frame_with_word(want, None)
    }

    // The same recorded and governed frame for contextual native interactions.
    fn frame_with_word(&mut self, want: Input, word: Option<sim::input::Travel>) -> Vec<Ev> {
        self.stepped += 1;
        let before = self.w.clone();
        if let Some(h) = self.hunter.as_mut() {
            h.watch(&self.w);
        }
        let mut pre = Vec::new();
        let hp_before = self.w.players[0].health;
        self.want = (want.aim, want.pitch);
        let mut input = self.gov[0].step(&self.w.players[0], want);
        input.travel = if let Some(word) = word {
            word
        } else if (want.travel == sim::input::Travel::TAKE
            && (self.w.near_proof(0) || self.w.at_camp_hunter(0).is_some()))
            || (want.travel == sim::input::Travel::BEFRIEND && self.w.can_befriend(0))
        {
            want.travel
        } else {
            self.camp_word()
        };
        let other = self.gov[1].step(&self.w.players[1], Input::default());
        self.governed += 1;
        let input = input.player_controls();
        self.screen_press(input.bits);
        let inputs = [input, other];
        self.tape.record(self.w.frame, inputs);
        let mut all = [Input::default(); MAX_PLAYERS];
        all[0] = input;
        all[1] = other;
        self.books.record(&self.w, all);
        self.books.advance(&mut self.w, inputs);
        self.books.confirm_through(self.w.frame, &self.w);
        self.camp_after(&before, hp_before, &mut pre);
        self.stepped_up(&before, &mut pre);
        self.aim = input.aim;
        self.pitch = input.pitch;
        if self.started && self.w.players[0].grounded {
            let o = self.w.map_origin();
            let p = self.w.players[0].pos;
            self.mem
                .stood([m(p.x.add(o.x)), m(p.y.add(o.y)), m(p.z.add(o.z))]);
        }
        if self.ran == 0 {
            self.hp0 = hp_before;
        }
        self.ran += 1;
        let mut cues = sound::cue::Cues::default();
        sound::cue::cues(&before, &self.w, &mut cues);
        self.newcomers.clear();
        let mut evs = self.detect(&before, &cues);
        // **Felled in the first hunt**: the game stands the fighter on the camp
        // road, says one line for twelve seconds and turns the view to the road
        // back (`game/src/main.rs`, `camp::guidance::road_yaw`).
        if let Some(why) = sim::breed::world::downed_by(&before, &self.w, 0) {
            evs.push(Ev {
                kind: Kind::Dead,
                at: self.ran,
                text: format!(
                    "you died -- you stand up on the camp road, whole. On the screen: \"{why}\""
                ),
            });
            if self.w.harrow_hunt_laid() {
                let back = self.w.harrow_witness().sub(self.w.players[0].pos);
                self.aim = (sim::math::atan2_turns(back.z, back.x).raw() & 0xFFFF) as u16;
                self.pitch = 0;
                self.want = (self.aim, 0);
            }
        }
        evs.append(&mut pre);
        for text in self.morph_frame(&before, hp_before) {
            evs.push(Ev {
                kind: Kind::Loot,
                at: self.ran,
                text,
            });
        }
        // The morph's mood, when it changes: told, and it wakes nothing.
        if let Some(word) = self.morph.as_mut().and_then(|p| p.word_of_mood.take()) {
            evs.push(Ev {
                kind: Kind::Pet,
                at: self.ran,
                text: word.say(),
            });
        }
        self.lure_events();
        self.ride_frame(&before, &mut evs);
        // Sounds.
        let me = self.w.players[0].pos;
        let (mx, mz) = (m(me.x), m(me.z));
        for c in cues.iter() {
            self.heard.push(Heard {
                own: (c.at[0] - mx).hypot(c.at[2] - mz) < 1.5,
                frame: self.w.frame,
                name: c.patch.name(),
                at: c.at,
            });
        }
        if self.heard.len() > 200 {
            self.heard.drain(..100);
        }
        if let Phase::RoundOver { winner, .. } = self.w.phase
            && before.valley.on
            && sim::underfall::is(self.w.arena)
        {
            // **The Underfall is a place, not a hunt**: the game plays on
            // through the round-over pause -- a kill quiets the place, a
            // death stands you back up on your cairn (`state.rs`, the valley
            // arm of RoundOver) -- so the session does not end. A death is
            // told when you wake (`detect`).
            if winner != QUARRY && !matches!(before.phase, Phase::RoundOver { .. }) {
                evs.push(Ev {
                    kind: Kind::Won,
                    at: self.ran,
                    text: "the hunt is won -- the world goes on".to_string(),
                });
            } else if winner == QUARRY && !matches!(before.phase, Phase::RoundOver { .. }) {
                // Told the frame it happens, not at the waking: hp 0 for the
                // length of the pause reads as the end of the game. Where she
                // wakes is found by running a copy through the pause. Dead
                // always stops a run; the wake list cannot turn it off.
                let Phase::RoundOver { left, .. } = self.w.phase else {
                    unreachable!()
                };
                let mut ahead = self.w.clone();
                for _ in 0..=left {
                    ahead.advance([Input::default(), Input::default()]);
                    if ahead.players[0].health > 0 {
                        break;
                    }
                }
                let o = ahead.map_origin();
                evs.push(Ev {
                    kind: Kind::Dead,
                    at: self.ran,
                    text: format!(
                        "you died -- you wake at {:.0},{:.0} in {:.1} s",
                        m(ahead.players[0].pos.x.add(o.x)),
                        m(ahead.players[0].pos.z.add(o.z)),
                        f32::from(left) / 60.0
                    ),
                });
            }
        } else if let Phase::RoundOver { winner, .. } = self.w.phase {
            let (kind, text) = if winner == QUARRY {
                (Kind::Dead, "you are dead; the creature won")
            } else {
                (Kind::Won, "the hunt is won")
            };
            if self.over.is_none() {
                self.over = Some(text.to_string());
                evs.push(Ev {
                    kind,
                    at: self.ran,
                    text: text.to_string(),
                });
            }
        }
        if self.screen_on() {
            return self.screen_frame(&before, evs);
        }
        evs
    }

    /// Does this event wake a running intent (or a watch)? What it is told by
    /// is the wake set; except that a body come back into view -- one seen
    /// before -- wakes it only if it is the one the intent is about: a flood
    /// of arrivals is listed in the reply, not each a stop.
    fn wakes_run(&self, e: &Ev, target: Option<Ent>) -> bool {
        if matches!(e.kind, Kind::Won | Kind::Dead) {
            return true;
        }
        if self.wake & e.kind.bit() == 0 {
            return false;
        }
        if e.kind != Kind::New {
            return true;
        }
        self.newcomers.iter().any(|(ent, first)| {
            e.text.starts_with(&format!("{} ", ent.label())) && (*first || target == Some(*ent))
        })
    }

    fn can_run(&self) -> Result<(), String> {
        if !self.started {
            return Err(err(
                "no_scenario",
                "no scenario",
                "`start gnawers champion`, or `list`",
            ));
        }
        if let Some(over) = &self.over {
            return Err(err(
                "over",
                over,
                "`save <path>`, `score`, or `start` again",
            ));
        }
        Ok(())
    }

    /// Hold `bits` for `frames`, with the crosshair wanted where it is.
    fn raw(
        &mut self,
        bits: u16,
        frames: u32,
        wakeable: bool,
        mut walk: Option<&mut passing::Walk>,
    ) -> (Vec<Ev>, u32) {
        let mut all = Vec::new();
        let mut ran = 0;
        self.ran = 0;
        self.screen_ways(bits);
        // **Turn, then click**: a hand still on its way to where it was told
        // to look finishes the turn before an attack is pressed (a few
        // frames, counted in what ran). Pressed at once, `look at m0; raw
        // lmb 4` swung at whatever was in front of the old look.
        const ATTACKS: u16 = Input::LEFT | Input::RIGHT | Input::MIDDLE;
        let turning = bits & ATTACKS != 0;
        let mut left = frames;
        let mut woken = false;
        while left > 0 {
            if let Some(w) = walk.as_mut() {
                w.watch(self, ran);
            }
            let arrived = !turning || (self.aim, self.pitch) == self.want || ran >= TURN_FIRST;
            let held = if arrived { bits } else { bits & !ATTACKS };
            left -= u32::from(arrived);
            let input = Input::looking_at(held, self.want.0, self.want.1);
            let evs = self.frame(input);
            ran += 1;
            let wake = wakeable && evs.iter().any(|e| self.wake & e.kind.bit() != 0);
            let over = self.over.is_some();
            all.extend(evs);
            // With `--sight screen` a wake is a person's: not before they could
            // have taken in what woke them.
            woken |= wake;
            if woken && self.w.frame >= self.taken_in() || over {
                break;
            }
        }
        (all, ran)
    }

    /// The events of a stretch of time, as lines under `+Nf`. The
    /// observation is not here: a chain prints it once, at its end.
    fn timed(&mut self, ran: u32, evs: &[Ev]) -> String {
        if self.screen_on() {
            return format!(
                "time passes{}{}",
                self.screen_lines(evs),
                self.screen_summary()
            );
        }
        let mut out = format!("+{ran}f");
        // What was seen of one creature acting on another is never crowded out
        // by the rest: the last six are always listed, in their place in time.
        let seen = evs.iter().filter(|e| e.kind == Kind::Seen).count();
        let skip_seen = seen.saturating_sub(6);
        let (mut shown, mut passed, mut more) = (0, 0, false);
        let start = self.w.frame.saturating_sub(ran);
        // What a fight said is never crowded out by the rest: blows taken and
        // dealt, a kill, a death, a fall are all listed (at most 14).
        let fight = |k: Kind| {
            matches!(
                k,
                Kind::Hit | Kind::Dealt | Kind::Kill | Kind::Dead | Kind::Fell | Kind::Ground
            )
        };
        let mut told = 0;
        // A continuous drain can tick dozens of times a second. Keep the
        // first tick and the full total without crowding out blows or tells.
        let cost_limit = if self.w.players[0].class == sim::Class::DualMage {
            1
        } else {
            6
        };
        let mut costs = 0;
        for e in evs {
            if e.kind == Kind::Cost {
                if costs >= cost_limit {
                    more = true;
                    continue;
                }
                costs += 1;
                out.push_str(&format!("\n  ev +{} cost {}", e.at, e.text));
                continue;
            }
            if e.kind == Kind::Seen {
                if passed < skip_seen {
                    passed += 1;
                    continue;
                }
                out.push_str(&format!("\n  ev f{} {}", start + e.at, e.text));
                continue;
            }
            if fight(e.kind) {
                if told >= 14 {
                    more = true;
                    continue;
                }
                told += 1;
                out.push_str(&format!("\n  ev +{} {} {}", e.at, e.kind.name(), e.text));
                continue;
            }
            if shown >= 6 {
                more = true;
                continue;
            }
            shown += 1;
            out.push_str(&format!("\n  ev +{} {} {}", e.at, e.kind.name(), e.text));
        }
        if more {
            out.push_str(" ...");
        }
        out.push_str(&self.fight_summary(evs));
        out
    }

    /// Why a `step`/`raw` stretch stopped: the end of the fight, the event
    /// that woke it, or just that the time was up.
    fn stop_reason<'a>(&self, evs: &'a [Ev], wakeable: bool) -> (&'static str, Option<&'a Ev>) {
        if let Some(e) = evs
            .iter()
            .find(|e| matches!(e.kind, Kind::Won | Kind::Dead))
        {
            return (e.kind.name(), Some(e));
        }
        if wakeable && let Some(e) = evs.iter().find(|e| self.wake & e.kind.bit() != 0) {
            return (e.kind.name(), Some(e));
        }
        ("time", None)
    }

    /// Record how the stretch just run ended: the line `run` ends the reply
    /// with. `woke: <reason> <key=value ...>`.
    fn settle(&mut self, reason: &str, ran: u32, ev: Option<&Ev>, why: Option<&str>) {
        if matches!(reason, "dead" | "won" | "over") {
            self.held = None;
        }
        let me = self.w.players[0];
        // A windup is a thing seen, where the screen names none.
        let reason = match reason {
            "windup" if self.screen_on() => "seen",
            r => r,
        };
        let mut s = if self.screen_on() {
            format!(
                "woke: {reason} t={} your bar {}",
                self.w.frame,
                self.own_bar()
            )
        } else {
            format!(
                "woke: {reason} t={} ran={ran}f hp={}/{}",
                self.w.frame,
                me.health,
                me.full_health()
            )
        };
        // Only what the screen shows.
        let foes: Vec<View> = self.views().into_iter().filter(|v| v.seen).collect();
        if let Some(n) = foes.first() {
            s.push_str(&format!(
                " foes={} nearest={}@{:.1}m",
                foes.len(),
                n.ent.label(),
                n.gap
            ));
        }
        if let Some(why) = why {
            s.push_str(&format!(" why={}", quoted(why)));
        }
        if let Some(e) = ev {
            s.push_str(&format!(" ev={}", quoted(&e.text)));
        }
        // What the strip says of it: the reason, else the event, else what was nearest.
        let near = match foes.first() {
            Some(n) => format!("nearest {}@{:.1}m", n.ent.label(), n.gap),
            None => "nothing on the screen".to_string(),
        };
        let said = why
            .map(str::to_string)
            .or_else(|| ev.map(|e| e.text.clone()))
            .unwrap_or(near);
        self.chain.settled = Some((reason.to_string(), said));
        self.chain.why = (ev.cloned(), why.map(str::to_string));
        self.chain.woke = Some(s);
        self.chain.need_obs = true;
    }

    // ------------------------------------------------------------------
    // The command line
    // ------------------------------------------------------------------

    fn at_teacher(&self) -> bool {
        sim::targets::near_teacher(&self.w, 0)
            && sim::targets::has_lesson(&self.w, 0)
            && self.w.players[0].health > 0
            && self.w.standing_course().is_none()
    }

    /// The loose plate lies within reach.
    fn at_plate(&self) -> bool {
        self.w.harrow_plate().is_some() && self.w.near_proof(0)
    }

    fn in_yard(&self) -> bool {
        let at = self.w.players[0].pos.add(self.w.map_origin());
        self.w.arena().bounds.holds(at.x, at.z)
    }

    fn previous_hint(steps: Option<usize>) -> String {
        match steps {
            Some(1) => "`take previous` to return to camp".into(),
            Some(n) => format!("`take previous` {n} times to return to camp"),
            None => "`take previous`".into(),
        }
    }

    /// Run one line (commands joined by `;`) and return the reply: each
    /// step's events, then -- once, if time ran or a fight began and no `obs`
    /// closed the line -- the observation, then the `woke:` line.
    pub fn run(&mut self, line: &str) -> String {
        self.chain = Chain::default();
        let stepped0 = self.stepped;
        self.screen_line();
        let practising = self.w.standing_course().is_some() && self.in_yard();
        let mut out = Vec::new();
        for part in line.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let r = self.command(part);
            // `--sight screen`: a refusal says only what the game shows; a hint that
            // names a scenario of this tool (`start underfall novice`) is not the game's.
            let r = if self.screen_on() {
                without_scenarios(r)
            } else {
                r
            };
            if !r.is_empty() {
                out.push(r);
            }
        }
        // `--sight screen`: the reply waits for a person's eyes.
        if self.screen_on() && self.stepped > stepped0 {
            let (held, ran) = self.screen_hold();
            if ran {
                out.push(
                    self.screen_lines(&held)
                        .trim_start_matches('\n')
                        .to_string(),
                );
                let end = held
                    .iter()
                    .find(|e| matches!(e.kind, Kind::Dead | Kind::Won))
                    .cloned();
                if let Some((reason, _)) = self.chain.settled.clone() {
                    let (ev, why) = self.chain.why.clone();
                    let reason = end.as_ref().map_or(reason, |e| e.kind.name().to_string());
                    self.settle(&reason, 0, end.or(ev).as_ref(), why.as_deref());
                }
                out.retain(|l| !l.is_empty());
            }
        }
        let asked = line.split(';').any(|p| {
            matches!(
                p.split_whitespace().next(),
                Some("start" | "obs" | "o" | "look?")
            )
        });
        // What the tester was shown: a picture, an observation, a look round.
        let shown = line.split(';').any(|p| {
            let mut w = p.split_whitespace();
            match w.next() {
                Some("eye" | "watch") => true,
                Some("look") => w.next() == Some("round"),
                _ => false,
            }
        });
        // A line that ended game time keeps its picture (`strip.rs`). A `start`
        // is a new walk, not a reply within one.
        let begins = line
            .split(';')
            .any(|p| p.split_whitespace().next() == Some("start"));
        let mut picture = None;
        if self.started && !begins && self.stepped > stepped0 {
            let (kind, reason) = match self.chain.settled.clone() {
                Some(k) => k,
                None => (
                    line.split_whitespace().next().unwrap_or("").to_string(),
                    String::new(),
                ),
            };
            picture = Some(self.record_picture(kind, reason));
        }
        if self.started && (self.chain.need_obs || asked || shown) {
            self.remember_screen();
        }
        let pic = self.picture && self.started && !self.replaying && (self.chain.need_obs || asked);
        if self.chain.need_obs && self.started {
            out.push(self.observe());
        }
        if self.started
            && (self.chain.need_obs || asked)
            && let Some(standing) = self.w.standing_course()
        {
            let steps = sim::targets::steps_to_camp(&self.w);
            if self.in_yard() || steps.is_none() {
                let lesson = if standing.time.is_some() {
                    "Course complete."
                } else {
                    standing.course.says(standing.section)
                };
                out.push(format!(
                    "{} ({} left). {lesson} `take` for next, `take again` to retry. Use {}.",
                    standing.course.name,
                    standing.left,
                    Self::previous_hint(steps)
                ));
            } else if practising || asked {
                // Clearing the fence doesn't end a course. Say it on
                // crossing or an explicit look, not on every step away.
                out.push(format!(
                    "Still in practice. Use {}.",
                    Self::previous_hint(steps)
                ));
            }
        }
        if self.started
            && (self.chain.need_obs || asked)
            // Only the loose plate's own light is a thing the game draws under every
            // way look: with the plate held the way back is the lit stakes and banner
            // (or the lozenge, or nothing under `--way none`), which the picture draws.
            && self.w.bred.first_hunt == sim::breed::world::FirstHunt::HarrowWon
            && let Some((light, at)) = self.w.harrow_return_light(0)
        {
            use sim::harrow::proof::ReturnLight;
            let (label, height) = match light {
                ReturnLight::Plate => ("A loose plate", 1.35),
                ReturnLight::Rise => ("The rise on the road back", 2.65),
                ReturnLight::Hunter => ("The hunters in camp", 2.65),
            };
            let distance = at.sub(self.w.players[0].pos).flat_len().to_f32_for_render();
            let lift = height + 0.1 * (distance - 8.).clamp(0., 45.);
            if self.visible(at.add(V3::new(
                Fx::ZERO,
                Fx::ratio((lift * 100.) as i32, 100),
                Fx::ZERO,
            ))) {
                let point = at.add(self.w.map_origin());
                out.push(format!(
                    "{label} by a glowing marker @{:.1},{:.1}",
                    point.x.to_f32_for_render(),
                    point.z.to_f32_for_render()
                ));
            }
        }
        if self.started && (self.chain.need_obs || asked) && self.at_plate() {
            out.push("A loose plate lies at your feet. Use `take`.".into());
        }
        if pic {
            // Not the `eye` command's picture: a player's, with no name tags.
            out.push(match self.sight() {
                Ok(p) => format!("eye: {}", p.display()),
                Err(e) => err(
                    "io",
                    e,
                    "--shots <dir> names a directory that can be written",
                ),
            });
        }
        if self.screen_on() && self.started && (self.stepped > stepped0 || asked) {
            self.screen_state_line();
        }
        if let Some(w) = self.chain.woke.take() {
            out.push(match picture {
                Some(n) => format!("{w} run={} pic={n}", self.run_id()),
                None => w,
            });
        }
        out.join("\n")
    }

    /// [`Session::run`] for a log being replayed: nothing is written to
    /// disk, so a picture is not taken twice.
    /// What the side channel has collected since the last call (`lures.rs`):
    /// lines for the rig's log, never for the player. Replies do not carry them.
    pub fn take_side(&mut self) -> Vec<String> {
        std::mem::take(&mut self.side)
    }

    pub fn replay(&mut self, line: &str) {
        self.replaying = true;
        self.run(line);
        self.replaying = false;
    }

    /// `--sight picture`: the frame is shown with every reply that ends time.
    pub fn set_picture(&mut self, on: bool) {
        self.picture = on;
    }

    /// Long walks say what was passed on the way (`passing.rs`): on unless
    /// turned off. The walking is the same either way.
    pub fn set_passing(&mut self, on: bool) {
        self.passing = on;
    }

    /// `--sight scene`: obs, and the reply to `start`, say what fills the view.
    pub fn set_scene_words(&mut self, on: bool) {
        self.scene_words = on;
    }

    /// What fills the view, in lines for a reply (empty without the flag).
    pub(crate) fn scene_text(&mut self) -> String {
        if !self.scene_words || self.replaying {
            return String::new();
        }
        let t = std::time::Instant::now();
        let mut opts = eye::Options::new(320, 180);
        opts.look = Some(eye::Look {
            aim: self.aim,
            pitch: self.pitch,
        });
        opts.overlay = false;
        opts.distant = eye::distant(&self.w, self.meadow());
        let img = eye::draw_with(&self.w, 0, &opts);
        let mut out = String::from("\nview fills with:");
        for l in eye::words::describe(&img) {
            // A mark on the floor is told without its measures in this mode.
            let l = if self.screen_on() && l.contains(" on the floor") {
                l.split(", ")
                    .filter(|p| !p.contains(|c: char| c.is_ascii_digit()))
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                l
            };
            out.push_str("\n- ");
            out.push_str(&l);
        }
        self.scene_ms = t.elapsed().as_secs_f32() * 1000.0;
        out
    }

    /// `--sight round`: describe the whole surroundings (`round.rs`).
    pub fn set_sight_round(&mut self, on: bool) {
        self.sight_round = on;
    }

    /// Where `eye` and `watch` put their pictures.
    pub fn set_shots(&mut self, dir: impl Into<PathBuf>) {
        self.shots = dir.into();
    }

    fn command(&mut self, line: &str) -> String {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((&cmd, args)) = words.split_first() else {
            return String::new();
        };
        if let Some(no) = self.screen_refuses(cmd, args) {
            return no;
        }
        match cmd {
            "help" | "h" | "?" => self.help(),
            "hop" => self.hop_cmd(args),
            "hops" => self.hops_cmd(),
            "list" | "ls" => self.list(),
            "skill" => self.skill_cmd(args),
            "start" => {
                let out = self.start(args);
                if !out.starts_with("error") {
                    self.hops.clear();
                    self.riding = hop::Riding::default();
                }
                out
            }
            "bag" | "feed" | "morph" => self.morph_cmd(cmd, args),
            "gear" => self.camp_gear(),
            "take"
                if self.morph.is_some()
                    && self.w.can_befriend(0)
                    && (args.is_empty() || args == ["morph"]) =>
            {
                if let Err(e) = self.can_run() {
                    return e;
                }
                let evs = self.frame(
                    Input::looking_at(0, self.want.0, self.want.1)
                        .travelling(sim::input::Travel::BEFRIEND),
                );
                self.settle("time", 1, evs.first(), None);
                if self.w.morphs[0].has {
                    "You hold out your hand. It leaves the wagon.".into()
                } else {
                    "It stays by the wagon.".into()
                }
            }
            "take" | "use" if self.at_the_offer(args) => self.take_class(args),
            "take" | "use" if args.is_empty() && self.at_plate() => {
                if let Err(e) = self.can_run() {
                    return e;
                }
                let evs = self.frame(
                    Input::looking_at(0, self.want.0, self.want.1)
                        .travelling(sim::input::Travel::TAKE),
                );
                self.settle("time", 1, evs.first(), None);
                match self.w.bred.first_hunt {
                    sim::breed::world::FirstHunt::HarrowPlate => {
                        "You lift the quarry plate. Take it to one of the hunters in camp.".into()
                    }
                    _ => "The plate stays where it is.".into(),
                }
            }
            "take" | "use"
                if (self.at_teacher() && matches!(args, [] | ["teacher"]))
                    || (self.w.standing_course().is_some()
                        && (matches!(args, [] | ["next"] | ["again"] | ["previous"])
                            || (args == ["leave"] && self.w.harrow_hunt_laid()))) =>
            {
                if let Err(e) = self.can_run() {
                    return e;
                }
                use sim::input::{CourseWord, Travel};
                let word = match args {
                    ["again"] => CourseWord::Again,
                    ["previous"] => CourseWord::Previous,
                    ["leave"] => {
                        let steps = sim::targets::steps_to_camp(&self.w);
                        if steps != Some(1) {
                            return format!("Use {}.", Self::previous_hint(steps));
                        }
                        CourseWord::Previous
                    }
                    _ => CourseWord::Next,
                };
                self.ran = 0;
                let events = self.frame_with_word(
                    Input::looking_at(0, self.want.0, self.want.1),
                    Some(Travel::course(word)),
                );
                self.face_arrival();
                self.settle("time", 1, events.first(), None);
                self.timed(1, &events)
            }
            "take" | "use" if self.may_leave(args) => self.leave_summit(),
            "take" if self.camp.is_none() && self.morph.is_some() => self.morph_take(args),
            "take" if self.morph.is_some() => self.take_any(args),
            "take" => self.camp_take(args),
            "use" if self.w.harrow_hunt_laid() && self.camp.is_none() => err(
                "nothing_near",
                "nothing to use within reach",
                "`obs` to look around",
            ),
            "use" | "mend" => self.camp_use(),
            "kit" if self.camp.is_some() => self.camp_kit(),
            "kit" => self.kit(),
            "obs" | "o" | "look?" => match self.can_see() {
                Err(e) => e,
                Ok(()) => {
                    self.chain.need_obs = false;
                    self.observe()
                }
            },
            "eye" => match self.can_see() {
                Err(e) => e,
                Ok(()) => self.eye_cmd(args),
            },
            "task" | "tasks" => self.tasks(),
            "wake" => self.set_wake(args),
            "look" => self.look_cmd(args),
            "step" | "s" | "wait" => {
                if let Err(e) = self.can_run() {
                    return e;
                }
                let n = match args.first().filter(|a| **a != "wake") {
                    None => 30,
                    Some(a) => match frames_of(a) {
                        Some(n) => n,
                        None => return time_err(a, "step <frames|2s> [wake]"),
                    },
                };
                let wakeable = args.contains(&"wake");
                let (evs, ran) = self.raw(0, n, wakeable, None);
                let (reason, ev) = self.stop_reason(&evs, wakeable);
                self.settle(reason, ran, ev, None);
                self.timed(ran, &evs)
            }
            "raw" | "hold" | "r" => {
                if let Err(e) = self.can_run() {
                    return e;
                }
                let usage = "raw <keys> <frames|2s> [wake], e.g. raw w+lmb 30";
                let (Some(keys), Some(t)) = (args.first(), args.get(1)) else {
                    return err("usage", "raw wants keys and a time", usage);
                };
                let Some(n) = frames_of(t) else {
                    return time_err(t, usage);
                };
                let bits = match keys_of(keys) {
                    Ok(b) => b,
                    Err(e) => return e,
                };
                let wakeable = args.contains(&"wake");
                // A long way walked on the keys is told like one the walker is sent on.
                let going = bits & (Input::W | Input::A | Input::S | Input::D) != 0;
                let mut walk = (self.passing && going).then(|| passing::Walk::new(self));
                let (evs, ran) = self.raw(bits, n, wakeable, walk.as_mut());
                let (reason, ev) = self.stop_reason(&evs, wakeable);
                self.settle(reason, ran, ev, None);
                let passage = walk.and_then(|w| w.finish(self, ran, None));
                self.timed(ran, &evs) + passage.as_deref().unwrap_or("")
            }
            "do" | "d" => self.asked(|s| s.do_intent(args)),
            "fight" => self.asked(|s| s.do_intent(&bot::fight_args(args))),
            "go" if args.first() == Some(&"on") => self.asked(|s| s.go_on(&args[1..])),
            "go" | "climb" | "flee" | "get" if bot::verb_of(cmd, args).is_some() => {
                let (verb, skip) = bot::verb_of(cmd, args).expect("checked");
                self.asked(|s| s.bot_command(verb, &args[skip..]))
            }
            "watch" => self.watch_cmd(args),
            "strip" => self.strip_cmd(args),
            "note" => self.note_cmd(args),
            "shot" => self.shot_cmd(args),
            "fork" => self.fork_cmd(args),
            "runs" => self.runs_cmd(),
            "save" => match args.first() {
                None => err("usage", "save wants a path", "save <path>"),
                Some(path) => {
                    let text = self.tape().to_text();
                    match std::fs::write(path, &text) {
                        Ok(()) => format!(
                            "saved {path}: {} frames, end t={}. score it: cargo run -p hunt --bin replay -- {path}",
                            self.tape.len(),
                            self.w.frame
                        ),
                        Err(e) => err(
                            "io",
                            format!("could not write {path}: {e}"),
                            "a directory that exists",
                        ),
                    }
                }
            },
            "score" => {
                let tape = self.tape();
                match hunt::replay::judge(&tape) {
                    // A start that set the world up by hand (on the plain, in
                    // the lake, the hunter brought) is not on the tape, so
                    // what plays back is another fight.
                    Ok(j) if j.matched == Some(false) => err(
                        "no_score",
                        "this start cannot be scored: a replay does not repeat how it was set up",
                        "nothing is wrong with your game; `run list` and `obs` still tell it",
                    ),
                    Ok(j) if self.screen_on() => {
                        let page = j.render(&tape, false);
                        self.screen_score(page)
                    }
                    Ok(j) => self.novice_score(j.render(&tape, false)),
                    Err(e) => err("cannot_judge", e, "start a fight first"),
                }
            }
            // A knob of the Oven, for trying a number before it is baked
            // (`bake_tuning --set` writes what is kept): `knob <id> <raw>`.
            "knob" => match (
                args.first(),
                args.get(1).and_then(|v| v.parse::<i32>().ok()),
            ) {
                (Some(id), Some(raw)) => {
                    match sim::oven::all_knobs().iter().find(|k| k.id() == *id) {
                        Some(k) => {
                            k.set_raw(raw);
                            format!("{id} = {raw}")
                        }
                        None => err(
                            "no_knob",
                            format!("no knob called {id}"),
                            "the id is the comment in tuned.rs",
                        ),
                    }
                }
                _ => err(
                    "usage",
                    "knob <id> <raw integer>",
                    "e.g. knob salvage.spear,_blows_that_land_before_the_shaft_splinters 40",
                ),
            },
            "quit" | "exit" => "bye".into(),
            _ => err("unknown_command", format!("no command `{cmd}`"), "`help`"),
        }
    }

    /// The scripted hunter for this world, as `start` makes it.
    pub(crate) fn fresh_hunter(&self) -> Option<hunt::Hunter> {
        let class = self.class;
        self.w.hunted().into_iter().flatten().next().and_then(|sp| {
            hunt::plans::card(sp)
                .map(|card| hunt::Hunter::of(card, 0, 0x2545_F491, hunt::jump_apex(class)))
        })
    }

    fn can_see(&self) -> Result<(), String> {
        if self.started {
            Ok(())
        } else {
            Err(err(
                "no_scenario",
                "no scenario",
                "`start gnawers champion`, or `list`",
            ))
        }
    }

    fn set_wake(&mut self, args: &[&str]) -> String {
        for a in args {
            if let Some(v) = a.strip_prefix("windup=") {
                match v.parse::<f32>() {
                    Ok(m) if m.is_finite() && m >= 0.0 => self.windup_within = m,
                    _ => {
                        return err(
                            "usage",
                            format!("`{a}` is not a distance"),
                            "windup=<metres>, a number of 0 or more",
                        );
                    }
                }
                continue;
            }
            let (on, name) = match a.chars().next() {
                Some('-') => (false, &a[1..]),
                Some('+') => (true, &a[1..]),
                _ => (true, *a),
            };
            let (name, on) = match name.split_once('=') {
                Some((n, v)) => (n, v != "off" && v != "0"),
                None => (name, on),
            };
            match Kind::ALL.iter().find(|(_, n)| *n == name) {
                Some((k, _)) => {
                    // A windup that cannot be seen is heard: one switch for both.
                    let bits = match k {
                        Kind::Windup => Kind::Windup.bit() | Kind::Heard.bit(),
                        k => k.bit(),
                    };
                    if on {
                        self.wake |= bits;
                    } else {
                        self.wake &= !bits;
                    }
                }
                None => {
                    return err(
                        "no_event",
                        format!("no event `{name}`"),
                        if self.screen_on() {
                            "hit seen heard new kill fell dead dealt cost loot task"
                        } else {
                            "hit cost windup new seen dealt kill fell dead task (done/cap/won always wake)"
                        },
                    );
                }
            }
        }
        let on: Vec<&str> = Kind::ALL
            .iter()
            .filter(|(k, _)| self.wake & k.bit() != 0)
            .map(|(_, n)| *n)
            .filter(|n| !(self.screen_on() && *n == "windup"))
            .collect();
        if self.screen_on() {
            return format!("wake: {}", on.join(" "));
        }
        format!(
            "wake: {} (windup within {}m)",
            on.join(" "),
            self.windup_within
        )
    }

    fn look_cmd(&mut self, args: &[&str]) -> String {
        if let Err(e) = self.can_see() {
            return e;
        }
        let usage = "look <yaw> [pitch] | look +20 | look at <id|near|landmark|x z>";
        match args {
            [] => {}
            ["round"] => return self.look_round(),
            ["at", rest @ ..] => {
                let name = if rest.is_empty() {
                    "near".to_string()
                } else {
                    rest.join(" ")
                };
                if let Some(v) = self.resolve(&name) {
                    // Close to, as `do attack` looks: the crosshair on a body
                    // a metre off is the floor under it, and a punch thrown
                    // down there goes under the body (two blind walks swung
                    // at an open Brackenmaw this way and never touched it).
                    self.want = if v.gap <= CLOSE_LOOK && self.swings_standing() {
                        self.close_look(&v, self.want.1)
                    } else {
                        self.look_onto(v.point)
                    };
                } else if let Some(look) = self.look_at_place(&name) {
                    self.want = look;
                } else {
                    return err(
                        "no_target",
                        format!("no `{name}` to look at"),
                        "a creature id from `obs`, a name from the `landmarks:` line, or <x> <z>",
                    );
                }
            }
            [yaw, rest @ ..] => {
                let Ok(d) = yaw.parse::<f32>() else {
                    return err("usage", format!("`{yaw}` is not an angle"), usage);
                };
                let turns = d / 360.0;
                let raw = (turns * 65536.0).round() as i32;
                if yaw.starts_with('+') || yaw.starts_with('-') {
                    self.want.0 = (self.want.0 as i32).wrapping_add(raw) as u16;
                } else {
                    self.want.0 = raw as u16;
                }
                if let Some(p) = rest.first().and_then(|p| p.parse::<f32>().ok()) {
                    let (down, up) = sim::camera::limits();
                    let raw = ((p / 360.0) * 65536.0).round() as i32;
                    self.want.1 = raw.clamp(down.neg().raw(), up.raw()) as i16;
                }
            }
        }
        // Before the first frame there is no hand to turn: the look is simply
        // where it starts.
        if self.governed == 0 {
            (self.aim, self.pitch) = self.want;
        }
        let show = |(a, p): (u16, i16)| {
            format!(
                "{:.0}/{:.0}",
                observe::deg(a as f32),
                p as f32 * 360.0 / 65536.0
            )
        };
        if (self.aim, self.pitch) == self.want {
            format!("look {}", show(self.want))
        } else {
            format!(
                "look {} (a hand turns over time; the screen is at {} until it has)",
                show(self.want),
                show((self.aim, self.pitch))
            )
        }
    }

    /// The look onto a landmark that has been on the screen, or onto a place
    /// by its numbers. The foot of it, or its middle if it is tall. **Level**
    /// toward a place whose ground has not been on the screen: the pitch would
    /// tell its height.
    fn look_at_place(&self, name: &str) -> Option<(u16, i16)> {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let f = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        if let Some([x, z]) = bot::place_of(name) {
            let mut at = V3::new(f(x).sub(o.x), me.y.add(Fx::from_int(3)), f(z).sub(o.z));
            at.y = self.w.terrain().ground_under(at);
            let (aim, pitch) = self.look_onto(at);
            return Some((aim, if self.mem.ground(x, z) { pitch } else { 0 }));
        }
        let want = name.to_lowercase();
        let gap = |l: &Landmark| flat_gap(V3::new(f(l.foot[0]), Fx::ZERO, f(l.foot[2])).sub(o), me);
        let lm = self
            .landmark_table()
            .into_iter()
            .filter(|l| l.name == want && self.mem.landmark_seen(l))
            .min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
        // From the water or shore, look at the first boulder, not ninety
        // metres over it. Keep the higher view for someone already climbing.
        let at_water = lm.name == "course"
            && sim::underfall::seam::LAID
            && m(me.y.add(o.y)) < sim::underfall::seam::RESTS[0].top as f32 / 100.;
        let lift = if lm.top > TALL && !at_water {
            lm.top * 0.5
        } else {
            0.0
        };
        let at = V3::new(f(lm.foot[0]), f(lm.foot[1] + lift), f(lm.foot[2])).sub(o);
        Some(self.look_onto(at))
    }

    /// Put the crosshair on a point: the simulation's own model (`aim`).
    pub(crate) fn look_onto(&self, at: V3) -> (u16, i16) {
        let me = &self.w.players[0];
        let to = at.sub(me.pos);
        let aim = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
        let pitch = sim::aim::look_onto_closely(me.pos, aim, me.aloft, me.clear, at);
        (aim, pitch)
    }

    // ------------------------------------------------------------------
    // The eye
    // ------------------------------------------------------------------

    /// The next numbered picture's path in the shots directory.
    fn next_shot(&self) -> Result<PathBuf, String> {
        std::fs::create_dir_all(&self.shots)
            .map_err(|e| format!("could not make {}: {e}", self.shots.display()))?;
        let mut top = 0u32;
        if let Ok(dir) = std::fs::read_dir(&self.shots) {
            for f in dir.flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                if let Some(n) = name
                    .strip_prefix("eye-")
                    .and_then(|r| r.strip_suffix(".png"))
                    .and_then(|r| r.parse::<u32>().ok())
                {
                    top = top.max(n);
                }
            }
        }
        let path = self.shots.join(format!("eye-{:04}.png", top + 1));
        Ok(std::path::absolute(&path).unwrap_or(path))
    }

    /// One quick-eye picture from the look the governor last SENT.
    fn shoot(&self, w: usize, h: usize) -> Result<PathBuf, String> {
        let path = self.next_shot()?;
        let mut opts = eye::Options::new(w, h);
        opts.look = Some(eye::Look {
            aim: self.aim,
            pitch: self.pitch,
        });
        // Nothing is written on the picture: the game's screen names no
        // creature and no place, and a name on one thing but not another is
        // a hint about which to look at.
        opts.names = false;
        opts.distant = eye::distant(&self.w, self.meadow());
        let img = eye::draw_with(&self.w, 0, &opts);
        img.write_png(&path.to_string_lossy())
            .map_err(|e| format!("could not write {}: {e}", path.display()))?;
        Ok(path)
    }

    /// The picture a player at the screen has: no names, no distances.
    fn sight(&self) -> Result<PathBuf, String> {
        let path = self.next_shot()?;
        let mut opts = eye::Options::new(480, 270);
        opts.look = Some(eye::Look {
            aim: self.aim,
            pitch: self.pitch,
        });
        opts.names = false;
        opts.distant = eye::distant(&self.w, self.meadow());
        let img = eye::draw_with(&self.w, 0, &opts);
        img.write_png(&path.to_string_lossy())
            .map_err(|e| format!("could not write {}: {e}", path.display()))?;
        Ok(path)
    }

    fn eye_cmd(&mut self, args: &[&str]) -> String {
        let usage = "eye [WxH]   e.g. eye 480x270 (default 320x180)";
        let (w, h) = match args.first() {
            None => (320, 180),
            Some(s) => {
                let parsed = s
                    .split_once('x')
                    .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)));
                match parsed {
                    Some((w, h)) if (16..=1920).contains(&w) && (9..=1080).contains(&h) => (w, h),
                    _ => {
                        return err("usage", format!("`{s}` is not a size"), usage);
                    }
                }
            }
        };
        match self.shoot(w, h) {
            Ok(p) => format!("eye: {}", p.display()),
            Err(e) => err(
                "io",
                e,
                "--shots <dir> names a directory that can be written",
            ),
        }
    }

    /// `watch 10s [every 2s]`: stand idle (governed) while the time runs, a
    /// picture every `k` seconds, and a log of what the creatures did.
    fn watch_cmd(&mut self, args: &[&str]) -> String {
        if let Err(e) = self.can_run() {
            return e;
        }
        let usage = "watch <N>s [every <k>s]";
        let Some(first) = args.first() else {
            return err("usage", "watch wants a time", usage);
        };
        let Some(n) = frames_of(first).filter(|n| *n > 0) else {
            return time_err(first, usage);
        };
        let every = match args.get(1) {
            None => None,
            Some(&"every") => match args.get(2) {
                None => return err("usage", "`every` wants a time", usage),
                Some(a) => match frames_of(a).filter(|k| *k > 0) {
                    Some(k) => Some(k),
                    None => return time_err(a, usage),
                },
            },
            Some(other) => return err("usage", format!("`{other}` after the time"), usage),
        };
        self.ran = 0;
        let mut log: Vec<String> = Vec::new();
        let mut dropped_lines = 0;
        let mut logged: Vec<(Ent, String)> = Vec::new();
        let mut all = Vec::new();
        let mut ran = 0;
        let mut snap = |s: &mut Session, log: &mut Vec<String>, dropped: &mut u32| {
            let mut bodies = s.bodies();
            if s.screen_on() {
                for v in &mut bodies {
                    v.doing = s.screen_doing(v);
                }
            }
            let changed: Vec<&View> = bodies
                .iter()
                .filter(|v| {
                    let key = state_key(&v.doing);
                    logged
                        .iter()
                        .find(|(e, _)| *e == v.ent)
                        .is_none_or(|(_, k)| *k != key)
                })
                .collect();
            if changed.is_empty() {
                return;
            }
            let seen: Vec<Ent> = s
                .views()
                .into_iter()
                .filter(|v| v.seen)
                .map(|v| v.ent)
                .collect();
            for v in changed.into_iter().filter(|v| seen.contains(&v.ent)) {
                let key = state_key(&v.doing);
                if log.len() < 80 {
                    log.push(format!(
                        "  f{} {} {} {} d{:.1} {}",
                        s.w.frame,
                        v.ent.label(),
                        v.name,
                        v.doing,
                        v.gap,
                        bearing_text(v.bearing)
                    ));
                } else {
                    *dropped += 1;
                }
                match logged.iter_mut().find(|(e, _)| *e == v.ent) {
                    Some((_, k)) => *k = key,
                    None => logged.push((v.ent, key)),
                }
            }
        };
        // What is on the screen as it begins.
        snap(self, &mut log, &mut dropped_lines);
        let mut shots: Vec<String> = Vec::new();
        let mut stop: Option<Ev> = None;
        for i in 0..n {
            let evs = self.frame(Input::looking_at(0, self.want.0, self.want.1));
            ran += 1;
            snap(self, &mut log, &mut dropped_lines);
            if let Some(k) = every
                && ran % k == 0
                && !self.replaying
            {
                let line = match self.shoot(320, 180) {
                    Ok(p) => format!("eye: {}", p.display()),
                    Err(e) => err(
                        "io",
                        e,
                        "--shots <dir> names a directory that can be written",
                    ),
                };
                // In order with the log: the frame it was taken on.
                log.push(format!("  f{} {line}", self.w.frame));
                shots.push(line);
            }
            let hit = evs.iter().find(|e| self.wakes_run(e, None)).cloned();
            all.extend(evs);
            if hit.is_some() || self.over.is_some() {
                stop = hit;
                let _ = i;
                break;
            }
        }
        let mut out = self.timed(ran, &all);
        for l in &log {
            out.push('\n');
            out.push_str(l);
        }
        if dropped_lines > 0 {
            out.push_str(&format!("\n  ... {dropped_lines} more changes"));
        }
        let (reason, ev) = match &stop {
            Some(e) => (e.kind.name(), Some(e)),
            None => ("time", None),
        };
        self.settle(reason, ran, ev, None);
        out
    }

    /// An intent the tester asked for: what it leaves unfinished is in hand.
    fn asked(&mut self, run: impl FnOnce(&mut Session) -> String) -> String {
        self.did = None;
        let out = run(self);
        if let Some(held) = self.did.take() {
            self.held = held;
        }
        out
    }

    fn do_intent(&mut self, args: &[&str]) -> String {
        if let Err(e) = self.can_run() {
            return e;
        }
        let Some((&name, rest)) = args.split_first() else {
            return err(
                "usage",
                "do what?",
                "do <auto|approach|goto|attack|circle-left|circle-right|retreat|wait|dodge|next|prev> [target] [8s]; goto takes <x> <z>",
            );
        };
        let mut cap = if name == "goto" {
            GOTO_CAP
        } else {
            DEFAULT_CAP
        };
        let mut target = None;
        let mut extra = None;
        let mut goal: Vec<f32> = Vec::new();
        for a in rest {
            if name == "goto"
                && goal.len() < 2
                && let Ok(v) = a.parse::<f32>()
                && v.is_finite()
            {
                goal.push(v);
            } else if a.ends_with('s') && uncapped(a).is_some() {
                match frames_of(a) {
                    Some(n) => cap = n,
                    None => return time_err(a, "8s"),
                }
            } else if target.is_none() && Ent::parse(a).is_some() || *a == "near" {
                target = Some(a.to_string());
            } else if name == "dodge"
                && extra.is_none()
                && ["l", "left", "r", "right", "f", "forward", "b", "back"].contains(a)
            {
                extra = Some(a.to_string());
            } else {
                return err(
                    "usage",
                    format!("`{a}` means nothing after `do {name}`"),
                    "do <intent> [c3|m0|d1|near] [8s]; dodge takes l r f b",
                );
            }
        }
        let goal = (goal.len() == 2).then(|| (goal[0], goal[1]));
        let doing = strip::Doing {
            name: name.to_string(),
            target,
            extra,
            goal,
        };
        self.run_intent(doing, cap)
    }

    /// A `do` intent, its words read, for up to `cap` frames.
    pub(crate) fn run_intent(&mut self, doing: strip::Doing, cap: u32) -> String {
        if let Some(no) = self.hands_only() {
            return no;
        }
        let intent = match Intent::make(
            self,
            &doing.name,
            doing.target.as_deref(),
            doing.extra.as_deref(),
            doing.goal,
        ) {
            Ok(i) => i,
            Err(e) => return e,
        };
        self.intent = Some(intent);
        self.ran = 0;
        let mut all = Vec::new();
        let mut reason = "cap".to_string();
        let mut why: Option<String> = Some(format!("{}s", cap / 60));
        let mut hit_ev: Option<Ev> = None;
        let mut ran = 0;
        // A `do goto` is a walk: what it passes is told, as a `go` tells it.
        let mut walk = (self.passing && doing.name == "goto").then(|| passing::Walk::new(self));
        self.screen_walked(true);
        loop {
            if ran >= cap {
                break;
            }
            if let Some(w) = walk.as_mut() {
                w.watch(self, ran);
            }
            let (input, done) = self.intent_frame(cap - ran);
            if let Some(d) = done {
                reason = match d.split([' ', ':']).next() {
                    Some("arrived") => "arrived",
                    Some("stuck") => "stuck",
                    _ => "done",
                }
                .into();
                why = Some(d);
                break;
            }
            let evs = self.frame(input);
            ran += 1;
            let aimed = self.intent.as_ref().and_then(|i| i.target_ent());
            let hit = evs.iter().find(|e| self.wakes_run(e, aimed)).cloned();
            all.extend(evs);
            if let Some(e) = hit {
                reason = e.kind.name().into();
                why = None;
                hit_ev = Some(e);
                break;
            }
            if self.over.is_some() {
                reason = "over".into();
                why = None;
                break;
            }
            if self.in_fight() {
                reason = "cannot".into();
                why = Some(screen::FROM_HERE.into());
                break;
            }
        }
        self.screen_walked(false);
        let rest = self.intent.as_ref().map(|i| i.rest);
        if reason != "arrived" && reason != "stuck" {
            if let Some(i) = self.intent.take() {
                self.parked = i.park(self.w.frame);
            }
        }
        self.intent = None;
        // The pitch the player had before the intent comes back: what was
        // looked down at to fight stays where the fight was.
        if let Some(rest) = rest {
            self.want.1 = rest;
        }
        self.settle(&reason, ran, hit_ev.as_ref(), why.as_deref());
        // A dodge is over in a moment: nothing of it to carry on.
        let finished = doing.name == "dodge"
            || matches!(
                reason.as_str(),
                "arrived" | "done" | "stuck" | "dead" | "won" | "over"
            );
        self.did = Some((!finished).then(|| strip::Held::doing(doing, cap, ran)));
        let held = self.did.clone().flatten();
        let passage = walk.and_then(|w| w.finish(self, ran, held));
        self.timed(ran, &all) + passage.as_deref().unwrap_or("")
    }
}

/// A landmark taller than this (metres) is looked at in its middle.
const TALL: f32 = 4.0;

/// A value for a `key=value` pair: bare, or in quotes if it has spaces.
fn quoted(s: &str) -> String {
    if s.contains(char::is_whitespace) {
        format!("\"{s}\"")
    } else {
        s.to_string()
    }
}

/// A creature's state without its counters: what a change of state is
/// judged on (`WINDUP lunge 12/18f` is one state for all twelve frames).
fn state_key(doing: &str) -> String {
    doing
        .split(|c: char| c.is_ascii_digit() || c == '{' || c == '(')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// `30` frames, or `2s` / `1.5s` seconds.
/// One command runs at most [`MAX_FRAMES`].
/// Game time in the strip's words: `mm:ss`.
pub(crate) fn mmss_of(frame: u32) -> String {
    let s = frame / 60;
    format!("{:02}:{:02}", s / 60, s % 60)
}

pub fn frames_of(s: &str) -> Option<u32> {
    uncapped(s).filter(|n| *n <= MAX_FRAMES)
}

/// The most frames one command may run: ten minutes.
pub const MAX_FRAMES: u32 = 36_000;

fn uncapped(s: &str) -> Option<u32> {
    if let Some(sec) = s.strip_suffix('s') {
        let v: f32 = sec.parse().ok().filter(|v: &f32| v.is_finite())?;
        return Some((v * 60.0).round().clamp(0.0, u32::MAX as f32) as u32);
    }
    s.parse().ok()
}

/// Why `s` is not a time one command can run.
fn time_err(s: &str, usage: &str) -> String {
    if uncapped(s).is_some_and(|n| n > MAX_FRAMES) {
        err(
            "usage",
            "too long",
            "at most 600s (36000 frames) in one command",
        )
    } else {
        err("usage", format!("`{s}` is not a time"), usage)
    }
}

/// `w+lmb` as the buttons.
pub fn keys_of(s: &str) -> Result<u16, String> {
    let mut bits = 0;
    for k in s.split('+') {
        bits |= match k {
            "-" | "none" | "" => 0,
            "w" => Input::W,
            "a" => Input::A,
            "s" => Input::S,
            "d" => Input::D,
            "jump" | "space" => Input::SPACE,
            "dodge" | "shift" => Input::SHIFT,
            "crouch" | "c" => Input::CROUCH,
            "lmb" | "l" | "left" => Input::LEFT,
            "rmb" | "right" => Input::RIGHT,
            "mmb" | "middle" => Input::MIDDLE,
            other => {
                return Err(err(
                    "bad_key",
                    format!("no key `{other}`"),
                    "w a s d jump dodge crouch lmb rmb mmb",
                ));
            }
        };
    }
    Ok(bits)
}

/// A bearing in degrees as the text prints it: R25, L40, 180 is behind.
pub(crate) fn bearing_text(deg: f32) -> String {
    if deg.abs() < 3.0 {
        "ahead".to_string()
    } else if deg > 0.0 {
        format!("R{:.0}", deg)
    } else {
        format!("L{:.0}", -deg)
    }
}

/// How far along the floor `a` is from `b`, metres. **The one distance**:
/// `V3::flat_len`, which is right at any distance the map has.
pub(crate) fn flat_gap(a: V3, b: V3) -> f32 {
    m(a.sub(b).flat_len())
}

pub(crate) fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}
