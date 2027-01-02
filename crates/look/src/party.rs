//! **The relief party's camp** at the top of the climb (`sim::underfall::
//! camp`): what the people hold and the captain's coat. sRGB albedos and
//! glows, each channel at or under one.

/// The captain's coat, where brightest and in its creases: a vermilion greatcoat with a cream sash (2027-01-02: the fawn one was lost among dark tents at 8 m),
/// so nobody takes him for one of the five.
pub const COAT_LIGHT: [f32; 3] = [1.0, 0.36, 0.12];
pub const COAT_DARK: [f32; 3] = [0.96, 0.24, 0.08];
/// His sash, and its creases.
pub const SASH_LIGHT: [f32; 3] = [0.96, 0.90, 0.70];
pub const SASH_DARK: [f32; 3] = [0.60, 0.52, 0.34];
/// How bright, linear luminance, a texel of the cloth is where it is dyed to
/// the light colour.
pub const DYE_FULL: f32 = 0.085;

/// Steel, brass and grip of the sword, and the stone that sharpens it.
pub const STEEL: [f32; 3] = [0.80, 0.83, 0.88];
pub const BRASS: [f32; 3] = [0.86, 0.66, 0.22];
pub const GRIP: [f32; 3] = [0.22, 0.12, 0.06];
pub const WHETSTONE: [f32; 3] = [0.45, 0.43, 0.40];
/// Leather and canvas: the pack, the book's boards, the captain's roll.
pub const LEATHER: [f32; 3] = [0.40, 0.24, 0.11];
pub const PAGE: [f32; 3] = [0.88, 0.83, 0.68];
pub const BANDAGE: [f32; 3] = [0.82, 0.78, 0.68];
/// The Elementalist's three: a stone, a flame, a ring of air.
pub const STONE: [f32; 3] = [0.56, 0.48, 0.38];
pub const FLAME: [f32; 3] = [1.0, 0.55, 0.10];
pub const AIR: [f32; 3] = [0.75, 0.95, 1.0];
/// A bead of the Blood mage's own.
pub const BLOOD: [f32; 3] = [0.80, 0.02, 0.06];
/// The Dual mage's two.
pub const LIGHT: [f32; 3] = [1.0, 0.92, 0.55];
pub const DARK: [f32; 3] = [0.30, 0.06, 0.52];
/// The fire's logs and its flames, outer and inner.
pub const LOG: [f32; 3] = [0.20, 0.12, 0.07];
pub const FIRE_OUTER: [f32; 3] = [1.0, 0.42, 0.05];
pub const FIRE_INNER: [f32; 3] = [1.0, 0.82, 0.30];
