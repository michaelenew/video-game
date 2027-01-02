//! Compare spear play from the wagon to a chosen crossing. Every press is on the
//! tape, including the walk down. See docs/context/places/underfall-exchange.md.
use sim::{
    Class, Fx, Input, V3, World,
    arena::ArenaId,
    breed::world::{self, Live},
    input::Travel,
    replay::Tape,
    salvage::{Piece, Weapon},
    state::Action,
    tuning::HUMAN_REACTION_FRAMES,
    underfall::{layout::MAIN_WAY, wreck},
};

struct Run {
    w: World,
    tape: Tape,
    ledger: regions::Ledger,
}

fn bearing(d: V3) -> u16 {
    sim::math::atan2_turns(d.z, d.x).raw() as u16
}

impl Run {
    fn press(&mut self, hand: Input) {
        let mut wire = [Input::default(); sim::state::MAX_PLAYERS];
        wire[0] = hand.player_controls();
        self.tape.record(self.w.frame, wire);
        self.ledger.record(&self.w, wire);
        self.ledger.advance(&mut self.w, wire);
        self.ledger.confirm_through(self.w.frame, &self.w);
    }

    fn walk(&mut self, to: V3) {
        self.press(Input::looking_at(Input::W, bearing(to), -1500));
    }

    fn armed() -> Self {
        let w = World::versus_in([Class::Recruit, Class::Champion], ArenaId::UNDERFALL).seated(1);
        let tape = Tape::begin(&w, "underfall-exchange");
        let ledger = regions::Ledger::for_tape(&tape, &w, false);
        let mut r = Self { w, tape, ledger };
        r.press(Input::default().travelling(Travel::NOVICE));

        // Approach the waiting companion directly, then check the nearest pickup.
        let friend = r.w.waiting_morph(0).unwrap();
        for _ in 0..360 {
            if r.w.can_befriend(0) {
                r.press(Input::default().travelling(Travel::BEFRIEND));
                break;
            }
            r.walk(friend.sub(r.w.players[0].pos));
        }
        assert!(r.w.any_morph(), "blocked before companion");
        let (x, z) = wreck::PIECES[1];
        let spear = V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z)).sub(r.w.map_origin());
        for _ in 0..90 {
            if matches!(
                r.w.piece_within_reach(0),
                Some((_, Piece::Weapon(Weapon::Spear)))
            ) {
                r.press(Input::default().travelling(Travel::TAKE));
                break;
            }
            r.walk(spear.sub(r.w.players[0].pos));
        }
        assert_eq!(r.w.players[0].kit.weapon(), Some(Weapon::Spear));
        // Leave by the companion's side of the wagon, clear of the wreck.
        let start = r.w.frame;
        while friend.sub(r.w.players[0].pos).flat_len() > Fx::ratio(1, 4) {
            assert!(r.w.frame - start < 90, "blocked by wagon");
            r.walk(friend.sub(r.w.players[0].pos));
        }
        r
    }

    fn live(&self, k: usize) -> Option<Live> {
        self.w.bred.slot_of(k).map(|i| self.w.bred.live[i])
    }

    fn road(&mut self, k: usize, after_spitter: bool) {
        let from = self.w.players[0].pos.add(self.w.map_origin());
        for &(x, z) in &MAIN_WAY {
            if after_spitter && Fx::ratio(z, 100) < from.z {
                continue;
            }
            let goal = V3::new(Fx::ratio(x, 100), Fx::ZERO, Fx::ratio(z, 100));
            let start = self.w.frame;
            loop {
                assert!(
                    self.w.frame - start < 1800,
                    "blocked on the way to {goal:?}"
                );
                let p = self.w.players[0].pos;
                let to = goal.sub(p.add(self.w.map_origin()));
                if to.flat_len() < Fx::from_int(2) {
                    break;
                }
                self.walk(to);
                if let Some(l) = self.live(k)
                    && (l.act == 3
                        || after_spitter
                            && world::stands(&l).sub(self.w.players[0].pos).flat_len()
                                < Fx::from_int(8))
                {
                    return;
                }
            }
        }
        panic!("missed kind {k} on the road");
    }

    // The camera listens from behind the hunter. A sound near the centre
    // of that view can come from well off the hunter's line of attack.
    fn report_spitter(&self, tick: i32, before: Option<Live>) {
        let Some(now) = self.live(17).filter(|l| l.alive() && l.act == 3) else {
            return;
        };
        let spec = world::moves_of(17).0[usize::from(now.index)].unwrap();
        let age = i32::from(now.act_a);
        let previous = before.filter(|l| l.act == now.act && l.index == now.index);
        if previous.is_some_and(|l| l.act_a == now.act_a) {
            return; // A held pose during hit freeze is still the same cue.
        }
        let phase = if age == 1 {
            "warning"
        } else if age == spec.startup {
            "release"
        } else {
            return;
        };

        let hand = self.tape.frames.last().unwrap()[0];
        let p = self.w.players[0];
        let eye = sim::camera::eye_under(p.pos, hand, p.aloft, p.clear, p.over, &self.w.terrain());
        let yaw = |d| f32::from(bearing(d).wrapping_sub(hand.aim) as i16) * 360. / 65536.;
        let source = world::stands(&now);
        let guard = self.live(7).filter(Live::alive).map_or_else(
            || String::from("absent"),
            |l| format!("{:+.1}°", yaw(world::stands(&l).sub(eye))),
        );
        println!(
            "+{tick} frame {} spitter {:?} {phase}, eye {:+.1}° (guard {guard}), hunter {:+.1}°",
            self.w.frame,
            spec.kind,
            yaw(source.sub(eye)),
            yaw(source.sub(p.pos)),
        );
    }

    /// **Can the crossing be walked past?** The whole road, end to end, armed and
    /// never attacking or dodging. Says which creatures began a move against the
    /// walker, what it cost, and whether the road's last point was reached.
    fn pass(&mut self) {
        // `PASS_WAIT=n`: stand n frames first, so the walk meets the road at
        // another moment (eight of them are the tables' eight seeds).
        for _ in 0..std::env::var("PASS_WAIT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
        {
            self.press(Input::default());
        }
        let start = self.w.frame;
        let hp = self.w.players[0].health;
        let mut seen = [false; 64];
        let mut last_hp = hp;
        let mut reached = 0;
        for (i, &(x, z)) in MAIN_WAY.iter().enumerate() {
            let goal = V3::new(Fx::ratio(x, 100), Fx::ZERO, Fx::ratio(z, 100));
            let at = self.w.frame;
            loop {
                if self.w.frame - at > 1500 || self.w.players[0].health <= 0 {
                    break;
                }
                let p = self.w.players[0].pos;
                let to = goal.sub(p.add(self.w.map_origin()));
                if to.flat_len() < Fx::from_int(2) {
                    reached = i + 1;
                    break;
                }
                let before = std::env::var("PASS_MOVES").is_ok().then(|| self.w.clone());
                self.walk(to);
                if let Some(b) = before
                    && b.players[0].impact_recovery() == sim::state::ImpactRecovery::None
                    && matches!(
                        self.w.players[0].impact_recovery(),
                        sim::state::ImpactRecovery::Airborne { .. }
                    )
                {
                    println!("  +{} FLOORED", self.w.frame - start);
                }
                for k in [4usize, 7, 17, 22, 23] {
                    if let Some(l) = self.live(k).filter(|l| l.alive() && l.act == 3)
                        && !seen[k]
                    {
                        seen[k] = true;
                        println!(
                            "frame {} (+{}): kind {k} begins a move at waypoint {i}",
                            self.w.frame,
                            self.w.frame - start
                        );
                        let _ = l;
                    }
                }
                if std::env::var("PASS_TRACE").is_ok() && (self.w.frame - start) % 60 == 0 {
                    for k in [4usize, 7, 17, 22, 23] {
                        if let Some(l) = self.live(k).filter(|l| l.alive()) {
                            let d = world::stands(&l).sub(self.w.players[0].pos).flat_len();
                            if d < Fx::from_int(40) {
                                println!(
                                    "  +{} wp{i} kind {k} {d:?} m act {} chase {} hunter {:?} walker {:?} ",
                                    self.w.frame - start,
                                    l.act,
                                    l.brain.pursuit.chase,
                                    world::stands(&l),
                                    self.w.players[0].pos
                                );
                            }
                        }
                    }
                }
                if std::env::var("PASS_MOVES").is_ok() {
                    for k in [4usize, 7, 17, 22, 23] {
                        if let Some(l) = self
                            .live(k)
                            .filter(|l| l.alive() && l.act == 3 && l.act_a == 1)
                        {
                            let sp = world::moves_of(k).0[usize::from(l.index)].unwrap();
                            println!(
                                "  +{} kind {k} begins {:?} at {:?} m, walker's hp {}",
                                self.w.frame - start,
                                sp.kind,
                                world::stands(&l).sub(self.w.players[0].pos).flat_len(),
                                self.w.players[0].health
                            );
                        }
                    }
                }
                let now = self.w.players[0].health;
                if now < last_hp {
                    println!(
                        "frame {} (+{}): took {} at waypoint {i}{}",
                        self.w.frame,
                        self.w.frame - start,
                        last_hp - now,
                        if std::env::var("PASS_MOVES").is_ok() {
                            format!(" ({:?})", self.w.players[0].action)
                        } else {
                            String::new()
                        }
                    );
                    last_hp = now;
                }
            }
            if self.w.players[0].health <= 0 {
                break;
            }
        }
        println!(
            "pass: reached waypoint {reached} of {}, {} frames, lost {} of {hp} HP, alive {}",
            MAIN_WAY.len(),
            self.w.frame - start,
            hp - self.w.players[0].health,
            self.w.players[0].health > 0
        );
    }

    fn fight(&mut self, k: usize, mode: &str) {
        let start = self.w.frame;
        let hp = self.w.players[0].health;
        let mut aim = self.tape.frames.last().unwrap()[0].aim;
        let mut next_click = 0;
        let mut blows = 0;
        let mut opening = true;
        let reach = Fx::ratio(5, 2).add(world::size_of(k).0.mul(Fx::ratio(3, 20)));
        println!(
            "{mode} vs kind {k}, frame {start}, {hp} HP, world {:016x}",
            self.w.state_checksum()
        );

        // One turn at most per second. Keep walking for a human reaction
        // before answering a tell. Come back in on the first recovery frame.
        let mut previous_spitter = None;
        for tick in 0..1200 {
            if matches!(k, 7 | 17) {
                self.report_spitter(tick, previous_spitter);
                previous_spitter = self.live(17);
            }
            let p = self.w.players[0];
            let Some(l) = self.live(k).filter(Live::alive) else {
                break;
            };
            if p.health <= 0
                || mode == "back"
                    && tick
                        >= std::env::var("BACK")
                            .ok()
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(240)
            {
                break;
            }
            let d = world::stands(&l).sub(p.pos);
            let target = bearing(d);
            let gap = d.flat_len();
            let mut danger = None;
            if l.act == 3 {
                let s = world::moves_of(k).0[usize::from(l.index)].unwrap();
                let t = i32::from(l.act_a);
                if t == 1 {
                    opening = tick == 0;
                    println!(
                        "+{tick} {:?} at {gap:?} m, {}/{}/{}",
                        s.kind, s.startup, s.active, s.recovery
                    );
                }
                if t > i32::from(HUMAN_REACTION_FRAMES) && t < s.startup + s.active {
                    danger = Some(s.startup - t);
                }
            }
            let mut bits = Input::W;
            if tick >= i32::from(HUMAN_REACTION_FRAMES) {
                aim = aim.wrapping_add_signed((target.wrapping_sub(aim) as i16).clamp(-1092, 1092));
                bits = match (mode, danger, p.action) {
                    ("back", _, _) => Input::S,
                    (_, _, Action::Dodge { .. }) | ("step", Some(_), _) => Input::D,
                    // Evade the opening, then stay close and keep thrusting.
                    ("once", Some(_), _) if opening => Input::D,
                    ("roll", Some(left), Action::Free) if left <= 8 => Input::D | Input::SHIFT,
                    ("roll", Some(left), _) => {
                        if left > 8 && gap > Fx::from_int(5) {
                            Input::W
                        } else {
                            0
                        }
                    }
                    _ => {
                        let mut b = if gap > Fx::ratio(17, 10) { Input::W } else { 0 };
                        if p.action == Action::Free
                            && tick >= next_click
                            && gap < reach
                            && (target.wrapping_sub(aim) as i16).unsigned_abs() < 4096
                        {
                            b |= Input::LEFT;
                            next_click = tick + 9;
                        }
                        b
                    }
                };
            }
            self.press(Input::looking_at(bits, aim, -1500));
            let after = self.w.players[0].health;
            if after < p.health {
                println!("+{} took {} damage", tick + 1, p.health - after);
            }
            if self.live(k).is_some_and(|a| a.health < l.health) || self.w.bred.is_slain(k) {
                blows += 1;
                println!("+{} spear hit {blows}", tick + 1);
            }
        }
        let elapsed = self.w.frame - start;
        if let Some(l) = self.live(k).filter(Live::alive) {
            let gap = world::stands(&l).sub(self.w.players[0].pos).flat_len();
            println!("distance at exit {gap:?} m");
        }
        println!(
            "{elapsed} frames, lost {} HP, {blows} contacts, slain={}",
            hp - self.w.players[0].health,
            self.w.bred.is_slain(k)
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let k: usize = args.next().expect("kind").parse().expect("kind number");
    let mode = args
        .next()
        .expect("rush, step, once, roll, back, clear or pass");
    assert!(matches!(
        mode.as_str(),
        "rush" | "step" | "once" | "roll" | "back" | "clear" | "pass"
    ));
    let mut r = Run::armed();
    // `SLAIN=4,17`: kinds already dead, so each fight is measured alone (the
    // crossing's hunters chase a walker, so the road to a later fight is not
    // free of the earlier ones).
    if let Ok(list) = std::env::var("SLAIN") {
        for k in list.split(',').filter_map(|k| k.parse::<u32>().ok()) {
            r.w.bred.slain |= 1u64 << k;
        }
    }
    if mode == "pass" {
        r.pass();
        return;
    }
    if mode == "clear" {
        assert_eq!(k, 7, "clear the spitter before the den guard");
        r.road(17, false);
        r.fight(17, "rush");
        assert!(r.w.bred.is_slain(17), "spitter survived");
        r.road(7, true);
        r.fight(7, "step");
    } else {
        r.road(k, false);
        r.fight(k, &mode);
    }
    if let Some(path) = args.next() {
        // Leave the outcome in view for a second. Score only the
        // exchange above, even when the other hunter keeps firing.
        if r.w.bred.is_slain(k) {
            let hand = r.tape.frames.last().unwrap()[0];
            for _ in 0..60 {
                r.press(Input::looking_at(0, hand.aim, hand.pitch));
            }
        }
        r.tape.finish(&r.w);
        std::fs::write(path, r.tape.to_text()).unwrap();
    }
}
