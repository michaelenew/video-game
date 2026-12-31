//! Playing against a person.
//!
//! In a browser, every player opens the same link -- two of you, or three or
//! four with `players=` in it (the Esc menu's room carries it):
//!
//!     https://…/?room=k3x9qw              (the page's "Play with a friend")
//!     https://…/?room=k3x9qw&board=tabs   (two tabs of one browser)
//!     https://…/?room=k3x9qw&broker=wss://… (one broker of your choosing)
//!
//! A desktop joins the same room with the same link, pasted:
//!
//!     game --join 'https://…/?room=k3x9qw#key=…'
//!
//! or, on a LAN, two desktops are given each other's address:
//!
//!     game --port 47811 --peer 192.168.1.20:47812
//!
//! **A room in the valley** is [`Driver::Groups`] (`net::group`; exploration
//! 0029 §12–14): everybody in it starts as a group of one in a world of
//! their own, and players near each other share one world in lockstep,
//! merging as they meet and splitting as they part. Nobody's trip moves
//! anybody else, and a fight far off costs nobody anything.
//!
//! **A room for one fight** -- an arena or a hunt -- is [`Driver::Room`] for
//! as long as it is open (`net::lobby`, `net::drop_in`;
//! `docs/design/versus.md` §6): played as training until somebody else is
//! in it, then online, and people come and go whenever they like -- each
//! change of who is in it a new GGRS session from the world at the frame it
//! happened. **Two desktops by address** start in [`Driver::Meeting`], meet
//! once, and play one session. Either way every tick goes through GGRS,
//! which owns when to save, load and advance -- the simulation only has to
//! do those three things correctly.
//!
//! **Which way of meeting is the one thing here that differs by platform**,
//! and it is chosen in [`start`]: a room is `net::browser` in a page and
//! `net::native` on a desktop -- the same brokers, the same sealed notes, the
//! same WebRTC data channel, built from different parts -- and only a desktop
//! can also go straight to an address over UDP. Past that the two are
//! one `Box<dyn net::Rendezvous>`, and the rest of the crate does not know
//! which it got. See `crates/net/src/meet.rs` for the seams and
//! [`docs/design/web.md`](../../../docs/design/web.md) for the reasoning.

use crate::platform::{self, Options};
use sim::{Input as SimInput, World};

/// A room this client is in: what to call it, and the link that brings a
/// friend into it. Shown in the Esc menu (`menu.rs`) with a Copy button.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub name: String,
    pub link: String,
}

/// How the match is being driven.
pub enum Driver {
    /// The training mode.
    Local,
    /// Looking for the other player. Played as training meanwhile; the match
    /// starts from `start`, not from wherever practice got to.
    Meeting {
        rendezvous: Box<dyn net::Rendezvous>,
        start: Box<World>,
        said: &'static str,
        /// `None` for two desktops meeting by address.
        room: Option<Room>,
    },
    /// Meeting failed, so this is training, and this is why -- and the
    /// meeting's own account of it ([`net::Rendezvous::report`]), kept for the
    /// Esc menu in dev mode, since the meeting itself is gone.
    Alone { why: String, report: Vec<String> },
    Online {
        session: Box<net::ggrs::P2PSession<net::SessionConfig>>,
        handle: usize,
        desynced: bool,
        gone: bool,
        room: Option<Room>,
        /// Frames with ticks since one was held back for being ahead; see
        /// [`pace`].
        paced: u32,
        /// The friend's game has gone quiet for a moment: loading an arena,
        /// say, or in a window the system has stopped drawing.
        quiet: bool,
        /// This second of the link, being counted; see [`Meter`].
        meter: Meter,
        /// How many play: two to four.
        players: usize,
        /// Everybody's id in seat order, and the crowd post box: what a cell
        /// leader's aggregates go out by and come in by (`net::cells`,
        /// `net::crowd`).
        roster: Vec<u64>,
        post: net::crowd::Post,
    },
    /// **A room** (`net::lobby`): people come into it and leave it whenever
    /// they like, up to its size, and its session changes with them
    /// (`net::drop_in`). Played as training until there is a session; the
    /// first one starts from `start`, the link's world.
    Room {
        play: Box<net::drop_in::DropIn>,
        start: Box<World>,
        room: Room,
        desynced: bool,
        gone: bool,
        quiet: bool,
        /// See [`pace`].
        paced: u32,
        /// See [`Meter`].
        meter: Meter,
    },
    /// **A room in the valley, played in groups** (`net::group::Room`,
    /// exploration 0029 §14): everybody starts as a group of one in a world
    /// of their own, and whoever comes near merges with them. Nobody's
    /// trip, hunt or tutorial moves anybody else. Played as training until
    /// the room's first line opens.
    Groups {
        play: Box<net::group::Room>,
        /// The link's world: my group of one starts from its place and its
        /// journey.
        start: Box<World>,
        room: Room,
        /// What I come as.
        class: sim::Class,
        /// Merges seen, so a new one begins the replay again.
        merges: u32,
        /// See [`Meter`].
        meter: Meter,
    },
}

/// **The link, counted a second at a time**, onto the tape
/// (`sim::replay::Link`), so a match that felt laggy says on its replay where
/// and why: the line (ping), the friend's machine (stalls while this one ran
/// smoothly), or this one (a slow frame). See `docs/design/replays.md` §6.
#[derive(Default)]
pub struct Meter {
    now: sim::replay::Link,
    /// The frame the second began on.
    since: u32,
}

impl Meter {
    /// A frame drawn, and how long it took on the wall clock.
    pub fn drawn(&mut self, wall: std::time::Duration) {
        self.now.slowest = self.now.slowest.max(wall.as_millis() as u32);
    }
}

/// The world's frames in a second of the link.
const SECOND: u32 = sim::TICK_HZ;

impl Driver {
    /// Which fighter this client drives. Online it is the GGRS handle; locally
    /// it is always player one, with player two on the second key set.
    pub fn local_player(&self) -> usize {
        match self {
            Driver::Online { handle, .. } => (*handle).min(sim::state::MAX_PLAYERS - 1),
            // In a room, the world seat the lineup gave this player.
            Driver::Room { play, .. } if play.session.is_some() => {
                play.seat().min(sim::state::MAX_PLAYERS - 1)
            }
            // In a group, the slot my id holds in my group's world.
            Driver::Groups { play, .. } => {
                play.session.as_ref().and_then(|s| s.my_slot()).unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// Is a match against a person running? Anything that edits the world
    /// outside a tick -- a restart, a class change, a rewind -- would edit it
    /// on one machine only, so all of those ask this first.
    pub fn online(&self) -> bool {
        match self {
            Driver::Online { .. } => true,
            Driver::Room { play, .. } => play.session.is_some(),
            Driver::Groups { play, .. } => play.session.is_some(),
            _ => false,
        }
    }

    /// The room this client is in, while it is meeting or playing in one.
    pub fn room(&self) -> Option<&Room> {
        match self {
            Driver::Meeting { room, .. } | Driver::Online { room, .. } => room.as_ref(),
            Driver::Room { room, .. } | Driver::Groups { room, .. } => Some(room),
            _ => None,
        }
    }

    /// How meeting is going, in detail: every meeting point's story, who has
    /// been heard from, the direct line. For dev mode's Esc menu. Empty in
    /// training, and in a match (which is past meeting).
    pub fn report(&self) -> Vec<String> {
        match self {
            Driver::Meeting { rendezvous, .. } => rendezvous.report(),
            Driver::Room { play, .. } => play.lobby.report(),
            Driver::Groups { play, .. } => play.lobby.report(),
            Driver::Alone { report, .. } => report.clone(),
            _ => Vec::new(),
        }
    }

    /// One line for the HUD, and for the page around the canvas.
    pub fn status(&self) -> Option<&str> {
        match self {
            Driver::Local => None,
            Driver::Meeting { said, .. } => Some(said),
            Driver::Alone { why, .. } => Some(why),
            Driver::Online { desynced: true, .. } => {
                Some("DESYNC: the two games disagree about the fight. A bug -- please report it.")
            }
            Driver::Online {
                gone: true,
                players: 2,
                ..
            } => Some("Your friend disconnected."),
            Driver::Online { gone: true, .. } => {
                Some("A friend disconnected; their fighter has left the fight.")
            }
            Driver::Online { quiet: true, .. } => {
                Some("Waiting for your friend's game: it has gone quiet for a moment…")
            }
            Driver::Online { handle, .. } => Some(seat_line(*handle)),
            Driver::Room { play, .. } if play.session.is_none() => Some(play.lobby.status()),
            Driver::Room { desynced: true, .. } => {
                Some("DESYNC: the games disagree about the fight. A bug -- please report it.")
            }
            Driver::Room { gone: true, .. } => {
                Some("A friend left; their seat is free for the next to come.")
            }
            Driver::Room { quiet: true, .. } => {
                Some("Waiting for a friend's game: it has gone quiet for a moment…")
            }
            Driver::Room { play, .. } => Some(seat_line(play.seat())),
            Driver::Groups { play, .. } => match &play.session {
                None => Some(play.lobby.status()),
                Some(s) if s.members().len() > 1 => {
                    Some("Online: in a group with the friends near you.")
                }
                Some(_) => Some("Online: your friends are elsewhere in the valley."),
            },
        }
    }
}

/// Which seat you play, as the HUD says it.
fn seat_line(seat: usize) -> &'static str {
    match seat {
        0 => "Online: you are player one (blue).",
        1 => "Online: you are player two (orange).",
        2 => "Online: you are player three (green).",
        _ => "Online: you are player four (violet).",
    }
}

/// Do these settings ask for a person to play against? Asked before the
/// world is built, because a world for two people seats player two even in a
/// hunt.
pub fn wanted(opts: &Options) -> bool {
    opts.value("--room").is_some() || opts.value("--peer").is_some()
}

/// What two clients must agree on to play: the build, and the world the match
/// starts from. The checksum covers the arena, both classes and every tuned
/// number, so a different link or a different Oven is caught here, before a
/// frame is played, rather than as a desync.
fn terms(start: &World) -> String {
    // The commit this was built from (`build.rs`), so a desktop built from
    // the commit the page was deployed from is the same build as the page.
    let build = env!("ARENA_BUILD");
    format!("{build}-{:016x}", start.checksum())
}

/// Start meeting the other player if these settings ask for one, and train
/// otherwise. `start` is the world the match will begin from: built from the
/// same settings, which is what makes it the same world on both machines.
///
/// `class` is what this player comes into a room as: their seat is given to
/// it when they join a match already going.
pub fn start(opts: &Options, start: &World, class: sim::Class) -> Driver {
    if let Some(lobby) = gathering(opts, start, class) {
        return match lobby {
            // **The valley is played in groups**: one map, everybody going
            // where they choose. An arena or a hunt link is one fight, and
            // plays as a room always has.
            Ok(lobby) if start.valley.on => Driver::Groups {
                play: Box::new(net::group::Room::new(lobby)),
                start: Box::new(start.clone()),
                room: room_of(opts).expect("a room's settings name it"),
                class,
                merges: 0,
                meter: Meter {
                    since: start.frame,
                    ..Meter::default()
                },
            },
            Ok(lobby) => Driver::Room {
                play: Box::new(net::drop_in::DropIn::new(lobby, net::p2p::INPUT_DELAY)),
                start: Box::new(start.clone()),
                room: room_of(opts).expect("a room's settings name it"),
                desynced: false,
                gone: false,
                quiet: false,
                paced: 0,
                meter: Meter {
                    since: start.frame,
                    ..Meter::default()
                },
            },
            Err(why) => {
                eprintln!("{why}");
                Driver::Alone {
                    why,
                    report: Vec::new(),
                }
            }
        };
    }
    match rendezvous(opts, start) {
        None => Driver::Local,
        Some(Ok(rendezvous)) => Driver::Meeting {
            rendezvous,
            start: Box::new(start.clone()),
            said: "Starting…",
            room: room_of(opts),
        },
        Some(Err(why)) => {
            eprintln!("{why}");
            Driver::Alone {
                why,
                report: Vec::new(),
            }
        }
    }
}

/// The settings a room's link carries, in the order they are written. The
/// room and its secret, how the two meet, and everything the starting world
/// is built from -- so whoever opens the link builds the same world.
const LINKED: &[&str] = &[
    "room", "players", "p1", "p2", "p3", "p4", "hunt", "arena", "temper", "board", "broker",
];

/// The link that brings a friend into the room these settings describe.
fn link_of(opts: &Options) -> String {
    let query: Vec<String> = LINKED
        .iter()
        .filter_map(|name| opts.value(name).map(|v| format!("{name}={v}")))
        .collect();
    let mut link = format!("{}?{}", platform::page_url(), query.join("&"));
    if let Some(key) = opts.value("--key") {
        link.push_str("#key=");
        link.push_str(key);
    }
    link
}

fn room_of(opts: &Options) -> Option<Room> {
    Some(Room {
        name: opts.value("--room")?.to_string(),
        link: link_of(opts),
    })
}

/// **Create a room**, from the Esc menu: a fresh name and secret, and the
/// fight being practised -- both classes, the creature, the arena, the temper
/// -- written into the link. The match then starts from the world that link
/// describes, built the way the friend who opens it will build it, so the two
/// agree even where the link could not say everything about the practice.
///
/// **For `players`**, two to four, chosen beside the button: a room is for as
/// many as its link says, and the practice only ever has two, so without the
/// choice every room made here was for two and a third friend was turned
/// away (2026-10-22). Seats the practice did not have are the first seat's
/// class, as `--p3` and `--p4` are when not given.
pub fn create(sim: &mut crate::Sim, players: u8) {
    let opts = room_settings(&sim.cur, players);
    enter(sim, &opts);
}

/// The settings a room made from the Esc menu carries: a fresh name and
/// secret, the fight `practice` is, and how many play.
fn room_settings(practice: &World, players: u8) -> Options {
    let mut opts = Options::default();
    opts.set("room", &net::seal::letters(6));
    opts.set("key", &net::seal::letters(26));
    for (name, value) in crate::picker::describe(practice) {
        opts.set(name, &value);
    }
    // Always said, so a room for two made after a match for four is for two.
    let players = players.clamp(2, sim::state::MAX_PLAYERS as u8);
    opts.set("players", &players.to_string());
    // How this run meets: the same brokers it was told to use, if any.
    for name in ["board", "broker"] {
        if let Some(value) = platform::value(name) {
            opts.set(name, value);
        }
    }
    opts
}

/// **Join a room** from a link a friend sent, pasted into the Esc menu.
pub fn join(sim: &mut crate::Sim, link: &str) -> Result<(), String> {
    let mut opts = Options::default();
    opts.absorb_link(link.trim());
    if opts.value("--room").is_none() {
        return Err("That is not a room link: it has no room= in it. Paste the whole link.".into());
    }
    enter(sim, &opts);
    Ok(())
}

/// **Leave** the room, or the match: back to training, the room forgotten.
pub fn leave(sim: &mut crate::Sim) {
    sim.driver = Driver::Local;
    platform::show_room(None);
}

/// Start meeting in the room these settings name, from the world they
/// describe, with player two seated as a person.
fn enter(sim: &mut crate::Sim, opts: &Options) {
    let world = crate::start_world(opts, crate::Dummy::Human);
    // Into the room as what you were practising as.
    let class = sim.cur.players[sim.local_player()].class;
    sim.dummy = crate::Dummy::Human;
    sim.driver = start(opts, &world, class);
    platform::show_room(sim.driver.room().map(|r| r.link.as_str()));
}

/// The room these settings name, if any: its name, and the secret after the
/// link's `#` that seals it (`net::seal`). On a desktop both arrive in
/// `--join <link>`, which `platform` unpacks into the same two names.
fn room_key(opts: &Options) -> Option<net::seal::RoomKey> {
    let room = opts.value("--room")?;
    Some(net::seal::RoomKey::new(
        room,
        opts.value("--key").unwrap_or(""),
    ))
}

/// **The room these settings name**, as a lobby people come and go from: the
/// page's brokers and WebRTC in a browser, the same over a desktop's own.
#[cfg(target_arch = "wasm32")]
fn gathering(
    opts: &Options,
    start: &World,
    class: sim::Class,
) -> Option<Result<Box<dyn net::lobby::Gathering>, String>> {
    let key = room_key(opts)?;
    let me = net::meet::fresh_id();
    let terms = terms(start);
    let n = crate::chosen_players(opts) as usize;
    Some(Ok(match (opts.value("--board"), opts.value("--broker")) {
        (Some("tabs"), _) => Box::new(net::browser::tabs(&key, me, &terms, n, class)),
        (_, Some(url)) => Box::new(net::browser::brokers(&[url], &key, me, &terms, n, class)),
        _ => Box::new(net::browser::public(&key, me, &terms, n, class)),
    }))
}

#[cfg(not(target_arch = "wasm32"))]
fn gathering(
    opts: &Options,
    start: &World,
    class: sim::Class,
) -> Option<Result<Box<dyn net::lobby::Gathering>, String>> {
    let key = room_key(opts)?;
    let me = net::meet::fresh_id();
    let terms = terms(start);
    let n = crate::chosen_players(opts) as usize;
    Some(match (opts.value("--board"), opts.value("--broker")) {
        (Some("tabs"), _) => Err(
            "board=tabs is two tabs of one browser, and this is not a browser. \
             Drop it from the link to meet through the public brokers."
                .into(),
        ),
        (_, Some(url)) => Ok(Box::new(net::native::brokers(
            &[url],
            &key,
            me,
            &terms,
            n,
            class,
        ))),
        _ => Ok(Box::new(net::native::public(&key, me, &terms, n, class))),
    })
}

/// Two machines straight to each other's address: a one-off meeting. A page
/// has no address to give, so it only ever meets in a room.
#[cfg(target_arch = "wasm32")]
fn rendezvous(_: &Options, _: &World) -> Option<Result<Box<dyn net::Rendezvous>, String>> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn rendezvous(opts: &Options, start: &World) -> Option<Result<Box<dyn net::Rendezvous>, String>> {
    let peer = opts.value("--peer")?;
    // Straight to an address is two machines: a room is how three or four meet.
    if crate::chosen_players(opts) > 2 {
        return Some(Err(
            "--peer reaches one other machine; three or four players meet in a room (--room)."
                .into(),
        ));
    }
    let Ok(peer) = peer.parse::<std::net::SocketAddr>() else {
        return Some(Err(format!(
            "--peer {peer} is not an address; it wants ip:port, like 192.168.1.20:47812"
        )));
    };
    let port = opts
        .value("--port")
        .and_then(|p| p.parse().ok())
        .unwrap_or(peer.port());
    Some(match net::direct::Direct::bind(port) {
        Ok(direct) => Ok(Box::new(direct.toward(
            peer,
            net::meet::fresh_id(),
            &terms(start),
        ))),
        Err(e) => Err(format!("could not open UDP port {port}: {e}")),
    })
}

/// Advance the meeting by a frame, and start the match the moment it is
/// ready: both clients from the agreed world, practice thrown away.
/// `delay` is the player's input delay (`Settings::input_delay`), for a
/// match that starts here; `delay=` (`--delay`) outranks it for a run.
pub fn meet(sim: &mut crate::Sim, now_ms: u64, delay: u8) {
    if matches!(sim.driver, Driver::Room { .. }) {
        tend_room(sim, now_ms, delay);
        return;
    }
    if matches!(sim.driver, Driver::Groups { .. }) {
        tend_groups(sim, now_ms);
        return;
    }
    let Driver::Meeting {
        rendezvous, said, ..
    } = &mut sim.driver
    else {
        return;
    };
    match rendezvous.poll(now_ms) {
        net::Progress::Waiting(why) => *said = why,
        net::Progress::Failed(why) => {
            // Printed whether or not dev mode is on: a console or a terminal
            // is where somebody looks once it has failed, and by then it is
            // too late to switch anything on and try again for the same story.
            let report = rendezvous.report();
            platform::log(&format!("meeting failed: {why}"));
            for line in &report {
                platform::log(line);
            }
            sim.driver = Driver::Alone { why, report };
        }
        net::Progress::Ready(seat) => {
            let handle = seat.handle;
            let players = seat.players;
            let roster = seat.roster.clone();
            let post = seat.post.clone();
            let Driver::Meeting { start, room, .. } =
                std::mem::replace(&mut sim.driver, Driver::Local)
            else {
                unreachable!("matched above");
            };
            // The player's own input delay, from the Esc menu, unless the
            // run says otherwise (`delay=`): on this side only. See
            // `net::p2p::INPUT_DELAY`.
            let delay = platform::value("--delay")
                .and_then(|d| d.parse().ok())
                .unwrap_or(delay as usize);
            sim.driver = match net::p2p::start_with_delay(seat, delay) {
                Ok(session) => {
                    eprintln!(
                        "online: you are player {}, input delay {delay} frames",
                        handle + 1
                    );
                    let start = *start;
                    sim.prev = start.clone();
                    sim.history = crate::Rewind::new(&start);
                    // The match is a new fight from an agreed start, and so
                    // is its replay.
                    sim.tape = sim::replay::Tape::begin(&start, crate::build());
                    sim.tape.online = Some((handle as u8, delay as u8));
                    sim.cur = start;
                    sim.paused = false;
                    sim.rehearsing = None;
                    // The books are kept for this seat's fighter: its own
                    // regions and their neighbours, nobody else's.
                    sim.ledger.sit(handle);
                    // From the agreed start, as every peer's are.
                    sim.ledger.begin(&sim.cur);
                    Driver::Online {
                        session: Box::new(session),
                        handle,
                        desynced: false,
                        gone: false,
                        room,
                        paced: 0,
                        quiet: false,
                        meter: Meter {
                            since: sim.cur.frame,
                            ..Meter::default()
                        },
                        players,
                        roster,
                        post,
                    }
                }
                Err(e) => Driver::Alone {
                    why: format!("could not start the match: {e}"),
                    report: Vec::new(),
                },
            };
        }
    }
}

/// **A room, a frame**: its lobby polled, a session started the moment it can
/// be -- from the link's world for the room's first, from the world the host
/// sent for somebody let into one going -- a closed line's seat given up,
/// the host's seat for a newcomer chosen (`net::drop_in::DropIn::tend`).
fn tend_room(sim: &mut crate::Sim, now_ms: u64, delay: u8) {
    let delay = platform::value("--delay")
        .and_then(|d| d.parse().ok())
        .unwrap_or(delay as usize);
    let crate::Sim {
        driver,
        cur,
        ledger,
        ..
    } = sim;
    let Driver::Room { play, start, .. } = driver else {
        return;
    };
    if let Some(why) = play.lobby.failed() {
        let report = play.lobby.report();
        platform::log(&format!("meeting failed: {why}"));
        for line in &report {
            platform::log(line);
        }
        sim.driver = Driver::Alone { why, report };
        return;
    }
    play.delay = delay;
    if play.tend(now_ms, cur, start, ledger) == net::drop_in::Change::Started {
        let seat = play.seat();
        eprintln!(
            "online: you are player {}, input delay {delay} frames",
            seat + 1
        );
        begin_again(sim, seat, delay);
    }
}

/// **A room of groups, a frame**: its lobby polled, a line to anybody new
/// taken in, and my group of one started once my first lines are open --
/// in the link's place, with its journey, alone.
fn tend_groups(sim: &mut crate::Sim, now_ms: u64) {
    let Driver::Groups {
        play, start, class, ..
    } = &mut sim.driver
    else {
        return;
    };
    if let Some(why) = play.lobby.failed() {
        let report = play.lobby.report();
        platform::log(&format!("meeting failed: {why}"));
        for line in &report {
            platform::log(line);
        }
        sim.driver = Driver::Alone { why, report };
        return;
    }
    let (place, journey, class) = (start.arena, start.valley, *class);
    if play.tend(now_ms, || World::arrive([class], journey, place, None, 1)) {
        let world = play.session.as_ref().map(|s| s.world.clone());
        if let Some(world) = world {
            eprintln!("online: in the valley, a group of one until somebody comes near");
            sim.cur = world;
            begin_again(sim, 0, 0);
            sim.ledger.sit(0);
            sim.ledger.begin(&sim.cur);
        }
    }
}

/// **A session started from the world now in hand**: the replay, the
/// interpolation and the rewind begin again from it, as for a match.
fn begin_again(sim: &mut crate::Sim, seat: usize, delay: usize) {
    let start = sim.cur.clone();
    sim.prev = start.clone();
    sim.history = crate::Rewind::new(&start);
    sim.tape = sim::replay::Tape::begin(&start, crate::build());
    sim.tape.online = Some((seat as u8, delay as u8));
    sim.paused = false;
    sim.rehearsing = None;
    if let Driver::Room { meter, .. } | Driver::Groups { meter, .. } = &mut sim.driver {
        meter.since = start.frame;
    }
}

/// Tell the page, or the terminal, when the line changes.
pub fn announce(sim: bevy::prelude::Res<crate::Sim>, mut last: bevy::prelude::Local<String>) {
    let now = sim.driver.status().unwrap_or("");
    if *last != now {
        now.clone_into(&mut last);
        platform::announce(now);
    }
}

/// How many of this frame's `ticks` to run online: all of them, unless this
/// side is ahead of the other.
///
/// Two clocks never agree exactly, and the one that runs fast gets ahead: its
/// predictions reach further, its rollbacks get longer, and at the session's
/// prediction limit it stops dead until the other catches up -- a stall you
/// feel as lag. GGRS measures the gap (`frames_ahead`) and leaves closing it
/// to the game, so the side that is ahead holds back one tick in every
/// [`PACE_EVERY`] frames: about a tenth slower, for as long as it is ahead,
/// which is too little to see and closes a frame's gap in under a second.
pub fn pace(sim: &mut crate::Sim, ticks: u32) -> u32 {
    let (session, paced, meter) = match &mut sim.driver {
        Driver::Online {
            session,
            paced,
            meter,
            ..
        } => (&mut **session, paced, meter),
        Driver::Room {
            play, paced, meter, ..
        } => match &mut play.session {
            Some(session) => (session, paced, meter),
            None => return ticks,
        },
        // A group waits for its slowest member by itself (`net::group`'s
        // window), and nobody outside it is anybody's to keep pace with.
        _ => return ticks,
    };
    if ticks == 0 {
        return 0;
    }
    *paced += 1;
    // Far ahead -- the other side has just come back from a long frame --
    // closes faster: every other frame, rather than one in ten.
    let every = if session.frames_ahead() > FAR_AHEAD {
        2
    } else {
        PACE_EVERY
    };
    if session.frames_ahead() > 0 && *paced >= every {
        *paced = 0;
        meter.now.held += 1;
        return ticks - 1;
    }
    ticks
}

/// See [`pace`].
const PACE_EVERY: u32 = 10;
const FAR_AHEAD: i32 = 3;

/// One networked tick.
///
/// GGRS decides when to save, load and advance; `handle_requests` services
/// those against the simulation. Rollbacks land here as a load followed by
/// several advances, all inside one call.
pub fn step(
    sim: &mut crate::Sim,
    local: SimInput,
    scape: &mut crate::sound::Soundscape,
    keeping: &mut crate::bag::Keeping,
    coach: &mut crate::tutorial::Coach,
) {
    let crate::Sim {
        driver,
        cur,
        prev,
        tape,
        spoor,
        ledger,
        ..
    } = sim;
    let mut world = Frame {
        cur,
        prev,
        tape,
        spoor,
        ledger,
        scape,
        keeping,
        coach,
    };
    match driver {
        Driver::Online {
            session,
            handle,
            desynced,
            roster,
            post,
            gone,
            quiet,
            meter,
            players,
            ..
        } => {
            let seats: Vec<usize> = (0..*players).collect();
            tick(
                session,
                &Seating {
                    handle: *handle,
                    seats: &seats,
                    lineup: false,
                    base: 0,
                    roster,
                    post,
                },
                local,
                &mut world,
                &mut Line {
                    desynced,
                    gone,
                    quiet,
                    meter,
                },
            );
        }
        Driver::Room {
            play,
            desynced,
            gone,
            quiet,
            meter,
            ..
        } => {
            // The host's admission of a newcomer rides in its own input, so
            // every machine seats them on the same frame.
            let travel = play.travel();
            let local = travel.map_or(local, |t| local.travelling(t));
            let seats = play.seats.clone();
            let roster = play.roster.clone();
            let (handle, base) = (play.handle, play.base);
            let (Some(session), Some(post)) = (&mut play.session, play.post.clone()) else {
                return;
            };
            let advanced = tick(
                session,
                &Seating {
                    handle,
                    seats: &seats,
                    lineup: true,
                    base,
                    roster: &roster,
                    post: &post,
                },
                local,
                &mut world,
                &mut Line {
                    desynced,
                    gone,
                    quiet,
                    meter,
                },
            );
            if advanced && travel.is_some() {
                play.sent();
            }
            // Somebody seated, at a frame now confirmed: the session for the
            // new lineup, from the world at that frame.
            if play.after(world.cur, world.ledger) == net::drop_in::Change::Switched {
                let seat = play.seat();
                let delay = play.delay;
                eprintln!("the room changed: you are player {}", seat + 1);
                begin_again(sim, seat, delay);
            }
        }
        Driver::Groups {
            play,
            merges,
            meter,
            ..
        } => {
            let Some(session) = &mut play.session else {
                return;
            };
            let me = session.my_slot().unwrap_or(0);
            let Frame {
                cur,
                prev,
                tape,
                spoor,
                ledger,
                scape,
                keeping,
                coach,
            } = &mut world;
            let began = bevy::platform::time::Instant::now();
            let (rollbacks, stalls) = (session.rollbacks, session.stalls);
            // Every frame the group plays, the first time and again after
            // a rollback, onto the tape and through the ears, the bag and
            // the tutorial, as GGRS's advances are.
            let advanced = session.tick_watching(local, &mut |before, inputs, after| {
                tape.record(before.frame, *inputs);
                // The region books, kept as every driver keeps them, so
                // training after the room goes on from where it is.
                ledger.record(before, *inputs);
                scape.observe(before, after);
                spoor.record(after);
                keeping.record(before, inputs, after, me);
                crate::tutorial::observe(coach, before, after, me);
            });
            meter.now.rollbacks += session.rollbacks - rollbacks;
            meter.now.stalls += session.stalls - stalls;
            meter.now.sim_us = meter.now.sim_us.max(began.elapsed().as_micros() as u32);
            if advanced {
                **prev = (**cur).clone();
            }
            // A rollback with no new frame changed the world too.
            **cur = session.world.clone();
            ledger.confirm_through(session.confirmed.min(cur.frame), cur);
            if cur.frame >= meter.since + SECOND {
                meter.now.frame = cur.frame;
                tape.measure(std::mem::take(&mut meter.now));
                meter.since = cur.frame;
            }
            // **A merge** is a new world: what came before it was another
            // group's, so the replay and the rest begin again from it.
            if session.merges != *merges {
                *merges = session.merges;
                **cur = session.world.clone();
                let seat = session.my_slot().unwrap_or(0);
                eprintln!("online: a group of {} now", session.members().len());
                begin_again(sim, seat, 0);
                sim.ledger.sit(seat);
                sim.ledger.begin(&sim.cur);
            }
        }
        _ => {}
    }
}

/// What a networked tick works on besides the session: the world and
/// everything kept frame by frame off it.
struct Frame<'a> {
    cur: &'a mut World,
    prev: &'a mut World,
    tape: &'a mut sim::replay::Tape,
    spoor: &'a mut view::spoor::Tracks,
    ledger: &'a mut regions::Ledger,
    scape: &'a mut crate::sound::Soundscape,
    keeping: &'a mut crate::bag::Keeping,
    coach: &'a mut crate::tutorial::Coach,
}

/// Who plays where in a session.
struct Seating<'a> {
    /// This machine's GGRS player.
    handle: usize,
    /// GGRS's players' world seats, in GGRS's order.
    seats: &'a [usize],
    /// A room's lineup: a seat nobody in the session plays has left.
    lineup: bool,
    /// The world's frame at GGRS's frame nought.
    base: u32,
    roster: &'a [u64],
    post: &'a net::crowd::Post,
}

/// How the line is doing: said on the HUD, counted on the replay.
struct Line<'a> {
    desynced: &'a mut bool,
    gone: &'a mut bool,
    quiet: &'a mut bool,
    meter: &'a mut Meter,
}

/// **One frame of a session**: its events, the seats of lines that closed,
/// the region gate, the input, the advance and every frame it replays, the
/// books, the crowd's relay, the second's count. True if a frame was made.
fn tick(
    session: &mut net::ggrs::P2PSession<net::SessionConfig>,
    seating: &Seating,
    local: SimInput,
    world: &mut Frame,
    line: &mut Line,
) -> bool {
    let Frame {
        cur,
        prev,
        tape,
        spoor,
        ledger,
        scape,
        keeping,
        coach,
    } = world;
    let Line {
        desynced,
        gone,
        quiet,
        meter,
    } = line;
    let handle = seating.handle;
    let me = seating
        .seats
        .get(handle)
        .copied()
        .unwrap_or(handle)
        .min(sim::state::MAX_PLAYERS - 1);
    // GGRS counts from nought in each session; the world counts on.
    let in_world = |c: i32| if c < 0 { c } else { seating.base as i32 + c };

    session.poll_remote_clients();
    for event in session.events() {
        match event {
            net::ggrs::GgrsEvent::DesyncDetected { frame, .. } => {
                // Should be impossible: the simulation is integer-only and
                // SyncTest covers it. If it happens, say so loudly rather than
                // letting the two players drift apart in silence.
                eprintln!("DESYNC at frame {}", in_world(frame));
                **desynced = true;
            }
            net::ggrs::GgrsEvent::Disconnected { .. } => {
                eprintln!("peer disconnected");
                **gone = true;
            }
            net::ggrs::GgrsEvent::NetworkInterrupted { .. } => {
                eprintln!("peer interrupted");
                **quiet = true;
            }
            net::ggrs::GgrsEvent::NetworkResumed { .. } => {
                eprintln!("peer resumed");
                **quiet = false;
            }
            _ => {}
        }
    }
    meter.now.quiet |= **quiet;

    // **Somebody's line closed**: they left. Their seat is given up now --
    // GGRS settles the frame with the others -- rather than after the
    // session's fifteen silent seconds, which froze the match for everybody
    // still in it (2026-10-22). Those seconds stay for a friend who is only
    // busy, drawing an arena for the first time.
    for peer in seating.post.take_closed() {
        let net::Peer::Line(player) = peer;
        if session.disconnect_player(player as usize).is_ok() {
            let seat = seating.seats.get(player as usize).copied().unwrap_or(0);
            eprintln!("player {} left", seat + 1);
            **gone = true;
        }
    }

    if session.current_state() != net::ggrs::SessionState::Running {
        return false;
    }

    // **The region gate**, online as locally: the next frame goes ahead only
    // once every stream the world follows has said what it reads
    // (`docs/design/regions.md`; the crowd field's lookahead, 0018 S1).
    // GGRS is not asked for a frame the ledger would hold, and the books are
    // brought up to what is confirmed first, every tick (`net::may_advance`):
    // a gate that heard only after an advance froze on the first late packet.
    if !net::may_advance(ledger, in_world(session.confirmed_frame()), cur) {
        meter.now.stalls += 1;
        return false;
    }

    if session
        .add_local_input(handle, net::NetInput::from(local))
        .is_err()
    {
        // Too far ahead of the peer. Waiting is the correct response.
        meter.now.stalls += 1;
        return false;
    }

    let was = (*cur).clone();
    let mut advanced = false;
    match session.advance_frame() {
        Ok(requests) => {
            // A rollback is a load and then every frame since played again;
            // the last advance is the new frame, the rest are the replay.
            let loads = requests
                .iter()
                .filter(|r| matches!(r, net::ggrs::GgrsRequest::LoadGameState { .. }))
                .count() as u32;
            let advances = requests
                .iter()
                .filter(|r| matches!(r, net::ggrs::GgrsRequest::AdvanceFrame { .. }))
                .count() as u32;
            advanced = advances > 0;
            if loads > 0 {
                let again = advances.saturating_sub(1);
                meter.now.rollbacks += loads;
                meter.now.resimulated += again;
                meter.now.deepest = meter.now.deepest.max(again);
            }
            let began = bevy::platform::time::Instant::now();
            // Every frame advanced goes on the tape by its frame number, so
            // a rollback's re-advance overwrites the prediction with what the
            // other player really pressed.
            // Kept on the region ledger -- its tape, and the crowd field's
            // due aggregates fed off it -- a re-advance overwriting its
            // prediction the same way the replay's does.
            let watch =
                |before: &World, inputs: [SimInput; sim::state::MAX_PLAYERS], after: &World| {
                    tape.record(before.frame, inputs);
                    // And sounded, the first time each frame is simulated.
                    scape.observe(before, after);
                    spoor.record(after);
                    // And kept: what was picked up and fed, by frame, so a
                    // re-advance corrects what a prediction got wrong.
                    keeping.record(before, &inputs, after, me);
                    // And tallied, in a tutorial hall: this seat's own checks.
                    crate::tutorial::observe(coach, before, after, me);
                };
            if seating.lineup {
                net::handle_requests_seated(cur, requests, ledger, seating.seats, watch);
            } else {
                net::handle_requests_kept(cur, requests, ledger, watch);
            }
            // The books are kept for confirmed frames only: what both
            // machines have agreed on, which is what a region's checksum
            // will one day be sent to a neighbour as.
            if let Ok(confirmed) = u32::try_from(in_world(session.confirmed_frame())) {
                ledger.confirm_through(confirmed, cur);
            }
            relay_the_crowd(cur, ledger, seating);
            meter.now.sim_us = meter.now.sim_us.max(began.elapsed().as_micros() as u32);
            **prev = was;
        }
        Err(net::ggrs::GgrsError::PredictionThreshold) => meter.now.stalls += 1,
        Err(e) => eprintln!("advance failed: {e}"),
    }

    // A second is up: what the line looks like now, and the second's counts.
    if cur.frame >= meter.since + SECOND {
        // The worst line of them: what a laggy match is worth knowing.
        for other in (0..seating.seats.len()).filter(|h| *h != handle) {
            if let Ok(stats) = session.network_stats(other) {
                meter.now.ping = meter.now.ping.max(stats.ping as u32);
                meter.now.queue = meter.now.queue.max(stats.send_queue_len as u32);
                meter.now.kbps = meter.now.kbps.max(stats.kbps_sent as u32);
            }
        }
        meter.now.ahead = session.frames_ahead();
        meter.now.frame = cur.frame;
        tape.measure(std::mem::take(&mut meter.now));
        meter.since = cur.frame;
    }
    advanced
}

/// A frame was drawn online: how long it took, for the link's record.
pub fn drawn(sim: &mut crate::Sim, wall: std::time::Duration) {
    if let Driver::Online { meter, .. }
    | Driver::Room { meter, .. }
    | Driver::Groups { meter, .. } = &mut sim.driver
    {
        meter.drawn(wall);
    }
}

/// **A cell leader's duty, and a listener's** (`docs/design/exploration/0018`
/// §5). At an epoch's frame the ledger summed every live region's aggregate;
/// for each one this peer leads this epoch, post it to every other peer that
/// leads a region next to it. And collect what the others posted -- two
/// leaders agreeing, or one unchallenged for an epoch -- and offer it to the
/// ledger, which feeds the field at the lookahead.
///
/// Whom to post to is read off the predicted world rather than a confirmed
/// one: a wrong guess is a packet to the wrong peer, never a different
/// simulation, and the gate holds for a stream that goes unheard.
///
/// Leaders are ranked by world seat; a post goes to the GGRS player playing
/// that seat, which in a room is not the same number.
fn relay_the_crowd(cur: &sim::World, ledger: &mut regions::Ledger, seating: &Seating) {
    let grid = sim::region::Grid::tuned();
    let epoch = (cur.frame / sim::tuning::crowd_epoch()) as u16;
    let members: Vec<net::cells::Member> = seating
        .roster
        .iter()
        .zip(seating.seats)
        .map(|(id, &seat)| net::cells::Member { seat, id: *id })
        .collect();
    let me = seating.seats.get(seating.handle).copied().unwrap_or(0);
    let post = seating.post;
    for a in ledger.summed() {
        if !net::cells::leads(cur, &grid, &members, a.region, epoch, me) {
            continue;
        }
        for (player, &other) in seating.seats.iter().enumerate() {
            if player == seating.handle {
                continue;
            }
            let leads_a_neighbour = a
                .region
                .neighbours()
                .iter()
                .any(|n| net::cells::leads(cur, &grid, &members, *n, epoch, other));
            if leads_a_neighbour {
                post.post(net::Peer::Line(player as u8), a);
            }
        }
    }
    for a in post.collect(cur.frame, sim::tuning::crowd_epoch()) {
        ledger.offer_heard(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A room made from the menu is for the players chosen**, whatever the
    /// practice had: the link says so, and the world it starts seats them all.
    #[test]
    fn a_room_from_the_menu_is_for_as_many_as_were_chosen() {
        let practice = crate::start_world(&Options::default(), crate::Dummy::Human);
        assert_eq!(practice.present(), 2);
        for players in 2..=4u8 {
            let opts = room_settings(&practice, players);
            assert_eq!(crate::chosen_players(&opts), players);
            assert!(
                link_of(&opts).contains(&format!("players={players}")),
                "the link for {players}: {}",
                link_of(&opts)
            );
            let world = crate::start_world(&opts, crate::Dummy::Human);
            assert_eq!(world.present(), players as usize, "{players} seated");
        }
        // A room made in the town is in the valley, and is played in
        // groups (`start`); a hunt's is one fight.
        let opts = room_settings(&practice, 3);
        assert!(crate::start_world(&opts, crate::Dummy::Human).valley.on);
        let mut hunt = room_settings(&practice, 2);
        hunt.set("hunt", "ridgeback");
        assert!(!crate::start_world(&hunt, crate::Dummy::Human).valley.on);
        // And back to two after a match for four.
        let four = crate::start_world(&room_settings(&practice, 4), crate::Dummy::Human);
        let opts = room_settings(&four, 2);
        assert_eq!(crate::start_world(&opts, crate::Dummy::Human).present(), 2);
    }
}
