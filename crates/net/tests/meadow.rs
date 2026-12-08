//! **The Meadow over real GGRS** (`sim::meadow`, decision 0007): two peers on
//! an in-process network with latency, jitter, loss and input delay, each
//! driven the way the game drives one -- the region gate (`net::may_advance`),
//! GGRS's requests serviced by the real glue (`net::handle_requests_kept`),
//! the books kept for the confirmed frames after each advance
//! (`Ledger::confirm_through`, which steps the Meadow) -- walking a scripted
//! fighter at the Underfall's three herds and away again, so that herds are
//! promoted and demoted again and again, many of them inside a rollback.
//!
//! - **Agreement.** Every confirmed frame's checksum is the same on both
//!   peers and the same as a single machine's with no network (`MEADOW_SEEDS`
//!   seeds of `MEADOW_FRAMES` frames, default 4 x 5,000; the bar of the
//!   spike, 20 x 20,000, is `agreement_twenty_seeds_of_twenty_thousand`,
//!   ignored by default, about two minutes in release).
//! - **The test can fail.** Told a frame is confirmed that is not -- the
//!   Meadow reading the head world -- it disagrees.
//! - **Late join.** A peer given the world and the Meadow's checkpoint
//!   (`net::raw::carry_bytes`) at a frame with hand-overs in flight plays on
//!   identical to a peer who never left; one given the world alone does not.
//!
//!   cargo test --release -p net --test meadow -- --nocapture

#[path = "../../sim/tests/meadow_script/mod.rs"]
mod meadow_script;

use ggrs::{
    DesyncDetection, GgrsError, GgrsEvent, GgrsRequest, Message, NonBlockingSocket, P2PSession,
    PlayerType, SessionBuilder, SessionState,
};
use meadow_script::*;
use net::{NetInput, Peer, SessionConfig};
use regions::Ledger;
use sim::meadow::{Meadow, tier};
use sim::state::MAX_PLAYERS;
use sim::{Input, World};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------------------
// An in-process network: latency in ticks, jitter (so reordering), loss.
// ---------------------------------------------------------------------------

struct Hub {
    q: [VecDeque<(u64, Message)>; 2],
    tick: u64,
    rng: Rng,
    lat: (u64, u64),
    lose_one_in: u64,
    /// Both sessions are running: GGRS retries a lost sync packet on a wall
    /// clock a loop that never sleeps does not reach, so none is lost before.
    live: bool,
}

struct Sock {
    hub: Arc<Mutex<Hub>>,
    me: usize,
}

impl NonBlockingSocket<Peer> for Sock {
    fn send_to(&mut self, msg: &Message, _: &Peer) {
        let mut h = self.hub.lock().unwrap();
        if h.live && h.lose_one_in > 0 && h.rng.next() % h.lose_one_in == 0 {
            return;
        }
        let (lo, hi) = h.lat;
        let d = lo + h.rng.next() % (hi - lo + 1);
        let at = h.tick + d;
        h.q[1 - self.me].push_back((at, msg.clone()));
    }
    fn receive_all_messages(&mut self) -> Vec<(Peer, Message)> {
        let mut h = self.hub.lock().unwrap();
        let now = h.tick;
        let mut out = Vec::new();
        let mut keep = VecDeque::new();
        while let Some((at, m)) = h.q[self.me].pop_front() {
            if at <= now {
                out.push((Peer::Line((1 - self.me) as u8), m));
            } else {
                keep.push_back((at, m));
            }
        }
        h.q[self.me] = keep;
        out
    }
}

fn session(me: usize, delay: usize, hub: &Arc<Mutex<Hub>>) -> P2PSession<SessionConfig> {
    SessionBuilder::<SessionConfig>::new()
        .with_num_players(2)
        .with_input_delay(delay)
        .with_max_prediction_window(net::MAX_ROLLBACK_FRAMES)
        .with_desync_detection_mode(DesyncDetection::On { interval: 30 })
        .add_player(PlayerType::Local, me)
        .unwrap()
        .add_player(PlayerType::Remote(Peer::Line((1 - me) as u8)), 1 - me)
        .unwrap()
        .start_p2p_session(Sock {
            hub: hub.clone(),
            me,
        })
        .unwrap()
}

// ---------------------------------------------------------------------------
// A peer: a world and the books (which keep the Meadow), driven as the game's
// online driver drives one.
// ---------------------------------------------------------------------------

struct Pk {
    me: usize,
    sess: P2PSession<SessionConfig>,
    world: World,
    ledger: Ledger,
    base: u32,
    delay: u32,
    reached: u32,
    /// The checksum of each frame as last saved.
    sum: Vec<u64>,
    /// The checksum of every frame at the moment it became final.
    conf: Vec<u64>,
    rollbacks: u32,
    promotions: u32,
    resim_promotions: u32,
    demotions: u32,
    desyncs: u32,
    max_lag: i32,
    /// Frames confirmed while a hand-over was in flight.
    in_flight: u32,
}

impl Pk {
    fn new(me: usize, delay: u32, hub: &Arc<Mutex<Hub>>, world: World, ledger: Ledger) -> Pk {
        let base = world.frame;
        Pk {
            me,
            sess: session(me, delay as usize, hub),
            world,
            ledger,
            base,
            delay,
            reached: base,
            sum: vec![0; 64],
            conf: Vec::new(),
            rollbacks: 0,
            promotions: 0,
            resim_promotions: 0,
            demotions: 0,
            desyncs: 0,
            max_lag: 0,
            in_flight: 0,
        }
    }

    /// Service GGRS's requests, one at a time, through the real glue. The
    /// walker's script moves it at the end of the frame it is keyed to, so
    /// the world every peer saves, confirms and re-runs from is the same.
    fn service(&mut self, sc: &Scenario, reqs: Vec<GgrsRequest<SessionConfig>>) {
        for req in reqs {
            let advance = matches!(req, GgrsRequest::AdvanceFrame { .. });
            match &req {
                GgrsRequest::SaveGameState { .. } => {
                    self.sum[(self.world.frame % 64) as usize] = self.world.checksum();
                }
                GgrsRequest::LoadGameState { .. } => self.rollbacks += 1,
                GgrsRequest::AdvanceFrame { .. } => {}
            }
            let next = self.world.frame + 1;
            let (due, n) = self.ledger.reports(next);
            let resim = next <= self.reached;
            // As a room's session is serviced (`net::drop_in`): GGRS's player `k`
            // is world seat `k`, and a seat nobody plays has left.
            net::handle_requests_seated(
                &mut self.world,
                vec![req],
                &mut self.ledger,
                &[0, 1],
                |_, _, _| {},
            );
            if advance {
                for r in &due[..n] {
                    match r.what {
                        sim::meadow::PROMOTE => {
                            self.promotions += 1;
                            if resim {
                                self.resim_promotions += 1;
                            }
                        }
                        _ => self.demotions += 1,
                    }
                }
                sc.warp(&mut self.world);
                self.reached = self.reached.max(self.world.frame);
            }
        }
    }

    /// Keep the books for every frame now final, which steps the Meadow.
    /// `mutate` is the mutation test: say every frame is final.
    fn confirm(&mut self, mutate: bool) {
        let c = self.sess.confirmed_frame();
        if c < 0 {
            return;
        }
        let head = self.world.frame;
        let lag = head as i32 - (self.base as i32 + c);
        self.max_lag = self.max_lag.max(lag);
        let cw = (self.base + c as u32).min(head);
        self.ledger
            .confirm_through(if mutate { head } else { cw }, &self.world);
        if self.ledger.meadow().due(cw + 1).1 > 0 {
            self.in_flight += 1;
        }
        // Record the checksum of every final frame whose state GGRS saved.
        let upto = cw.min(head.saturating_sub(1));
        while (self.base + self.conf.len() as u32) < upto {
            let f = self.base + self.conf.len() as u32;
            self.conf.push(self.sum[(f % 64) as usize]);
        }
    }
}

struct Net {
    lat: (u64, u64),
    lose_one_in: u64,
    skip_percent: u64,
    seed: u64,
}

fn net_for(seed: u64) -> (Net, [u32; 2]) {
    let mut r = Rng(0x1234_5678 ^ seed.wrapping_mul(0x9e37_79b9));
    for _ in 0..4 {
        r.next();
    }
    let delay_a = (seed % 13) as u32;
    let delay_b = (r.next() % 13) as u32;
    let lo = r.next() % 3;
    let hi = lo + 1 + seed % 7;
    (
        Net {
            lat: (lo, hi),
            lose_one_in: if seed % 4 == 3 { 25 } else { 0 },
            skip_percent: [0, 5, 12, 20][(seed % 4) as usize],
            seed,
        },
        [delay_a, delay_b],
    )
}

/// What the wire does to an input is part of the script, and the first frames
/// (before any delayed input lands) are the wire's blank.
fn scenario_for(seed: u64, frames: u32, w: &World) -> Scenario {
    let mut sc = Scenario::new(seed, frames, w);
    for v in [&mut sc.seat0, &mut sc.seat1] {
        for i in v.iter_mut() {
            *i = Input::from(NetInput::from(*i));
        }
        for i in v.iter_mut().take(16) {
            *i = Input::from(NetInput::default());
        }
    }
    sc
}

fn fresh_ledger(world: &World, me: usize) -> Ledger {
    let mut l = Ledger::new(world, me, false);
    l.sit(me);
    l.begin(world);
    l
}

/// **The no-network reference**: one machine, the same books, every frame
/// confirmed at once. Returns the checksum after every frame and the Meadow's
/// digest at the end.
/// `restart` is a frame at which the lineup restarts (`Ledger::begin` on the
/// world as it stands there, as `DropIn` does on every peer when somebody is
/// seated): the books begin again, the crowd's tape with them.
fn single_machine(sc: &Scenario, frames: u32, restart: Option<u32>) -> (Vec<u64>, u64) {
    let (mut w, _) = world();
    let mut ledger = fresh_ledger(&w, 0);
    let mut sums = Vec::new();
    for _ in 0..frames {
        // Every seat nobody plays has left, as the room's driver says it.
        let mut inputs = [Input::default().travelling(sim::input::Travel::LEFT); MAX_PLAYERS];
        inputs[0] = sc.input(0, w.frame);
        inputs[1] = sc.input(1, w.frame);
        ledger.record(&w, inputs);
        ledger.advance(&mut w, inputs);
        sc.warp(&mut w);
        ledger.confirm_through(w.frame, &w);
        if restart == Some(w.frame) {
            ledger.begin(&w);
        }
        sums.push(w.checksum());
    }
    (sums, ledger.meadow().digest())
}

/// Drive two peers until both have made `frames` frames and everything is
/// confirmed. `on_tick` sees both after every tick and says whether to stop.
fn play(
    sc: &Scenario,
    net: &Net,
    frames: u32,
    starts: [(World, Ledger); 2],
    delays: [u32; 2],
    mutate: bool,
    mut on_tick: impl FnMut(&mut [Pk; 2]) -> bool,
) -> ([Pk; 2], bool) {
    let hub = Arc::new(Mutex::new(Hub {
        q: [VecDeque::new(), VecDeque::new()],
        tick: 0,
        rng: Rng(0xfeed_f00d ^ net.seed),
        lat: net.lat,
        lose_one_in: net.lose_one_in,
        live: false,
    }));
    let [(w0, l0), (w1, l1)] = starts;
    let mut ps = [
        Pk::new(0, delays[0], &hub, w0, l0),
        Pk::new(1, delays[1], &hub, w1, l1),
    ];
    let mut pace = Rng(0xabcd ^ net.seed);
    let mut ticks = 0u64;
    let mut idle_after = 0;
    loop {
        ticks += 1;
        {
            let mut h = hub.lock().unwrap();
            h.tick = ticks;
            h.live = ps
                .iter()
                .all(|p| p.sess.current_state() == SessionState::Running);
        }
        let order = if ticks % 2 == 0 { [0, 1] } else { [1, 0] };
        for &i in &order {
            let p = &mut ps[i];
            p.sess.poll_remote_clients();
            for e in p.sess.events() {
                if let GgrsEvent::DesyncDetected { .. } = e {
                    p.desyncs += 1;
                }
            }
            if p.sess.current_state() != SessionState::Running {
                continue;
            }
            // The region gate, told what is confirmed before it is asked, as
            // the online driver does it every tick.
            let confirmed = p.sess.confirmed_frame();
            let in_world = if confirmed < 0 {
                -1
            } else {
                p.base as i32 + confirmed
            };
            if !net::may_advance(&mut p.ledger, in_world, &p.world) {
                continue;
            }
            let behind = pace.next() % 100 < net.skip_percent;
            let mut advanced = false;
            if p.world.frame < p.base + frames && !behind {
                let cf = p.sess.current_frame().max(0) as u32;
                let f = p.base + cf + p.delay;
                let inp = NetInput::from(sc.input(p.me, f));
                p.sess.add_local_input(p.me, inp).unwrap();
                match p.sess.advance_frame() {
                    Ok(reqs) => {
                        p.service(sc, reqs);
                        advanced = true;
                    }
                    Err(GgrsError::PredictionThreshold) => {}
                    Err(e) => panic!("ggrs: {e:?}"),
                }
            }
            // Only after an advance: GGRS corrects a mispredicted frame
            // inside `advance_frame`, and a frame is confirmed *and
            // corrected* only once that has run (`net::may_advance`).
            if advanced {
                p.confirm(mutate);
            }
        }
        if on_tick(&mut ps) {
            return (ps, false);
        }
        let done = ps.iter().all(|p| p.world.frame >= p.base + frames);
        if done {
            idle_after += 1;
            if idle_after > 400 {
                break;
            }
        }
        if ticks > (frames as u64) * 40 + 5_000 {
            return (ps, true);
        }
    }
    (ps, false)
}

struct Outcome {
    mismatches: u32,
    vs_ref: u32,
    compared: usize,
    promotions: u32,
    resim_promotions: u32,
    rollbacks: u32,
    desyncs: u32,
    late: u32,
    violations: u32,
    max_lag: i32,
    in_flight: u32,
    stalled: bool,
    digests_equal: bool,
}

fn run_seed(seed: u64, frames: u32, mutate: bool) -> Outcome {
    let (w, _) = world();
    let sc = scenario_for(seed, frames, &w);
    let (net, delays) = net_for(seed);
    let (rsums, rdigest) = single_machine(&sc, frames, None);
    let starts = [
        (w.clone(), fresh_ledger(&w, 0)),
        (w.clone(), fresh_ledger(&w, 1)),
    ];
    let (ps, stalled) = play(&sc, &net, frames, starts, delays, mutate, |_| false);
    let n = ps[0].conf.len().min(ps[1].conf.len());
    let (mut mismatches, mut vs_ref) = (0, 0);
    for f in 0..n {
        if ps[0].conf[f] != ps[1].conf[f] {
            mismatches += 1;
        }
        // conf[f] is the checksum of world frame f; rsums[k] is after k + 1.
        if f >= 1 && f - 1 < rsums.len() && ps[0].conf[f] != rsums[f - 1] {
            vs_ref += 1;
        }
    }
    // Both books, kept through the same last frame, hold the same Meadow.
    let (a, b) = (ps[0].ledger.meadow(), ps[1].ledger.meadow());
    let digests_equal = a.through != b.through || a.digest() == b.digest();
    let _ = rdigest;
    Outcome {
        mismatches,
        vs_ref,
        compared: n,
        promotions: ps[0].promotions + ps[1].promotions,
        resim_promotions: ps[0].resim_promotions + ps[1].resim_promotions,
        rollbacks: ps[0].rollbacks + ps[1].rollbacks,
        desyncs: ps[0].desyncs + ps[1].desyncs,
        late: a.late + b.late,
        violations: a.violations + b.violations,
        max_lag: ps[0].max_lag.max(ps[1].max_lag),
        in_flight: ps[0].in_flight + ps[1].in_flight,
        stalled,
        digests_equal,
    }
}

fn many(seeds: u64, frames: u32, mutate: bool) -> Vec<Outcome> {
    let mut out: Vec<Option<Outcome>> = (0..seeds).map(|_| None).collect();
    let threads = 4;
    std::thread::scope(|s| {
        let per = (seeds as usize).div_ceil(threads);
        for (c, chunk) in out.chunks_mut(per).enumerate() {
            s.spawn(move || {
                for (k, slot) in chunk.iter_mut().enumerate() {
                    *slot = Some(run_seed((c * per + k) as u64 + 1, frames, mutate));
                }
            });
        }
    });
    out.into_iter().map(Option::unwrap).collect()
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn report(label: &str, outs: &[Outcome]) {
    println!("--- {label}");
    let sum = |f: &dyn Fn(&Outcome) -> u64| outs.iter().map(f).sum::<u64>();
    println!(
        "TOTAL {label}: {} seeds, frames compared {}, mismatches between peers {}, against one machine {}, GGRS desync events {} | promotions applied {} (inside a re-simulated frame: {}), rollbacks {} | late reports {} violations {} | confirms with a hand-over in flight {} | deepest head-over-confirmed lag {} | stalled {}",
        outs.len(),
        sum(&|o| o.compared as u64),
        sum(&|o| o.mismatches as u64),
        sum(&|o| o.vs_ref as u64),
        sum(&|o| o.desyncs as u64),
        sum(&|o| o.promotions as u64),
        sum(&|o| o.resim_promotions as u64),
        sum(&|o| o.rollbacks as u64),
        sum(&|o| o.late as u64),
        sum(&|o| o.violations as u64),
        sum(&|o| o.in_flight as u64),
        outs.iter().map(|o| o.max_lag).max().unwrap_or(0),
        outs.iter().filter(|o| o.stalled).count(),
    );
}

fn agreement(seeds: u64, frames: u32) {
    let outs = many(seeds, frames, false);
    report("MEADOW", &outs);
    let bad: u32 = outs.iter().map(|o| o.mismatches + o.vs_ref).sum();
    let resim: u32 = outs.iter().map(|o| o.resim_promotions).sum();
    assert_eq!(bad, 0, "the peers disagreed");
    assert!(outs.iter().all(|o| !o.stalled && o.digests_equal));
    assert_eq!(outs.iter().map(|o| o.desyncs).sum::<u32>(), 0);
    assert!(
        outs.iter().all(|o| o.late == 0 && o.violations == 0),
        "a report was late, or the Meadow contradicted the world"
    );
    assert!(
        resim >= 10 * seeds as u32 / 2,
        "only {resim} promotions inside a rollback window"
    );
}

#[test]
fn two_peers_agree_over_real_ggrs() {
    agreement(env("MEADOW_SEEDS", 4), env("MEADOW_FRAMES", 5_000) as u32);
}

#[test]
#[ignore = "the spike's bar, 20 seeds of 20,000 frames: about two minutes in release"]
fn agreement_twenty_seeds_of_twenty_thousand() {
    agreement(20, 20_000);
}

/// **The mutation**: the Meadow told every frame is confirmed, so it reads
/// the head world, which a rollback then corrects. Agreement must fail; if it
/// does not, the test is blind and every result above is void.
#[test]
fn reading_the_head_world_breaks_agreement() {
    let outs = many(
        env("MEADOW_SEEDS", 4).max(4),
        env("MEADOW_FRAMES", 5_000) as u32,
        true,
    );
    report("MUTANT (head world)", &outs);
    let broken = outs
        .iter()
        .filter(|o| {
            o.mismatches + o.vs_ref > 0
                || o.desyncs > 0
                || o.violations > 0
                || o.late > 0
                || !o.digests_equal
        })
        .count();
    println!("MUTANT: {broken} of {} seeds failed agreement", outs.len());
    assert!(
        broken * 2 >= outs.len(),
        "the test is nearly blind: the mutant failed {broken} of {} seeds",
        outs.len()
    );
}

// ---------------------------------------------------------------------------
// Late join
// ---------------------------------------------------------------------------

/// **A peer joins late.** The pair plays on until a confirmed frame with a
/// hand-over in flight. There the host sends the joiner the world and the
/// Meadow's checkpoint -- one message, `net::raw::carry_bytes`, as the lobby
/// sends it -- and both the continuing peer and the joiner start a new
/// session at that frame (`DropIn`: the lineup restarts on every peer). The
/// pair must then play every frame as one machine does; a control given the
/// world and no checkpoint must not.
#[test]
fn a_late_joiner_ends_identical_to_a_continuing_peer() {
    let mut controls_diverged = 0;
    // Three join points by default, the spike's six with `MEADOW_JOINS=6`.
    let joins = env("MEADOW_JOINS", 3) as usize;
    for seed in [3u64, 6, 9, 12, 15, 18].into_iter().take(joins) {
        let frames = 9_000;
        let k = 1_500;
        let (w, _) = world();
        let sc = scenario_for(seed, frames + k, &w);
        let (net, delays) = net_for(seed);
        // Phase one: the pair, until a frame with a hand-over in flight.
        let mut taken: Option<(u32, Vec<u8>, u64, World)> = None;
        let starts = [
            (w.clone(), fresh_ledger(&w, 0)),
            (w.clone(), fresh_ledger(&w, 1)),
        ];
        let (mut pair, _) = play(&sc, &net, frames, starts, delays, false, |ps| {
            let a = &mut ps[0];
            let j = a.ledger.meadow().through;
            if j > 3_000 && j <= a.world.frame {
                let m = a.ledger.meadow();
                let live = m.animals[..m.n]
                    .iter()
                    .any(|r| matches!(r.tier, tier::PROMOTING | tier::DEMOTING));
                // The world at that frame: the head's own, or off the tape.
                let at = if j == a.world.frame {
                    Some(a.world.clone())
                } else {
                    a.ledger.tape().get(j + 1).map(|e| e.before.clone())
                };
                if live && let Some(world_j) = at {
                    assert_eq!(world_j.frame, j);
                    // What the host sends: the world of that frame and the
                    // Meadow of that frame, in one message.
                    if let Some(bytes) = net::raw::carry_bytes(&world_j, a.ledger.meadow_at(j)) {
                        let digest = a.ledger.meadow().digest();
                        // The host's own books begin again at that frame, as
                        // `DropIn::after` has them (`Ledger::begin`).
                        a.ledger.begin(&world_j);
                        assert_eq!(
                            a.ledger.meadow().digest(),
                            digest,
                            "a restart lost the Meadow"
                        );
                        taken = Some((j, bytes, digest, world_j));
                        return true;
                    }
                }
            }
            false
        });
        let (j, bytes, digest, world_j) = taken.expect("no frame with a hand-over in flight");
        let (rsums, _) = single_machine(&sc, j + k + 10, Some(j));
        let host = std::mem::replace(&mut pair[0].ledger, Ledger::new(&world_j, 0, false));
        // The joiner builds its state from the one message.
        let carried = net::raw::carry_from(&bytes).expect("the message");
        assert_eq!(carried.world.checksum(), world_j.checksum());
        let mut joiner = Ledger::new(&carried.world, 1, false);
        joiner.sit(1);
        joiner.begin(&carried.world);
        assert!(joiner.install_meadow(carried.meadow.expect("a Meadow with the world")));
        assert_eq!(
            joiner.meadow().digest(),
            digest,
            "the checkpoint did not carry the Meadow"
        );
        // The control joiner has the world and nothing else.
        let naive = fresh_ledger(&world_j, 1);
        assert_ne!(
            naive.meadow().digest(),
            digest,
            "a fresh Meadow was the same: not a test"
        );
        // A second host with the true Meadow, for the control's pair.
        let host2 = {
            let mut l = Ledger::new(&world_j, 0, false);
            l.sit(0);
            l.begin(&world_j);
            l.install_meadow(
                Meadow::from_checkpoint(&bytes[std::mem::size_of::<World>()..]).unwrap(),
            );
            l
        };
        let phase_two = |host: Ledger, joiner: Ledger| {
            let (ps, stalled) = play(
                &sc,
                &net,
                k,
                [(world_j.clone(), host), (world_j.clone(), joiner)],
                [0, 0],
                false,
                |_| false,
            );
            let n = ps[0].conf.len().min(ps[1].conf.len());
            let mut bad = 0;
            for i in 0..n {
                let f = j as usize + i;
                if ps[0].conf[i] != ps[1].conf[i] {
                    bad += 1;
                }
                if i >= 1 && f >= 1 && f - 1 < rsums.len() && ps[1].conf[i] != rsums[f - 1] {
                    bad += 1;
                }
            }
            let v = ps[0].ledger.meadow().violations + ps[1].ledger.meadow().violations;
            (n, bad, v, stalled, ps[0].desyncs + ps[1].desyncs)
        };
        let (n, bad, v, stalled, desyncs) = phase_two(host, joiner);
        println!(
            "seed {seed}: join at frame {j}; one message of {} B (world {} + checkpoint {}); compared {n} frames, {bad} differing, violations {v}, desyncs {desyncs}, stalled {stalled}",
            bytes.len(),
            std::mem::size_of::<World>(),
            bytes.len() - std::mem::size_of::<World>(),
        );
        assert_eq!((bad, v, desyncs), (0, 0, 0), "the joiner diverged");
        assert!(n > 1_200 && !stalled);
        let (_, cbad, cv, _, cdes) = phase_two(host2, naive);
        println!(
            "seed {seed}: CONTROL (world without the checkpoint): {cbad} frames differing, violations {cv}, desyncs {cdes}"
        );
        if cbad + cv + cdes > 0 {
            controls_diverged += 1;
        }
    }
    assert!(
        controls_diverged == joins,
        "the control diverged {controls_diverged} times of {joins}: the checkpoint is not shown to be needed"
    );
}

/// The one message, and every way it can be wrong.
#[test]
fn the_message_is_all_or_nothing() {
    let (w, m) = world();
    let bytes = net::raw::carry_bytes(&w, Some(&m)).expect("a world and its Meadow");
    assert!(bytes.len() > std::mem::size_of::<World>());
    let back = net::raw::carry_from(&bytes).unwrap();
    assert_eq!(back.world.checksum(), w.checksum());
    assert_eq!(back.meadow.unwrap().digest(), m.digest());
    // A Meadow world with no Meadow is not sent; nor with another frame's.
    assert!(net::raw::carry_bytes(&w, None).is_none());
    let mut later = w.clone();
    later.frame += 1;
    assert!(net::raw::carry_bytes(&later, Some(&m)).is_none());
    // Not read without its checkpoint, nor with a damaged one.
    assert!(net::raw::carry_from(&bytes[..std::mem::size_of::<World>()]).is_none());
    assert!(net::raw::world_from(&bytes[..std::mem::size_of::<World>()]).is_none());
    let mut bad = bytes.clone();
    let at = bytes.len() - 20;
    bad[at] ^= 1;
    assert!(net::raw::carry_from(&bad).is_none());
    assert!(net::raw::carry_from(&bytes[..bytes.len() - 1]).is_none());
    // A world with no Meadow is its own bytes, and takes nothing more.
    let plain = sim::World::with_classes([sim::Class::Champion, sim::Class::Champion]);
    let pb = net::raw::carry_bytes(&plain, None).unwrap();
    assert_eq!(pb.len(), std::mem::size_of::<World>());
    assert!(net::raw::carry_from(&pb).unwrap().meadow.is_none());
    let mut extra = pb.clone();
    extra.push(0);
    assert!(net::raw::carry_from(&extra).is_none());
}
