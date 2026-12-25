//! The Esc menu: everything that is not the fight.
//!
//! Escape lets go of the mouse and brings it up; a click in the arena takes
//! the mouse back and puts it away. While it is up:
//!
//! - **Play a friend.** *Create a room* makes one from the fight being
//!   practised, for two, three or four players (chosen beside it), and
//!   shows its link with a *Copy link* button; *Join* takes a
//!   link a friend sent. While a room is active it is listed instead -- its
//!   name, how meeting is going, the link, *Copy link* and *Leave*. Rooms
//!   are `online.rs`; this only draws them.
//! - **Connection details**, in dev mode (F10): the meeting's own account of
//!   how each meeting point's connection went, for a room that will not form.
//! - **Save replay.** The fight so far -- every frame of it, from its start
//!   -- as a file (a download, in a browser) that
//!   `cargo run -p hunt --bin replay` judges and `--replay` plays back. `Y`
//!   does the same without the menu. See `docs/design/replays.md`.
//! - **Training dummy**, alone: bring it into a hunt or the valley's
//!   peaceful places, send it away again, choose what it does, how hard the
//!   sparring bot plays, and its class ([`dummy`]). A duel always has it. The
//!   number keys still pick what it does; this is where somebody who was
//!   never told finds it.
//! - **World**: the game's two worlds -- the valley, Hearth's square with
//!   the journey kept (as `V` is), and the opening, the cell and the
//!   Warden's keep -- the one you are in lit. A trip on the wire ([`world`]).
//! - **Versus stages**: a button for every floating duel stage, every
//!   five-point map, and every
//!   King of the Hill map (`sim::versus`), the one you are on lit. A trip
//!   on the wire, as `Shift+N` is, so the other player comes too
//!   ([`stages`]).
//! - **Fast travel**, in the valley: to any cairn this player has touched
//!   ([`crate::cairns`]) -- every one in dev mode -- out of a fight. A trip
//!   on the wire, so the other player comes too.
//! - **Volume**: a slider for the master volume, the same setting Page Up
//!   and Page Down step, saved as it is moved ([`volume`]).
//! - **Progress** -- the creatures, their trophies and tempers -- on the right,
//!   which is otherwise hidden: it is reference, not something to read
//!   mid-fight (`hud::update_picker` writes it; [`show_progress`] shows it).
//!
//! In a browser the page releases the mouse itself on Escape and the key never
//! reaches the game, so the camera also opens the menu when the page reports
//! the lock gone (`platform::pointer_lock_lost`). Either way, the menu is up
//! exactly when the player has stepped out of the fight.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

/// Whether the menu is up, and what has been typed into it.
#[derive(Resource, Default)]
pub struct Menu {
    pub open: bool,
    /// The join box.
    draft: String,
    /// Why the last join was refused, until the next try.
    refused: Option<String>,
    /// "Copied" on the button for a moment after a copy.
    copied_at: Option<f64>,
    /// The same, for the connection details.
    details_copied_at: Option<f64>,
    /// The last replay saved, and when: shown on the screen for a moment
    /// whether or not the menu is open.
    told: Option<(String, f64)>,
    /// How many the next room is for, beside *Create a room*; zero until
    /// chosen, which is two.
    players: u8,
}

/// How long "replay saved" stays on the screen (s).
const SAVED_FOR: f64 = 6.0;

/// The hub owns the screen while it is open; the menu waits. **Not the
/// Oven** (2026-10-19): `--dev` opens the Oven from the start, and with the
/// menu waiting on it there was no menu, and so no "Save replay", in dev
/// mode at all. Beside the Oven it goes to the right of the screen.
fn visible(menu: &Menu, hub: &crate::hub::Hub) -> bool {
    menu.open && !hub.open
}

/// The cairn this player last touched is one they have touched: kept for
/// fast travel, and saved as it is learned.
pub fn notice_cairns(sim: Res<crate::Sim>, mut cairns: ResMut<crate::cairns::Cairns>) {
    let me = sim.local_player();
    cairns.notice(&sim.cur, me);
}

#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are its resources
pub fn draw(
    mut contexts: EguiContexts,
    mut menu: ResMut<Menu>,
    mut sim: ResMut<crate::Sim>,
    palette: Res<crate::palette::Palette>,
    hub: Res<crate::hub::Hub>,
    time: Res<Time<Real>>,
    cairns: Res<crate::cairns::Cairns>,
    mut settings: ResMut<crate::settings::Settings>,
    mut coach: ResMut<crate::tutorial::Coach>,
) {
    let now = time.elapsed_secs_f64();
    // None as the window closes: the frame the context is gone and the
    // menu still runs (the panic on quit, 2026-10-16).
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    // **A save says so on the screen**, from `Y` or the button, menu or no
    // menu: it went only to the terminal and the menu, and with the menu
    // hidden a save looked like nothing at all.
    if let Some(at) = &sim.saved
        && menu.told.as_ref().is_none_or(|(was, _)| was != at)
    {
        menu.told = Some((at.clone(), now));
    }
    if let Some((at, when)) = &menu.told
        && now - when < SAVED_FOR
    {
        egui::Area::new(egui::Id::new("replay saved"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 140.0))
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(format!("Replay saved: {at}"));
                });
            });
    }
    if !visible(&menu, &hub) {
        return;
    }
    let (corner, offset) = if palette.open {
        (egui::Align2::RIGHT_TOP, egui::vec2(-18.0, 150.0))
    } else {
        (egui::Align2::LEFT_TOP, egui::vec2(18.0, 150.0))
    };
    egui::Window::new("Menu")
        .anchor(corner, offset)
        .resizable(false)
        .collapsible(false)
        // **Two columns** (2026-10-22): one ran down past the bottom of a
        // page's canvas, and egui pushed it up over the class buttons.
        // Playing others on the left, the fight on the right -- and never
        // taller than the room under the class buttons: what does not fit
        // scrolls, so the window stays where it is anchored on any screen.
        .default_width(760.0)
        .show(ctx, |ui| {
            let room = (ctx.screen_rect().height() - offset.y - 48.0).max(160.0);
            egui::ScrollArea::vertical().max_height(room).show(ui, |ui| {
            ui.columns(2, |cols| {
            let [left, right] = cols else { return };
            let ui = left;
            ui.heading("Play a friend");
            ui.add_space(4.0);
            match sim.driver.room().cloned() {
                Some(room) => {
                    ui.label(egui::RichText::new(format!("Room {}", room.name)).strong());
                    if let Some(line) = sim.driver.status() {
                        ui.label(line);
                    }
                    start_match(ui, &mut sim);
                    ui.add_space(4.0);
                    ui.label("Send your friend this link. In a browser it opens the game; on a desktop it goes to game --join.");
                    // A `&str` is a read-only text buffer: selectable, not editable.
                    ui.add(
                        egui::TextEdit::singleline(&mut room.link.as_str())
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                    ui.horizontal(|ui| {
                        let copied = menu.copied_at.is_some_and(|t| now - t < 1.5);
                        if ui
                            .button(if copied { "Copied" } else { "Copy link" })
                            .clicked()
                        {
                            ui.ctx().copy_text(room.link.clone());
                            menu.copied_at = Some(now);
                        }
                        if ui.button("Leave").clicked() {
                            crate::online::leave(&mut sim);
                        }
                    });
                }
                None => {
                    if let Some(why) = sim.driver.status() {
                        ui.label(egui::RichText::new(why).weak());
                        ui.add_space(4.0);
                    }
                    let mut players = menu.players.max(2);
                    ui.horizontal(|ui| {
                        if ui.button("Create a room").clicked() {
                            crate::online::create(&mut sim, players);
                            menu.refused = None;
                        }
                        ui.label("for");
                        for n in 2..=sim::state::MAX_PLAYERS as u8 {
                            ui.selectable_value(&mut players, n, n.to_string());
                        }
                        ui.label("players");
                    });
                    menu.players = players;
                    ui.label(
                        egui::RichText::new(
                            "Makes a link for the fight you are practising: these classes, this creature, this arena.",
                        )
                        .weak(),
                    );
                    ui.add_space(8.0);
                    ui.label("Or join a friend's room:");
                    let mut join = false;
                    ui.horizontal(|ui| {
                        let field = ui.add(
                            egui::TextEdit::singleline(&mut menu.draft)
                                .hint_text("paste their link")
                                .desired_width(260.0),
                        );
                        join = ui.button("Join").clicked()
                            || field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    });
                    if join {
                        let draft = std::mem::take(&mut menu.draft);
                        menu.refused = crate::online::join(&mut sim, &draft).err();
                        if menu.refused.is_some() {
                            menu.draft = draft;
                        }
                    }
                    if let Some(why) = &menu.refused {
                        ui.colored_label(egui::Color32::from_rgb(255, 120, 120), why);
                    }
                }
            }
            details(ui, &mut menu, &sim, now);
            input_delay(ui, &mut settings);
            ui.separator();
            ui.heading("Replay");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Save replay").clicked() {
                    crate::save_replay(&mut sim);
                }
                ui.label(
                    egui::RichText::new(format!(
                        "the fight so far: {} frames, {:.0} s",
                        sim.tape_len(),
                        sim.tape_len() as f32 / sim::TICK_HZ as f32
                    ))
                    .weak(),
                );
            });
            if let Some(at) = &sim.saved {
                ui.label(egui::RichText::new(format!("Saved: {at}")).weak());
            }
            ui.label(
                egui::RichText::new(
                    "Y saves too. Send the file to be judged: cargo run -p hunt --bin replay -- <file>.",
                )
                .weak(),
            );
            ui.separator();
            ui.label(egui::RichText::new("Click the arena to play. Esc brings this back.").weak());
            let ui = right;
            crate::tutorial::menu(ui, &mut sim, &mut coach);
            world(ui, &mut sim);
            ui.separator();
            stages(ui, &mut sim);
            dummy(ui, &mut sim);
            fast_travel(ui, &mut sim, &cairns);
            volume(ui, &mut settings);
            });
            });
        });
}

/// Whether this player is ready, how many are, and of how many.
pub fn ready(sim: &crate::Sim) -> (bool, usize, usize) {
    let seats = 0..sim::state::MAX_PLAYERS;
    let here = seats.clone().filter(|&i| sim.cur.is_present(i)).count();
    let ready = seats
        .filter(|&i| sim.cur.is_present(i) && sim.cur.starting.has(i))
        .count();
    (sim.cur.starting.has(sim.local_player()), ready, here)
}

/// **Start match**, in a room with people in it: everybody in the fight
/// presses it, and the frame the last of them does the match starts, on every
/// machine at once (`sim::state::World::ready`). Pressed again, taken back.
/// On the wire as any trip is.
fn start_match(ui: &mut egui::Ui, sim: &mut crate::Sim) {
    if !sim.driver.online() {
        return;
    }
    let (mine, ready, here) = ready(sim);
    ui.horizontal(|ui| {
        if ui
            .button(if mine { "Not ready" } else { "Start match" })
            .clicked()
        {
            sim.travel = sim::input::Travel::START;
        }
        ui.label(egui::RichText::new(format!("{ready} of {here} ready")).weak());
    });
}

/// **Input delay online**: how many frames your own presses wait, so they
/// reach the others before they are needed -- fewer stalls and fewer jumps
/// for that many frames on your own hands. Saved as it moves; a match takes
/// it as it starts (`online::meet`), so a change waits for the next one.
fn input_delay(ui: &mut egui::Ui, settings: &mut crate::settings::Settings) {
    use crate::settings::MAX_INPUT_DELAY;
    ui.separator();
    ui.heading("Online");
    ui.add_space(4.0);
    let mut delay = settings.input_delay;
    ui.horizontal(|ui| {
        ui.label("Input delay");
        ui.add(
            egui::Slider::new(&mut delay, 0..=MAX_INPUT_DELAY)
                .custom_formatter(|v, _| format!("{v:.0} frames ({:.0} ms)", v * 1000.0 / 60.0)),
        );
    });
    ui.label(
        egui::RichText::new(
            "Your presses wait this long so they reach your friends in time: fewer freezes and jumps. From the next match.",
        )
        .weak(),
    );
    if delay != settings.input_delay {
        settings.input_delay = delay;
        settings.save();
    }
}

/// **Volume**: the master volume as a slider, in the tenths Page Up and Page
/// Down step it by, so the file keeps the number the keys would have written.
/// Saved on each change -- a tenth at a time, so a drag is a handful of writes.
/// What is already sounding plays out at the old level; every cue is short.
fn volume(ui: &mut egui::Ui, settings: &mut crate::settings::Settings) {
    ui.separator();
    ui.heading("Sound");
    ui.add_space(4.0);
    let mut level = settings.volume;
    ui.horizontal(|ui| {
        ui.label("Volume");
        ui.add(
            egui::Slider::new(&mut level, 0.0..=1.0)
                .step_by(0.1)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
    });
    ui.label(egui::RichText::new("Page Up and Page Down set it too.").weak());
    if level != settings.volume {
        settings.volume = level;
        settings.save();
    }
}

/// **World**: the game's two worlds, a button each, the one you are in
/// lit -- **the valley** (`sim::valley`), Hearth's square with the journey
/// kept, as `V` is (`Travel::VALLEY`); and **the opening**
/// (`docs/design/opening.md`), the cell, the yard and the Warden's keep on
/// its floating island, as a hunt of the Warden (`Travel::hunt`), built and
/// not finished. Each a trip on the wire, so a peer comes too.
fn world(ui: &mut egui::Ui, sim: &mut crate::Sim) {
    use sim::arena::ArenaId;
    use sim::species::SpeciesId;
    ui.separator();
    ui.heading("World");
    ui.add_space(4.0);
    let in_valley = sim.cur.valley.on;
    if ui
        .selectable_label(in_valley, "The valley")
        .on_hover_text("Hearth's square, with your journey so far kept. V does the same.")
        .clicked()
        && !in_valley
    {
        sim.travel = sim::input::Travel::VALLEY;
    }
    let in_opening = sim.cur.arena == ArenaId::WARDEN;
    if ui
        .selectable_label(in_opening, "The opening: the Warden's keep")
        .on_hover_text(
            "Out of the cell, across the yard and the causeway, into the Warden's keep. It sleeps until you come in.",
        )
        .clicked()
        && !in_opening
    {
        sim.travel = sim::input::Travel::hunt(SpeciesId::WARDEN);
    }
    ui.label(
        egui::RichText::new(
            "The opening is unfinished: the Warden moves like a big Ridgeback for now. You start in the cell.",
        )
        .weak(),
    );
}

/// **Versus stages**: a row of buttons for the floating duel stages and one
/// for the King of the Hill maps, each with its theme on hover, the one you
/// are on lit. A trip on the wire (`Travel::arena`), exactly what `Shift+N`
/// asks for, so a peer goes too and both build the fight on the same frame.
fn stages(ui: &mut egui::Ui, sim: &mut crate::Sim) {
    use sim::versus::{Kind, STAGES};
    ui.separator();
    ui.heading("Versus stages");
    ui.add_space(4.0);
    let mut go = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Floating duel").strong());
        for s in STAGES.iter().filter(|s| s.kind == Kind::Duel) {
            let here = sim.cur.arena == s.arena;
            if ui
                .selectable_label(here, s.arena.get().name)
                .on_hover_text(s.theme)
                .clicked()
                && !here
            {
                go = Some(s.arena);
            }
        }
    });
    // King of the Hill: a row a map, in its three sizes
    // (`sim::arena::hills::sizes`).
    ui.label(egui::RichText::new("King of the Hill").strong());
    let looks = sim::arena::hills::sizes::looks_like;
    for base in STAGES
        .iter()
        .filter(|s| s.kind == Kind::Hill && looks(s.arena) == s.arena)
    {
        ui.horizontal_wrapped(|ui| {
            ui.label(base.arena.get().name);
            for (s, size) in STAGES
                .iter()
                .filter(|s| looks(s.arena) == base.arena)
                .zip(["big", "bigger", "biggest"])
            {
                let here = sim.cur.arena == s.arena;
                if ui
                    .selectable_label(here, size)
                    .on_hover_text(s.theme)
                    .clicked()
                    && !here
                {
                    go = Some(s.arena);
                }
            }
        });
    }
    // Five points: a button a map.
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Five points").strong());
        for s in STAGES.iter().filter(|s| s.kind == Kind::Front) {
            let here = sim.cur.arena == s.arena;
            if ui
                .selectable_label(here, s.arena.get().name)
                .on_hover_text(s.theme)
                .clicked()
                && !here
            {
                go = Some(s.arena);
            }
        }
    });
    let line = match sim::versus::of(sim.cur.arena) {
        Some(s) => s.theme,
        None => "Knock them off the edge, or hold the point. Shift+N steps through them too.",
    };
    ui.label(egui::RichText::new(line).weak());
    if let Some(arena) = go {
        sim.travel = sim::input::Travel::arena(arena);
    }
}

/// What the dummy does, as the menu names it: the number keys' modes, less
/// the second set of keys, which is nobody's (2026-10-20). The sparring bot is
/// one entry; how good it is is the Difficulty row under it.
const DUMMY_MODES: [(crate::Dummy, &str); 4] = [
    (crate::Dummy::Idle, "Stands still"),
    (crate::Dummy::Block, "Blocks"),
    (crate::Dummy::Attack, "Attacks now and then"),
    (crate::Dummy::Bot(hunt::Level::Normal), "Sparring bot"),
];

/// The sparring bot's levels, as the Difficulty row names them.
fn level_name(level: hunt::Level) -> &'static str {
    match level {
        hunt::Level::Beginner => "Beginner",
        hunt::Level::Easy => "Easy",
        hunt::Level::Normal => "Normal",
        hunt::Level::Hard => "Hard",
        hunt::Level::Expert => "Expert",
    }
}

/// **The training dummy**: in or out, what it does, its class. Alone only --
/// against a person the second seat is theirs. A duel always has it
/// ([`sim::World::present`]), so there it can be changed but not sent away.
fn dummy(ui: &mut egui::Ui, sim: &mut crate::Sim) {
    if sim.driver.online() {
        return;
    }
    ui.separator();
    ui.heading("Training dummy");
    ui.add_space(4.0);
    let (mut mode, mut with) = (sim.dummy, sim.with_dummy);
    let mut class = sim.cur.players[1].class;
    // A duel's pick is still a duel, though nobody can be hurt in it.
    let duel = sim.cur.pvp() || matches!(sim.cur.phase, sim::state::Phase::Picking { .. });
    if duel {
        ui.label(egui::RichText::new("A duel always has its opponent.").weak());
    } else {
        let here = sim.cur.is_present(1);
        ui.horizontal(|ui| {
            if ui
                .button(if here { "Remove dummy" } else { "Add dummy" })
                .clicked()
            {
                with = !here;
                if here && mode == crate::Dummy::Human {
                    mode = crate::Dummy::Idle;
                }
            }
            ui.label(egui::RichText::new("restarts this place").weak());
        });
    }
    let bot = |m: crate::Dummy| matches!(m, crate::Dummy::Bot(_));
    let named = DUMMY_MODES
        .iter()
        .find(|(m, _)| *m == mode || bot(*m) && bot(mode))
        .map_or("Player two's keys", |(_, name)| name);
    ui.horizontal(|ui| {
        ui.label("Does");
        egui::ComboBox::from_id_salt("dummy mode")
            .selected_text(named)
            .show_ui(ui, |ui| {
                for (m, name) in DUMMY_MODES {
                    // Picking the bot again keeps the level it is on.
                    let already = bot(m) && bot(mode);
                    if ui.selectable_label(m == mode || already, name).clicked() && !already {
                        mode = m;
                    }
                }
            });
    });
    if let crate::Dummy::Bot(mut level) = mode {
        ui.horizontal_wrapped(|ui| {
            ui.label("Difficulty");
            for l in hunt::Level::ALL {
                ui.selectable_value(&mut level, l, level_name(l));
            }
        });
        ui.label(egui::RichText::new(level.blurb()).weak());
        mode = crate::Dummy::Bot(level);
    }
    ui.horizontal(|ui| {
        ui.label("Class");
        egui::ComboBox::from_id_salt("dummy class")
            .selected_text(class.name())
            .show_ui(ui, |ui| {
                for c in sim::class::ROTATION {
                    ui.selectable_value(&mut class, c, c.name());
                }
            });
    });
    if matches!(mode, crate::Dummy::Bot(_)) && sim.cur.creatures_here() {
        ui.label(
            egui::RichText::new("The sparring bot fights only in a duel; here it stands.").weak(),
        );
    }
    if (mode, with, class) != (sim.dummy, sim.with_dummy, sim.cur.players[1].class) {
        crate::change_dummy(sim, mode, with, class);
    }
}

/// **Fast travel**: a button for every cairn on offer, by place, from the
/// bottom up. Asked for on the wire (`Travel::cairn`), and the world refuses
/// it in a fight, so the buttons are off there and say why.
fn fast_travel(ui: &mut egui::Ui, sim: &mut crate::Sim, cairns: &crate::cairns::Cairns) {
    if !sim.cur.valley.on {
        return;
    }
    ui.separator();
    ui.heading("Fast travel");
    ui.add_space(4.0);
    let offered = cairns.offered(crate::dev_mode());
    if offered.is_empty() {
        ui.label(
            egui::RichText::new(
                "Touch a cairn -- a snow-topped stone -- and you can come back to it from here.",
            )
            .weak(),
        );
        return;
    }
    let free = sim.cur.peaceful();
    if !free {
        ui.label(egui::RichText::new("Not in a fight.").weak());
    }
    let mut go = None;
    egui::ScrollArea::vertical()
        .id_salt("fast travel")
        .max_height(260.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (i, place) in offered.chunk_by(|a, b| a.place == b.place).enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(place[0].place).strong());
                        for o in place {
                            let up = ui.add_enabled(free, egui::Button::new(&o.label));
                            if up.clicked() {
                                go = Some(o.k);
                            }
                        }
                    });
                });
            }
        });
    if let Some(k) = go {
        sim.travel = sim::input::Travel::cairn(k);
    }
    if crate::dev_mode() {
        ui.label(egui::RichText::new("Dev mode: every cairn, touched or not.").weak());
    }
}

/// **Connection details**, in dev mode: the meeting's own account of itself
/// (`net::Rendezvous::report`) -- each meeting point's connection step by step,
/// who has been heard from, the direct line -- with a button to copy it all,
/// because the person reading it is usually about to paste it to somebody.
/// Outside dev mode, a room that is meeting or has failed says where they are.
fn details(ui: &mut egui::Ui, menu: &mut Menu, sim: &crate::Sim, now: f64) {
    let report = sim.driver.report();
    if report.is_empty() {
        return;
    }
    ui.add_space(6.0);
    if !crate::dev_mode() {
        ui.label(egui::RichText::new("F10 (dev mode) shows the connection details.").weak());
        return;
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Connection details").strong());
        let copied = menu.details_copied_at.is_some_and(|t| now - t < 1.5);
        if ui
            .button(if copied { "Copied" } else { "Copy details" })
            .clicked()
        {
            let mut text = sim.driver.status().unwrap_or("").to_string();
            for line in &report {
                text.push('\n');
                text.push_str(line);
            }
            ui.ctx().copy_text(text);
            menu.details_copied_at = Some(now);
        }
    });
    egui::ScrollArea::vertical()
        .max_height(280.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for line in &report {
                ui.label(egui::RichText::new(line).monospace().small());
            }
        });
}

/// The progress list on the right is part of the menu: shown while it is up,
/// hidden in the fight. The HUD's online line is the other way round: the
/// menu says the same thing, and the line would sit across the list.
pub fn show_progress(
    menu: Res<Menu>,
    hub: Res<crate::hub::Hub>,
    mut progress: Query<
        &mut Visibility,
        (
            With<crate::hud::PickerText>,
            Without<crate::hud::OnlineText>,
        ),
    >,
    mut online: Query<&mut Visibility, With<crate::hud::OnlineText>>,
) {
    let up = visible(&menu, &hub);
    let shown = |yes: bool| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for mut v in progress.iter_mut() {
        v.set_if_neq(shown(up));
    }
    for mut v in online.iter_mut() {
        v.set_if_neq(shown(!up));
    }
}
