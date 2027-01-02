//! Local Story characters. A save holds an identity and, after graduation,
//! the replay start of a fresh attempt at the hunt. The guest has no slot.
use sim::replay::{Scene, Start};

pub const COLORS: [&str; 3] = ["Gold", "Jade", "Rose"];
pub const SIGNS: [&str; 3] = ["Sun", "Peak", "Star"];
pub const NAME: usize = 16;

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Hunter {
    pub name: String,
    pub color: usize,
    pub sign: usize,
    pub camp: Option<Start>,
}
#[derive(Default)]
pub struct Roster {
    pub hunters: Vec<Hunter>,
    pub draft: Hunter,
    pub active: Option<usize>,
    pub warning: Option<&'static str>,
    previous: Option<String>,
}

impl Roster {
    pub fn load(text: Option<String>) -> Self {
        if let Some(text) = text
            && let Some(hunters) = parse(&text)
        {
            return Self {
                hunters,
                previous: Some(text),
                ..Self::default()
            };
        }
        Self {
            warning: Some("Cannot read local characters. Story is still available."),
            ..Self::default()
        }
    }

    pub fn keep(&mut self) -> Result<usize, &'static str> {
        let mut hunter = self.draft.clone();
        hunter.name = hunter.name.trim().to_owned();
        if !valid(&hunter.name) {
            return Err("Use letters, digits, spaces or dashes in your name.");
        }
        if duplicate(&self.hunters, &hunter.name) {
            return Err("That name is already taken here.");
        }
        let i = self.hunters.len();
        self.hunters.push(hunter);
        if let Err(e) = self.save() {
            self.hunters.pop();
            return Err(e);
        }
        self.draft = Hunter::default();
        Ok(i)
    }

    pub fn save(&mut self) -> Result<(), &'static str> {
        let before = self.previous.as_ref().ok_or("Local storage unavailable.")?;
        if crate::platform::load_characters().as_ref() != Some(before) {
            return Err("Local characters changed elsewhere. Reload before saving.");
        }
        let text = encode(&self.hunters);
        if !crate::platform::save_characters(&text) {
            return Err("Could not save on this device.");
        }
        self.previous = Some(text);
        Ok(())
    }
}

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= NAME
        && name.chars().any(char::is_alphanumeric)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == ' ' || c == '-')
}

fn duplicate(hunters: &[Hunter], name: &str) -> bool {
    hunters
        .iter()
        .any(|h| h.name.to_lowercase() == name.to_lowercase())
}

fn encode(hunters: &[Hunter]) -> String {
    let mut s = String::from("hunters-1\n");
    for h in hunters {
        let camp = h.camp.map(|c| c.to_line()).unwrap_or_default();
        s.push_str(&format!("{}|{}|{}|{}\n", h.name, h.color, h.sign, camp));
    }
    s
}

fn parse(s: &str) -> Option<Vec<Hunter>> {
    let mut out = Vec::new();
    if s.is_empty() {
        return Some(out);
    }
    let mut lines = s.lines();
    if lines.next()? != "hunters-1" {
        return None;
    }
    for line in lines {
        let mut fields = line.split('|');
        let name = fields.next()?;
        let color = fields.next()?.parse::<usize>().ok()?;
        let sign = fields.next()?.parse::<usize>().ok()?;
        let save = fields.next()?;
        if fields.next().is_some()
            || !valid(name)
            || duplicate(&out, name)
            || color >= COLORS.len()
            || sign >= SIGNS.len()
        {
            return None;
        }
        let camp = if save.is_empty() {
            None
        } else {
            let start = Start::parse(save).ok()?;
            if !matches!(start.scene, Some(Scene::Harrow(_)))
                || !(start.classes[0] == sim::Class::Recruit
                    || sim::class::MOVERS.contains(&start.classes[0]))
                || start.seats != 1
                || start.dev
                || start.to_line() != save
            {
                return None;
            }
            Some(start)
        };
        out.push(Hunter {
            name: name.into(),
            color,
            sign,
            camp,
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_recruit_graduating_keeps_the_other_at_the_wreck() {
        use sim::{Class, World, replay::Camp, salvage::Carry, targetcourses::COURSES};
        let class = Class::DualMage;
        // A bare Yard always starts the Champion's first course.
        let lesson = COURSES.iter().position(|c| c.class == class).unwrap();
        let mut world = World::yard([class; 2], lesson).seated(1);
        world.begin_harrow_hunt();
        world.players[0].kit = Carry::GRADUATED;
        world.wake_morph(0);
        let saved = Camp::arrival(&world, &[]).expect("camp");
        let hunters = vec![
            Hunter {
                name: "River".into(),
                color: 1,
                sign: 2,
                camp: Some(saved),
            },
            Hunter {
                name: "Sol".into(),
                ..Hunter::default()
            },
        ];
        let roster = Roster::load(Some(encode(&hunters)));
        assert_eq!(roster.hunters, hunters);
        assert!(roster.active.is_none());
        assert!(roster.warning.is_none());
        assert_eq!(
            roster.hunters[0].camp.unwrap().world().players[0].class,
            class
        );
        assert!(roster.hunters[1].camp.is_none());
    }

    #[test]
    fn a_recruit_at_harrowgate_is_kept_with_the_spear_it_holds() {
        use sim::{Class, replay::Camp, salvage::Weapon};
        let mut saved = sim::harrow::start::recruit_camp_start();
        let hunters = vec![Hunter {
            name: "Ash".into(),
            camp: Some(saved),
            ..Hunter::default()
        }];
        let roster = Roster::load(Some(encode(&hunters)));
        assert!(roster.warning.is_none());
        assert_eq!(roster.hunters, hunters);
        let w = roster.hunters[0].camp.unwrap().world();
        assert_eq!(w.players[0].class, Class::Recruit);
        assert_eq!(w.players[0].kit.weapon(), Some(Weapon::Spear));
        // The front's own call: the same save is not rewritten.
        assert_eq!(Camp::record(&mut saved, &w, &[]), Some(false));
    }

    #[test]
    fn separate_slots_and_a_bad_record_cannot_replace_another() {
        let a = Hunter {
            name: "Mara".into(),
            color: 2,
            ..Hunter::default()
        };
        let b = Hunter {
            name: "Hal-9".into(),
            sign: 1,
            ..Hunter::default()
        };
        let hunters = vec![a, b];
        let text = encode(&hunters);
        assert_eq!(parse(&text), Some(hunters));
        for bad in [
            "Mara|1|1|",
            "mara|2|1|",
            "A|9|2|",
            "B|0|0|p1=champion",
            "C|0|0|bad",
            "|0|1|",
        ] {
            assert_eq!(parse(&format!("{text}{bad}\n")), None);
        }
    }
}
