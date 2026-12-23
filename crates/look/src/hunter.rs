//! **The dying hunter's colours** (the figure on the Underfall's wake ledge):
//! the Reaver's long coat dyed to old buff leather, a dark stain on the
//! side, and the small lantern beside them. All albedos and lights, every
//! channel no more than one.

/// Old buff leather where the cloth is brightest (sRGB).
pub const BUFF_LIGHT: [f32; 3] = [0.78, 0.62, 0.40];
/// The same leather in its creases and shaded pieces.
pub const BUFF_DARK: [f32; 3] = [0.24, 0.17, 0.10];
/// The sash at the belt: a dull oxblood, not a seat's colour.
pub const SASH_LIGHT: [f32; 3] = [0.34, 0.20, 0.15];
pub const SASH_DARK: [f32; 3] = [0.14, 0.08, 0.06];
/// The stain on the flank.
pub const STAIN: [f32; 3] = [0.20, 0.035, 0.025];
/// How bright, linear luminance, a texel of the Reaver's cloth is where it
/// is dyed to [`BUFF_LIGHT`]. Her cloth is a dark violet and brown, so this
/// is low.
pub const DYE_FULL: f32 = 0.070;

/// The lantern's flame and what it lights (sRGB).
pub const FLAME: [f32; 3] = [1.0, 0.72, 0.34];
pub const LANTERN_LIGHT: [f32; 3] = [1.0, 0.66, 0.34];
/// Its iron.
pub const LANTERN_IRON: [f32; 3] = [0.13, 0.11, 0.10];
/// The warm pool it lays on the ground, at the middle (sRGB, alpha): the
/// ground's own paint does not take a point light, so the pool is drawn.
pub const POOL: [f32; 4] = [1.0, 0.62, 0.28, 0.30];
