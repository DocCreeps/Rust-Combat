//! Recrutement de personnages à la taverne.

use std::rc::Rc;

use combat::{Character, ClassProfile, Item, MAX_CHARACTER_LEVEL};

use super::super::menus::ui::{read_index, render_page};
use super::super::world::encounters::profile_index;
use super::roster::{TAVERN_CANDIDATES, TavernCandidate};

// Présente les candidats et recrute le compagnon choisi si l’équipe et l’or le permettent.
pub(in crate::game) fn visit(
    hero: &mut Character,
    companions: &mut Vec<Character>,
    profiles: &[Rc<ClassProfile>],
) {
    if companions.len() >= 3 {
        render_page(
            "TAVERNE",
            "GROUPE COMPLET",
            Some(hero),
            companions,
            &["Tu as déjà recruté trois compagnons.".to_owned()],
        );
        return;
    }
    let candidates: Vec<_> = TAVERN_CANDIDATES
        .iter()
        .filter(|candidate| {
            candidate.name != hero.name()
                && companions
                    .iter()
                    .all(|companion| companion.name() != candidate.name)
        })
        .collect();
    let mut content = vec![format!("Recrutement : {}/3 compagnons", companions.len())];
    for (index, candidate) in candidates.iter().enumerate() {
        let price = recruitment_price(candidate, hero.level());
        let affordability = if hero.gold() < price {
            " — or insuffisant"
        } else {
            ""
        };
        content.push(format!(
            "{}. {} ({}) — {} — {} or{affordability}",
            index + 1,
            candidate.name,
            candidate.class.name(),
            candidate.role,
            price,
        ));
    }
    content.push(format!("{}. Retour", candidates.len() + 1));
    render_page("TAVERNE", "RECRUTEMENT", Some(hero), companions, &content);
    let Some(choice) = read_index("Recrutement : ", candidates.len() + 1) else {
        return;
    };
    if choice == candidates.len() {
        return;
    }

    let candidate = candidates[choice];
    let price = recruitment_price(candidate, hero.level());
    if let Err(error) = hero.spend_gold(price) {
        println!("Recrutement impossible : {error}.");
        return;
    }
    let mut companion = Character::new(
        candidate.name,
        Rc::clone(&profiles[profile_index(candidate.class)]),
    );
    // Les recrues arrivent un peu en retrait et conservent ensuite leur propre
    // niveau et leur propre expérience de combat.
    let recruitment_level = hero
        .level()
        .saturating_sub(2)
        .max(1)
        .min(MAX_CHARACTER_LEVEL);
    for _ in 1..recruitment_level {
        let needed = companion.experience_to_next_level();
        companion.gain_experience(needed);
    }
    companion.add_item(Item::starter_weapon());
    if let Err(error) = companion.equip_item(0) {
        hero.gain_gold(price);
        println!("Recrutement annulé : {error}.");
        return;
    }
    companion.add_item(Item::health_potion());
    println!("{} rejoint le groupe.", companion.name());
    companions.push(companion);
}

// Calcule le coût du recrutement selon le candidat et le niveau du héros.
pub(in crate::game) fn recruitment_price(candidate: &TavernCandidate, hero_level: u32) -> u32 {
    candidate
        .price
        .saturating_add(hero_level.saturating_sub(1).saturating_mul(5))
}
