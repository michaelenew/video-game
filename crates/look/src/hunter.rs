//! **The dying hunter's colours** (the figure on the Underfall's wake ledge):
//! the Reaver's long coat dyed to old buff leather, a dark stain on the
//! side, and the small lantern beside them. All albedos and lights, every
//! channel no more than one.

/// Old buff leather where the coat is brightest (sRGB).
pub const BUFF_LIGHT: [f32; 3] = [0.76, 0.60, 0.38];
/// The same in its creases.
pub const BUFF_DARK: [f32; 3] = [0.20, 0.14, 0.08];
/// Where her kit is brown leather (jerkin, belt, straps): saddle brown, so
/// the figure is not one colour.
pub const LEATHER: [f32; 3] = [0.34, 0.18, 0.09];
/// The sash at the belt: a dull oxblood, not a seat's colour.
pub const SASH_LIGHT: [f32; 3] = [0.34, 0.20, 0.15];
pub const SASH_DARK: [f32; 3] = [0.14, 0.08, 0.06];
/// The stain on the flank.
pub const STAIN: [f32; 3] = [0.17, 0.02, 0.015];
/// How bright, linear luminance, a texel of the Reaver's cloth is where it
/// is dyed to [`BUFF_LIGHT`]. Her cloth is a dark violet and brown, so this
/// is low.
pub const DYE_FULL: f32 = 0.085;
/// What the dyed colour is multiplied by, linear, on the legs and boots, on
/// the hood, and on the mask, which greys it into a beard.
pub const LEGS: [f32; 3] = [0.30, 0.28, 0.30];
pub const HOOD: [f32; 3] = [0.42, 0.45, 0.48];
pub const BEARD: [f32; 3] = [0.95, 1.35, 2.30];

/// The lantern's flame and what it lights (sRGB).
pub const FLAME: [f32; 3] = [1.0, 0.72, 0.34];
pub const LANTERN_LIGHT: [f32; 3] = [1.0, 0.66, 0.34];
/// Its iron.
pub const LANTERN_IRON: [f32; 3] = [0.13, 0.11, 0.10];
/// The warm pool it lays on the ground, at the middle (sRGB, alpha): the
/// ground's own paint does not take a point light, so the pool is drawn.
pub const POOL: [f32; 4] = [1.0, 0.62, 0.28, 0.30];
