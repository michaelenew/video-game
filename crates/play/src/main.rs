//! `play`: the game on stdin and stdout, one short line at a time.
//!
//!     cargo run --release -p play                       # a conversation; each reply ends in `.`
//!     cargo run --release -p play -- --log s.txt 'start gnawers champion'
//!     cargo run --release -p play -- --log s.txt 'do auto 10s'
//!     (--shots <dir> is where `eye` and `watch` write their pictures)
//!
//! With `--log FILE` every call is its own process: the commands that changed
//! the game are kept in FILE and replayed silently first (the simulation is
//! deterministic, so that is the same game), then the new command runs.

use std::io::{BufRead, Write};

/// Commands that change the game: the ones a log keeps.
const MUTATING: [&str; 27] = [
    "start", "step", "s", "wait", "raw", "hold", "r", "look", "do", "d", "wake", "watch", "obs",
    "o", "look?", "take", "use", "mend", "feed", "go", "climb", "get", "flee", "fight", "fork",
    "note", "hop",
];

fn mutating(line: &str) -> bool {
    line.split(';').any(|part| {
        part.split_whitespace()
            .next()
            .is_some_and(|c| MUTATING.contains(&c))
    })
}

/// The side channel: lines for the rig's log, appended to `--lure-log`, never
/// printed (a player who reads one has been told where to go).
fn side(session: &mut play::Session, path: &Option<String>) {
    let lines = session.take_side();
    if let (Some(p), false) = (path, lines.is_empty()) {
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            for l in lines {
                let _ = writeln!(f, "{l}");
            }
        }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut log: Option<String> = None;
    if let Some(i) = args.iter().position(|a| a == "--log") {
        if i + 1 >= args.len() {
            eprintln!("--log wants a file");
            std::process::exit(2);
        }
        log = Some(args.remove(i + 1));
        args.remove(i);
    }
    let mut lure_log: Option<String> = None;
    if let Some(i) = args.iter().position(|a| a == "--lure-log") {
        if i + 1 >= args.len() {
            eprintln!("--lure-log wants a file");
            std::process::exit(2);
        }
        lure_log = Some(args.remove(i + 1));
        args.remove(i);
    }
    let mut session = play::Session::new();
    // `--way none`: the game's own switch (no stakes, banners or way-back marks); the
    // picture draws none either, and that is the default (as the game's).
    // `--way stakes` draws the stakes and banners.
    if let Some(i) = args.iter().position(|a| a == "--way") {
        match args.get(i + 1).map(String::as_str) {
            Some("stakes") => eye::set_way_marks(true),
            Some("none") => eye::set_way_marks(false),
            _ => {
                eprintln!("--way wants `stakes` or `none` (default)");
                std::process::exit(2);
            }
        }
        args.remove(i + 1);
        args.remove(i);
    }
    if let Some(i) = args.iter().position(|a| a == "--hands") {
        session.set_hands(true);
        args.remove(i);
    }
    if let Some(i) = args.iter().position(|a| a == "--sight") {
        match args.get(i + 1).map(String::as_str) {
            Some("text") => {}
            Some("scene") => session.set_scene_words(true),
            Some("picture") => session.set_picture(true),
            Some("round") => session.set_sight_round(true),
            Some("both") => {
                session.set_picture(true);
                session.set_scene_words(true);
            }
            // What the screen and the speakers carry (`screen.rs`): the same
            // picture and scene words as `both`, and none of the game's data.
            Some("screen") => {
                session.set_picture(true);
                session.set_scene_words(true);
                session.set_screen(true);
            }
            _ => {
                eprintln!("--sight wants `scene`, `picture`, `both`, `round`, `screen` or `text`");
                std::process::exit(2);
            }
        }
        args.remove(i + 1);
        args.remove(i);
    }
    if let Some(i) = args.iter().position(|a| a == "--shots") {
        if i + 1 >= args.len() {
            eprintln!("--shots wants a directory");
            std::process::exit(2);
        }
        session.set_shots(args.remove(i + 1));
        args.remove(i);
    }
    if let Some(i) = args.iter().position(|a| a == "--start") {
        let rest: Vec<String> = args.drain(i..).skip(1).collect();
        args.insert(0, format!("start {}", rest.join(" ")));
    }

    if let Some(path) = log {
        // One command per process: replay the log silently, then run it.
        let past = std::fs::read_to_string(&path).unwrap_or_default();
        for line in past.lines() {
            session.replay(line);
        }
        session.take_side();
        let line = args.join(" ");
        if line.is_empty() {
            println!("{}", session.help());
            return;
        }
        let reply = session.run(&line);
        side(&mut session, &lure_log);
        println!("{reply}");
        if mutating(&line) {
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
            {
                let _ = writeln!(f, "{line}");
            }
        }
        return;
    }

    // A conversation. Each reply ends with a line holding a single dot.
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    if !args.is_empty() {
        let reply = session.run(&args.join(" "));
        side(&mut session, &lure_log);
        let _ = writeln!(out, "{reply}\n.");
    } else {
        let _ = writeln!(
            out,
            "play: `help` teaches it; `start gnawers champion` begins.\n."
        );
    }
    let _ = out.flush();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let t = line.trim();
        if t == "quit" || t == "exit" {
            break;
        }
        let reply = session.run(&line);
        side(&mut session, &lure_log);
        let _ = writeln!(out, "{reply}\n.");
        let _ = out.flush();
    }
}
