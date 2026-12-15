use std::rc::Rc;

use combat::{Character, Class, ClassProfile, MAX_CHARACTER_LEVEL};

use super::*;

fn character(name: &str, class: Class) -> Character {
    Character::new(name, Rc::new(ClassProfile::new(class)))
}

#[test]
fn every_party_member_receives_the_same_shared_experience() {
    let mut hero = character("Bran", Class::Warrior);
    let mut companions = vec![
        character("Yseult", Class::Cleric),
        character("Sile", Class::Thief),
        character("Nara", Class::Scholar),
    ];

    let awarded = progression::rewards::award_group_experience(&mut hero, &mut companions, 3);

    assert_eq!(awarded, 79);
    assert_eq!(hero.experience(), awarded);
    assert!(
        companions
            .iter()
            .all(|companion| companion.experience() == awarded)
    );
}

#[test]
fn recruitment_and_rest_costs_scale_with_progression() {
    let candidate = locations::roster::TAVERN_CANDIDATES
        .iter()
        .find(|candidate| candidate.name == "Bran")
        .expect("the roster contains Bran");

    assert_eq!(locations::tavern::recruitment_price(candidate, 1), 50);
    assert_eq!(locations::tavern::recruitment_price(candidate, 10), 95);
    assert_eq!(
        locations::tavern::recruitment_price(candidate, MAX_CHARACTER_LEVEL),
        545
    );
    assert_eq!(locations::inn::price(1), 10);
    assert_eq!(locations::inn::price(10), 37);
    assert_eq!(locations::inn::price(MAX_CHARACTER_LEVEL), 307);
}

#[test]
fn loot_equipment_scales_through_level_seventy_five() {
    assert_eq!(
        progression::rewards::weapon_loot_for_level(9)
            .unwrap()
            .name(),
        "Épée d'acier"
    );
    assert_eq!(
        progression::rewards::weapon_loot_for_level(20)
            .unwrap()
            .name(),
        "Lame runique"
    );
    assert_eq!(
        progression::rewards::weapon_loot_for_level(75)
            .unwrap()
            .name(),
        "Lame céleste"
    );
    assert_eq!(
        progression::rewards::armor_loot_for_level(50)
            .unwrap()
            .name(),
        "Armure antique"
    );
    assert!(progression::rewards::weapon_loot_for_level(1).is_none());
    assert!(progression::rewards::armor_loot_for_level(1).is_none());
}

#[test]
fn monster_templates_scale_from_base_stats_and_have_distinct_moves() {
    let wolf = world::monsters::MONSTERS[0];
    let base = wolf.stats_at_level(wolf.base_level);
    let scaled = wolf.stats_at_level(wolf.base_level + 10);
    assert_eq!(scaled.max_hp - base.max_hp, 120);
    assert_eq!(scaled.attack - base.attack, 20);
    assert_eq!(scaled.defense - base.defense, 10);
    assert_ne!(
        world::monsters::MONSTERS[0].special_move.name,
        world::monsters::MONSTERS[9].special_move.name
    );
    assert_eq!(world::monsters::MONSTERS[9].quest_drop_chance, 100);
    let distinct_materials: std::collections::HashSet<_> = world::monsters::MONSTERS
        .iter()
        .map(|monster| monster.specific_drop.create_item().catalog_id())
        .collect();
    assert_eq!(distinct_materials.len(), world::monsters::MONSTERS.len());
}
