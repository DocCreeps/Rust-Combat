//! Menu de préparation avant de repartir au combat.

use std::rc::Rc;

use combat::{Character, ClassProfile};

use super::super::locations::{guild, inn, shop, tavern};
use super::ui::{print_character, print_party, read_index, show_skills};

#[derive(Debug, Clone, Copy)]
enum PreparationAction {
    Guild,
    Shop,
    Rest,
    Tavern,
    Start,
    Quit,
}

pub(in crate::game) fn preparation_menu(
    hero: &mut Character,
    companions: &mut Vec<Character>,
    profiles: &[Rc<ClassProfile>],
) -> bool {
    loop {
        let rest_price = inn::price(hero.level());
        println!();
        print_character(hero);
        show_skills(&hero.available_skills());
        print_party(companions);
        let mut actions = Vec::new();
        actions.push(PreparationAction::Guild);
        actions.push(PreparationAction::Shop);
        actions.push(PreparationAction::Rest);
        if companions.len() < 3 {
            actions.push(PreparationAction::Tavern);
        }
        actions.push(PreparationAction::Start);
        actions.push(PreparationAction::Quit);

        for (index, action) in actions.iter().enumerate() {
            let label = match action {
                PreparationAction::Guild => "Guilde — équipement et compétences",
                PreparationAction::Shop => "Boutique",
                PreparationAction::Rest => {
                    // This label is printed immediately below with the current price.
                    "Auberge — repos complet"
                }
                PreparationAction::Tavern => "Taverne — recruter un compagnon (3 maximum)",
                PreparationAction::Start => "Commencer le combat",
                PreparationAction::Quit => "Quitter",
            };
            if matches!(action, PreparationAction::Rest) {
                println!("{}. {label} pour {rest_price} or", index + 1);
            } else {
                println!("{}. {label}", index + 1);
            }
        }

        let Some(choice) = read_index("Choix : ", actions.len()) else {
            return false;
        };
        match actions[choice] {
            PreparationAction::Guild => guild::visit(hero, companions),
            PreparationAction::Shop => shop::visit(hero, companions),
            PreparationAction::Rest => inn::visit(hero, companions),
            PreparationAction::Tavern => tavern::visit(hero, companions, profiles),
            PreparationAction::Start => return true,
            PreparationAction::Quit => return false,
        }
    }
}
