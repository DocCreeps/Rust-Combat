use std::rc::Rc;

use combat::{Character, ClassProfile, Item};

use super::super::locations::roster::TAVERN_CANDIDATES;
use super::super::world::encounters::profile_index;
use super::ui::{read_index, render_page};

// Demande un nom et une classe, puis construit le héros de départ.
pub(in crate::game) fn create_character(profiles: &[Rc<ClassProfile>]) -> Option<Character> {
    let candidates: Vec<_> = TAVERN_CANDIDATES
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            format!(
                "{}. {} — {} — {}",
                index + 1,
                candidate.name,
                candidate.class.name(),
                candidate.role
            )
        })
        .collect();
    render_page(
        "NOUVELLE PARTIE",
        "CHOISIR UN AVENTURIER",
        None,
        &[],
        &candidates,
    );
    let choice = read_index("Aventurier : ", TAVERN_CANDIDATES.len())?;
    let candidate = TAVERN_CANDIDATES[choice];
    let mut character = Character::new(
        candidate.name,
        Rc::clone(&profiles[profile_index(candidate.class)]),
    );

    // L'aventurier commence avec son équipement de base, sans butin gratuit.
    character.add_item(Item::starter_weapon());
    if let Err(error) = character.equip_item(0) {
        println!("Impossible d'équiper l'arme de départ : {error}.");
        return None;
    }
    character.add_item(Item::health_potion());

    Some(character)
}
