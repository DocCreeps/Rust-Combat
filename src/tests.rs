use std::rc::Rc;

use super::*;

fn character(class: Class) -> Character {
    Character::new("Ari", Rc::new(ClassProfile::new(class)))
}

fn skill_index(character: &Character, job: Class, name: &str) -> usize {
    character
        .skills()
        .iter()
        .position(|skill| skill.job() == job && skill.name() == name)
        .expect("the job skill exists")
}

fn victories_to_level_ten(enemy_offset: i8) -> u32 {
    let mut hero = character(Class::Warrior);
    let mut victories = 0;
    while hero.level() < 10 {
        let enemy_level = match enemy_offset {
            -1 => hero.level().saturating_sub(1).max(1),
            1 => hero.level().saturating_add(1).min(MAX_CHARACTER_LEVEL),
            _ => hero.level(),
        };
        hero.gain_experience(experience_reward(enemy_level));
        victories += 1;
    }
    victories
}

#[test]
fn transferring_an_item_moves_it_to_the_recipient() {
    let mut source = character(Class::Warrior);
    let mut recipient = character(Class::Thief);
    source.add_item(Item::health_potion());

    source
        .transfer_item_to(&mut recipient, 0)
        .expect("the source inventory has an item");

    assert!(source.inventory().is_empty());
    assert_eq!(recipient.inventory()[0].name(), "Potion de vie");
}

#[test]
fn health_potion_restores_hp_and_is_consumed() {
    let mut hero = character(Class::Warrior);
    hero.receive_damage(50);
    hero.add_item(Item::health_potion());

    let restored = hero.use_item(0).expect("potions can be consumed");

    assert_eq!(restored, 30);
    assert_eq!(hero.hp(), 80);
    assert!(hero.inventory().is_empty());
}

#[test]
fn mana_potion_restores_missing_mana_and_is_consumed() {
    let mut hero = character(Class::Warrior);
    let mut enemy = character(Class::Thief);
    let mut rng = GameRng::new(19);
    let guard = skill_index(&hero, Class::Warrior, "Rempart");
    for _ in 0..3 {
        hero.use_skill(guard, &mut enemy, &mut rng)
            .expect("the guard skill costs mana");
    }
    hero.add_item(Item::mana_potion());

    assert_eq!(hero.use_item(0), Ok(12));
    assert_eq!(hero.mp(), 24);
    assert!(hero.inventory().is_empty());
}

#[test]
fn higher_level_potions_restore_useful_amounts() {
    let mut hero = character(Class::Warrior);
    let xp_to_level_20: u32 = (1..20).map(|level| 100 + 125 * (level - 1)).sum();
    hero.gain_experience(xp_to_level_20);
    assert_eq!(hero.level(), 20);
    hero.receive_damage(200);
    hero.add_item(Item::health_potion_for_level(hero.level()));
    assert_eq!(hero.use_item(0), Ok(120));

    let mut hero = character(Class::Warrior);
    let xp_to_level_50: u32 = (1..50).map(|level| 100 + 125 * (level - 1)).sum();
    hero.gain_experience(xp_to_level_50);
    let mut enemy = character(Class::Thief);
    let mut rng = GameRng::new(73);
    let guard = skill_index(&hero, Class::Warrior, "Rempart");
    for _ in 0..20 {
        hero.use_skill(guard, &mut enemy, &mut rng)
            .expect("the guard skill remains usable at high level");
    }
    hero.add_item(Item::mana_potion_for_level(hero.level()));
    assert_eq!(hero.use_item(0), Ok(80));
    assert_eq!(hero.mp(), hero.stats().max_mp);
}

#[test]
fn experience_curve_grows_and_levels_up_automatically() {
    let mut hero = character(Class::Warrior);
    let original_stats = hero.stats();

    let levels_gained = hero.gain_experience(120);

    assert_eq!(levels_gained, 1);
    assert_eq!(hero.level(), 2);
    assert_eq!(hero.experience(), 20);
    assert_eq!(hero.experience_to_next_level(), 225);
    assert_eq!(hero.stats().max_hp, original_stats.max_hp + 10);
    assert_eq!(hero.stats().attack, original_stats.attack + 2);
}

#[test]
fn level_ten_takes_about_forty_five_equal_level_victories() {
    assert_eq!(victories_to_level_ten(0), 45);
    assert_eq!(victories_to_level_ten(1), 38);
    assert_eq!(victories_to_level_ten(-1), 52);
}

#[test]
fn level_one_hundred_takes_about_six_hundred_forty_six_equal_level_victories() {
    let mut hero = character(Class::Warrior);
    let mut victories = 0;

    while hero.level() < MAX_CHARACTER_LEVEL {
        hero.gain_experience(experience_reward(hero.level()));
        victories += 1;
    }

    assert_eq!(victories, 646);
}

#[test]
fn character_progression_stops_at_level_one_hundred() {
    let mut hero = character(Class::Warrior);

    assert_eq!(hero.gain_experience(u32::MAX), 99);
    assert_eq!(hero.level(), MAX_CHARACTER_LEVEL);
    assert_eq!(hero.experience(), 0);
    assert_eq!(hero.experience_to_next_level(), 0);
    assert_eq!(hero.gain_experience(10_000), 0);
    assert_eq!(hero.level(), MAX_CHARACTER_LEVEL);
}

#[test]
fn skills_unlock_by_level_and_gain_levels_through_use() {
    let mut hero = character(Class::Warrior);
    let mut enemy = character(Class::Thief);
    let mut rng = GameRng::new(47);

    assert_eq!(hero.available_skills().len(), 2);
    hero.gain_experience(325);
    assert_eq!(hero.level(), 3);
    assert_eq!(hero.available_skills().len(), 4);

    let defensive_skill = skill_index(&hero, Class::Warrior, "Rempart");
    for _ in 0..4 {
        hero.use_skill(defensive_skill, &mut enemy, &mut rng)
            .expect("the defensive skill is unlocked");
    }
    assert_eq!(hero.skills()[defensive_skill].rank_progress(), Some((4, 5)));
    hero.use_skill(defensive_skill, &mut enemy, &mut rng)
        .expect("the defensive skill is unlocked");
    assert_eq!(hero.skills()[defensive_skill].level(), 2);
    assert_eq!(hero.skills()[defensive_skill].rank_progress(), Some((0, 7)));
}

#[test]
fn skill_mastery_requires_one_hundred_seventeen_uses() {
    let mut hero = character(Class::Warrior);
    let mut enemy = character(Class::Thief);
    let mut rng = GameRng::new(47);
    let defensive_skill = skill_index(&hero, Class::Warrior, "Rempart");
    let mut uses = 0;

    while hero.skills()[defensive_skill].level() < 10 {
        hero.rest();
        hero.use_skill(defensive_skill, &mut enemy, &mut rng)
            .expect("the skill is unlocked and the character has enough mana");
        uses += 1;
    }

    assert_eq!(uses, 117);
    assert_eq!(hero.skills()[defensive_skill].rank_progress(), None);
}

#[test]
fn skill_costs_limit_repeated_casting_without_mana_recovery() {
    let mut scholar = character(Class::Scholar);
    let mut enemy = character(Class::Warrior);
    let mut rng = GameRng::new(73);
    scholar.gain_experience(325);
    let fire = skill_index(&scholar, Class::Scholar, "Boule de feu");

    for _ in 0..3 {
        scholar
            .use_skill(fire, &mut enemy, &mut rng)
            .expect("the scholar has enough mana for three fire spells");
    }

    assert_eq!(scholar.mp(), 4);
    assert_eq!(
        scholar.use_skill(fire, &mut enemy, &mut rng),
        Err(CombatError::NotEnoughMana)
    );
}

#[test]
fn priest_can_spend_mana_to_heal_a_party_member() {
    let mut cleric = character(Class::Cleric);
    let mut ally = character(Class::Warrior);
    ally.receive_damage(40);
    let holy_heal = skill_index(&cleric, Class::Cleric, "Soin des blessures");

    let result = cleric
        .use_heal_on(holy_heal, &mut ally)
        .expect("the cleric's healing skill is unlocked at level one");

    assert_eq!(
        result.effects,
        vec![SkillEffect::HpRestored {
            recipient: EffectRecipient::Target,
            amount: 40,
        }]
    );
    assert_eq!(ally.hp(), 100);
    assert_eq!(cleric.mp(), 24);
}

#[test]
fn level_one_defense_skill_reduces_the_next_hit_more_than_basic_defend() {
    let mut warrior = character(Class::Warrior);
    let mut enemy = character(Class::Thief);
    let mut rng = GameRng::new(31);
    let iron_guard = skill_index(&warrior, Class::Warrior, "Rempart");

    let result = warrior
        .use_skill(iron_guard, &mut enemy, &mut rng)
        .expect("the warrior's level-one defensive skill is available");

    assert_eq!(
        result.effects,
        vec![SkillEffect::Guarded {
            reduction_percent: 62
        }]
    );
    assert!(warrior.is_guarding());
    assert_eq!(warrior.mp(), 20);
}

#[test]
fn secondary_job_adds_its_active_skills_and_can_be_changed_at_the_guild() {
    let mut warrior = character(Class::Warrior);
    assert_eq!(
        warrior.change_secondary_class(Some(Class::Scholar)),
        Err(CombatError::SecondaryClassLocked)
    );
    warrior.gain_experience(5_400);
    let original_stats = warrior.stats();

    warrior
        .change_secondary_class(Some(Class::Scholar))
        .expect("a level-ten character can take a secondary job");

    assert!(warrior.has_class(Class::Scholar));
    assert_eq!(warrior.stats().max_hp, original_stats.max_hp + 15);
    assert_eq!(warrior.available_skills().len(), 12);
    assert!(
        warrior
            .unlocked_support_skills()
            .contains(&SupportSkill::ScholarReserve)
    );

    warrior
        .change_secondary_class(Some(Class::Thief))
        .expect("the guild allows changing the secondary job");
    assert!(!warrior.has_class(Class::Scholar));
    assert!(warrior.has_class(Class::Thief));
    assert!(
        warrior
            .unlocked_support_skills()
            .contains(&SupportSkill::ScholarReserve)
    );
    assert_eq!(
        warrior.change_secondary_class(Some(Class::Warrior)),
        Err(CombatError::PrimaryClassCannotBeSecondary)
    );
    warrior
        .change_secondary_class(None)
        .expect("the secondary job can be removed at the guild");
    assert_eq!(warrior.available_skills().len(), 6);
}

#[test]
fn support_skills_unlock_by_level_and_have_four_equipment_slots() {
    let mut warrior = character(Class::Warrior);
    assert!(warrior.unlocked_support_skills().is_empty());
    warrior.gain_experience(5_400);
    warrior
        .change_secondary_class(Some(Class::Scholar))
        .expect("a level-ten character can equip a secondary job");

    assert_eq!(warrior.unlocked_support_skills().len(), 4);
    for support_skill in warrior.unlocked_support_skills().to_vec() {
        warrior
            .equip_support_skill(support_skill)
            .expect("unlocked support skills can be equipped");
    }
    warrior
        .change_secondary_class(Some(Class::Thief))
        .expect("changing jobs unlocks that job's support skills");
    assert_eq!(
        warrior.equip_support_skill(SupportSkill::QuickHands),
        Err(CombatError::SkillSlotsFull)
    );
    assert_eq!(warrior.equipped_support_skills().len(), MAX_EQUIPPED_SKILLS);
}

#[test]
fn cleric_shield_unlocks_at_level_three_and_guards_an_ally() {
    let mut priest = character(Class::Cleric);
    let mut ally = character(Class::Warrior);
    let barrier = skill_index(&priest, Class::Cleric, "Prière à la Flamme");

    assert_eq!(
        priest.use_shield_on(barrier, &mut ally),
        Err(CombatError::SkillLocked { required_level: 3 })
    );
    priest.gain_experience(325);

    let result = priest
        .use_shield_on(barrier, &mut ally)
        .expect("the prayer unlocks at level three");

    assert_eq!(
        result.effects,
        vec![SkillEffect::Shielded {
            recipient: EffectRecipient::Target,
            reduction_percent: 58
        }]
    );
    assert!(ally.is_guarding());
    assert_eq!(priest.mp(), 30);
}

#[test]
fn secondary_cleric_job_can_heal_and_revive_a_fallen_ally() {
    let mut warrior = character(Class::Warrior);
    let mut ally = character(Class::Warrior);
    warrior.gain_experience(5_400);
    warrior
        .change_secondary_class(Some(Class::Cleric))
        .expect("a level-ten warrior can take cleric as a secondary job");
    ally.receive_damage(ally.stats().max_hp);
    let heal = skill_index(&warrior, Class::Cleric, "Soin des blessures");

    let result = warrior
        .use_heal_on(heal, &mut ally)
        .expect("a character with the cleric job can heal an ally");

    assert_eq!(
        result.effects,
        vec![SkillEffect::HpRestored {
            recipient: EffectRecipient::Target,
            amount: 51,
        }]
    );
    assert!(ally.is_alive());
    assert_eq!(ally.hp(), 51);
}

#[test]
fn thief_job_marks_an_enemy_for_a_team_damage_bonus() {
    let mut thief = character(Class::Thief);
    let mut enemy = character(Class::Warrior);
    let mut rng = GameRng::new(29);
    thief.gain_experience(325);
    let mark = skill_index(&thief, Class::Thief, "Vitriol de hibou");

    let result = thief
        .use_skill(mark, &mut enemy, &mut rng)
        .expect("the level-three marking skill is unlocked");

    assert_eq!(
        result.effects,
        vec![SkillEffect::Marked { bonus_percent: 20 }]
    );
    assert!(enemy.is_marked());
}

#[test]
fn protecting_the_party_guards_the_warrior_for_one_attack() {
    let mut warrior = character(Class::Warrior);
    let mut enemy = character(Class::Scholar);
    warrior.protect_party();
    assert!(warrior.is_protecting_party());

    let _ = enemy.attack(&mut warrior, &mut GameRng::new(97));

    assert!(!warrior.is_protecting_party());
    assert!(warrior.hp() >= 80);
}

#[test]
fn random_generator_repeats_a_seeded_sequence() {
    let mut first = GameRng::new(123);
    let mut second = GameRng::new(123);
    for _ in 0..10 {
        assert_eq!(first.range(0, 99), second.range(0, 99));
    }
}

#[test]
fn inventory_stacks_consumables_and_status_remedies() {
    let mut hero = character(Class::Warrior);
    hero.receive_damage(20);
    hero.add_item(Item::health_potion());
    hero.add_item(Item::health_potion());
    hero.add_item(Item::antidote());
    hero.add_item(Item::antidote());

    assert_eq!(hero.inventory().len(), 2);
    assert_eq!(hero.inventory()[0].quantity(), 2);
    assert_eq!(hero.inventory()[1].quantity(), 2);
    assert_eq!(hero.use_item(0), Ok(20));
    assert_eq!(hero.inventory()[0].quantity(), 1);

    assert!(hero.apply_status(StatusKind::Poison, 3));
    assert_eq!(
        hero.process_turn_status(),
        TurnStatus::Damage {
            kind: StatusKind::Poison,
            amount: 5,
        }
    );
    assert_eq!(hero.use_item(1), Ok(0));
    assert_eq!(hero.active_status(), None);
    assert_eq!(hero.inventory()[1].quantity(), 1);
}

#[test]
fn one_turn_stun_cannot_skip_a_second_turn() {
    let mut hero = character(Class::Warrior);
    assert!(hero.apply_status(StatusKind::Stunned, 1));
    assert_eq!(hero.process_turn_status(), TurnStatus::Stunned);
    assert_eq!(hero.process_turn_status(), TurnStatus::None);
}

#[test]
fn combat_only_offers_skills_the_character_can_afford() {
    let mut hero = character(Class::Warrior);
    let mut enemy = character(Class::Thief);
    let mut rng = GameRng::new(73);
    let slash = skill_index(&hero, Class::Warrior, "Taillade agressive");
    for _ in 0..2 {
        hero.use_skill(slash, &mut enemy, &mut rng)
            .expect("the warrior has enough MP for two slashes");
    }

    let usable_names: Vec<_> = hero
        .usable_skills()
        .iter()
        .map(|(_, skill)| skill.name())
        .collect();
    assert!(!usable_names.contains(&"Taillade agressive"));
    assert!(usable_names.contains(&"Rempart"));
}

#[test]
fn character_save_record_keeps_progression_equipment_and_stacks() {
    let mut hero = character(Class::Warrior);
    while hero.level() < 10 {
        let needed = hero.experience_to_next_level();
        hero.gain_experience(needed);
    }
    hero.gain_experience(17);
    hero.gain_gold(543);
    hero.change_secondary_class(Some(Class::Cleric)).unwrap();
    hero.equip_support_skill(SupportSkill::IronWill).unwrap();
    hero.add_item(Item::vitality_ring());
    hero.equip_item(0).unwrap();
    hero.add_item(Item::health_potion());
    hero.add_item(Item::health_potion());
    hero.receive_damage(37);

    let mut enemy = character(Class::Scholar);
    let mut rng = GameRng::new(73);
    let slash = skill_index(&hero, Class::Warrior, "Taillade agressive");
    hero.use_skill(slash, &mut enemy, &mut rng).unwrap();

    let restored = Character::from_save_record(&hero.to_save_record()).unwrap();
    assert_eq!(restored.name(), hero.name());
    assert_eq!(restored.class(), hero.class());
    assert_eq!(restored.secondary_class(), hero.secondary_class());
    assert_eq!(restored.level(), hero.level());
    assert_eq!(restored.experience(), hero.experience());
    assert_eq!(restored.gold(), hero.gold());
    assert_eq!(restored.hp(), hero.hp());
    assert_eq!(restored.mp(), hero.mp());
    assert_eq!(restored.stats(), hero.stats());
    assert_eq!(
        restored.equipped_accessory().unwrap().name(),
        "Anneau de vigueur"
    );
    assert!(restored.is_support_skill_equipped(SupportSkill::IronWill));
    assert_eq!(restored.inventory()[0].quantity(), 2);
    assert_eq!(
        restored.skills()[slash].level(),
        hero.skills()[slash].level()
    );
    assert_eq!(
        restored.skills()[slash].rank_progress(),
        hero.skills()[slash].rank_progress()
    );
}

#[test]
fn item_catalog_contains_gear_remedies_and_quest_materials() {
    let categories: Vec<_> = item_catalog().iter().map(|item| item.category()).collect();
    assert!(categories.contains(&ItemCategory::Accessory));
    assert!(categories.contains(&ItemCategory::StatusRemedy));
    assert!(categories.contains(&ItemCategory::Quest));
    assert!(categories.contains(&ItemCategory::MonsterMaterial));
    assert_eq!(item_catalog().len(), 38);
    assert_eq!(Item::wolf_pelt().name(), "Fourrure de loup");
    assert_eq!(Item::dragon_scale().name(), "Écaille de dragon ancien");
}
