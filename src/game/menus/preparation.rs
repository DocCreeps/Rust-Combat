//! Menu de préparation avant de repartir au combat.

use std::rc::Rc;

use combat::{Character, ClassProfile, GameRng};

use super::super::locations::{church, guild, inn, shop, tavern};
use super::ui::{read_index, render_page};

#[derive(Debug, Clone, Copy)]
enum PreparationAction {
    Guild,
    Shop,
    Rest,
    Church,
    Tavern,
    Start,
    Quit,
}

// Affiche les activités disponibles avant le prochain combat.
pub(in crate::game) fn preparation_menu(
    hero: &mut Character,
    companions: &mut Vec<Character>,
    profiles: &[Rc<ClassProfile>],
    rng: &mut GameRng,
) -> bool {
    loop {
        let rest_price = inn::price(hero.level());
        let mut actions = Vec::new();
        actions.push(PreparationAction::Guild);
        actions.push(PreparationAction::Shop);
        actions.push(PreparationAction::Rest);
        actions.push(PreparationAction::Church);
        if companions.len() < 3 {
            actions.push(PreparationAction::Tavern);
        }
        actions.push(PreparationAction::Start);
        actions.push(PreparationAction::Quit);

        let mut content = vec!["Équipement, repos et recrutement avant le départ.".to_owned()];
        content.push("Compétences actives :".to_owned());
        content.extend(
            hero.available_skills()
                .iter()
                .map(|(_, skill)| format!("- {} · {} MP", skill.name(), skill.mana_cost())),
        );
        content.push(String::new());
        for (index, action) in actions.iter().enumerate() {
            let label = match action {
                PreparationAction::Guild => "Guilde — équipement et compétences",
                PreparationAction::Shop => "Boutique",
                PreparationAction::Rest => {
                    // This label is printed immediately below with the current price.
                    "Auberge — repos partiel"
                }
                PreparationAction::Church => "Église — guérison complète et résurrection",
                PreparationAction::Tavern => "Taverne — recruter un compagnon (3 maximum)",
                PreparationAction::Start => "Commencer le combat",
                PreparationAction::Quit => "Quitter",
            };
            if matches!(action, PreparationAction::Rest) {
                content.push(format!("{}. {label} pour {rest_price} or", index + 1));
            } else {
                content.push(format!("{}. {label}", index + 1));
            }
        }
        render_page("CAMP", "INTERACTIONS", Some(hero), companions, &content);

        let Some(choice) = read_index("Choix : ", actions.len()) else {
            return false;
        };
        match actions[choice] {
            PreparationAction::Guild => guild::visit(hero, companions),
            PreparationAction::Shop => shop::visit(hero, companions),
            PreparationAction::Rest => inn::visit(hero, companions, rng),
            PreparationAction::Church => church::visit(hero, companions),
            PreparationAction::Tavern => tavern::visit(hero, companions, profiles),
            PreparationAction::Start => return true,
            PreparationAction::Quit => return false,
        }
    }
}
