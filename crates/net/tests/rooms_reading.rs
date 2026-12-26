//! **What a room costs the people already in it** (ignored: a reading, not a
//! guard -- exploration 0045). Peers on an in-memory board and lines, driven the
//! way the game's online driver drives one, a frame every sixtieth of a second:
//! what somebody coming, leaving, pausing and vanishing does to the others, and
//! whether two people in an Underfall room played in groups ever meet.
//!
//! `cargo test --release -p net --test rooms_reading -- --ignored --nocapture --test-threads 1`

use net::drop_in::{Change, DropIn};
use net::lobby::Lobby;
use net::loopback::{Hall, Lossy, Switchboard};
use net::meet::{Line, LineState};
use net::{NetInput, handle_requests_seated};
use sim::state::MAX_PLAYERS;
use sim::{Class, Input, World};

/// How many the link says: the fighters its world is built with.
const SEATS: u8 = MAX_PLAYERS as u8;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The world a room for four on the Underfall starts from, as a link builds
/// it, with its first fighters standing at the foot of the way down -- near
/// the first herd, which comes into the world, while two more stay records.
fn start() -> World {
    let mut w = sim::replay::Start {
        classes: [Class::Champion; sim::state::MAX_PLAYERS],
        hunt: None,
        arena: Some(sim::arena::ArenaId::UNDERFALL),
        temper: 0,
        seats: SEATS,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world();
    assert!(w.meadow.on);
    for (i, x) in [(0, -2), (1, 2)] {
        let (x, z) = (sim::Fx::from_int(x), sim::Fx::from_int(260));
        let y = w
            .terrain()
            .floor_below(sim::V3::new(x, sim::Fx::from_int(1000), z));
        w.players[i].pos = sim::V3::new(x, y, z);
    }
    w
}

/// A line whose packets arrive `late` after they were sent, as a friend's
/// house does.
struct Late<L> {
    line: L,
    late: Duration,
    coming: std::collections::VecDeque<(Instant, Vec<u8>)>,
}

impl<L: Line> Line for Late<L> {
    fn offer(&mut self) {
        self.line.offer();
    }
    fn answer(&mut self, offer: &str) {
        self.line.answer(offer);
    }
    fn accept(&mut self, answer: &str) {
        self.line.accept(answer);
    }
    fn description(&mut self, now_ms: u64) -> Option<String> {
        self.line.description(now_ms)
    }
    fn state(&mut self) -> LineState {
        self.line.state()
    }
    fn send(&mut self, packet: &[u8]) {
        self.line.send(packet);
    }
    fn recv(&mut self) -> Option<Vec<u8>> {
        while let Some(bytes) = self.line.recv() {
            self.coming.push_back((Instant::now() + self.late, bytes));
        }
        if self
            .coming
            .front()
            .is_some_and(|(t, _)| *t <= Instant::now())
        {
            return self.coming.pop_front().map(|(_, b)| b);
        }
        None
    }
    fn report(&self, out: &mut Vec<String>) {
        self.line.report(out);
    }
}

struct Peer {
    name: &'static str,
    play: DropIn,
    world: World,
    ledger: regions::Ledger,
    /// Each frame's checksum, the last word on it.
    sums: HashMap<u32, u64>,
    /// Every line this peer made, so it can hang them all up.
    #[allow(dead_code)]
    made: Arc<Mutex<Vec<u32>>>,
    gone: bool,
    switches: u32,
    /// Press "Start match" on the next frame made.
    ready: bool,
    rng: u64,
    /// Not polled at all for now: a page in a hidden tab, or a game that
    /// vanished without closing.
    asleep: bool,
    /// When it last made a new frame, and the longest it has gone without.
    last: Instant,
    longest: Duration,
    /// Frames taken back at a switch, the most at once.
    rewound: u32,
}

struct Room {
    hall: Hall,
    switch: Switchboard,
    start: World,
    peers: Vec<Peer>,
    began: Instant,
    /// Lose one packet in this many on every line (0: none): the browser's
    /// data channel, unordered and never resent (`net::browser`).
    loss: usize,
    /// How long a packet takes one way.
    late: Duration,
}

impl Room {
    fn new() -> Room {
        Room {
            hall: Hall::default(),
            switch: Switchboard::default(),
            start: start(),
            peers: Vec::new(),
            began: Instant::now(),
            loss: 0,
            late: Duration::ZERO,
        }
    }

    fn arrive(&mut self, name: &'static str, id: u64, class: Class) {
        let switch = self.switch.clone();
        let made: Arc<Mutex<Vec<u32>>> = Arc::default();
        let mine = made.clone();
        let (board, loss, late) = (self.hall.board(), self.loss, self.late);
        let lobby: Box<dyn net::lobby::Gathering> = if loss > 0 {
            Box::new(Lobby::new(
                board,
                move || Lossy::new(switch.line(), loss, id),
                id,
                "t",
                MAX_PLAYERS,
                class,
            ))
        } else {
            Box::new(Lobby::new(
                board,
                move || {
                    let line = switch.line();
                    mine.lock().unwrap().push(line.serial());
                    Late {
                        line,
                        late,
                        coming: Default::default(),
                    }
                },
                id,
                "t",
                MAX_PLAYERS,
                class,
            ))
        };
        let world = self.start.clone();
        let ledger = regions::Ledger::new(&world, 0, false);
        self.peers.push(Peer {
            name,
            play: DropIn::new(lobby, 2),
            world,
            ledger,
            sums: HashMap::new(),
            made,
            gone: false,
            switches: 0,
            ready: false,
            asleep: false,
            last: Instant::now(),
            longest: Duration::ZERO,
            rewound: 0,
            rng: id.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
        });
    }

    #[allow(dead_code)]
    fn leave(&mut self, name: &str) {
        let p = self.peers.iter_mut().find(|p| p.name == name).unwrap();
        for &serial in p.made.lock().unwrap().iter() {
            self.switch.hang_up(serial);
        }
        // Lines the others made to it are hung up from their end too.
        p.gone = true;
    }

    /// One round: every peer that is here tends its room and plays a frame.
    fn round(&mut self) {
        let now = self.began.elapsed().as_millis() as u64;
        for p in self.peers.iter_mut().filter(|p| !p.gone && !p.asleep) {
            let had = (p.world.frame, p.play.epoch);
            let change = p.play.tend(now, &mut p.world, &self.start, &mut p.ledger);
            if change == Change::Started {
                p.sums.clear();
            }
            let travel = p.play.travel();
            let handle = p.play.handle;
            let Some(session) = &mut p.play.session else {
                continue;
            };
            session.poll_remote_clients();
            for event in session.events() {
                if let net::ggrs::GgrsEvent::DesyncDetected { frame, .. } = event {
                    println!("  {}: DESYNC at frame {frame}", p.name);
                    p.asleep = true;
                }
            }
            if session.current_state() != net::ggrs::SessionState::Running {
                continue;
            }
            let base = p.play.base as i32;
            let world_confirmed = |c: i32| if c < 0 { c } else { base + c };
            if !net::may_advance(
                &mut p.ledger,
                world_confirmed(session.confirmed_frame()),
                &p.world,
            ) {
                continue;
            }
            p.rng ^= p.rng << 13;
            p.rng ^= p.rng >> 7;
            p.rng ^= p.rng << 17;
            let mut input = Input::aimed((p.rng & 0x1ff) as u16, (p.rng >> 20) as u16);
            if let Some(t) = travel {
                input = input.travelling(t);
            } else if p.ready {
                input = input.travelling(sim::input::Travel::START);
            }
            if session
                .add_local_input(handle, NetInput::from(input))
                .is_err()
            {
                continue;
            }
            let Ok(requests) = session.advance_frame() else {
                continue;
            };
            let confirmed = world_confirmed(session.confirmed_frame());
            let advanced = requests
                .iter()
                .any(|r| matches!(r, net::ggrs::GgrsRequest::AdvanceFrame { .. }));
            if advanced {
                p.longest = p.longest.max(p.last.elapsed());
                p.last = Instant::now();
            }
            if travel.is_some() && advanced {
                p.play.sent();
            } else if p.ready && advanced {
                p.ready = false;
            }
            let sums = &mut p.sums;
            let seats = p.play.seats.clone();
            handle_requests_seated(
                &mut p.world,
                requests,
                &mut p.ledger,
                &seats,
                |_, _, after| {
                    sums.insert(after.frame, after.checksum());
                },
            );
            if let Ok(c) = u32::try_from(confirmed) {
                p.ledger.confirm_through(c, &p.world);
            }
            // The crowd's leaders, as the game relays them.
            if let Some(post) = p.play.post.clone() {
                let grid = sim::region::Grid::tuned();
                let epoch = (p.world.frame / sim::tuning::crowd_epoch()) as u16;
                let members: Vec<net::cells::Member> = p
                    .play
                    .roster
                    .iter()
                    .zip(&p.play.seats)
                    .map(|(id, &seat)| net::cells::Member { seat, id: *id })
                    .collect();
                let me = p.play.seat();
                for a in p.ledger.summed() {
                    if !net::cells::leads(&p.world, &grid, &members, a.region, epoch, me) {
                        continue;
                    }
                    for (player, &other) in p.play.seats.iter().enumerate() {
                        if player != handle
                            && a.region.neighbours().iter().any(|n| {
                                net::cells::leads(&p.world, &grid, &members, *n, epoch, other)
                            })
                        {
                            post.post(net::Peer::Line(player as u8), a);
                        }
                    }
                }
                for a in post.collect(p.world.frame, sim::tuning::crowd_epoch()) {
                    p.ledger.offer_heard(a);
                }
            }
            if p.play.after(&mut p.world, &mut p.ledger) == Change::Switched {
                p.switches += 1;
                p.rewound = p.rewound.max((had.0 + 1).saturating_sub(p.world.frame));
                // The frames past the switch were dropped with the old
                // session: what is kept from here is the new one's.
                let from = p.world.frame;
                p.sums.retain(|f, _| *f <= from);
            }
        }
    }

    /// Play for `secs`, and say what each peer's worst wait for a new frame was.
    fn play(&mut self, what: &str, secs: f32) {
        for p in &mut self.peers {
            (p.last, p.longest, p.rewound) = (Instant::now(), Duration::ZERO, 0);
        }
        let until = Instant::now() + Duration::from_secs_f32(secs);
        while Instant::now() < until {
            let t = Instant::now();
            self.round();
            std::thread::sleep(Duration::from_micros(16_667).saturating_sub(t.elapsed()));
        }
        println!("{what}");
        for p in self.peers.iter_mut().filter(|p| !p.gone && !p.asleep) {
            p.longest = p.longest.max(p.last.elapsed());
            println!(
                "  {}: frame {}, seats {:?}, longest wait for a frame {} ms, frames taken back {}, {:?}",
                p.name,
                p.world.frame,
                p.play.seats,
                p.longest.as_millis(),
                p.rewound,
                p.play.lobby.status(),
            );
        }
    }

    fn peer(&mut self, name: &str) -> &mut Peer {
        self.peers.iter_mut().find(|p| p.name == name).unwrap()
    }
}

#[test]
#[ignore]
fn coming_and_going_in_the_underfall() {
    let mut r = Room::new();
    println!(
        "World {} bytes; seats in the link {SEATS}",
        std::mem::size_of::<World>()
    );
    r.arrive("ann", 0x10, Class::Champion);
    r.play("ann alone, 2 s", 2.0);
    r.arrive("bo", 0x20, Class::Elementalist);
    r.play("bo comes, 6 s", 6.0);
    r.arrive("cy", 0x30, Class::DualMage);
    r.play("cy comes into it, 6 s", 6.0);
    r.arrive("dee", 0x40, Class::BloodMage);
    r.play("dee comes into it, 6 s", 6.0);
    r.leave("dee");
    r.play("dee closes the game, 4 s", 4.0);
    r.peer("cy").asleep = true;
    r.play("cy's tab is hidden, 3 s", 3.0);
    r.peer("cy").asleep = false;
    r.play("cy is back, 4 s", 4.0);
    r.peer("cy").asleep = true;
    r.play("cy vanishes without closing, 20 s", 20.0);
    r.peer("cy").asleep = false;
    r.play("cy comes back after 20 s, 6 s", 6.0);
    r.peer("ann").gone = false;
    r.leave("ann");
    r.play("ann, the host, closes the game, 4 s", 4.0);
}

/// The same coming and going between houses: what the pause at a join is made of.
#[test]
#[ignore]
fn coming_and_going_with_distance_between() {
    for ms in [20, 50, 100] {
        let mut r = Room::new();
        r.late = Duration::from_millis(ms);
        r.arrive("ann", 0x10, Class::Champion);
        r.arrive("bo", 0x20, Class::Elementalist);
        r.play(&format!("== {ms} ms one way: ann and bo start, 8 s"), 8.0);
        r.play("the two play, 4 s", 4.0);
        r.arrive("cy", 0x30, Class::DualMage);
        r.play("cy comes into it, 8 s", 8.0);
        r.leave("cy");
        r.play("cy closes the game, 4 s", 4.0);
    }
}

/// The valley's own session (`net::group`), which has no introductions to make
/// again: a third coming into a group of two in the town, the same distances.
#[test]
#[ignore]
fn a_third_comes_into_a_group_in_the_town() {
    for ms in [20, 50, 100] {
        let (hall, switch) = (Hall::default(), Switchboard::default());
        let arrive = |id: u64| {
            let switch = switch.clone();
            let lobby = Lobby::new(
                hall.board(),
                move || Late {
                    line: switch.line(),
                    late: Duration::from_millis(ms),
                    coming: Default::default(),
                },
                id,
                "t",
                MAX_PLAYERS,
                Class::Champion,
            );
            net::group::Room::new(Box::new(lobby))
        };
        let mut rooms = vec![arrive(0x10), arrive(0x20)];
        let began = Instant::now();
        let mut last = [Instant::now(); 3];
        let mut longest = [Duration::ZERO; 3];
        let mut came = None;
        let mut met = None;
        let mut before = 0;
        while began.elapsed() < Duration::from_secs(40) {
            let t = Instant::now();
            if came.is_none() && began.elapsed() > Duration::from_secs(8) {
                came = Some(
                    rooms
                        .iter()
                        .map(|r| r.session.as_ref().unwrap().members().len())
                        .collect::<Vec<_>>(),
                );
                rooms.push(arrive(0x30));
                last = [Instant::now(); 3];
                longest = [Duration::ZERO; 3];
            }
            let now = began.elapsed().as_millis() as u64;
            for (i, r) in rooms.iter_mut().enumerate() {
                r.tend(now, || {
                    World::arrive(
                        [Class::Champion],
                        Default::default(),
                        sim::valley::START,
                        None,
                        1,
                    )
                });
                if let Some(s) = &mut r.session
                    && s.tick(Input::default())
                {
                    longest[i] = longest[i].max(last[i].elapsed());
                    last[i] = Instant::now();
                }
            }
            let all = rooms
                .iter()
                .all(|r| r.session.as_ref().is_some_and(|s| s.members().len() == 3));
            if met.is_none() && rooms.len() == 3 && all {
                met = Some(began.elapsed().as_millis() - 8_000);
            }
            if std::env::var("ROOMS_TRACE").is_ok()
                && rooms.len() == 3
                && now / 1000 != before / 1000
            {
                for r in &rooms {
                    println!("  {} s {:?}", now / 1000, r.session);
                }
            }
            before = now;
            std::thread::sleep(Duration::from_micros(16_667).saturating_sub(t.elapsed()));
        }
        println!("  one group of three after {met:?} ms");
        println!(
            "{ms} ms one way: groups before {came:?}, after {:?}; longest wait for a frame {:?} ms",
            rooms
                .iter()
                .map(|r| r.session.as_ref().unwrap().members().len())
                .collect::<Vec<_>>(),
            longest.map(|d| d.as_millis()),
        );
    }
}

/// A member of a group whose page is hidden: how long the other waits.
#[test]
#[ignore]
fn a_member_of_a_group_goes_silent() {
    let (hall, switch) = (Hall::default(), Switchboard::default());
    let mut rooms: Vec<net::group::Room> = [0x10u64, 0x20]
        .iter()
        .map(|&id| {
            let switch = switch.clone();
            let class = Class::Champion;
            let make = move || switch.line();
            let lobby = Lobby::new(hall.board(), make, id, "t", MAX_PLAYERS, class);
            net::group::Room::new(Box::new(lobby))
        })
        .collect();
    let began = Instant::now();
    let mut last = Instant::now();
    let mut longest = Duration::ZERO;
    let mut heard = 2;
    while began.elapsed() < Duration::from_secs(45) {
        if heard == 2 && began.elapsed() > Duration::from_secs(5) {
            heard = 1;
            longest = Duration::ZERO;
        }
        let now = began.elapsed().as_millis() as u64;
        for r in rooms.iter_mut().take(heard) {
            r.tend(now, || {
                World::arrive(
                    [Class::Champion],
                    Default::default(),
                    sim::valley::START,
                    None,
                    1,
                )
            });
        }
        for (i, r) in rooms.iter_mut().enumerate().take(heard) {
            if let Some(s) = &mut r.session
                && s.tick(Input::default())
                && i == 0
            {
                longest = longest.max(last.elapsed());
                last = Instant::now();
            }
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    println!(
        "silent for 40 s: the other's longest wait {} ms, still waiting {} ms",
        longest.as_millis(),
        last.elapsed().as_millis()
    );
}

/// Two in a room of groups, standing where a link puts them: one group?
#[test]
#[ignore]
fn do_two_in_a_room_of_groups_meet() {
    for (name, place) in [
        ("the town", sim::valley::START),
        ("the Underfall", sim::underfall::START),
    ] {
        let hall = Hall::default();
        let switch = Switchboard::default();
        let mut rooms: Vec<net::group::Room> = [0x10u64, 0x20]
            .iter()
            .map(|&id| {
                let switch = switch.clone();
                let lobby = Lobby::new(
                    hall.board(),
                    move || switch.line(),
                    id,
                    "t",
                    MAX_PLAYERS,
                    Class::Champion,
                );
                net::group::Room::new(Box::new(lobby))
            })
            .collect();
        let began = Instant::now();
        let mut met = None;
        while began.elapsed() < Duration::from_secs(20) && met.is_none() {
            let now = began.elapsed().as_millis() as u64;
            for r in &mut rooms {
                r.tend(now, || {
                    World::arrive([Class::Champion], Default::default(), place, None, 1)
                });
                if let Some(s) = &mut r.session {
                    s.tick(Input::default());
                }
            }
            if rooms
                .iter()
                .all(|r| r.session.as_ref().is_some_and(|s| s.members().len() == 2))
            {
                met = Some(began.elapsed());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let s = rooms[0].session.as_ref().expect("a session");
        println!(
            "{name}: {}; keeps a Meadow {}, creatures there {}, frame {}",
            met.map_or("never one group in 20 s".into(), |t| format!(
                "one group after {} ms",
                t.as_millis()
            )),
            s.world.meadow.on,
            s.world.creatures_here(),
            s.world.frame,
        );
        let m = sim::group::merge(&s.world, &rooms[1].session.as_ref().unwrap().world);
        println!("  merge says {:?}", m.err());
    }
}
