//! **The column of light over a thing lying about** (the recruit's kit and
//! the morph's parts): there to find it from across the basin, and gone by
//! the time you are near enough to see the thing itself. From near by five of
//! them read as poles.

/// **One colour for everything that can be taken**: a warm gold. There were
/// three, for a weapon, armour and a salve, and nobody who played learned
/// them; and one was blue, which in the Underfall says *this way out* (the
/// crystals of the climb were taken for loot, 2026-12-24). What a thing is, is
/// said when it is in reach.
pub const TAKE: [f32; 3] = [1.0, 0.72, 0.28];

/// Nothing of a column is drawn this near, in metres along the ground.
pub const GONE: f32 = 25.0;
/// And all of it from here.
pub const FULL: f32 = 40.0;
/// Past here it thins toward a glint,
pub const FAR: f32 = 80.0;
/// which it is from here on.
pub const GLINT: f32 = 160.0;
/// The alpha of a whole column.
pub const ALPHA: f32 = 0.3;
/// How many strengths a column is drawn in: one material each, made once.
pub const STEPS: usize = 8;

/// How a column `away` metres off is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    /// Which of the [`STEPS`] strengths, the last the whole one.
    pub step: usize,
    /// Its width, as a share of the whole.
    pub width: f32,
}

/// The alpha of strength `step`.
pub fn alpha(step: usize) -> f32 {
    ALPHA * (step + 1) as f32 / STEPS as f32
}

/// The wreck lies one ledge below the Recruit. Keep just one weapon lit
/// across that drop. Fade it to the usual pickup cue on the landing.
pub fn first_weapon(away: f32) -> Option<Column> {
    faded(away, 3.0, 10.0)
}

/// The column at `away` metres, or none at all.
pub fn column(away: f32) -> Option<Column> {
    faded(away, GONE, FULL)
}

fn faded(away: f32, gone: f32, full: f32) -> Option<Column> {
    let near = ((away - gone) / (full - gone)).clamp(0.0, 1.0);
    let far = ((away - FAR) / (GLINT - FAR)).clamp(0.0, 1.0);
    if near <= 0.0 {
        return None;
    }
    let strength = near * (1.0 - 0.5 * far);
    Some(Column {
        step: ((strength * STEPS as f32).ceil() as usize).clamp(1, STEPS) - 1,
        width: (0.35 + 0.65 * near) * (1.0 - 0.55 * far),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_weapon_shines_from_the_ledge_and_fades_on_approach() {
        let wake = 10.0_f32.hypot(6.2);
        assert_eq!(column(wake), None);
        assert_eq!(first_weapon(wake), column(FULL));
        assert!(first_weapon(6.0).unwrap().step < STEPS - 1);
        assert_eq!(first_weapon(3.0), None);
        assert_eq!(first_weapon(GLINT), column(GLINT));
    }

    #[test]
    fn a_column_is_gone_near_whole_at_a_distance_and_thin_far_off() {
        assert_eq!(column(0.0), None);
        assert_eq!(column(GONE), None);
        let mut last = 0.0;
        for k in 1..=15 {
            let c = column(GONE + k as f32).unwrap();
            assert!(c.width > last);
            last = c.width;
        }
        let whole = column(FULL).unwrap();
        assert_eq!((whole.step, whole.width), (STEPS - 1, 1.0));
        let far = column(GLINT).unwrap();
        assert!(far.width < 0.5 && far.step < STEPS - 1);
        assert_eq!(column(1000.0), Some(far));
        assert!(alpha(STEPS - 1) <= 1.0);
    }
}
