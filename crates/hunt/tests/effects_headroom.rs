//! **How full does `World::effects` get?** (128 slots, `POOLED_FOR` 4 x 32;
//! one shared table, and a full table evicts the *owner's own* oldest, see
//! `state::spawn_effect_at`.) A measurement, not a rule: it changes nothing in
//! the simulation and only reads the world after each frame.
//!
//! Run: `cargo test --release -p hunt --test effects_headroom -- --ignored --nocapture`
//! (about a minute). Ignored because it is a measurement; the one assert is
//! that no scenario ever fills the table, which is what would make a cast
//! silently do nothing.

use hunt::duel::spar_traced;
use hunt::{Level, plans};
use sim::class::ALL_CLASSES;
use sim::effects::MAX_EFFECTS;
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, World};

#[derive(Default, Clone)]
struct Peak {
    total: usize,
    per_owner: usize,
    frame: u32,
    who: String,
    kinds: String,
}

impl Peak {
    fn see(&mut self, w: &World, who: &str) {
        let live = w.effects.iter().flatten().count();
        let mut owners = [0usize; MAX_PLAYERS + 1];
        for e in w.effects.iter().flatten() {
            owners[(e.owner as usize).min(MAX_PLAYERS)] += 1;
        }
        let top = owners.iter().copied().max().unwrap_or(0);
        self.per_owner = self.per_owner.max(top);
        if live > self.total {
            self.total = live;
            self.frame = w.frame;
            self.who = who.to_string();
            let mut kinds: Vec<String> = Vec::new();
            for e in w.effects.iter().flatten() {
                kinds.push(format!("{:?}", e.kind));
            }
            kinds.sort();
            kinds.dedup();
            self.kinds = kinds.join(",");
        }
    }
    fn merge(&mut self, o: &Peak) {
        self.per_owner = self.per_owner.max(o.per_owner);
        if o.total > self.total {
            let po = self.per_owner;
            *self = o.clone();
            self.per_owner = po;
        }
    }
}

fn report(name: &str, p: &Peak) {
    println!(
        "{name:28} peak {:3}/{MAX_EFFECTS} (margin {:3}), most by one owner {:3}; at f{} {} [{}]",
        p.total,
        MAX_EFFECTS - p.total,
        p.per_owner,
        p.frame,
        p.who,
        p.kinds
    );
}

#[test]
#[ignore = "a measurement: cargo test --release -p hunt --test effects_headroom -- --ignored --nocapture"]
fn how_full_the_effects_table_gets() {
    let mut overall = Peak::default();

    // Versus: every ordered class pairing, the sparring bot at two levels.
    let mut versus = Peak::default();
    for a in ALL_CLASSES {
        for b in ALL_CLASSES {
            let mut p = Peak::default();
            for (level, seed) in [(Level::Normal, 3), (Level::Expert, 11)] {
                spar_traced([a, b], [level; 2], 3 * 3600, seed, |w, _| {
                    p.see(w, &format!("duel {a:?} v {b:?} {level:?}"));
                });
            }
            versus.merge(&p);
        }
    }
    report("versus (36 pairings x2)", &versus);
    overall.merge(&versus);

    // Hunts: every class, one hunter and four, against every species with a plan.
    let species = [
        SpeciesId::RIDGEBACK,
        SpeciesId::BRACKENMAW,
        SpeciesId::GNAWERS,
        SpeciesId::GNATS,
        SpeciesId::BROODMOTHER,
        SpeciesId::HORNBACK,
        SpeciesId::MIREBACK,
        SpeciesId::SANDMAW,
        SpeciesId::PAIR,
        SpeciesId::VEILSTALKER,
        SpeciesId::MANTIS,
        SpeciesId::GALEWING,
        SpeciesId::SIEGESHELL,
    ];
    for sp in species {
        let card = plans::card(sp).expect("a plan");
        let mut per = Peak::default();
        for class in ALL_CLASSES {
            for (partners, seed) in [(1usize, 5u32), (4, 9)] {
                let mut p = Peak::default();
                let name = format!("hunt {class:?} x{partners} v {}", card.species.get().name);
                hunt::play_card_in(
                    card,
                    None,
                    0,
                    [class; MAX_PLAYERS],
                    partners,
                    18_000,
                    seed,
                    |w| p.see(w, &name),
                );
                per.merge(&p);
            }
        }
        report(card.species.get().name, &per);
        overall.merge(&per);
    }

    // The Brackenmaw on its own ground, every class, governed hand.
    let card = plans::card(SpeciesId::BRACKENMAW).unwrap();
    let mut shore = Peak::default();
    let mut frames = 0;
    for class in ALL_CLASSES {
        for seed in 1..=4u32 {
            let mut p = Peak::default();
            let name = format!("underfall {class:?} s{seed}");
            let r = hunt::play_card_in_with(
                card,
                Some(sim::arena::ArenaId::UNDERFALL),
                0,
                [class; MAX_PLAYERS],
                1,
                36_000,
                seed.wrapping_mul(2_654_435_761) | 1,
                true,
                |w| p.see(w, &name),
            );
            frames += r.frames;
            shore.merge(&p);
        }
    }
    report("brackenmaw, Underfall", &shore);
    println!("  ({frames} frames played over the shore runs)");
    overall.merge(&shore);

    // The worst table anyone could seat: eight of one caster at once.
    let mut eight = Peak::default();
    for sp in [
        SpeciesId::BROODMOTHER,
        SpeciesId::MANTIS,
        SpeciesId::BRACKENMAW,
    ] {
        let card = plans::card(sp).unwrap();
        for class in [Class::BloodMage, Class::Elementalist, Class::DualMage] {
            let mut p = Peak::default();
            let name = format!("hunt {class:?} x8 v {}", card.species.get().name);
            hunt::play_card_in(card, None, 0, [class; MAX_PLAYERS], 8, 18_000, 21, |w| {
                p.see(w, &name)
            });
            eight.merge(&p);
        }
    }
    report("eight seats, three casters", &eight);
    overall.merge(&eight);

    println!();
    report("OVERALL", &overall);
    assert!(overall.total < MAX_EFFECTS, "the table filled");
}
