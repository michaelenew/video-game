//! **The Meadow through the lobby**: the late join that is not a harness's --
//! lobbies on an in-memory board, lines on a switchboard, each peer driven
//! the way the game's online driver drives one (`net::drop_in`) in the
//! Underfall, where a herd is in the world and two more are records in the
//! Meadow. A third and a fourth come in mid-match: the host's lobby sends each
//! the world **and the Meadow's checkpoint** (`Gathering::send_world`), the
//! lineup restarts on every peer at the frame they are seated
//! (`DropIn::after`, `Ledger::begin`), and all four agree on every frame and
//! on the Meadow itself.
//!
//! (A browser peer reaches the same lobby over a WebRTC data channel: the
//! lobby is generic over its line, `net::meet::Line`, and the world travels
//! the same chunks. What is not run here is the channel itself.)

use net::drop_in::{Change, DropIn};
use net::lobby::Lobby;
use net::loopback::{Hall, Lossy, Switchboard};
use net::{NetInput, handle_requests_seated};
use sim::{Class, Input, World};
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
        seats: 4,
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
        }
    }

    fn arrive(&mut self, name: &'static str, id: u64, class: Class) {
        let switch = self.switch.clone();
        let made: Arc<Mutex<Vec<u32>>> = Arc::default();
        let mine = made.clone();
        let (board, loss) = (self.hall.board(), self.loss);
        let lobby: Box<dyn net::lobby::Gathering> = if loss > 0 {
            Box::new(Lobby::new(
                board,
                move || Lossy::new(switch.line(), loss, id),
                id,
                "t",
                4,
                class,
            ))
        } else {
            Box::new(Lobby::new(
                board,
                move || {
                    let line = switch.line();
                    mine.lock().unwrap().push(line.serial());
                    line
                },
                id,
                "t",
                4,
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
        for p in self.peers.iter_mut().filter(|p| !p.gone) {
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
                    panic!("{}: desync at frame {frame}", p.name);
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
                // The frames past the switch were dropped with the old
                // session: what is kept from here is the new one's.
                let from = p.world.frame;
                p.sums.retain(|f, _| *f <= from);
            }
        }
    }

    fn run_until(&mut self, limit: Duration, done: impl Fn(&Room) -> bool) {
        let until = Instant::now() + limit;
        while Instant::now() < until {
            self.round();
            if done(self) {
                return;
            }
            std::thread::sleep(Duration::from_micros(500));
        }
        let state: Vec<String> = self
            .peers
            .iter()
            .map(|p| {
                format!(
                    "{}: frame {} epoch {} seats {:?} running {} state {:?} confirmed {} -- {}",
                    p.name,
                    p.world.frame,
                    p.play.epoch,
                    p.play.seats,
                    p.play.session.is_some(),
                    p.play.session.as_ref().map(|s| s.current_state()),
                    p.play.confirmed(),
                    p.play.lobby.status()
                )
            })
            .collect();
        let reports: Vec<String> = self
            .peers
            .iter()
            .map(|p| format!("{}: {}", p.name, p.play.lobby.report().join(" | ")))
            .collect();
        panic!("timed out:\n{}\n{}", state.join("\n"), reports.join("\n"));
    }

    fn here(&self) -> impl Iterator<Item = &Peer> {
        self.peers.iter().filter(|p| !p.gone)
    }

    /// Everybody here plays the same lineup and has made `frames` frames in it.
    fn settled(&self, players: usize, frames: u32) -> bool {
        let here: Vec<&Peer> = self.here().collect();
        let Some(first) = here.first() else {
            return false;
        };
        // Frames made in the session running now: past where it began.
        here.iter().all(|p| {
            p.play.seats.len() == players
                && p.play.epoch == first.play.epoch
                && p.play.session.is_some()
                && p.world.frame > p.play.base + frames
        })
    }

    /// Every frame everybody here has confirmed and played again since, the
    /// same on all of them.
    fn agree(&self) {
        let here: Vec<&Peer> = self.here().collect();
        let confirmed = here
            .iter()
            .filter(|p| p.play.session.is_some())
            .map(|p| p.play.confirmed())
            .min()
            .unwrap_or(0)
            .max(0) as u32;
        let from = here
            .iter()
            .map(|p| p.sums.keys().min().copied().unwrap_or(0))
            .max()
            .unwrap_or(0);
        let mut checked = 0;
        for f in from..confirmed.saturating_sub(12) {
            let sums: Vec<Option<&u64>> = here.iter().map(|p| p.sums.get(&f)).collect();
            if sums.iter().all(Option::is_some) {
                checked += 1;
                assert!(
                    sums.windows(2).all(|w| w[0] == w[1]),
                    "frame {f}: {:?}",
                    here.iter()
                        .map(|p| (p.name, p.sums.get(&f)))
                        .collect::<Vec<_>>()
                );
            }
        }
        assert!(checked > 30, "only {checked} frames to compare");
    }
}

fn meadow_of(p: &Peer) -> &sim::meadow::Meadow {
    p.ledger.meadow()
}

/// Everybody has the same Meadow, as of the frame each last confirmed.
fn same_meadow(room: &Room) {
    let here: Vec<&Peer> = room.here().collect();
    // Digests are of the Meadow at its own frame; compare at the oldest.
    let at = here.iter().map(|p| meadow_of(p).through).min().unwrap();
    for p in &here {
        assert!(p.ledger.meadow().live, "{}: no Meadow", p.name);
        assert_eq!(
            meadow_of(p).violations,
            0,
            "{}: the Meadow contradicted the world",
            p.name
        );
        assert_eq!(meadow_of(p).late, 0, "{}: a report was late", p.name);
    }
    let digests: Vec<_> = here
        .iter()
        .map(|p| p.ledger.meadow_at(at).map(|m| m.digest()))
        .collect();
    assert!(
        digests.iter().all(Option::is_some),
        "frame {at} not kept: {digests:?}"
    );
    assert!(
        digests.windows(2).all(|w| w[0] == w[1]),
        "the Meadows differ at frame {at}: {digests:?}"
    );
}

#[test]
fn a_newcomer_is_sent_the_meadow_with_the_world() {
    let mut room = Room::new();
    room.arrive("a", 0x10, Class::Champion);
    room.arrive("b", 0x20, Class::Elementalist);
    room.run_until(Duration::from_secs(30), |r| r.settled(2, 400));
    room.agree();
    same_meadow(&room);
    // The first herd is in the world on both; the other two are not.
    for p in room.here() {
        assert!(p.world.critters.any(), "{}: the herd never came in", p.name);
        assert!(p.world.meadow.on);
    }

    // A third comes in mid-match: through the host's lobby, world and Meadow.
    room.arrive("c", 0x30, Class::DualMage);
    room.run_until(Duration::from_secs(30), |r| r.settled(3, 150));
    room.agree();
    same_meadow(&room);
    let c = room.peers.iter().find(|p| p.name == "c").unwrap();
    assert!(c.world.critters.any() && c.world.meadow.on);
    assert!(c.ledger.meadow().live);

    // And a fourth, which is the room's last seat.
    room.arrive("d", 0x40, Class::BloodMage);
    room.run_until(Duration::from_secs(30), |r| r.settled(4, 150));
    room.agree();
    same_meadow(&room);
    for p in room.here() {
        assert_eq!(p.play.seats, vec![0, 1, 2, 3]);
    }
}

/// **The browser's channel.** A page reaches the same lobby over a WebRTC data
/// channel that is unordered and never resent (`net::browser`, the channel's
/// `max_retransmits` is 0), so the world and its Meadow arrive in chunks of
/// which some are lost and are sent again until the newcomer says it has them
/// all. This is that, on lines that lose one packet in six. **What is not run
/// here is the channel itself**: no browser, no WebRTC.
#[test]
fn a_newcomer_is_sent_the_meadow_over_a_channel_that_loses_packets() {
    let mut room = Room::new();
    room.loss = 6;
    room.arrive("a", 0x10, Class::Champion);
    room.arrive("b", 0x20, Class::Elementalist);
    room.run_until(Duration::from_secs(60), |r| r.settled(2, 400));
    room.arrive("c", 0x30, Class::DualMage);
    room.run_until(Duration::from_secs(60), |r| r.settled(3, 150));
    room.agree();
    same_meadow(&room);
    let c = room.peers.iter().find(|p| p.name == "c").unwrap();
    assert!(c.world.critters.any() && c.ledger.meadow().live);
}
