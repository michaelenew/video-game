//! **The reading face**: Alegreya, for words a person reads -- what is said,
//! the kit's line, the rock's offer, the place's name, the round's banner.
//! One place holds the faces, the sizes and the colours, so that the next
//! screen (the front door's menu) asks here. Numbers that change every frame
//! and the developer's readouts keep bevy's monospace.
//!
//! The two files are compiled into the game, as `paper.jpg` is, so they are
//! there on the first frame on the desk and in the page alike: nothing is
//! asked of a disk or a server. Cut to Latin, under the SIL Open Font License
//! (`assets/fonts/OFL.txt`, `THIRD_PARTY.md`).

use bevy::asset::{load_internal_binary_asset, weak_handle};
use bevy::prelude::*;

/// Alegreya Medium: the words.
pub const WORDS: Handle<Font> = weak_handle!("7b1c2a5e-3d5f-4f0b-9a43-1f7f0c9d6a11");
/// Alegreya SC Medium, true small capitals: a speaker's name.
pub const NAMES: Handle<Font> = weak_handle!("c4a9e0d2-8b16-4c7a-b2e5-5a0d3e91f7c2");

/// The same two files, for egui, which keeps its own fonts (`front.rs`).
pub const WORDS_TTF: &[u8] = include_bytes!("../assets/fonts/Alegreya-Medium.ttf");
pub const NAMES_TTF: &[u8] = include_bytes!("../assets/fonts/AlegreyaSC-Medium.ttf");

/// The words' colour.
pub const CREAM: Color = Color::srgb(0.953, 0.918, 0.847);
/// A speaker's name.
pub const GOLD: Color = Color::srgb(0.851, 0.718, 0.467);

/// The kit's line and the rock's offer (px).
pub const SMALL: f32 = 18.0;
/// The place's name at the top.
pub const PLACE: f32 = 19.0;
/// The round's banner.
pub const BANNER: f32 = 48.0;

/// The reading face at `size`.
pub fn reading(size: f32) -> TextFont {
    TextFont {
        font: WORDS,
        font_size: size,
        ..default()
    }
}

/// A shadow under words that stand on the bare world: the face's strokes are
/// finer than the monospace they replace, and the Underfall has pale water.
pub const SHADOW: TextShadow = TextShadow {
    offset: Vec2::new(1.0, 1.0),
    color: Color::srgba(0.0, 0.0, 0.0, 0.75),
};

/// What a spoken line is set at, on a screen `w` by `h`: 31 px at 760 tall,
/// following the height, no smaller than a phone held sideways can read, and
/// no wider than a tall phone can take in a few lines.
pub fn spoken(w: f32, h: f32) -> f32 {
    (31.0 * h / 760.0).min(w * 0.056).max(15.0).round()
}

/// **The words as they are set**: a typist's `'`, `...` and `--` become the
/// printer's marks. Done where they are drawn; the words themselves stay
/// plain.
pub fn set(words: &str) -> String {
    words
        .replace("...", "\u{2026}")
        .replace("--", "\u{2013}")
        .replace('\'', "\u{2019}")
}

/// **No word alone on a last line**: the last two are tied with a space that
/// does not break.
pub fn tie(words: &str) -> String {
    match words.rsplit_once(' ') {
        Some((head, last)) if head.contains(' ') => format!("{head}\u{a0}{last}"),
        _ => words.to_string(),
    }
}

/// Puts the two faces into the app, before anything is drawn.
pub struct TypefacePlugin;

impl Plugin for TypefacePlugin {
    fn build(&self, app: &mut App) {
        load_internal_binary_asset!(app, WORDS, "../assets/fonts/Alegreya-Medium.ttf", font);
        load_internal_binary_asset!(app, NAMES, "../assets/fonts/AlegreyaSC-Medium.ttf", font);
    }
}

fn font(bytes: &[u8], _path: String) -> Font {
    Font::try_from_bytes(bytes.to_vec()).expect("a font compiled into the game is a font")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typists_marks_become_a_printers() {
        assert_eq!(
            set("Recruit... you're alive."),
            "Recruit\u{2026} you\u{2019}re alive."
        );
        assert_eq!(set("walk away -- or not"), "walk away \u{2013} or not");
        for l in &sim::underfall::orders::LINES {
            let s = set(l.says);
            assert!(
                !s.contains('\'') && !s.contains("...") && !s.contains('"'),
                "{s}"
            );
        }
    }

    /// A character the cut left out would be drawn as a box or in another
    /// face, so every one the hunter can say is looked for in both.
    #[test]
    fn both_faces_have_every_character_the_hunter_says() {
        use sim::underfall::orders::{LINES, SPEAKER};
        let all: String = LINES
            .iter()
            .map(|l| set(l.says))
            .chain([set(SPEAKER), crate::voice::titled(SPEAKER)])
            .collect();
        for ttf in [WORDS_TTF, NAMES_TTF] {
            let face = ttf_parser::Face::parse(ttf, 0).expect("a TrueType file");
            for c in all.chars() {
                assert!(face.glyph_index(c).is_some(), "no glyph for {c:?}");
            }
        }
    }

    #[test]
    fn the_last_two_words_are_tied() {
        assert_eq!(tie("the only way out."), "the only way\u{a0}out.");
        assert_eq!(tie("Good. Go."), "Good. Go.");
        let face = ttf_parser::Face::parse(WORDS_TTF, 0).expect("a TrueType file");
        assert!(face.glyph_index('\u{a0}').is_some());
    }

    /// Lining figures of one width, so that a changing number moves nothing
    /// (the cut was made with the face's `.tf` digits for its digits).
    #[test]
    fn every_figure_is_the_same_width() {
        let face = ttf_parser::Face::parse(WORDS_TTF, 0).expect("a TrueType file");
        let wide: Vec<_> = ('0'..='9')
            .map(|c| face.glyph_hor_advance(face.glyph_index(c).expect("a figure")))
            .collect();
        assert!(wide.iter().all(|w| *w == wide[0]), "{wide:?}");
    }

    #[test]
    fn a_spoken_line_follows_the_screen_and_stays_readable() {
        assert_eq!(spoken(1280.0, 760.0), 31.0);
        assert_eq!(spoken(480.0, 285.0), 15.0);
        assert!((18.0..26.0).contains(&spoken(390.0, 760.0)));
        assert!(spoken(1920.0, 1080.0) > 40.0);
    }
}
