//! One recorded Story run, with the play rig's route-aware climber and hunt's
//! class runners. Inputs only. This tests continuity, not human discovery.

use std::fmt::Write;

use hunt::bred::{BredPlan, stood_up};
use hunt::course::{Runner, Skill};
use sim::arena::{ArenaId, cm};
use sim::breed::homes::{FIRST_HUNT, HARROW_HUNT_MARK};
use sim::breed::world;
use sim::harrow::TEACHER;
use sim::input::{CourseWord, Travel};
use sim::math::atan2_turns;
use sim::replay::{Camp, Start, Tape};
use sim::salvage::Carry;
use sim::underfall::camp;
use sim::{Class, Fx, Input, V3, World};

fn position(w: &World) -> V3 {
    w.players[0].pos.add(w.map_origin())
}

fn metres(p: V3) -> String {
    format!(
        "({:.1}, {:.1}, {:.1})",
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render()
    )
}

fn seconds(frame: u32) -> f32 {
    frame as f32 / 60.
}

fn note(log: &mut String, w: &World, event: &str) {
    writeln!(log, "{:6.1}s  {event}", seconds(w.frame)).unwrap();
}

/// How long the retry may take, frames: a scripted Recruit needs about four
/// minutes (`docs/context/creatures/fight-sheet.md`).
const HUNT_LIMIT: u32 = 60 * 600;

/// All subsequent movement and combat continue the same input tape and the
/// same crowd history as the walk to the summit.
struct Run {
    w: World,
    tape: Tape,
    books: regions::Ledger,
    log: String,
    /// The class whose hunter the plate goes to.
    class: Class,
    /// It has been handed over: until then the seat is a Recruit.
    taken: bool,
    companion: bool,
}

impl Run {
    /// What the seat should be now.
    fn seat(&self) -> Class {
        if self.taken {
            self.class
        } else {
            Class::Recruit
        }
    }

    fn step(&mut self, input: Input) {
        let mut wire = [Input::default(); sim::state::MAX_PLAYERS];
        wire[0] = input;
        self.tape.record(self.w.frame, wire);
        self.books.record(&self.w, wire);
        self.books.advance(&mut self.w, wire);
        self.books.confirm_through(self.w.frame, &self.w);
    }

    fn ask(&mut self, travel: Travel) {
        self.step(Input::default().travelling(travel));
    }

    fn at_camp(&self) -> Result<(), String> {
        let w = &self.w;
        if w.arena != ArenaId::YARD
            || !w.harrow_hunt_laid()
            || w.standing_course().is_some()
            || w.players[0].class != self.seat()
            || w.players[0].kit.is_graduated() != self.taken
            || w.morphs[0].has != self.companion
        {
            return Err(format!(
                "Lost Story progression at frame {}. Class {:?}, kit {:?}, morph {}, hunt {:?}.",
                w.frame, w.players[0].class, w.players[0].kit, w.morphs[0].has, w.bred.first_hunt
            ));
        }
        Ok(())
    }

    fn walk(&mut self, goal: V3, near: f32) -> Result<(), String> {
        let mut best = f32::MAX;
        let mut since = 0;
        for f in 0..3600 {
            let d = goal.sub(position(&self.w));
            let gap = d.flat_len().to_f32_for_render();
            if gap <= near {
                return Ok(());
            }
            if gap < best - 0.5 {
                best = gap;
                since = f;
            }
            let keys = if f - since > 60 {
                Input::W | Input::A
            } else {
                Input::W
            };
            self.step(Input::looking_at(
                keys,
                atan2_turns(d.z, d.x).raw() as u16,
                0,
            ));
        }
        Err(format!(
            "Blocked at {} on the way to {}",
            metres(position(&self.w)),
            metres(goal)
        ))
    }

    fn lesson(&mut self) -> Result<(), String> {
        // From a hunter's mark back to the road in, clear of the tents. Pass
        // them on the outside, then enter through the opening
        // in the west fence before turning toward the time board.
        for (x, z) in [
            (sim::harrow::ARRIVAL.x, sim::harrow::ARRIVAL.z),
            (-3300, sim::harrow::ARRIVAL.z),
            (-3300, 0),
            (TEACHER.x, 0),
            (TEACHER.x, TEACHER.z),
        ] {
            self.walk(V3::new(cm(x), Fx::ZERO, cm(z)), 1.0)?;
        }
        if !sim::targets::near_teacher(&self.w, 0) {
            return Err("The teacher is out of reach".into());
        }
        self.ask(Travel::course(CourseWord::Next));
        let lesson = self.w.standing_course().ok_or("X did not start a lesson")?;
        if lesson.course.class != self.class || self.w.bred.on {
            return Err("Wrong lesson or hunt still active".into());
        }
        note(
            &mut self.log,
            &self.w,
            &format!("At the teacher, X starts {}.", lesson.course.slug),
        );
        let mut runner = Runner::new(0, Skill::Good);
        for _ in 0..3600 {
            let input = runner.input(&self.w);
            self.step(input);
            if self.w.standing_course().is_some_and(|s| s.time.is_some()) {
                note(&mut self.log, &self.w, "The last target breaks.");
                self.ask(Travel::course(CourseWord::Previous));
                self.at_camp()?;
                note(
                    &mut self.log,
                    &self.w,
                    if self.companion {
                        "Shift+X returns to camp with class, kit and morph intact."
                    } else {
                        "Shift+X returns me to camp alone with my class and kit."
                    },
                );
                return Ok(());
            }
        }
        Err("The teacher's first lesson did not finish in 60 s".into())
    }

    fn leave_camp(&mut self) -> Result<(), String> {
        let watch = self.w.harrow_witness().add(self.w.map_origin());
        self.walk(watch, 2.)?;
        for _ in 0..60 {
            self.step(Input::default());
        }
        if self.w.bred.slot_of(FIRST_HUNT).is_some() {
            return Err("The quarry is already awake at the roadside hunter".into());
        }
        let crest = self.w.harrow_saddle().add(self.w.map_origin());
        self.walk(crest, 1.5)?;
        let i = self
            .w
            .bred
            .slot_of(FIRST_HUNT)
            .ok_or("No herd beyond the saddle")?;
        let gap = self.w.bred.live[i]
            .pos()
            .sub(self.w.players[0].pos)
            .flat_len();
        note(
            &mut self.log,
            &self.w,
            &format!(
                "I pass the hunter on the west road. At the crest the quarry is {:.1} m away.",
                gap.to_f32_for_render()
            ),
        );
        Ok(())
    }

    fn meet(&mut self) -> Result<(), String> {
        self.leave_camp()?;
        let (x, z) = HARROW_HUNT_MARK;
        let mark = V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z));
        let (moves, _) = world::moves_of(FIRST_HUNT);
        for _ in 0..900 {
            let quarry = self.w.bred.slot_of(FIRST_HUNT).map(|i| self.w.bred.live[i]);
            let d = quarry.map_or_else(
                || mark.sub(position(&self.w)),
                |l| l.pos().sub(self.w.players[0].pos),
            );
            if let Some(live) = quarry
                && live.act == 3
                && moves[live.index as usize].is_some_and(|m| {
                    m.kind == sim::breed::build::MoveKind::Charge
                        && i32::from(live.act_a) < m.startup
                })
            {
                note(
                    &mut self.log,
                    &self.w,
                    &format!(
                        "The quarry winds up to charge, {:.1} m away.",
                        d.flat_len().to_f32_for_render()
                    ),
                );
                return Ok(());
            }
            let keys = if d.flat_len() > Fx::from_int(11) {
                Input::W
            } else {
                0
            };
            self.step(Input::looking_at(
                keys,
                atan2_turns(d.z, d.x).raw() as u16,
                0,
            ));
        }
        Err("The quarry never warned of a charge".into())
    }

    fn lose_and_retry(&mut self) -> Result<(), String> {
        let mut hits = 0;
        for _ in 0..10800 {
            let previous = self.w.clone();
            let before = previous.players[0];
            let i = self
                .w
                .bred
                .slot_of(FIRST_HUNT)
                .ok_or("The quarry disappeared before defeat")?;
            let d = self.w.bred.live[i].pos().sub(before.pos);
            // Deliberately walk back into range and never dodge or strike.
            let keys = if d.flat_len() > Fx::from_int(4) {
                Input::W
            } else {
                0
            };
            self.step(Input::looking_at(
                keys,
                atan2_turns(d.z, d.x).raw() as u16,
                0,
            ));
            let now = self.w.players[0];
            if now.health < before.health {
                hits += 1;
                if hits == 1 {
                    note(
                        &mut self.log,
                        &self.w,
                        &format!(
                            "I stay in range. My health drops from {} to {}.",
                            before.health, now.health
                        ),
                    );
                }
            }
            if let Some(hint) = world::downed_by(&previous, &self.w, 0) {
                note(
                    &mut self.log,
                    &self.w,
                    &format!(
                        "I keep walking into attacks. I fall and the game advises me to try again. “{hint}”"
                    ),
                );
                self.at_camp()?;
                if self.w.first_hunt_won()
                    || self.w.players[0].health != self.w.players[0].full_health()
                {
                    return Err("Retry failed to restore the hunter and hunt".into());
                }
                note(
                    &mut self.log,
                    &self.w,
                    &format!(
                        "Back on my feet at {}, a Recruit still, with {}.",
                        metres(position(&self.w)),
                        held(&self.w)
                    ),
                );
                return Ok(());
            }
        }
        Err(format!(
            "Could not exercise defeat in 180 s. {hits} damaging frames, {} HP left at {}.",
            self.w.players[0].health,
            metres(position(&self.w))
        ))
    }

    // Reload a copy. Never replace the uninterrupted route or its history.
    fn check_rest(&self, save: &Start) -> Result<(), String> {
        use sim::breed::world::FirstHunt::{HarrowPlate, HarrowWon};
        let back = Start::parse(&save.to_line())?.world();
        let phase = self.w.bred.first_hunt;
        // A Recruit's wreck loot is not saved: it comes back bare-handed.
        let kit = if self.taken {
            Carry::GRADUATED
        } else {
            Carry::NONE
        };
        if back.players[0].class != self.seat()
            || back.players[0].kit != kit
            || back.morphs[0].has != self.companion
            || back.morphs[0].morph != self.w.morphs[0].morph
            || back.morphs[0].bag != self.w.morphs[0].bag
            || back.morphs[0].meals != self.w.morphs[0].meals
            || back.morphs[0].lent.is_some()
            || back.bred.first_hunt != phase
            || back.harrow_proof_target().is_some() != matches!(phase, HarrowWon | HarrowPlate)
            || phase == HarrowWon
                && back
                    .harrow_proof_target()
                    .is_some_and(|p| p.sub(back.harrow_witness()).flat_len() > Fx::from_int(5))
        {
            return Err(format!("Harrowgate reload lost progress at {phase:?}"));
        }
        Ok(())
    }

    fn claim(&mut self, save: &mut Start) -> Result<(), String> {
        use sim::breed::world::FirstHunt;
        if self.w.bred.first_hunt != FirstHunt::HarrowWon
            || self.w.bred.slot_of(FIRST_HUNT).is_none()
        {
            return Err("The loose plate did not start beside a real kill".into());
        }
        let at = self
            .w
            .harrow_proof_target()
            .ok_or("Lost track of the first plate")?;
        // A killing blow can leave us standing on a spike or the carcass.
        // Being over the plate does not put it in reach. Step down toward the
        // actual prompt before trying Take.
        self.walk(at.add(self.w.map_origin()), 1.7)?;
        for _ in 0..180 {
            if self.w.near_proof(0) {
                break;
            }
            let d = at.sub(self.w.players[0].pos);
            let key = if d.flat_len() > Fx::ratio(1, 4) {
                Input::W
            } else {
                0
            };
            self.step(Input::looking_at(
                key,
                atan2_turns(d.z, d.x).raw() as u16,
                0,
            ));
        }
        if !self.w.near_proof(0) {
            return Err(format!(
                "No prompt for the plate at {} near {}",
                metres(position(&self.w)),
                metres(at.add(self.w.map_origin()))
            ));
        }
        self.ask(Travel::TAKE);
        self.proved(FirstHunt::HarrowPlate, save)?;
        note(
            &mut self.log,
            &self.w,
            "I take the loose plate by the kill. The hunters are back in camp.",
        );
        Ok(())
    }

    /// The hunt's proof has reached `phase`, and a save keeps it.
    fn proved(&self, phase: world::FirstHunt, save: &mut Start) -> Result<(), String> {
        if self.w.bred.first_hunt != phase || !self.w.first_hunt_won() {
            return Err(format!(
                "X failed to reach {phase:?} at {}",
                metres(position(&self.w))
            ));
        }
        if Camp::record(save, &self.w, &[]) != Some(true) {
            return Err(format!("Could not save {phase:?}"));
        }
        self.check_rest(save)
    }

    /// **The choice**: back over the crest to the camp's fire, onto the mark of
    /// the hunter of the class wanted, and one X. It is the class, the flash and
    /// the notch, on the one frame `World::became` says so.
    fn choose(&mut self, save: &mut Start) -> Result<(), String> {
        let hunter = sim::harrow::camp::hunter_of(self.class).ok_or("No hunter for this class")?;
        self.walk(self.w.harrow_saddle().add(self.w.map_origin()), 1.5)?;
        self.walk(self.w.harrow_witness().add(self.w.map_origin()), 2.)?;
        let mark = V3::new(cm(hunter.mark.x), Fx::ZERO, cm(hunter.mark.z));
        self.walk(mark, 1.)?;
        for _ in 0..30 {
            self.step(Input::default());
        }
        if self.w.at_camp_hunter(0) != Some(self.class) {
            return Err(format!(
                "Missed the {} at {}",
                self.class.name(),
                metres(position(&self.w))
            ));
        }
        self.ask(Travel::TAKE);
        if self.w.became(0) != Some(self.class) {
            return Err(format!("X did not make me the {}", self.class.name()));
        }
        self.taken = true;
        note(
            &mut self.log,
            &self.w,
            &format!("I become the {}.", self.class.name()),
        );
        self.proved(world::FirstHunt::HarrowNotched, save)?;
        note(
            &mut self.log,
            &self.w,
            &format!(
                "I show the plate. The {} cuts the first notch in my token. “{}”",
                self.class.name(),
                sim::harrow::proof::RELEASE
            ),
        );
        // The flash holds the hands for its first second.
        for _ in 0..sim::tuning::becoming_length() {
            self.step(Input::default());
        }
        self.at_camp()
    }

    fn fight(&mut self) -> Result<(), String> {
        let start = self.w.frame;
        self.leave_camp()?;
        let mut plan = BredPlan::new(0, FIRST_HUNT, 1);
        let mut openings = 0;
        let mut used = 0;
        let mut hit = false;
        let mut open = false;
        let mut first_blow = true;
        let mut warned = false;
        let (moves, _) = world::moves_of(FIRST_HUNT);
        let mut last_damage = self.w.frame;
        let mut quiet = 0;
        for _ in 0..HUNT_LIMIT {
            let i = self
                .w
                .bred
                .slot_of(FIRST_HUNT)
                .ok_or("Lost sight of the live quarry")?;
            let live = self.w.bred.live[i];
            let before = self.w.players[0];
            if !warned
                && live.act == 3
                && let Some(m) = moves[live.index as usize]
                && i32::from(live.act_a) < m.startup
                && m.damage > 0
            {
                note(
                    &mut self.log,
                    &self.w,
                    &format!(
                        "I see the next windup ({:?}) {:.1} s after falling.",
                        m.kind,
                        seconds(self.w.frame - start)
                    ),
                );
                warned = true;
            }
            plan.watch(&self.w);
            self.step(plan.act(&self.w));
            let p = self.w.players[0];
            if p.health <= 0 || stood_up(&before, &p) {
                return Err(format!(
                    "Defeated on the retry after {openings} openings. Quarry HP {}.",
                    live.health
                ));
            }
            let current = self.w.bred.live[i];
            if current.health < live.health || p.health < before.health {
                if first_blow {
                    note(
                        &mut self.log,
                        &self.w,
                        &format!(
                            "The first blow lands {:.1} s after falling. My health changes by {}, the quarry’s by {}.",
                            seconds(self.w.frame - start),
                            p.health - before.health,
                            current.health - live.health
                        ),
                    );
                    first_blow = false;
                }
                quiet = quiet.max(self.w.frame - last_damage);
                last_damage = self.w.frame;
            }
            let exposed = world::open(&current);
            if exposed && !open {
                openings += 1;
                hit = false;
                if openings == 1 {
                    note(
                        &mut self.log,
                        &self.w,
                        "The quarry recovers from its attack. There is an opening.",
                    );
                }
            }
            if (exposed || open) && !hit && current.health < live.health {
                used += 1;
                hit = true;
                if used == 1 {
                    note(&mut self.log, &self.w, "My attack lands in an opening.");
                }
            }
            open = exposed;
            if self.w.first_hunt_won() {
                note(
                    &mut self.log,
                    &self.w,
                    &format!(
                        "The quarry falls {:.1} s after I fell. I hit during {used} of {openings} openings. I have {} HP left.",
                        seconds(self.w.frame - start),
                        p.health
                    ),
                );
                writeln!(self.log,"         The longest gap between damaging blows, counting from the crest, was {:.1} s.",seconds(quiet)).unwrap();
                for _ in 0..60 {
                    self.step(Input::default());
                }
                self.at_camp()?;
                if used == 0 {
                    return Err("No opening was used in the retry".into());
                }
                if !self.w.first_hunt_won() {
                    return Err("Victory failed to persist".into());
                }
                return Ok(());
            }
        }
        Err(format!(
            "Hunt unfinished after {} s and {openings} openings.",
            HUNT_LIMIT / 60
        ))
    }
}

/// A deliberate stop on the west bank. The pilot knows where to stand.
/// Record the warning and the floor under the crest separately from
/// the rider's position. A raised crest alone says nothing about footing.
fn watch_bank(s: &mut play::Session, log: &mut String) -> Result<(), String> {
    use sim::heave::{PIT_LINE, along};
    // The west bank is out of sight behind the wreck. Descend by the
    // visible waterfall route and look again before choosing a bank.
    s.run("look round");
    s.run("go waterfall 28s");
    s.run("look round");
    go(s, "go -78 247 120s")?;
    s.run("look at -84 250");
    let point = along(PIT_LINE, Fx::from_int(42)).0;
    let initial = position(s.world());
    note(
        log,
        s.world(),
        &format!("I stop on the west bank at {}.", metres(initial)),
    );
    let mut warnings = 0;
    let mut rumbling = false;
    let mut swell = 0f32;
    let mut ridge = 0f32;
    let mut high = 0f32;
    let mut revealed = false;
    while s.world().frame < 380 * 60 {
        let w = s.world();
        if w.heave.line != PIT_LINE
            || w.players[0].health <= 0
            || position(w).sub(initial).flat_len() > Fx::from_int(30)
        {
            return Err(format!("{log}Lost the watch at {}.", metres(position(w))));
        }
        let now = w.frame;
        let lift = w.heave.lift(now, point.x, point.z).to_f32_for_render();
        if now < 180 * 60 {
            swell = swell.max(lift);
        } else {
            ridge = ridge.max(lift);
        }
        if now / 60 == 160 && lift.abs() > 0.01 {
            return Err("The first swell left a ridge".into());
        }
        let active = w.heave.pit_rumble() > Fx::ZERO;
        if active && !rumbling {
            warnings += 1;
            note(log, w, "The low warning begins.");
        }
        rumbling = active;
        high = high.max(position(w).y.sub(initial.y).to_f32_for_render());
        if !revealed && w.heave.pit_back(Fx::from_int(42)) > Fx::ratio(1, 2) {
            note(
                log,
                w,
                &format!(
                    "The bank has split. The back rises at the sampled crest. My feet are at {}.",
                    metres(position(w))
                ),
            );
            revealed = true;
        }
        // Observe every quarter second during the movement.
        let step = if (115..145).contains(&(now / 60)) || now >= 355 * 60 {
            15
        } else {
            60
        };
        let result = s.run(&format!("step {step}"));
        if s.world().frame == now {
            return Err(format!("Stopped on the bank: {result}"));
        }
    }
    let w = s.world();
    let left = w.heave.lift(w.frame, point.x, point.z).to_f32_for_render();
    note(
        log,
        w,
        &format!(
            "The swell peaked at {swell:.1} m, the ridge at {ridge:.1} m. The crest still stands {left:.1} m higher. My feet rose by up to {high:.1} m."
        ),
    );
    if warnings != 2
        || !revealed
        || swell <= 0.
        || ridge <= swell
        || left <= 0.
        || w.heave.pit_back(Fx::from_int(42)) != Fx::ZERO
    {
        return Err(format!(
            "{log}Incomplete bank sequence, observed {warnings} warnings"
        ));
    }
    // Cross near the low eastern saddle before resuming the ordinary way up.
    go(s, "go -30 241 30s")?;
    go(s, "go -30 279 30s")?;
    note(
        log,
        s.world(),
        "I cross through the low part of the new ridge.",
    );
    Ok(())
}

/// Take a piece of the wreck the way a tester does, by its name.
fn arm(s: &mut play::Session, log: &mut String, piece: &str) -> Result<(), String> {
    let before = s.world().players[0].kit;
    let mut said = s.run(&format!("take {piece}"));
    if s.world().players[0].kit == before {
        s.run("look round");
        said = s.run(&format!("take {piece}"));
    }
    if s.world().players[0].kit == before {
        return Err(format!(
            "Could not take the {piece} at {}: {said}",
            metres(position(s.world()))
        ));
    }
    note(
        log,
        s.world(),
        &format!("I take the {piece} from the wreck."),
    );
    Ok(())
}

/// What the Recruit holds, in words.
fn held(w: &World) -> &'static str {
    match w.players[0].kit.weapon() {
        Some(sim::salvage::Weapon::Spear) => "the spear from the wreck",
        Some(sim::salvage::Weapon::Maul) => "the maul from the wreck",
        None => "bare hands",
    }
}

/// Walk, climb and leave the summit with the column through the play rig.
fn summit(class: Class, watch: bool, companion: bool) -> Result<Run, String> {
    let mut log = String::from(
        "Story simulation from the Recruit’s wake. The pilot knows the climb and the hunter knows the quarry. The course runner has practiced.\n",
    );
    let mut s = play::Session::new();
    s.pilot(true);
    s.run("start underfall novice morph");
    s.run("wake new=off");
    s.run("look round");
    if s.world().players[0].class != Class::Recruit || s.world().morphs[0].has {
        return Err("Expected the Recruit to wake alone".into());
    }
    note(
        &mut log,
        s.world(),
        "I wake in the Underfall as a Recruit. I am alone.",
    );
    go(&mut s, "go -41 32 15s")?;
    // The navigation command stops about 2.5 m short. Step into arm’s reach.
    s.run("raw w 10");
    let seen = s.run("obs");
    if !seen.contains("Hold out your hand") || s.world().morphs[0].has {
        return Err(format!(
            "No choice by the wreck at {}: {seen}",
            metres(position(s.world()))
        ));
    }
    if companion {
        let found = s.run("take");
        let m = &s.world().morphs[0];
        if !m.has || m.morph.of != sim::breed::morph::Morph::UNFORMED {
            return Err(format!("Failed to pick up the unformed morph: {found}"));
        }
        note(
            &mut log,
            s.world(),
            "I hold out my hand by the wagon. A little pink creature follows.",
        );
    } else {
        note(
            &mut log,
            s.world(),
            "I leave the little creature by the wagon.",
        );
    }
    if watch {
        watch_bank(&mut s, &mut log)?;
    }
    arm(&mut s, &mut log, "spear")?;
    // Stepping to it turned the look; the fall has to be on the screen again.
    s.run("look round");
    go(&mut s, "go waterfall 120s")?;
    let apron = sim::underfall::layout::APRON;
    go(
        &mut s,
        &format!("go {} {} 15s", apron.x as f32 / 100., apron.z as f32 / 100.),
    )?;
    note(
        &mut log,
        s.world(),
        &format!(
            "I reach the first step by the waterfall at {}.",
            metres(position(s.world()))
        ),
    );
    let mut last = String::new();
    for _ in 0..12 {
        last = s.run("climb course 90s");
        if last.contains("out on the lid") {
            break;
        }
    }
    if !last.contains("out on the lid") {
        return Err(format!(
            "Climb stopped at {}: {last}",
            metres(position(s.world()))
        ));
    }
    note(
        &mut log,
        s.world(),
        &format!(
            "The last lift carries me up. I step onto the roof at {}.",
            metres(position(s.world()))
        ),
    );
    let (x, z) = camp::CAPTAIN.at;
    go(
        &mut s,
        &format!("go {} {} 30s", x as f32 / 100., z as f32 / 100.),
    )?;
    // Hear him out: the way on opens when his exchange is done.
    let mut seen = String::new();
    for _ in 0..90 {
        seen = s.run("step 30; obs");
        if seen.contains(camp::LEAVE) {
            break;
        }
    }
    if !seen.contains(camp::LEAVE) {
        return Err(format!(
            "The captain never let me go at {}: {seen}",
            metres(position(s.world()))
        ));
    }
    let left = s.run("take");
    if s.world().arena != ArenaId::YARD || s.world().players[0].class != Class::Recruit {
        return Err(format!("Could not leave the summit: {left}"));
    }
    note(
        &mut log,
        s.world(),
        "I hear the captain out and go with the column, still a Recruit.",
    );
    let tape = s.tape();
    let mut books = regions::Ledger::for_tape(&tape, &tape.world()?, false);
    let w = tape.play(&mut books, |_, _, _| {})?;
    if tape.matched(&w) != Some(true) {
        return Err("Summit replay diverged".into());
    }
    let mut r = Run {
        w,
        tape,
        books,
        log,
        class,
        taken: false,
        companion,
    };
    r.step(Input::default());
    r.at_camp()?;
    note(
        &mut r.log,
        &r.w,
        if companion {
            "The road opens into Harrowgate. My spear and morph came through."
        } else {
            "I reach Harrowgate alone with my spear."
        },
    );
    Ok(r)
}

fn go(s: &mut play::Session, goal: &str) -> Result<(), String> {
    let mut next = goal;
    for _ in 0..40 {
        let result = s.run(next);
        let wake = result
            .lines()
            .rev()
            .find(|x| x.starts_with("woke:"))
            .unwrap_or("");
        if wake.starts_with("woke: arrived") {
            return Ok(());
        }
        if wake.starts_with("woke: unseen") {
            s.run("look round");
            next = goal;
        } else if wake.starts_with("woke: dead")
            || wake.starts_with("woke: cannot")
            || result.starts_with("error")
        {
            return Err(format!(
                "Could not reach {goal} from {}: {result}",
                metres(position(s.world()))
            ));
        } else {
            next = "go on 120s";
        }
    }
    Err(format!("No progress toward {goal}"))
}

/// Run a class from wake to the first notch, checking that replay from frame zero
/// reproduces the joined route, including an optional lesson and a defeat.
pub fn run(class: Class, train: bool, watch: bool) -> Result<(String, Tape), String> {
    travel(class, train, watch, true)
}

/// Pass the waiting morph without taking it when checking the solo route.
pub fn travel(
    class: Class,
    train: bool,
    watch: bool,
    companion: bool,
) -> Result<(String, Tape), String> {
    let mut r = summit(class, watch, companion)?;
    let route = |r: &mut Run| -> Result<(), String> {
        let arrival = r.w.morphs[0];
        let mut save = Camp::arrival(&r.w, &[]).ok_or("Could not save camp arrival")?;
        r.check_rest(&save)?;
        r.meet()?;
        r.lose_and_retry()?;
        // Walk back immediately. The last attack may still be in recovery
        // near the road, so a fresh charge is not guaranteed on the retry.
        r.fight()?;
        if Camp::record(&mut save, &r.w, &[]) != Some(true) {
            return Err("Could not save the victory".into());
        }
        r.check_rest(&save)?;
        writeln!(
            r.log,
            "I brought {} parts to camp. After victory all {} in my bag survive reloading.",
            arrival.items().count(),
            r.w.morphs[0].items().count()
        )
        .unwrap();
        r.claim(&mut save)?;
        r.choose(&mut save)?;
        // The teacher has nothing for a Recruit: the lesson is the class's.
        if train {
            r.lesson()?;
        }
        // Spend a real drop after the last hunt milestone. A save triggered
        // only by proof would quietly give the part back on the next load.
        let first = r.w.morphs[0].items().next();
        if let Some(part) = first {
            let before = r.w.morphs[0].items().count();
            r.ask(Travel::feed(part));
            let left = r.w.morphs[0].items().count();
            if left + 1 != before || Camp::record(&mut save, &r.w, &[part]) != Some(true) {
                return Err("Could not feed and save a part after the notch".into());
            }
            r.check_rest(&save)?;
            note(
                &mut r.log,
                &r.w,
                &format!(
                    "I feed one part. After resting, the growth remains and my bag holds {left}."
                ),
            );
        }
        writeln!(
            r.log,
            "Reloads matched at camp arrival, victory, plate and class."
        )
        .unwrap();
        Ok(())
    };
    route(&mut r).map_err(|e| format!("{}{e}", r.log))?;
    r.tape.finish(&r.w);
    // Check the file representation too. A tape usable only in memory
    // would not let another reader reproduce a decision.
    let saved = Tape::from_text(&r.tape.to_text())?;
    let end = saved.play(&mut r.books, |_, _, _| {})?;
    if saved.matched(&end) != Some(true) || end.state_checksum() != r.w.state_checksum() {
        return Err("Final replay diverged".into());
    }
    writeln!(
        r.log,
        "Replay from the start matched at frame {}.",
        end.frame
    )
    .unwrap();
    let block = ledger(&r.log);
    r.log.push_str(&block);
    writeln!(r.log, "  {}", crate::exchange::tell_hunt(&r.tape)?).unwrap();
    Ok((r.log, r.tape))
}

/// Minutes as m:ss, as `rig/walk-ledger.py` prints them.
fn mmss(seconds: Option<f32>) -> String {
    seconds.map_or_else(
        || "-".to_string(),
        |s| {
            let s = s.round() as u32;
            format!("{}:{:02}", s / 60, s % 60)
        },
    )
}

/// The time printed on the first line of the log that holds `phrase`.
fn first_time(log: &str, phrase: &str) -> Option<f32> {
    let line = log.lines().find(|l| l.contains(phrase))?;
    line.split_once('s')?.0.trim().parse().ok()
}

/// Where the first hour's minutes went, in the stretches `rig/walk-ledger.py`
/// prints for the blind walks, read off the journey's own event times. The pilot
/// cannot separate the wreck from the walk, so that stretch is `-`.
pub fn ledger(log: &str) -> String {
    let wake = first_time(log, "I wake in the Underfall");
    let class = first_time(log, "I become the ");
    let notch = first_time(log, "cuts the first notch");
    let marks = [
        (
            "walk",
            first_time(log, "I reach the first step by the waterfall"),
        ),
        ("climb", first_time(log, "The last lift carries me up")),
        ("summit", first_time(log, "go with the column")),
        ("camp", first_time(log, "the quarry is")),
        ("hunt", first_time(log, "I take the loose plate")),
        ("plate", class),
    ];
    let mut out = String::from("\nLEDGER (game time, as rig/walk-ledger.py counts it)\n");
    writeln!(
        out,
        "  wreck   -     (not separable in the pilot: it wakes and walks on)"
    )
    .unwrap();
    let mut before = wake;
    let mut stretch = |out: &mut String, name: &str, at: Option<f32>| {
        let span = before.zip(at).map(|(a, b)| b - a);
        write!(out, "  {name:<7} {}", mmss(span)).unwrap();
        if at.is_some() {
            before = at;
        }
    };
    for (name, at) in marks {
        stretch(&mut out, name, at);
        out.push('\n');
    }
    let choice = wake.zip(class).map(|(a, b)| b - a);
    writeln!(
        out,
        "  choice  at {} from the wake: the class taken, which ends `plate`",
        mmss(choice)
    )
    .unwrap();
    stretch(&mut out, "notch", notch);
    out.push_str("  (the same press as the class)\n");
    let deaths = log.matches("I fall and the game advises").count();
    let retries = log.matches("Back on my feet").count();
    writeln!(out, "  deaths {deaths}, retries {retries}").unwrap();
    let total = wake.zip(notch).map(|(a, b)| b - a);
    writeln!(out, "  total to the notch {}", mmss(total)).unwrap();
    writeln!(
        out,
        "The owner's target for the time to the advancement, retries included, is 45 to 55 minutes; this pilot, which knows the way, takes {}.",
        mmss(choice)
    )
    .unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::{Run, ledger};
    use sim::breed::world::FirstHunt;
    use sim::replay::{Camp, Tape};
    use sim::{Class, Input};

    const LOG: &str = "Story.\n   0.0s  I wake in the Underfall as a Recruit. I am alone.\n 100.0s  I reach the first step by the waterfall at (1, 2, 3).\n 400.0s  The last lift carries me up. I step onto the roof.\n 500.0s  I hear the captain out and go with the column, still a Recruit.\n 620.0s  I pass the hunter on the west road. At the crest the quarry is 30.0 m away.\n 700.0s  I keep walking into attacks. I fall and the game advises me to try again.\n 705.0s  Back on my feet at (1, 2, 3).\n 800.0s  I take the loose plate by the kill.\n 830.0s  I become the Champion.\n 830.0s  The Champion cuts the first notch in my token.\n";

    #[test]
    fn stretches_sum_to_the_total_and_a_defeat_counts_once() {
        let text = ledger(LOG);
        assert!(text.contains("walk    1:40"), "{text}");
        assert!(text.contains("climb   5:00"), "{text}");
        assert!(text.contains("summit  1:40"), "{text}");
        assert!(text.contains("camp    2:00"), "{text}");
        assert!(text.contains("hunt    3:00"), "{text}");
        assert!(text.contains("plate   0:30"), "{text}");
        assert!(text.contains("deaths 1, retries 1"), "{text}");
        assert!(text.contains("total to the notch 13:50"), "{text}");
        assert!(text.contains("choice  at 13:50 from"), "{text}");
        assert!(text.contains("notch   0:00"), "{text}");
        assert!(text.contains("takes 13:50."), "{text}");
        let secs = |t: &str| -> u32 {
            let (m, s) = t.split_once(':').unwrap();
            m.parse::<u32>().unwrap() * 60 + s.parse::<u32>().unwrap()
        };
        let sum: u32 = ["walk", "climb", "summit", "camp", "hunt", "plate", "notch"]
            .iter()
            .map(|n| {
                let line = text
                    .lines()
                    .find(|l| l.trim_start().starts_with(n))
                    .unwrap();
                secs(line.split_whitespace().nth(1).unwrap())
            })
            .sum();
        assert_eq!(sum, secs("13:50"), "{text}");
    }

    /// The word, the class and the notch are one frame, and it is the frame the
    /// world says `became` on, read off the tape alone.
    #[test]
    fn the_class_is_told_on_the_frame_the_world_says_it() {
        for class in sim::class::MOVERS {
            let w = sim::harrow::start::recruit_with_plate_start(class).world();
            let mut save = Camp::arrival(&w, &[]).expect("a Recruit's camp");
            let mut tape = Tape::begin(&w, "test");
            tape.start = sim::harrow::start::recruit_with_plate_start(class);
            let mut r = Run {
                books: regions::Ledger::for_tape(&tape, &w, false),
                w,
                tape,
                log: String::new(),
                class,
                taken: false,
                companion: false,
            };
            r.choose(&mut save).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(r.w.players[0].class, class);
            let start = r.tape.world().unwrap();
            let mut books = regions::Ledger::for_tape(&r.tape, &start, false);
            let mut told = Vec::new();
            let mut see = |_: &_, _: [Input; sim::state::MAX_PLAYERS], w: &sim::World| {
                if let Some(c) = w.became(0) {
                    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
                    told.push((c, w.frame));
                }
            };
            r.tape.play(&mut books, &mut see).unwrap();
            let [(became, frame)]: [(Class, u32); 1] = told.try_into().unwrap();
            assert_eq!(became, class);
            let line = format!(
                "{:6.1}s  I become the {}.",
                super::seconds(frame),
                class.name()
            );
            assert!(r.log.contains(&line), "{line} missing in {}", r.log);
        }
    }
}
