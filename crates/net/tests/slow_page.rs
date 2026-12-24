//! **A page that stands still while it loads can still be joined.**
//!
//! A browser prepares its graphics on the page's own thread, and on a slow
//! machine that is half a minute in which the page reads no note and answers
//! nobody. The room gives two networks thirty seconds to open a line, and
//! used to count them by the clock on the wall: they were gone before the page
//! took its third step, at both ends (2026-12-24). Here two rooms are driven
//! by a clock of the test's own, and one of them is not polled for a while.

use net::lobby::{Gathering, Lobby};
use net::loopback::{Hall, MemoryBoard, Switchboard, SwitchedLine};
use net::meet::{Line, LineState};
use sim::Class;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Peer = Lobby<MemoryBoard, Box<dyn Line>>;

const HOST: u64 = 1;
const FRIEND: u64 = 2;

fn peer(hall: &Hall, id: u64, line: impl Fn() -> Box<dyn Line> + Send + Sync + 'static) -> Peer {
    Lobby::new(hall.board(), line, id, "t", 2, Class::Champion)
}

/// How a line between two browsers is getting on, by the offer it began with:
/// each end's looks at it since the answer was accepted, and whether that end
/// still has it.
#[derive(Default)]
struct Opening {
    looks: [u32; 2],
    gone: [bool; 2],
}

type Openings = Arc<Mutex<HashMap<String, Opening>>>;

/// How many looks each end takes before the line is open.
const LOOKS: u32 = 20;

/// **A line that opens the way a browser's does.** It takes a moment to say
/// how it can be reached; once its answer is accepted, both ends have to be
/// awake a while before it is open; and one whose far end was thrown away
/// before that is never told: it goes on trying.
struct Browsers {
    line: SwitchedLine,
    asked: Option<u64>,
    end: usize,
    offer: String,
    openings: Openings,
}

/// What the lines of one test are made from.
#[derive(Clone, Default)]
struct Exchange(Switchboard, Openings);

impl Exchange {
    fn line(&self) -> Browsers {
        Browsers {
            line: self.0.line(),
            asked: None,
            end: 0,
            offer: String::new(),
            openings: self.1.clone(),
        }
    }
}

impl Drop for Browsers {
    fn drop(&mut self) {
        let mut all = self.openings.lock().unwrap();
        all.entry(self.offer.clone()).or_default().gone[self.end] = true;
    }
}

impl Line for Browsers {
    fn offer(&mut self) {
        self.line.offer();
        self.offer = format!("offer {}", self.line.serial());
    }
    fn answer(&mut self, offer: &str) {
        self.line.answer(offer);
        self.end = 1;
        self.offer = offer.into();
    }
    fn accept(&mut self, answer: &str) {
        self.line.accept(answer);
    }
    fn description(&mut self, now: u64) -> Option<String> {
        let asked = *self.asked.get_or_insert(now);
        (now >= asked + 1_500)
            .then(|| self.line.description(now))
            .flatten()
    }
    fn state(&mut self) -> LineState {
        let at = self.line.state();
        if at != LineState::Open {
            return at;
        }
        let mut all = self.openings.lock().unwrap();
        let it = all.entry(self.offer.clone()).or_default();
        let open = it.looks.iter().all(|n| *n >= LOOKS);
        match (open, it.gone[1 - self.end]) {
            (true, true) => LineState::Failed,
            (true, false) => LineState::Open,
            (false, true) => LineState::Negotiating,
            (false, false) => {
                it.looks[self.end] += 1;
                LineState::Negotiating
            }
        }
    }
    fn send(&mut self, packet: &[u8]) {
        self.line.send(packet);
    }
    fn recv(&mut self) -> Option<Vec<u8>> {
        self.line.recv()
    }
}

fn pair() -> [Peer; 2] {
    let hall = Hall::default();
    let switch = Exchange::default();
    [HOST, FRIEND].map(|id| {
        let switch = switch.clone();
        peer(&hall, id, move || Box::new(switch.line()))
    })
}

fn together(p: &Peer) -> bool {
    p.lineup().is_some_and(|l| l.go && l.members.len() == 2)
}

/// Poll both every `step` until `until`, the `frozen` one not at all for
/// `freeze` once it has first been told who sits where -- the moment its
/// thirty seconds used to begin. Returns when each failed, and the other's
/// words half way through the freeze.
fn play(
    peers: &mut [Peer; 2],
    step: u64,
    frozen: usize,
    freeze: u64,
    until: u64,
) -> ([Option<(u64, String)>; 2], &'static str) {
    let mut failed = [None, None];
    let mut asleep_from: Option<u64> = None;
    let mut said = "";
    let mut now = 1_000;
    while now < until {
        for (k, p) in peers.iter_mut().enumerate() {
            let asleep = asleep_from.is_some_and(|t| now > t && now - t < freeze);
            if k == frozen && asleep {
                continue;
            }
            p.poll(now);
            if failed[k].is_none() {
                failed[k] = p.failed().map(|why| (now, why));
            }
            if k == frozen && asleep_from.is_none() && p.lineup().is_some() {
                asleep_from = Some(now);
            }
        }
        if asleep_from.is_some_and(|t| now - t == freeze / 2 / step * step) {
            said = peers[1 - frozen].status();
        }
        now += step;
    }
    (failed, said)
}

/// Either of them may be the one that is loading, for forty seconds or for a
/// minute and a half, on a quick machine and on one that draws a picture
/// every three seconds.
#[test]
fn a_friend_whose_page_stands_still_is_waited_for() {
    for step in [100, 3_000] {
        for frozen in [0, 1] {
            for freeze in [10_000, 40_000, 90_000] {
                let mut peers = pair();
                let (failed, said) = play(&mut peers, step, frozen, freeze, 200_000);
                let what = format!("step {step}, {frozen} frozen for {freeze}");
                assert_eq!(failed, [None, None], "{what}");
                assert!(peers.iter().all(together), "{what}: not together");
                assert!(!said.is_empty(), "{what}: never froze");
                if freeze > 10_000 {
                    assert!(said.contains("loading"), "{what}: it said {said:?}");
                }
            }
        }
    }
}

/// Three come into a room one after another, in every order of their ids --
/// which say who offers a line to whom, and with the coming who is host -- and
/// each in turn stands still, beginning at every moment of the meeting.
/// Whoever was part way to whom, nobody is told it failed.
#[test]
fn three_meet_whoever_stands_still_and_whenever() {
    for ids in [
        [1, 2, 3],
        [1, 3, 2],
        [2, 1, 3],
        [2, 3, 1],
        [3, 1, 2],
        [3, 2, 1],
    ] {
        for frozen in 0..3 {
            for from in (1_000..8_000).step_by(200) {
                for freeze in [12_000, 40_000] {
                    let hall = Hall::default();
                    let switch = Exchange::default();
                    let mut peers: Vec<Option<Peer>> = (0..3).map(|_| None).collect();
                    for now in (1_000..130_000).step_by(100) {
                        for (k, p) in peers.iter_mut().enumerate() {
                            if now < 1_000 + 700 * k as u64 {
                                continue;
                            }
                            let p = p.get_or_insert_with(|| {
                                let switch = switch.clone();
                                Lobby::new(
                                    hall.board(),
                                    move || Box::new(switch.line()) as Box<dyn Line>,
                                    ids[k],
                                    "t",
                                    3,
                                    Class::Champion,
                                )
                            });
                            if k != frozen || now < from || now >= from + freeze {
                                p.poll(now);
                            }
                        }
                    }
                    let what = format!("{ids:?}, {frozen} frozen from {from} for {freeze}");
                    // The two awake may have started without the third, who is
                    // then a newcomer to a running match (`drop_in.rs`).
                    for (k, p) in peers.iter().enumerate() {
                        let p = p.as_ref().expect("came in");
                        assert_eq!(p.failed(), None, "{what}: {k}");
                        let started = p.lineup().is_some_and(|l| l.go && l.has(ids[k]));
                        assert!(started || k == frozen, "{what}: {k} waits");
                    }
                }
            }
        }
    }
}

/// **An end that had its answer and then stood still offers again.** Two of
/// three stand still together, the offering one a little longer, so the host
/// lets both go and has them back one after the other: the one that answered
/// has thrown its line away, and the one that offered still holds a line whose
/// answer it accepted. (Of two alone the host always makes the offer, and
/// offers afresh to whoever comes back.)
#[test]
fn two_who_stood_still_find_each_other_again() {
    for from in (1_000..8_000).step_by(100) {
        for later in [500, 1_000, 2_000, 3_000] {
            let hall = Hall::default();
            let switch = Exchange::default();
            let mut peers = [1, 2, 3].map(|id| {
                let switch = switch.clone();
                Lobby::new(
                    hall.board(),
                    move || Box::new(switch.line()) as Box<dyn Line>,
                    id,
                    "t",
                    3,
                    Class::Champion,
                )
            });
            for now in (1_000..160_000).step_by(100) {
                peers[0].poll(now);
                if now < from || now >= from + 20_000 + later {
                    peers[1].poll(now);
                }
                if now < from || now >= from + 20_000 {
                    peers[2].poll(now);
                }
            }
            for (k, p) in peers.iter().enumerate() {
                assert_eq!(p.failed(), None, "from {from}, {later} later: {k}");
            }
        }
    }
}

/// A line the browser gives up on by itself, as it does when the far page
/// stands still just after it is answered; the next one works.
struct GivesUp {
    line: Browsers,
    looks: Option<u32>,
}

impl Line for GivesUp {
    fn offer(&mut self) {
        self.line.offer();
    }
    fn answer(&mut self, offer: &str) {
        self.line.answer(offer);
    }
    fn accept(&mut self, answer: &str) {
        if self.looks.is_none() {
            self.line.accept(answer);
        }
    }
    fn description(&mut self, now: u64) -> Option<String> {
        self.line.description(now)
    }
    fn state(&mut self) -> LineState {
        match &mut self.looks {
            Some(0) => LineState::Failed,
            Some(n) => {
                *n -= 1;
                LineState::Negotiating
            }
            None => self.line.state(),
        }
    }
    fn send(&mut self, packet: &[u8]) {
        self.line.send(packet);
    }
    fn recv(&mut self) -> Option<Vec<u8>> {
        self.line.recv()
    }
}

#[test]
fn a_line_the_browser_gave_up_on_is_tried_again() {
    for gives_up in [HOST, FRIEND] {
        let hall = Hall::default();
        let switch = Exchange::default();
        let mut peers = [HOST, FRIEND].map(|id| {
            let switch = switch.clone();
            let made = std::sync::atomic::AtomicU32::new(0);
            peer(&hall, id, move || {
                let first = made.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 0;
                Box::new(GivesUp {
                    line: switch.line(),
                    looks: (first && id == gives_up).then_some(50),
                })
            })
        });
        let (failed, _) = play(&mut peers, 100, 0, 0, 60_000);
        assert_eq!(failed, [None, None], "{gives_up} gave up");
        assert!(
            peers.iter().all(together),
            "{gives_up} gave up: not together"
        );
    }
}

/// A friend who really went is given up on by the one who would connect to
/// them -- and it is not put down to the network.
#[test]
fn a_host_who_never_comes_back_is_given_up_on() {
    let mut peers = pair();
    let ([_, friend], _) = play(&mut peers, 100, 0, u64::MAX, 300_000);
    let (at, why) = friend.expect("the friend gives up");
    assert!((100_000..150_000).contains(&at), "at {at} ms");
    assert!(why.contains("stopped answering"), "{why}");
}

/// The host goes on waiting, and says for whom.
#[test]
fn a_host_whose_friend_goes_keeps_the_room_open() {
    let mut peers = pair();
    let ([host, _], _) = play(&mut peers, 100, 1, u64::MAX, 300_000);
    assert_eq!(host, None);
    assert!(
        peers[0].status().contains("gone quiet"),
        "{}",
        peers[0].status()
    );
}

/// A line between two networks that will not take one.
struct Refused;

impl Line for Refused {
    fn offer(&mut self) {}
    fn answer(&mut self, _: &str) {}
    fn accept(&mut self, _: &str) {}
    fn description(&mut self, _: u64) -> Option<String> {
        Some("x".into())
    }
    fn state(&mut self) -> LineState {
        LineState::Negotiating
    }
    fn send(&mut self, _: &[u8]) {}
    fn recv(&mut self) -> Option<Vec<u8>> {
        None
    }
}

/// Two pages wide awake whose networks will not have it are still told so, in
/// the thirty seconds they always were.
#[test]
fn a_network_that_refuses_is_still_said_so() {
    let hall = Hall::default();
    let mut peers = [HOST, FRIEND].map(|id| peer(&hall, id, || Box::new(Refused)));
    let (failed, _) = play(&mut peers, 100, 0, 0, 60_000);
    for f in failed {
        let (at, why) = f.expect("it gives up");
        assert!((30_000..36_000).contains(&at), "at {at} ms");
        assert!(why.contains("networks would not open"), "{why}");
    }
}

/// A line whose ends each take six seconds to say how they can be reached.
struct SlowToSay {
    line: Browsers,
    asked: Option<u64>,
}

impl Line for SlowToSay {
    fn offer(&mut self) {
        self.line.offer();
    }
    fn answer(&mut self, offer: &str) {
        self.line.answer(offer);
    }
    fn accept(&mut self, answer: &str) {
        self.line.accept(answer);
    }
    fn description(&mut self, now: u64) -> Option<String> {
        let asked = *self.asked.get_or_insert(now);
        let said = self.line.description(now);
        said.filter(|_| now >= asked + 6_000)
    }
    fn state(&mut self) -> LineState {
        self.line.state()
    }
    fn send(&mut self, packet: &[u8]) {
        self.line.send(packet);
    }
    fn recv(&mut self) -> Option<Vec<u8>> {
        self.line.recv()
    }
}

/// **A line is not thrown away for how long its answer took.** Twelve seconds
/// went by before this one was accepted; the ten it is then tried for begin
/// there, or no such line would ever open.
#[test]
fn an_answer_slow_to_come_is_still_tried() {
    let hall = Hall::default();
    let switch = Exchange::default();
    let mut peers = [HOST, FRIEND].map(|id| {
        let switch = switch.clone();
        peer(&hall, id, move || {
            Box::new(SlowToSay {
                line: switch.line(),
                asked: None,
            })
        })
    });
    let (failed, _) = play(&mut peers, 100, 0, 0, 60_000);
    assert_eq!(failed, [None, None]);
    assert!(peers.iter().all(together), "not together");
}
