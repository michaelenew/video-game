//! One X action at the wagon. Maren's line and the action row share this
//! decision so an available pickup never has to wait for the orders to end.
use sim::{Class, World, wreck::Camp};

pub(crate) fn key(camp: &Camp, w: &World, morph: bool) -> Option<String> {
    if w.players[0].class != Class::Recruit || w.players[0].health <= 0 {
        return None;
    }
    if morph && w.can_befriend(0) {
        return Some("[X] Hold out your hand".into());
    }
    let (piece, _) = camp.take_check(w).ok()?;
    Some(format!("[X] Take {}", piece.name()))
}

pub(crate) fn during_orders(camp: &Camp, w: &World, morph: bool) -> Option<String> {
    sim::underfall::orders::due(w, 0)?;
    key(camp, w, morph)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        Input,
        arena::ArenaId,
        salvage::{Piece, Weapon},
        underfall::orders,
    };

    #[test]
    fn the_wagon_key_works_before_maren_finishes() {
        let mut w = World::arrive(
            [Class::Champion; 2],
            sim::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        let mut camp = Camp::wake(&w);
        w.advance([Input::default().travelling(camp.word())]);
        camp.hear(&w);
        let start = w.players[0].pos;
        assert_eq!(during_orders(&camp, &w, true), None);
        w.players[0].pos = w.waiting_morph(0).unwrap();
        assert_eq!(
            during_orders(&camp, &w, true).as_deref(),
            Some("[X] Hold out your hand")
        );
        let maul = Piece::Weapon(Weapon::Maul);
        w.players[0].pos = sim::wreck::ground(&w)
            .into_iter()
            .find(|(p, _)| *p == maul)
            .unwrap()
            .1;
        assert_eq!(camp.saying(&w).unwrap().who, orders::SPEAKER);
        assert_eq!(
            during_orders(&camp, &w, true),
            Some(format!("[X] Take {}", maul.name()))
        );
        let frame = w.frame;
        w.frame = orders::QUIET;
        assert_eq!(during_orders(&camp, &w, true), None);
        assert!(key(&camp, &w, true).is_some());
        w.frame = frame;
        assert_eq!(camp.take_nearest(&w).unwrap().0, maul);
        w.advance([Input::default().travelling(camp.word())]);
        assert_eq!(w.players[0].kit.weapon(), Some(Weapon::Maul));
        assert_ne!(
            during_orders(&camp, &w, true),
            Some(format!("[X] Take {}", maul.name()))
        );
        w.players[0].pos = start;
        assert_eq!(during_orders(&camp, &w, true), None);
        assert!(camp.saying(&w).is_some());
    }
}
