//! Could a hand have played this? Audit a tape against the limits of one.
//!
//!     cargo run -p hunt --bin hand -- <file>
//!     cargo run -p hunt --bin hand -- <file> --seat 1 --lines 20
//!     cargo run -p hunt --bin hand -- --limits
//!
//! The file is a replay (the Esc menu's *Save replay*, `--record`). Every
//! seat somebody pressed anything on is audited (`hunt::hand`): button
//! rates and holds, how fast the look turns, and whether defences land
//! inside the reaction delay after a creature's wind-up too often to be
//! anything but prediction. `--lines <n>` prints the first n violations of
//! each seat. Exits 1 if any seat could not have been a hand, 2 on a bad
//! file.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--limits") {
        print!("{}", hunt::hand::table());
        return;
    }
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse::<usize>().ok())
    };
    let seat = value("--seat");
    let lines = value("--lines").unwrap_or(0);
    let path = args.iter().enumerate().find(|(i, a)| {
        !a.starts_with("--") && !(*i > 0 && matches!(args[*i - 1].as_str(), "--seat" | "--lines"))
    });
    let Some((_, path)) = path else {
        eprintln!("usage: hand <file> [--seat <n>] [--lines <n>] | hand --limits");
        std::process::exit(2);
    };
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("could not read {path}: {e}");
        std::process::exit(2);
    });
    let tape = sim::replay::Tape::from_text(&text).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(2);
    });
    let audits = match seat {
        Some(s) => hunt::hand::audit_tape(&tape, s).map(|a| vec![a]),
        None => hunt::hand::audit_seats(&tape),
    }
    .unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(2);
    });
    let mut bad = false;
    for audit in &audits {
        print!("{}", audit.render());
        for v in audit.violations.iter().take(lines) {
            println!("    {}", v.line());
        }
        bad |= !audit.clean();
    }
    if audits.is_empty() {
        println!("nobody pressed anything");
    }
    if bad {
        std::process::exit(1);
    }
}
