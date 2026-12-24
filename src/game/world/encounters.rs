//! Création des rencontres à partir des modèles de monstres.

use std::rc::Rc;

use combat::{Character, Class, ClassProfile, GameRng, MAX_CHARACTER_LEVEL};

use super::super::menus::ui::{read_index, render_page};
use super::monsters::{MONSTERS, MonsterDrop, MonsterMove, MonsterTemplate};

pub(in crate::game) struct MonsterEncounter {
    pub(in crate::game) character: Character,
    pub(in crate::game) special_move: MonsterMove,
    pub(in crate::game) quest_drop_chance: u32,
    pub(in crate::game) specific_drop: MonsterDrop,
    pub(in crate::game) specific_drop_chance: u32,
}

// Choisit un monstre aléatoire et ajuste son niveau à celui du groupe.
pub(in crate::game) fn random_adventure_enemy(
    player_level: u32,
    profiles: &[Rc<ClassProfile>],
    rng: &mut GameRng,
) -> Option<MonsterEncounter> {
    let level = match rng.range(0, 2) {
        0 => player_level.saturating_sub(1).max(1),
        1 => player_level.min(MAX_CHARACTER_LEVEL),
        _ => player_level.saturating_add(1).min(MAX_CHARACTER_LEVEL),
    };
    let available: Vec<_> = MONSTERS
        .iter()
        .filter(|monster| monster.base_level <= level)
        .collect();
    let monster_index = rng.range(0, available.len() as u32 - 1) as usize;
    let monster = available[monster_index];

    Some(make_enemy(monster, level, profiles))
}

// Construit le combat correspondant au choix d’arène du joueur.
pub(in crate::game) fn choose_arena_enemy(
    hero: &Character,
    companions: &[Character],
    profiles: &[Rc<ClassProfile>],
) -> Option<MonsterEncounter> {
    let player_level = hero.level();
    let available: Vec<_> = MONSTERS
        .iter()
        .filter(|monster| monster.base_level <= player_level)
        .collect();
    let mut choices: Vec<_> = available
        .iter()
        .enumerate()
        .map(|(index, monster)| {
            format!(
                "{}. {} (niv. {})",
                index + 1,
                monster.name,
                monster.base_level
            )
        })
        .collect();
    choices.push(format!("{}. Retour", available.len() + 1));
    render_page("ARÈNE", "ADVERSAIRES", Some(hero), companions, &choices);
    let monster_index = read_index("Monstre : ", available.len() + 1)?;
    if monster_index == available.len() {
        return None;
    }
    let monster = available[monster_index];

    let difficulty_options = arena_difficulties(player_level, monster.base_level);
    let mut difficulty_lines: Vec<_> = difficulty_options
        .iter()
        .enumerate()
        .map(|(index, (description, level))| {
            format!("{}. {description} — niveau {level}", index + 1)
        })
        .collect();
    difficulty_lines.insert(0, format!("{} — {}", monster.name, monster.description));
    difficulty_lines.insert(1, format!("Technique : {}", monster.special_move.name));
    difficulty_lines.push(format!("{}. Retour", difficulty_options.len() + 1));
    render_page(
        "ARÈNE",
        format!("NIVEAU POUR {}", monster.name).as_str(),
        Some(hero),
        companions,
        &difficulty_lines,
    );
    let difficulty_index = read_index("Difficulté : ", difficulty_options.len() + 1)?;
    if difficulty_index == difficulty_options.len() {
        return None;
    }
    let level = difficulty_options[difficulty_index].1;
    Some(make_enemy(monster, level, profiles))
}

// Renvoie les niveaux de défi accessibles dans l’arène.
pub(in crate::game) fn arena_difficulties(
    player_level: u32,
    monster_minimum: u32,
) -> Vec<(&'static str, u32)> {
    let options = [
        (
            "Défi facile",
            player_level.saturating_sub(2).max(monster_minimum).max(1),
        ),
        (
            "À ton niveau",
            player_level.clamp(monster_minimum, MAX_CHARACTER_LEVEL),
        ),
        (
            "Défi difficile",
            player_level
                .saturating_add(2)
                .min(MAX_CHARACTER_LEVEL)
                .max(monster_minimum),
        ),
    ];
    let mut available = Vec::new();
    for option in options {
        if !available.iter().any(|(_, level)| *level == option.1) {
            available.push(option);
        }
    }
    available
}

// Crée un combattant ennemi depuis son archétype et son niveau.
pub(in crate::game) fn make_enemy(
    monster: &MonsterTemplate,
    level: u32,
    profiles: &[Rc<ClassProfile>],
) -> MonsterEncounter {
    MonsterEncounter {
        character: Character::new_with_stats(
            monster.name,
            Rc::clone(&profiles[profile_index(monster.archetype)]),
            level,
            monster.stats_at_level(level),
        ),
        special_move: monster.special_move,
        quest_drop_chance: monster.quest_drop_chance,
        specific_drop: monster.specific_drop,
        specific_drop_chance: monster.specific_drop_chance,
    }
}

// Trouve l’emplacement du profil associé à une classe.
pub(in crate::game) fn profile_index(class: Class) -> usize {
    Class::BASIC
        .iter()
        .position(|candidate| *candidate == class)
        .expect("a monster uses a basic job as its combat archetype")
}
