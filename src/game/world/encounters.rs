//! Création des rencontres à partir des modèles de monstres.

use std::rc::Rc;

use combat::{Character, Class, ClassProfile, GameRng, MAX_CHARACTER_LEVEL};

use super::super::menus::ui::read_index;
use super::monsters::{MONSTERS, MonsterDrop, MonsterMove, MonsterTemplate};

pub(in crate::game) struct MonsterEncounter {
    pub(in crate::game) character: Character,
    pub(in crate::game) special_move: MonsterMove,
    pub(in crate::game) quest_drop_chance: u32,
    pub(in crate::game) specific_drop: MonsterDrop,
    pub(in crate::game) specific_drop_chance: u32,
}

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

    println!("\nLa route te mène face à un monstre : {}.", monster.name);
    Some(make_enemy(monster, level, profiles))
}

pub(in crate::game) fn choose_arena_enemy(
    player_level: u32,
    profiles: &[Rc<ClassProfile>],
) -> Option<MonsterEncounter> {
    let available: Vec<_> = MONSTERS
        .iter()
        .filter(|monster| monster.base_level <= player_level)
        .collect();
    println!("\nChoisis le monstre de l'arène :");
    for (index, monster) in available.iter().enumerate() {
        println!(
            "{}. {} — niveau conseillé {} — {}",
            index + 1,
            monster.name,
            monster.base_level,
            monster.description
        );
    }
    let monster_index = read_index("Monstre : ", available.len())?;
    let monster = available[monster_index];

    let difficulty_options = arena_difficulties(player_level, monster.base_level);
    println!("Niveau du combat :");
    for (index, (description, level)) in difficulty_options.iter().enumerate() {
        println!("{}. {description} — niveau {level}", index + 1);
    }
    let difficulty_index = read_index("Difficulté : ", difficulty_options.len())?;
    let level = difficulty_options[difficulty_index].1;
    Some(make_enemy(monster, level, profiles))
}

fn arena_difficulties(player_level: u32, monster_minimum: u32) -> Vec<(&'static str, u32)> {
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

fn make_enemy(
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

pub(in crate::game) fn profile_index(class: Class) -> usize {
    Class::BASIC
        .iter()
        .position(|candidate| *candidate == class)
        .expect("a monster uses a basic job as its combat archetype")
}
