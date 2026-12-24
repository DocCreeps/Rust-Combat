//! XP, or et butin accordés après une victoire.

use combat::{
    Character, Class, GameRng, Item, ItemCategory, MAX_CHARACTER_LEVEL, experience_reward,
    item_for_level,
};

use super::super::world::monsters::MonsterDrop;

// Calcule puis distribue l’or et le butin d’une victoire.
pub(in crate::game) fn reward_after_battle(
    hero: &mut Character,
    companions: &mut [Character],
    enemy: &Character,
    quest_drop_chance: u32,
    specific_drop: MonsterDrop,
    specific_drop_chance: u32,
    rng: &mut GameRng,
) {
    let gold_reward = rng.range(10, 18) * enemy.level();
    award_group_experience(hero, companions, enemy.level());
    hero.gain_gold(gold_reward);

    println!("Récompense du groupe : {gold_reward} pièces d'or.");

    let level_for_loot = hero.level();
    let ordinary_loot = match rng.range(0, 99) {
        0..=19 => item_for_level(ItemCategory::HealthPotion, level_for_loot),
        20..=34 => item_for_level(ItemCategory::ManaPotion, level_for_loot),
        35..=44 => Some(
            weapon_loot_for_level(level_for_loot)
                .unwrap_or_else(|| Item::health_potion_for_level(level_for_loot)),
        ),
        45..=54 => Some(
            armor_loot_for_level(level_for_loot)
                .unwrap_or_else(|| Item::health_potion_for_level(level_for_loot)),
        ),
        55..=59 => item_for_level(ItemCategory::Accessory, level_for_loot),
        60..=64 => Some(match rng.range(0, 2) {
            0 => Item::antidote(),
            1 => Item::cooling_balm(),
            _ => Item::awakening_salts(),
        }),
        _ => None,
    };
    let mut found_loot = false;
    if let Some(item) = ordinary_loot {
        assign_loot(item, hero);
        found_loot = true;
    }
    if rng.range(0, 99) < specific_drop_chance {
        assign_loot(specific_drop.create_item(), hero);
        found_loot = true;
    }
    if rng.range(0, 99) < quest_drop_chance {
        assign_loot(Item::seal_fragment(), hero);
        found_loot = true;
    }
    if !found_loot {
        println!("Aucun butin cette fois.");
    }
}

// Place le butin gagné dans le sac du héros.
fn assign_loot(item: Item, hero: &mut Character) {
    println!(
        "Butin : {} ×{} rejoint le sac de {}.",
        item.name(),
        item.quantity(),
        hero.name()
    );
    hero.add_item(item);
}

// Donne la même expérience à chaque membre vivant du groupe.
pub(in crate::game) fn award_group_experience(
    hero: &mut Character,
    companions: &mut [Character],
    enemy_level: u32,
) -> u32 {
    let shared_xp = experience_reward(enemy_level);
    println!("XP partagée : {shared_xp} XP pour chaque membre du groupe (sans division).");
    award_experience(hero, shared_xp);
    for companion in companions.iter_mut() {
        award_experience(companion, shared_xp);
    }
    shared_xp
}

// Choisit une arme de butin correspondant au niveau du monstre.
pub(in crate::game) fn weapon_loot_for_level(level: u32) -> Option<Item> {
    item_for_level(ItemCategory::Weapon, level)
}

// Choisit une armure de butin correspondant au niveau du monstre.
pub(in crate::game) fn armor_loot_for_level(level: u32) -> Option<Item> {
    item_for_level(ItemCategory::Armor, level)
}

// Ajoute l’expérience au personnage et annonce chaque niveau gagné.
fn award_experience(character: &mut Character, xp_reward: u32) {
    if character.level() >= MAX_CHARACTER_LEVEL {
        println!("{} a déjà atteint le niveau maximum.", character.name());
        return;
    }
    let old_level = character.level();
    let levels_gained = character.gain_experience(xp_reward);
    println!(
        "{} gagne {xp_reward} XP ({}/{} vers le prochain niveau).",
        character.name(),
        character.experience(),
        character.experience_to_next_level(),
    );

    if levels_gained == 0 {
        return;
    }
    println!(
        "{} atteint le niveau {}.",
        character.name(),
        character.level()
    );
    for (_, skill) in character
        .available_skills()
        .into_iter()
        .filter(|(_, skill)| {
            skill.required_level() > old_level && skill.required_level() <= character.level()
        })
    {
        println!("{} débloque {}.", character.name(), skill.name());
    }
    if old_level < 10 && character.level() >= 10 {
        println!(
            "{} peut maintenant choisir un métier secondaire à la Guilde.",
            character.name()
        );
    }
    for job in Class::ADVANCED {
        if job.advanced_license().is_some_and(|required_level| {
            required_level > old_level && required_level <= character.level()
        }) {
            println!(
                "La licence de {} est maintenant disponible à la Guilde pour {}.",
                job.name(),
                character.name()
            );
        }
    }
}
