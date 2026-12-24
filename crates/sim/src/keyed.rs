//! **Baked values found by name, at compile time.**
//!
//! `tuned.rs` holds a line per knob, `("Key", raw)`, in a slice with no length
//! written down. [`table`] turns that into the array the Oven indexes by a
//! knob's position, while the crate compiles: nothing is looked up, built or
//! allocated when the game runs. A knob with no line, a line with no knob and
//! two lines with one key each stop the build and say which.
//!
//! So a line's *place* in the file means nothing, and neither does a knob's
//! place in its list: a wrong order cannot hand a knob another's value. The
//! bake writes the lines in the order of a hash of their keys ([`order`]),
//! which scatters new knobs, so that two branches adding one each rarely
//! write into the same spot.

/// The longest key.
const KEY_MAX: usize = 64;

/// A knob's key: its parts joined by `.`.
#[derive(Clone, Copy)]
pub struct Key {
    bytes: [u8; KEY_MAX],
    len: usize,
}

impl Key {
    pub const EMPTY: Key = Key {
        bytes: [0; KEY_MAX],
        len: 0,
    };

    pub const fn of(parts: &[&str]) -> Key {
        let mut key = Key::EMPTY;
        let mut p = 0;
        while p < parts.len() {
            if p > 0 {
                key = key.push(b".");
            }
            key = key.push(parts[p].as_bytes());
            p += 1;
        }
        key
    }

    const fn push(mut self, more: &[u8]) -> Key {
        assert!(self.len + more.len() <= KEY_MAX, "a knob's key is too long");
        let mut i = 0;
        while i < more.len() {
            self.bytes[self.len] = more[i];
            self.len += 1;
            i += 1;
        }
        self
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }

    const fn is(&self, text: &[u8]) -> bool {
        if self.len != text.len() {
            return false;
        }
        let mut i = 0;
        while i < self.len {
            if self.bytes[i] != text[i] {
                return false;
            }
            i += 1;
        }
        true
    }
}

/// FNV-1a.
const fn fnv(text: &[u8], len: usize) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    let mut i = 0;
    while i < len {
        h = (h ^ text[i] as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    h
}

/// Where a key's line goes in the file: sorted by this. A move's lines (or a
/// class's) share what comes before the last `.` and so stay together.
pub fn order(key: &str) -> (u32, &str, u32, &str) {
    let (group, leaf) = key.rsplit_once('.').unwrap_or((key, ""));
    let hash = |s: &str| fnv(s.as_bytes(), s.len());
    (hash(group), group, hash(leaf), leaf)
}

/// The open-addressed index of the keys: a power of two, at least twice as
/// many as the largest table.
const SLOTS: usize = 16384;

/// The slot holding `text`, or the empty one where it would go.
const fn find<const N: usize>(keys: &[Key; N], slots: &[u16; SLOTS], text: &[u8]) -> usize {
    let mut at = fnv(text, text.len()) as usize % SLOTS;
    while slots[at] != 0 && !keys[slots[at] as usize - 1].is(text) {
        at = (at + 1) % SLOTS;
    }
    at
}

/// Stop the build, saying `<before><key><after>`.
const fn refuse(table: &str, before: &str, key: &[u8], after: &str) -> ! {
    let parts: [&[u8]; 5] = [
        table.as_bytes(),
        b": ",
        before.as_bytes(),
        key,
        after.as_bytes(),
    ];
    let mut text = [0u8; 320];
    let mut len = 0;
    let mut p = 0;
    while p < parts.len() {
        let mut i = 0;
        while i < parts[p].len() && len < text.len() {
            text[len] = parts[p][i];
            len += 1;
            i += 1;
        }
        p += 1;
    }
    match std::str::from_utf8(text.split_at(len).0) {
        Ok(message) => panic!("{}", message),
        Err(_) => panic!("tuned.rs does not match the knobs"),
    }
}

/// The values of `lines` in the order of `keys`.
pub const fn table<const N: usize>(name: &str, keys: &[Key; N], lines: &[(&str, i32)]) -> [i32; N] {
    assert!(N * 2 <= SLOTS, "keyed::SLOTS is too small for this table");
    let mut slots = [0u16; SLOTS];
    let mut i = 0;
    while i < N {
        let key = keys[i].bytes.split_at(keys[i].len).0;
        let at = find(keys, &slots, key);
        if slots[at] != 0 {
            refuse(name, "two knobs have the key \"", key, "\"");
        }
        slots[at] = i as u16 + 1;
        i += 1;
    }
    let mut values = [0; N];
    let mut seen = [false; N];
    let mut l = 0;
    while l < lines.len() {
        let (key, raw) = lines[l];
        let found = slots[find(keys, &slots, key.as_bytes())];
        if found == 0 {
            refuse(
                name,
                "tuned.rs has a line \"",
                key.as_bytes(),
                "\" and no knob has that key (removed or renamed?)",
            );
        }
        let knob = found as usize - 1;
        if seen[knob] {
            refuse(
                name,
                "tuned.rs has two lines for \"",
                key.as_bytes(),
                "\": delete one",
            );
        }
        seen[knob] = true;
        values[knob] = raw;
        l += 1;
    }
    let mut k = 0;
    while k < N {
        if !seen[k] {
            refuse(
                name,
                "tuned.rs has no line for the knob \"",
                keys[k].bytes.split_at(keys[k].len).0,
                "\": add (\"<key>\", <raw value>), anywhere in the list, then bake",
            );
        }
        k += 1;
    }
    values
}
