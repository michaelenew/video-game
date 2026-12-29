//! Where the desktop and the browser differ.
//!
//! Five things, and only five. Three of them are here: **how a run is
//! configured**, **where its settings are kept** (and the trophy record beside
//! them, which is kept the same way for the same reason), and **what a crash
//! looks like** -- with the line that says how meeting a peer is going, which
//! goes to the same two places a crash does. [`crate::online`] owns the
//! fourth, **how a peer is reached**. The
//! fifth — whether there is a checkout to commit a tuning session to — belongs
//! to the two files that want one, [`crate::bake`] and [`crate::hub`], which
//! carry their own browser half and are the two exemptions in
//! `crates/game/tests/one_platform.rs`.
//!
//! A **sixth** has had to be added, reluctantly, and it is here because this is
//! where a difference goes: [`draws_outlines`]. The line round every silhouette
//! is read off a depth prepass, and WebGL2 cannot read a depth texture at
//! all -- it reaches naga as a shadow sampler, whose only operation is a
//! comparison, so there is no arrangement of the shader that gets the number
//! out. It is a capability the platform does not have rather than a choice,
//! which is the one honest reason to add to this list, and it goes away the day
//! the browser build asks for WebGPU instead.
//!
//! That test is the rule: nothing outside those four files may reach the host,
//! so everything else in the crate is written once and compiled twice.
//!
//! **The query string is the command line.** A browser has no argv, and a URL
//! is the only thing you can hand somebody, so `index.html?p1=champion&dev`
//! starts the run that `game --p1 champion --dev` starts. Both go through
//! [`Options`], and `the_same_run_spelled_two_ways` below is the test that
//! keeps the two spellings equal.
//!
//! Names are matched loosely — case is ignored, and `-` and `_` are the same
//! letter — so `--shot-frame`, `SHOT_FRAME=` and `?shot_frame=` are one name
//! rather than three. Not tidiness: the flags are lower case and the
//! environment variables upper case for no reason anyone remembers, and
//! somebody editing a URL should not have to know which of the two a knob
//! happened to be.

use std::sync::OnceLock;

// ---------------------------------------------------------------------------
// The parser both spellings go through
// ---------------------------------------------------------------------------

/// The flags and values a run was started with.
///
/// A `Vec` and a linear scan: this is built once at startup and read a dozen
/// times, so the frame budget has no opinion about it and neither should we.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Options {
    pairs: Vec<(String, Option<String>)>,
}

// Four of the pieces below live on one platform and are compiled into both.
// `from_args` and `is_name` are the desktop's; `from_query` and `decode` are
// the browser's. Each is built everywhere because the tests at the bottom of
// this file run on the host and never on wasm, and a `cfg` would compile the
// subject of the test out from under it. Hence `allow(dead_code)`: not code
// nobody calls, code the other platform calls.

/// A word that names a flag rather than giving a value for one.
///
/// Dashes and then a letter. The letter is what keeps `--shot-pitch -0.3` from
/// reading its own value as a second flag, which is the only way a single-dash
/// name can go wrong here.
#[allow(dead_code)]
fn is_name(word: &str) -> bool {
    let rest = word.trim_start_matches('-');
    rest.len() < word.len() && rest.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// Two names are the same name if they differ only in case, in which of the
/// two word separators they use, or in whether they are written with the
/// leading dashes of a flag.
///
/// The dashes matter for one reason: it lets a call site ask for `"--p1"`,
/// spelled exactly the way the manual says to type it, which is what keeps
/// `crates/manual/tests/complete.rs` able to find every flag the game reads.
fn same(a: &str, b: &str) -> bool {
    let key = |s: &str| {
        s.trim_start_matches('-')
            .chars()
            .map(|c| {
                if c == '-' {
                    '_'
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect::<String>()
    };
    key(a) == key(b)
}

impl Options {
    /// From a command line: `--name`, or `--name value` when the next word is
    /// not itself a flag. `-h` counts as a name too.
    ///
    /// Pass the arguments without the program name.
    #[allow(dead_code)]
    pub fn from_args<I: IntoIterator<Item = String>>(args: I) -> Options {
        let args: Vec<String> = args.into_iter().collect();
        let mut pairs = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            if !is_name(arg) {
                continue;
            }
            let value = args.get(i + 1).filter(|next| !is_name(next)).cloned();
            pairs.push((arg.trim_start_matches('-').to_string(), value));
        }
        Options { pairs }
    }

    /// From a URL query string: `p1=champion&dev&oven_search=jump%20height`,
    /// with or without the leading `?`.
    #[allow(dead_code)]
    pub fn from_query(query: &str) -> Options {
        let pairs = query
            .trim_start_matches('?')
            .split('&')
            .filter(|part| !part.is_empty())
            .map(|part| match part.split_once('=') {
                Some((name, value)) => (decode(name), Some(decode(value))),
                None => (decode(part), None),
            })
            .collect();
        Options { pairs }
    }

    /// A link's settings, added under the ones already given: the query
    /// string, and the part after `#` -- where a room's secret travels, because
    /// a browser never sends that part to the server. So `--join <link>` is
    /// the desktop opening the link a friend sent, and a flag typed beside it
    /// still wins over the link's.
    #[allow(dead_code)]
    pub fn absorb_link(&mut self, link: &str) {
        let (rest, fragment) = link.split_once('#').unwrap_or((link, ""));
        let query = rest.split_once('?').map_or("", |(_, q)| q);
        for (name, value) in Options::from_query(&format!("{query}&{fragment}")).pairs {
            if !self.pairs.iter().any(|(key, _)| same(key, &name)) {
                self.pairs.push((name, value));
            }
        }
    }

    /// Nothing was said at all.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// Give a name a value, replacing any it had. How the Esc menu writes a
    /// room it has just made into the settings a link is built from.
    pub fn set(&mut self, name: &str, value: &str) {
        self.pairs.retain(|(key, _)| !same(key, name));
        self.pairs.push((
            name.trim_start_matches('-').to_string(),
            Some(value.to_string()),
        ));
    }

    /// The value given for a name, if it was given one.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(key, _)| same(key, name))
            .and_then(|(_, value)| value.as_deref())
    }

    /// Is this switch on?
    ///
    /// Present and not switched off. `--dev`, `?dev` and `?dev=1` are on;
    /// `?dev=0` is off. The off spellings exist because a URL gets edited by
    /// hand, often by somebody who did not write it, and changing a `1` to a
    /// `0` is easier to do correctly than deleting a parameter out of the
    /// middle of a query string.
    pub fn flag(&self, name: &str) -> bool {
        match self.pairs.iter().find(|(key, _)| same(key, name)) {
            None => false,
            Some((_, None)) => true,
            Some((_, Some(value))) => !matches!(
                value.to_ascii_lowercase().as_str(),
                "0" | "false" | "no" | "off"
            ),
        }
    }
}

/// Whether a menu offers to quit: a page is left by leaving it.
pub const QUITS: bool = cfg!(not(target_arch = "wasm32"));

/// Percent-decoding, plus `+` for a space.
///
/// Fifteen lines rather than a dependency, for the same reason `settings.rs`
/// parses its own four keys. A malformed escape is left as written: a search
/// box that came back with a literal `%zz` in it is a great deal easier to
/// understand than one that silently came back empty.
#[allow(dead_code)]
fn decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

// ---------------------------------------------------------------------------
// What the rest of the crate calls
// ---------------------------------------------------------------------------

/// How this run was configured: argv on the desktop, the query string in the
/// browser.
pub fn options() -> &'static Options {
    #[cfg(test)]
    if let Some(o) = *PRETENDED.lock().unwrap_or_else(|e| e.into_inner()) {
        return o;
    }
    static OPTIONS: OnceLock<Options> = OnceLock::new();
    OPTIONS.get_or_init(read_options)
}

#[cfg(test)]
static PRETENDED: std::sync::Mutex<Option<&'static Options>> = std::sync::Mutex::new(None);

/// As if this run had been started with these arguments, for a test that
/// starts the game; `None` puts the run's own back.
#[cfg(test)]
pub fn pretend(args: Option<&[&str]>) {
    let given = args.map(|a| {
        let owned = a.iter().map(|s| s.to_string());
        &*Box::leak(Box::new(Options::from_args(owned)))
    });
    *PRETENDED.lock().unwrap_or_else(|e| e.into_inner()) = given;
}

/// Is this switch on for this run?
pub fn flag(name: &str) -> bool {
    options().flag(name)
}

/// The value this run gave for a name, if any.
pub fn value(name: &str) -> Option<&'static str> {
    options().value(name)
}

/// A knob that is spelled as an environment variable on the desktop.
///
/// The process environment wins where there is one, and the command line or
/// the query string answers otherwise — so `SHOT_FRAME=200 game`,
/// `game --shot-frame 200` and `?shot_frame=200` all mean the same thing.
pub fn env(key: &str) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(from_environment) = std::env::var(key) {
        return Some(from_environment);
    }
    value(key).map(str::to_string)
}

/// `env`, parsed. `None` if it is absent or is not a number.
pub fn env_parsed<T: std::str::FromStr>(key: &str) -> Option<T> {
    env(key)?.parse().ok()
}

// ---------------------------------------------------------------------------
// The desktop
// ---------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod host {
    use std::path::PathBuf;

    pub fn read_options() -> super::Options {
        let mut options = super::Options::from_args(std::env::args().skip(1));
        if let Some(link) = options.value("--join").map(str::to_string) {
            options.absorb_link(&link);
        }
        options
    }

    /// Where one of the player's files lives: `~/.config/arena/<file>`.
    ///
    /// An environment variable overrides each one (`ARENA_SETTINGS`,
    /// `ARENA_TROPHIES`), which is what makes this testable and what lets two
    /// people on one machine keep separate settings without a profile system.
    fn path(file: &str, overridden_by: &str) -> Option<PathBuf> {
        if let Some(explicit) = super::env(overridden_by) {
            return Some(PathBuf::from(explicit));
        }
        let home = std::env::var("HOME").ok()?;
        Some(PathBuf::from(home).join(".config/arena").join(file))
    }

    pub fn read_from(p: &std::path::Path) -> Option<String> {
        std::fs::read_to_string(p).ok()
    }

    pub fn write_to(p: &std::path::Path, text: &str, what: &str) {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(p, text) {
            eprintln!("could not save {what} to {}: {e}", p.display());
        }
    }

    /// A file's bytes, or none.
    #[cfg(test)]
    pub fn read_bytes(p: &std::path::Path) -> Vec<u8> {
        std::fs::read(p).unwrap_or_default()
    }

    /// The names of the files in a folder.
    #[cfg(test)]
    pub fn files_in(p: &std::path::Path) -> Vec<String> {
        std::fs::read_dir(p)
            .into_iter()
            .flatten()
            .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
            .collect()
    }

    /// [`write_to`] for a file that is not text: a baked body.
    #[cfg(test)]
    pub fn write_bytes(p: &std::path::Path, bytes: &[u8], what: &str) {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(p, bytes) {
            eprintln!("could not save {what} to {}: {e}", p.display());
        }
    }

    pub fn load_settings() -> Option<String> {
        read_from(&path("settings.conf", "ARENA_SETTINGS")?)
    }

    pub fn save_settings(text: &str) {
        let Some(p) = path("settings.conf", "ARENA_SETTINGS") else {
            return;
        };
        write_to(&p, text, "settings");
    }

    /// The trophy record ([`crate::trophies`]): a file beside the settings,
    /// in its own format, so a person can read which creatures they have
    /// beaten and delete the file to start again.
    pub fn load_trophies() -> Option<String> {
        read_from(&path("trophies.conf", "ARENA_TROPHIES")?)
    }

    pub fn save_trophies(text: &str) {
        let Some(p) = path("trophies.conf", "ARENA_TROPHIES") else {
            return;
        };
        write_to(&p, text, "trophies");
    }

    /// Missing is a fresh roster, while unreadable must block an overwrite.
    pub fn load_characters() -> Option<String> {
        let p = path("characters.conf", "ARENA_CHARACTERS")?;
        match std::fs::read_to_string(p) {
            Ok(s) => Some(s),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
            Err(_) => None,
        }
    }

    pub fn save_characters(text: &str) -> bool {
        let Some(p) = path("characters.conf", "ARENA_CHARACTERS") else {
            return false;
        };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&tmp, text)
            .and_then(|_| std::fs::rename(&tmp, &p))
            .is_ok()
    }

    /// The best times of the challenge courses, beside the trophies.
    pub fn load_times() -> Option<String> {
        read_from(&path("times.conf", "ARENA_TIMES")?)
    }

    pub fn save_times(text: &str) {
        let Some(p) = path("times.conf", "ARENA_TIMES") else {
            return;
        };
        write_to(&p, text, "best times");
    }

    /// The cairns this player has touched ([`crate::cairns`]), for fast
    /// travel: a file beside the trophies, and like them, delete it to
    /// start again.
    pub fn load_cairns() -> Option<String> {
        read_from(&path("cairns.conf", "ARENA_CAIRNS")?)
    }

    pub fn save_cairns(text: &str) {
        let Some(p) = path("cairns.conf", "ARENA_CAIRNS") else {
            return;
        };
        write_to(&p, text, "cairns");
    }

    /// A replay (`sim::replay`), as a file in a folder beside the settings:
    /// `~/.config/arena/replays/<name>`, or the folder `ARENA_REPLAYS` names.
    /// Returns where it went, for the menu and the terminal.
    pub fn save_replay(name: &str, text: &str) -> Option<String> {
        let p = path("replays", "ARENA_REPLAYS")?.join(name);
        write_to(&p, text, "the replay");
        Some(p.display().to_string())
    }

    /// A replay to play back (`--replay <file>`): the file's text.
    pub fn load_replay(path: &str) -> Option<String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Some(text),
            Err(e) => {
                eprintln!("could not read the replay {path}: {e}");
                None
            }
        }
    }

    /// Nothing to install: a panic already prints to the terminal the game was
    /// started from.
    pub fn report_panics() {}

    /// A window's mouse arrives one move at a time already.
    pub fn one_move_an_event() {}

    /// A window is drawn at the screen's own pixels.
    pub fn fewer_pixels() {}

    /// A developer's line: the terminal the game was started from.
    pub fn say(line: &str) {
        eprintln!("{line}");
    }

    /// The terminal the game was started from is the only place to say it.
    pub fn announce(line: &str) {
        if !line.is_empty() {
            eprintln!("{line}");
        }
    }

    /// A line for whoever is debugging: the terminal.
    pub fn log(line: &str) {
        eprintln!("{line}");
    }

    /// A fault of the game's own that it goes on past: the terminal.
    pub fn fault(line: &str) {
        eprintln!("ERROR: {line}");
    }

    /// Where the published page lives, which is what a room's link opens: a
    /// friend without the game clicks it and plays in their browser.
    /// `--page <url>` points it at another deploy.
    pub fn page_url() -> String {
        super::value("--page")
            .unwrap_or("https://michaelenew.github.io/video-game/")
            .to_string()
    }

    /// A desktop has no address bar, so the link goes to the terminal too,
    /// for whoever started the game from one.
    pub fn show_room(link: Option<&str>) {
        if let Some(link) = link {
            eprintln!("room: {link}");
        }
    }

    /// A desktop window keeps the mouse until the game lets go of it.
    pub fn pointer_lock_lost() -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// The browser
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
mod host {
    /// A text file written for a person to look at (a sheet from a test):
    /// there is no filesystem in a page, so it says so and writes nothing.
    /// Only a test writes a sheet, and there are none in a page.
    #[allow(dead_code)]
    pub fn write_to(_p: &std::path::Path, _text: &str, what: &str) {
        web_sys::console::warn_1(&format!("no filesystem in a page: {what} not written").into());
    }

    /// One key, so a second prototype on the same origin does not overwrite
    /// this one's settings.
    const STORAGE_KEY: &str = "arena.settings";

    /// The query string, and the part after `#`, which carries a room's
    /// secret precisely because it is never sent to the server.
    pub fn read_options() -> super::Options {
        let location = web_sys::window().map(|w| w.location());
        let part = |get: fn(&web_sys::Location) -> Result<String, wasm_bindgen::JsValue>| {
            location
                .as_ref()
                .and_then(|l| get(l).ok())
                .unwrap_or_default()
        };
        let query = part(web_sys::Location::search);
        let fragment = part(web_sys::Location::hash);
        super::Options::from_query(&format!(
            "{}&{}",
            query.trim_start_matches('?'),
            fragment.trim_start_matches('#')
        ))
    }

    /// `localStorage`, holding exactly the text the desktop writes to a file.
    ///
    /// Same format on purpose: a settings file and a browser's local storage
    /// are two places to keep four lines, not two ideas about what a setting
    /// is. It is also per-origin and per-browser, so a shared link cannot
    /// carry one player's sensitivity to another.
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn load_settings() -> Option<String> {
        storage()?.get_item(STORAGE_KEY).ok()?
    }

    pub fn save_settings(text: &str) {
        if let Some(store) = storage() {
            // Storage can be full or switched off entirely. Losing a
            // sensitivity setting is not a reason to interrupt a match.
            let _ = store.set_item(STORAGE_KEY, text);
        }
    }

    /// The trophy record's key: beside the settings, never in them, so
    /// clearing one does not clear the other.
    const TROPHY_KEY: &str = "arena.trophies";

    pub fn load_trophies() -> Option<String> {
        storage()?.get_item(TROPHY_KEY).ok()?
    }

    pub fn save_trophies(text: &str) {
        if let Some(store) = storage() {
            // As above: a full store loses the record, not the match.
            let _ = store.set_item(TROPHY_KEY, text);
        }
    }

    /// Local Story characters, shared between tabs for this origin.
    const CHARACTERS_KEY: &str = "arena.characters";
    pub fn load_characters() -> Option<String> {
        Some(
            storage()?
                .get_item(CHARACTERS_KEY)
                .ok()?
                .unwrap_or_default(),
        )
    }

    pub fn save_characters(text: &str) -> bool {
        storage().is_some_and(|s| s.set_item(CHARACTERS_KEY, text).is_ok())
    }

    const TIMES_KEY: &str = "arena.times";

    pub fn load_times() -> Option<String> {
        storage()?.get_item(TIMES_KEY).ok()?
    }

    pub fn save_times(text: &str) {
        if let Some(store) = storage() {
            let _ = store.set_item(TIMES_KEY, text);
        }
    }

    /// The cairns touched, beside the trophies.
    const CAIRN_KEY: &str = "arena.cairns";

    pub fn load_cairns() -> Option<String> {
        storage()?.get_item(CAIRN_KEY).ok()?
    }

    pub fn save_cairns(text: &str) {
        if let Some(store) = storage() {
            let _ = store.set_item(CAIRN_KEY, text);
        }
    }

    /// A replay, as a **download**: a page has no folder to write to, and a
    /// replay is a file to send somebody rather than a setting to keep, so it
    /// goes the way a file leaves a page -- a blob, a link to it, a click.
    /// Returns what the browser was told to call it.
    pub fn save_replay(name: &str, text: &str) -> Option<String> {
        use wasm_bindgen::JsCast;
        let document = web_sys::window()?.document()?;
        let parts = js_sys::Array::new();
        parts.push(&wasm_bindgen::JsValue::from_str(text));
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("text/plain");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
        let anchor: web_sys::HtmlAnchorElement =
            document.create_element("a").ok()?.dyn_into().ok()?;
        anchor.set_href(&url);
        anchor.set_download(name);
        anchor.click();
        let _ = web_sys::Url::revoke_object_url(&url);
        Some(format!("downloaded as {name}"))
    }

    /// A page has no file to open: `?replay=` is said no to, in the console.
    pub fn load_replay(path: &str) -> Option<String> {
        log(&format!(
            "a page cannot open the replay {path}: play it back on a desktop with --replay"
        ));
        None
    }

    /// Put the panic message where the player can read it.
    ///
    /// Without this a panic in the browser is a blank canvas and
    /// `RuntimeError: unreachable` in a console nobody opened. Somebody who was
    /// sent a link and hit a driver bug should be able to say *what* broke
    /// without being talked through the developer tools.
    /// A developer's line: the browser console, as a warning -- an error would
    /// fail the page-load smoke test, and this is a finding, not a failure.
    pub fn say(line: &str) {
        web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(line));
    }

    pub fn report_panics() {
        std::panic::set_hook(Box::new(|info| {
            let message = format!("{info}");
            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&message));
            let element = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("fatal"));
            if let Some(element) = element {
                element.set_text_content(Some(&message));
                let _ = element.remove_attribute("hidden");
            }
        }));
    }

    /// **One mouse move per `pointermove`**, not every move the browser
    /// folded into it.
    ///
    /// winit reads a pointer event's `getCoalescedEvents()` where the browser
    /// has it, and turns every entry into a `CursorMoved` and a `MouseMotion`.
    /// With the pointer locked, Chromium hands back lists of tens of
    /// thousands of entries, all at the same place and none of them moving,
    /// and the list grows with the frame time: the slower a frame, the more
    /// events the next one reads, the slower it is. The page went from a
    /// clean start to a black canvas about ten seconds after the click that
    /// captured the mouse, with a third of a gigabyte in Bevy's event queues
    /// (2026-10-18).
    ///
    /// Without the method winit reads the event itself, as it already does
    /// on Safari, which has none. Nothing is lost: Chromium sums the folded
    /// movement into the event it dispatches, and the mouse turns the camera
    /// by movement, never by where a pointer that is locked would have been.
    pub fn one_move_an_event() {
        use wasm_bindgen::JsCast;
        let name = wasm_bindgen::JsValue::from_str;
        let prototype = js_sys::Reflect::get(&js_sys::global(), &name("PointerEvent"))
            .and_then(|class| js_sys::Reflect::get(&class, &name("prototype")));
        if let Ok(prototype) = prototype {
            if let Some(prototype) = prototype.dyn_ref::<js_sys::Object>() {
                let _ = js_sys::Reflect::delete_property(prototype, &name("getCoalescedEvents"));
            }
        }
    }

    /// **One drawn pixel per CSS pixel**, unless `?scale=` asks for more.
    ///
    /// winit sizes the canvas's picture by `devicePixelRatio`, so a laptop
    /// with a 2x screen drew four times the pixels a 1x one does, and every
    /// one of them through the whole frame -- shading, fog, the shadow
    /// lookup, FXAA, tonemapping. A frame here is paid by the pixel
    /// (`docs/design/web.md`, §"What a browser frame costs"), so that was a
    /// quarter of the speed for a sharper picture.
    ///
    /// Two things are changed before winit reads them, the way
    /// [`one_move_an_event`] changes `PointerEvent`: the page's
    /// `devicePixelRatio` is held at no more than the scale, and
    /// `ResizeObserverEntry`'s `devicePixelContentBoxSize` is removed, so
    /// winit measures the canvas in CSS pixels times that ratio (its
    /// Safari path) rather than in the screen's own pixels. The browser
    /// stretches the picture to the canvas's size on the page.
    pub fn fewer_pixels() {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;
        let Some(window) = web_sys::window() else {
            return;
        };
        let scale = super::value("--scale")
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|s| *s > 0.0)
            .unwrap_or(1.0);
        let ratio = window.device_pixel_ratio().min(scale);
        let name = wasm_bindgen::JsValue::from_str;
        let entry = js_sys::Reflect::get(&js_sys::global(), &name("ResizeObserverEntry"))
            .and_then(|class| js_sys::Reflect::get(&class, &name("prototype")));
        if let Ok(prototype) = entry {
            if let Some(prototype) = prototype.dyn_ref::<js_sys::Object>() {
                let _ =
                    js_sys::Reflect::delete_property(prototype, &name("devicePixelContentBoxSize"));
            }
        }
        let getter = Closure::<dyn Fn() -> f64>::new(move || ratio);
        let descriptor = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&descriptor, &name("get"), getter.as_ref());
        let _ = js_sys::Reflect::set(&descriptor, &name("configurable"), &true.into());
        getter.forget();
        let window: &js_sys::Object = window.unchecked_ref();
        js_sys::Object::define_property(window, &name("devicePixelRatio"), &descriptor);
    }

    /// This page's own address, without its query or `#`: a room made here is
    /// a room on this deploy.
    pub fn page_url() -> String {
        web_sys::window()
            .map(|w| w.location())
            .and_then(|l| Some(format!("{}{}", l.origin().ok()?, l.pathname().ok()?)))
            .unwrap_or_default()
    }

    /// The room's link in the address bar, so a reload stays in the room and
    /// the bar itself is a way to share it; the bare page when leaving.
    pub fn show_room(link: Option<&str>) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let url = link.map_or_else(page_url, str::to_string);
        if let Ok(history) = window.history() {
            let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
        }
    }

    /// The browser releases the mouse itself on Escape, and the key never
    /// reaches the game. So the game asks: has the page lost its lock?
    pub fn pointer_lock_lost() -> bool {
        web_sys::window()
            .and_then(|w| w.document())
            .is_some_and(|d| d.pointer_lock_element().is_none())
    }

    /// How meeting the other player is going, in `#online-status` beside the
    /// share link -- where somebody waiting for a friend is looking, rather
    /// than only on the canvas behind the mouse capture.
    pub fn announce(line: &str) {
        let element = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("online-status"));
        if let Some(element) = element {
            element.set_text_content(Some(line));
        }
        if !line.is_empty() {
            web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(line));
        }
    }

    /// A line for whoever is debugging: the browser's console.
    pub fn log(line: &str) {
        web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(line));
    }

    /// A fault of the game's own that it goes on past: an error on the
    /// browser's console, which `scripts/web-smoke.sh` fails on.
    pub fn fault(line: &str) {
        web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(line));
    }
}

use host::read_options;
pub use host::{
    announce, fault, fewer_pixels, load_cairns, load_characters, load_replay, load_settings,
    load_times, load_trophies, log, one_move_an_event, page_url, pointer_lock_lost, report_panics,
    save_cairns, save_characters, save_replay, save_settings, save_times, save_trophies, say,
    show_room,
};

/// A sheet a test draws, written where a person can look at it.
#[cfg(test)]
pub use host::write_to;
/// A baked body, written and checked by its tests.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub use host::{files_in, read_bytes, write_bytes};

// ---------------------------------------------------------------------------

/// Whether this build can draw the line round a silhouette.
///
/// `crate::outline` reads the depth prepass, and WebGL2 has no way to read a
/// depth texture: naga binds one as a shadow sampler, which can compare a value
/// against it and nothing else. So the browser draws the same arenas in the
/// same colours with no lines on them, which is a real difference and is said
/// plainly here rather than discovered.
///
/// It is a platform capability, not a setting. When the browser build moves to
/// WebGPU this becomes `true` everywhere and the whole thing goes.
pub fn draws_outlines() -> bool {
    !cfg!(target_arch = "wasm32")
}

/// Whether the brush's strokes are drawn as splats (`crate::splats`): a
/// pass of its own with the prepass depth, which the browser build has not
/// been tried with yet, so there the brush stays at the pixel.
pub fn draws_splats() -> bool {
    !cfg!(target_arch = "wasm32")
}

/// **A picture only the painted looks read**: the baked brush sheets
/// (`strokes.png`, 8.6 MB) and the paper scan (`paper.jpg`). The desktop
/// carries them in the program. A page does not (2026-12-24: they were 40% of
/// its gzipped download, and the default page is plain): `index.html` fetches
/// them before the game starts, only when the link asks for `look` or
/// `pretty`, and leaves them on `window.arenaSheets`.
pub fn sheet(sheet: Sheet) -> std::borrow::Cow<'static, [u8]> {
    #[cfg(not(target_arch = "wasm32"))]
    return std::borrow::Cow::Borrowed(match sheet {
        Sheet::Strokes => include_bytes!(concat!(env!("OUT_DIR"), "/strokes.png")),
        Sheet::Paper => include_bytes!("paper.jpg"),
    });
    #[cfg(target_arch = "wasm32")]
    {
        let name = match sheet {
            Sheet::Strokes => "strokes.png",
            Sheet::Paper => "paper.jpg",
        };
        let get = |of: &wasm_bindgen::JsValue, key: &str| {
            js_sys::Reflect::get(of, &key.into()).unwrap_or_default()
        };
        let bytes = get(&get(&js_sys::global(), "arenaSheets"), name);
        assert!(!bytes.is_undefined(), "the page did not fetch {name}");
        std::borrow::Cow::Owned(js_sys::Uint8Array::new(&bytes).to_vec())
    }
}

/// Which of [`sheet`]'s pictures.
#[derive(Clone, Copy)]
pub enum Sheet {
    Strokes,
    Paper,
}

/// Whether this build draws the still world's shadow once (`crate::still`)
/// rather than into Bevy's cascades every frame.
///
/// The map is drawn by a camera into a half-float picture, which WebGL2
/// renders only with an extension, and read back four texels a pixel; the
/// browser keeps the cascades it has always had until it moves to WebGPU.
/// A platform capability, like [`draws_outlines`], not a setting.
pub fn bakes_shadows() -> bool {
    !cfg!(target_arch = "wasm32")
}

/// Whether more than one distant light is drawn: the sun, and the sky's
/// fill (`crate::onelight`).
///
/// Bevy's shaders are built for one on WebGL2, which has room for no more.
/// A platform capability, like [`draws_outlines`]; `--one-light` has the
/// desktop do without the second too, so that a page's light can be looked
/// at without building the page.
pub fn draws_two_suns() -> bool {
    !cfg!(target_arch = "wasm32") && !flag("--one-light")
}

/// **Where the files the game reads as it goes are** (2026-10-21): the
/// characters' models (`crate::models`), which were compiled into the
/// program and are now read when a seat first plays the class.
///
/// A desktop build reads [`checkout`]'s `crates/game/assets`: the launchers
/// build from a checkout and run there, and a run started from anywhere
/// (`./target/debug/game`, a screenshot) still finds them. A page reads
/// `assets/` beside itself, which `crates/web/build-game.sh` fills.
pub fn asset_root() -> String {
    if cfg!(target_arch = "wasm32") {
        "assets".to_string()
    } else {
        checkout()
            .join("crates/game/assets")
            .to_string_lossy()
            .into_owned()
    }
}

/// **The checkout this run belongs to**: the one the program was compiled
/// in, unless `ARENA_CHECKOUT` names another. `scripts/game-bin.sh` reuses
/// one binary across checkouts and sets it, so each reads its own assets.
pub fn checkout() -> std::path::PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(named) = std::env::var("ARENA_CHECKOUT") {
        return named.into();
    }
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    game.ancestors().nth(2).unwrap_or(game).to_path_buf()
}

/// **How much memory the game holds**, for `--profile`'s census. On Linux,
/// what the system says is resident (`/proc/self/statm`, in its usual
/// four-kilobyte pages). In a browser, the size of the program's own memory,
/// which only ever grows -- memory a WebAssembly program frees is kept for
/// its next allocation, never handed back -- so it is the high-water mark
/// the tab costs. `None` elsewhere, where nobody has asked yet.
pub fn memory_bytes() -> Option<u64> {
    #[cfg(target_arch = "wasm32")]
    {
        Some(core::arch::wasm32::memory_size::<0>() as u64 * 65536)
    }
    #[cfg(target_os = "linux")]
    {
        let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
        let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
        Some(pages * 4096)
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "linux")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_run_spelled_two_ways() {
        // The whole point of the file. If these ever disagree, a link somebody
        // was sent starts a different game from the one that was tested.
        let command_line = Options::from_args(
            ["--p1", "champion", "--p2", "reaver", "--dev", "--hunt"].map(String::from),
        );
        let url = Options::from_query("?p1=champion&p2=reaver&dev&hunt");

        for name in ["--p1", "--p2", "p1", "p2"] {
            assert_eq!(command_line.value(name), url.value(name), "value {name}");
        }
        for name in ["--dev", "--hunt", "dev", "hunt", "oven", "nothing_at_all"] {
            assert_eq!(command_line.flag(name), url.flag(name), "flag {name}");
        }
    }

    #[test]
    fn a_flag_with_a_value_after_it_still_reads_as_on() {
        // `--dev --p1 champion` must not swallow `--p1` as dev's value, and
        // `?dev=1` must not read as off.
        let args = Options::from_args(["--dev", "--p1", "champion"].map(String::from));
        assert!(args.flag("dev"));
        assert_eq!(args.value("dev"), None);
        assert_eq!(args.value("p1"), Some("champion"));
        assert!(Options::from_query("dev=1&p1=champion").flag("dev"));
    }

    #[test]
    fn a_switch_can_be_switched_off_in_a_url() {
        for off in ["dev=0", "dev=false", "dev=no", "dev=OFF"] {
            assert!(!Options::from_query(off).flag("dev"), "{off}");
        }
        for on in ["dev", "dev=1", "dev=yes", "dev=please"] {
            assert!(Options::from_query(on).flag("dev"), "{on}");
        }
    }

    #[test]
    fn case_and_the_two_word_separators_are_the_same_name() {
        let url = Options::from_query("shot_frame=200");
        assert_eq!(url.value("SHOT_FRAME"), Some("200"));
        assert_eq!(url.value("shot-frame"), Some("200"));
        let args = Options::from_args(["--shot-frame", "200"].map(String::from));
        assert_eq!(args.value("SHOT_FRAME"), Some("200"));
    }

    #[test]
    fn a_value_survives_being_url_encoded() {
        let url = Options::from_query("?oven_search=jump%20height&note=a%2Bb+c");
        assert_eq!(url.value("oven_search"), Some("jump height"));
        assert_eq!(url.value("note"), Some("a+b c"));
    }

    #[test]
    fn nonsense_in_a_url_does_not_lose_the_rest_of_it() {
        // A URL arrives however somebody retyped it. Whatever is legible
        // should still be read.
        let url = Options::from_query("?&&p1=champion&%zz=1&trailing%");
        assert_eq!(url.value("p1"), Some("champion"));
        assert!(url.flag("trailing%"));
    }

    #[test]
    fn a_negative_number_is_a_value_and_not_a_flag() {
        // `SHOT_PITCH` is an angle and angles go below the horizon.
        let args = Options::from_args(["--shot-pitch", "-0.3", "-h"].map(String::from));
        assert_eq!(args.value("SHOT_PITCH"), Some("-0.3"));
        assert!(args.flag("-h"));
    }

    /// The trophy record survives the desktop's store: written to a file and
    /// read back, the same text. (The browser's half is local storage, which
    /// a host test cannot reach; it holds the same text under its own key,
    /// and `./scripts/web-smoke.sh` is what loads it.)
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_trophy_record_round_trips_through_the_desktop_store() {
        use crate::trophies::Trophies;
        use sim::species::SpeciesId;
        let dir = std::env::temp_dir().join(format!("arena-trophies-{}", std::process::id()));
        let file = dir.join("nested/trophies.conf");
        assert_eq!(
            host::read_from(&file),
            None,
            "a store that was never written"
        );
        let mut record = Trophies::default();
        record.record(SpeciesId::RIDGEBACK, 0);
        record.record(SpeciesId::RIDGEBACK, 1);
        record.record(SpeciesId::SIEGESHELL, 0);
        host::write_to(&file, &record.to_text(), "trophies");
        let back = Trophies::from_text(&host::read_from(&file).expect("written"));
        assert_eq!(back, record);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_pasted_link_is_the_run_it_was_sent_as() {
        // `--join` on a desktop is opening the link: its room, its classes,
        // and the secret after the `#`. A flag typed beside it wins.
        let mut args = Options::from_args(
            [
                "--join",
                "https://x.github.io/video-game/?room=k3x9qw&p1=reaver&p2=champion#key=abc123",
                "--p2",
                "bulwark",
            ]
            .map(String::from),
        );
        args.absorb_link(args.value("join").unwrap().to_string().as_str());
        assert_eq!(args.value("room"), Some("k3x9qw"));
        assert_eq!(args.value("key"), Some("abc123"));
        assert_eq!(args.value("p1"), Some("reaver"));
        assert_eq!(args.value("p2"), Some("bulwark"));
        // The page reads its own address the same way.
        let page = Options::from_query("room=k3x9qw&p1=reaver&key=abc123");
        for name in ["room", "key", "p1"] {
            assert_eq!(args.value(name), page.value(name), "{name}");
        }
    }

    #[test]
    fn an_absent_name_is_absent_in_both() {
        assert_eq!(Options::default().value("p1"), None);
        assert!(!Options::default().flag("dev"));
        assert_eq!(Options::from_query("").value("p1"), None);
        assert_eq!(Options::from_args(Vec::<String>::new()).value("p1"), None);
    }
}
