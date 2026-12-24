//! Actions et ordre des tours pendant un combat.

use super::world::monsters::MonsterMove;
use combat::{AttackOutcome, Character, Class, EffectRecipient, GameRng, ItemCategory, TurnStatus};

pub(super) mod party;

use super::menus::ui::{
    print_character, print_combat_status, read_index, render_page, resource_bar,
    show_attack_result, show_character_skills, show_items, show_skill_result, show_skills,
};
use party::{group_member_name, party_member, party_member_mut, with_party_member_pair_mut};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BattleResult {
    Victory,
    Defeat,
    Fled,
    Quit,
}

// Calcule la probabilité de fuite à partir de la vitesse des deux combattants.
pub(super) fn escape_chance(actor_speed: i32, enemy_speed: i32) -> u32 {
    (50 + (actor_speed - enemy_speed) * 2).clamp(20, 80) as u32
}

#[derive(Debug, Clone, Copy)]
enum PlayerAction {
    Attack,
    Skill,
    Defend,
    Item,
    Protect,
    Flee,
    Status,
}
// Joue les tours jusqu’à la victoire, la défaite ou la fuite.
pub(super) fn run_battle(
    hero: &mut Character,
    companions: &mut [Character],
    enemy: &mut Character,
    special_move: MonsterMove,
    rng: &mut GameRng,
) -> BattleResult {
    let mut round = 1;
    while group_has_living_member(hero, companions) && enemy.is_alive() {
        // Initiative is recalculated at the start of every round from each
        // combatant's current speed (including equipment and support skills).
        let mut turn_order: Vec<(i32, Option<usize>)> = (0..=companions.len())
            .filter(|index| party_member(hero, companions, *index).is_alive())
            .map(|index| {
                (
                    party_member(hero, companions, index).stats().speed,
                    Some(index),
                )
            })
            .collect();
        turn_order.push((enemy.stats().speed, None));
        turn_order.sort_by_key(|(speed, _)| std::cmp::Reverse(*speed));

        let initiative = turn_order
            .iter()
            .map(|(speed, actor)| match actor {
                Some(index) => format!(
                    "{} (Vit. {speed})",
                    party_member(hero, companions, *index).name()
                ),
                None => format!("{} (Vit. {speed})", enemy.name()),
            })
            .collect::<Vec<_>>()
            .join(" → ");
        print_combat_status(
            round,
            hero,
            companions,
            enemy,
            special_move.name,
            &initiative,
        );

        for (_, actor) in turn_order {
            match actor {
                None if enemy.is_alive() => {
                    enemy_turn(enemy, hero, companions, special_move, rng);
                    if !group_has_living_member(hero, companions) {
                        return BattleResult::Defeat;
                    }
                }
                Some(actor_index) if enemy.is_alive() => {
                    if party_member(hero, companions, actor_index).is_alive() {
                        if process_party_status(actor_index, hero, companions) {
                            if !group_has_living_member(hero, companions) {
                                return BattleResult::Defeat;
                            }
                            continue;
                        }
                        let mut fled = false;
                        if !player_turn(
                            actor_index,
                            round,
                            &initiative,
                            hero,
                            companions,
                            enemy,
                            special_move,
                            rng,
                            &mut fled,
                        ) {
                            return BattleResult::Quit;
                        }
                        if fled {
                            return BattleResult::Fled;
                        }
                    }
                    if !enemy.is_alive() {
                        return BattleResult::Victory;
                    }
                }
                _ => {}
            }
        }
        round += 1;
    }

    if enemy.is_alive() && !group_has_living_member(hero, companions) {
        BattleResult::Defeat
    } else if !enemy.is_alive() {
        BattleResult::Victory
    } else {
        BattleResult::Defeat
    }
}
// Vérifie si le héros ou au moins un compagnon est vivant.
fn group_has_living_member(hero: &Character, companions: &[Character]) -> bool {
    hero.is_alive() || companions.iter().any(Character::is_alive)
}

// Applique les effets de statut et leurs dégâts aux membres concernés.
fn process_party_status(
    member_index: usize,
    hero: &mut Character,
    companions: &mut [Character],
) -> bool {
    let member = party_member_mut(hero, companions, member_index);
    let status = member.process_turn_status();
    match status {
        TurnStatus::None => false,
        TurnStatus::Damage { kind, amount } => {
            println!(
                "{} subit {amount} dégâts ({}) au début de son tour.",
                member.name(),
                kind.name()
            );
            !member.is_alive()
        }
        TurnStatus::Stunned => {
            println!("{} est étourdi et perd son tour.", member.name());
            true
        }
    }
}

// Affiche les actions du tour et applique le choix du joueur.
fn player_turn(
    actor_index: usize,
    round: u32,
    initiative: &str,
    hero: &mut Character,
    companions: &mut [Character],
    enemy: &mut Character,
    enemy_special: MonsterMove,
    rng: &mut GameRng,
    fled: &mut bool,
) -> bool {
    loop {
        let actor_name = party_member(hero, companions, actor_index)
            .name()
            .to_owned();
        let mut actions = vec![PlayerAction::Attack];
        if !party_member(hero, companions, actor_index)
            .usable_skills()
            .is_empty()
        {
            actions.push(PlayerAction::Skill);
        }
        actions.push(PlayerAction::Defend);
        if !party_member(hero, companions, actor_index)
            .usable_items()
            .is_empty()
        {
            actions.push(PlayerAction::Item);
        }
        let actor_is_warrior =
            party_member(hero, companions, actor_index).has_class(Class::Warrior);
        let another_member_alive = (0..=companions.len())
            .any(|index| index != actor_index && party_member(hero, companions, index).is_alive());
        if actor_is_warrior && another_member_alive {
            actions.push(PlayerAction::Protect);
        }
        actions.push(PlayerAction::Flee);
        actions.push(PlayerAction::Status);
        let enemy_stats = enemy.stats();
        let mut menu_lines = vec![
            format!("TOUR {round} · ORDRE : {initiative}"),
            format!("ADVERSAIRE : {} — niv. {}", enemy.name(), enemy.level()),
            format!(
                "PV {} {}/{}",
                resource_bar(enemy.hp(), enemy_stats.max_hp, 8),
                enemy.hp(),
                enemy_stats.max_hp
            ),
            format!(
                "PM {} {}/{}",
                resource_bar(enemy.mp(), enemy_stats.max_mp, 6),
                enemy.mp(),
                enemy_stats.max_mp
            ),
            format!("Technique connue : {}", enemy_special.name),
            String::new(),
            format!("Action de {actor_name} :"),
        ];
        for (index, action) in actions.iter().enumerate() {
            let label = match action {
                PlayerAction::Attack => "Attaquer".to_owned(),
                PlayerAction::Skill => "Compétence".to_owned(),
                PlayerAction::Defend => "Se défendre".to_owned(),
                PlayerAction::Item => "Consommer un objet".to_owned(),
                PlayerAction::Protect => "Protéger l'équipe".to_owned(),
                PlayerAction::Flee => {
                    let speed = party_member(hero, companions, actor_index).stats().speed;
                    format!(
                        "Tenter de fuir — {} %",
                        escape_chance(speed, enemy.stats().speed)
                    )
                }
                PlayerAction::Status => "Voir les stats".to_owned(),
            };
            menu_lines.push(format!("{}. {label}", index + 1));
        }
        render_page(
            "COMBAT",
            format!("TOUR DE {actor_name}").as_str(),
            Some(hero),
            companions,
            &menu_lines,
        );
        let Some(choice) = read_index(&format!("Action de {actor_name} : "), actions.len()) else {
            return false;
        };
        match actions[choice] {
            PlayerAction::Attack => {
                let outcome = party_member_mut(hero, companions, actor_index).attack(enemy, rng);
                show_attack_result(&actor_name, enemy.name(), outcome);
                return true;
            }
            PlayerAction::Skill => {
                let (skill_index, skill_kind) = {
                    let skills = party_member(hero, companions, actor_index).usable_skills();
                    show_skills(&skills);
                    let Some(display_index) = read_index("Compétence : ", skills.len()) else {
                        return false;
                    };
                    (skills[display_index].0, skills[display_index].1.kind())
                };
                let actor_can_heal = can_heal_allies(party_member(hero, companions, actor_index));
                let targetable_support = skill_kind == combat::SkillKind::Shield
                    || (skill_kind == combat::SkillKind::Heal && actor_can_heal)
                    || matches!(
                        skill_kind,
                        combat::SkillKind::RestoreAlly | combat::SkillKind::RestoreMana
                    );
                let mut target_name = enemy.name().to_owned();
                let result = if targetable_support {
                    let can_target_ko = skill_kind == combat::SkillKind::RestoreAlly
                        || skill_kind == combat::SkillKind::Heal;
                    let targets: Vec<usize> = (0..=companions.len())
                        .filter(|index| {
                            can_target_ko || party_member(hero, companions, *index).is_alive()
                        })
                        .collect();
                    println!("Cible de la compétence :");
                    for (display_index, target_index) in targets.iter().enumerate() {
                        println!(
                            "{}. {}",
                            display_index + 1,
                            group_member_name(*target_index, hero, companions)
                        );
                    }
                    let Some(target_choice) = read_index("Allié : ", targets.len()) else {
                        return false;
                    };
                    let target_index = targets[target_choice];
                    target_name = group_member_name(target_index, hero, companions);
                    use_support_skill_on_member(
                        actor_index,
                        target_index,
                        skill_index,
                        skill_kind,
                        hero,
                        companions,
                        enemy,
                        rng,
                    )
                } else {
                    if matches!(
                        skill_kind,
                        combat::SkillKind::Heal
                            | combat::SkillKind::Guard
                            | combat::SkillKind::Restore
                            | combat::SkillKind::RestoreMana
                            | combat::SkillKind::RestoreAlly
                    ) {
                        target_name = actor_name.clone();
                    }
                    party_member_mut(hero, companions, actor_index).use_skill(
                        skill_index,
                        enemy,
                        rng,
                    )
                };

                match result {
                    Ok(result) => {
                        let skill =
                            &party_member(hero, companions, actor_index).skills()[skill_index];
                        show_skill_result(&actor_name, &target_name, skill, &result.effects);
                        if let Some(level) = result.reached_level {
                            println!(
                                "{} améliore {} au niveau {level} grâce à son utilisation.",
                                actor_name,
                                skill.name(),
                            );
                        }
                        return true;
                    }
                    Err(error) => println!("Action impossible : {error}."),
                }
            }
            PlayerAction::Defend => {
                party_member_mut(hero, companions, actor_index).defend();
                println!("{actor_name} réduit de moitié les dégâts du prochain coup.");
                return true;
            }
            PlayerAction::Protect => {
                party_member_mut(hero, companions, actor_index).protect_party();
                println!("{actor_name} attire sur lui la prochaine attaque visant l'équipe.");
                return true;
            }
            PlayerAction::Flee => {
                let speed = party_member(hero, companions, actor_index).stats().speed;
                let chance = escape_chance(speed, enemy.stats().speed);
                if rng.range(0, 99) < chance {
                    println!("{actor_name} s'échappe. Aucun XP, or ou butin n'est gagné.");
                    *fled = true;
                } else {
                    println!("La fuite échoue ({chance} % de chance).");
                }
                return true;
            }
            PlayerAction::Item => {
                let (item_index, category, item_name) = {
                    let usable_items = party_member(hero, companions, actor_index).usable_items();
                    show_items(&usable_items);
                    let Some(choice) = read_index("Objet à utiliser : ", usable_items.len())
                    else {
                        return false;
                    };
                    (
                        usable_items[choice].0,
                        usable_items[choice].1.category(),
                        usable_items[choice].1.name().to_owned(),
                    )
                };
                match party_member_mut(hero, companions, actor_index).use_item(item_index) {
                    Ok(amount) => {
                        match category {
                            ItemCategory::HealthPotion => {
                                println!(
                                    "{actor_name} utilise {item_name} et récupère {amount} PV."
                                );
                            }
                            ItemCategory::ManaPotion => {
                                println!(
                                    "{actor_name} utilise {item_name} et récupère {amount} PM."
                                );
                            }
                            ItemCategory::StatusRemedy => {
                                println!("{actor_name} utilise {item_name} et soigne son état.");
                            }
                            _ => println!("{item_name} ne peut pas être utilisé en combat."),
                        }
                        return true;
                    }
                    Err(error) => println!("Action impossible : {error}. Réessaie."),
                }
            }
            PlayerAction::Status => {
                print_character(hero);
                show_character_skills(hero);
                for companion in companions.iter() {
                    print_character(companion);
                    show_character_skills(companion);
                }
            }
        }
    }
}
// Applique une compétence de soutien au membre choisi.
fn use_support_skill_on_member(
    actor_index: usize,
    target_index: usize,
    skill_index: usize,
    kind: combat::SkillKind,
    hero: &mut Character,
    companions: &mut [Character],
    enemy: &mut Character,
    rng: &mut GameRng,
) -> Result<combat::SkillUseResult, combat::CombatError> {
    if actor_index == target_index {
        let actor = party_member_mut(hero, companions, actor_index);
        if kind == combat::SkillKind::Shield {
            return actor.use_shield_on_self(skill_index);
        }
        return actor.use_skill(skill_index, enemy, rng);
    }

    with_party_member_pair_mut(
        hero,
        companions,
        actor_index,
        target_index,
        |actor, target| match kind {
            combat::SkillKind::Heal => actor.use_heal_on(skill_index, target),
            combat::SkillKind::Shield => actor.use_shield_on(skill_index, target),
            combat::SkillKind::RestoreAlly => actor.use_restore_on(skill_index, target),
            combat::SkillKind::RestoreMana => actor.use_mana_restore_on(skill_index, target),
            _ => Err(combat::CombatError::NotSupportSkill),
        },
    )
}

// Choisit et applique l’action du monstre pendant son tour.
fn enemy_turn(
    enemy: &mut Character,
    hero: &mut Character,
    companions: &mut [Character],
    special_move: MonsterMove,
    rng: &mut GameRng,
) {
    match enemy.process_turn_status() {
        TurnStatus::None => {}
        TurnStatus::Damage { kind, amount } => println!(
            "{} subit {amount} dégâts ({}) au début de son tour.",
            enemy.name(),
            kind.name()
        ),
        TurnStatus::Stunned => {
            println!("{} est étourdi et perd son tour.", enemy.name());
            return;
        }
    }
    if !enemy.is_alive() {
        println!("{} succombe à ses blessures.", enemy.name());
        return;
    }

    let healing_skill = enemy
        .available_skills()
        .into_iter()
        .find(|(_, skill)| {
            skill.kind() == combat::SkillKind::Heal && skill.mana_cost() <= enemy.mp()
        })
        .map(|(index, _)| index);
    if enemy.hp() * 100 / enemy.stats().max_hp < 35
        && let Some(skill_index) = healing_skill
        && let Ok(result) = enemy.use_skill(skill_index, hero, rng)
        && let Some(amount) = result.hp_restored_for(EffectRecipient::Caster)
    {
        println!("{} utilise un soin et récupère {amount} HP.", enemy.name());
        return;
    }

    let Some(target_index) = choose_party_target(hero, companions, rng) else {
        return;
    };
    let target_name = group_member_name(target_index, hero, companions);

    let low_health = enemy.hp() * 2 <= enemy.stats().max_hp;
    if special_move.guard_when_low && low_health && rng.range(0, 99) < 40 {
        enemy.defend();
        println!("{} se met en garde.", enemy.name());
        return;
    }
    if rng.range(0, 99) < special_move.use_chance {
        let target = if target_index == 0 {
            &mut *hero
        } else {
            &mut companions[target_index - 1]
        };
        let outcome = enemy.attack_with_bonus_percent(target, special_move.bonus_percent, rng);
        println!("{} utilise {}.", enemy.name(), special_move.name);
        show_attack_result(enemy.name(), &target_name, outcome);
        if outcome_damage(outcome) > 0
            && let Some(status) = special_move.status
            && rng.range(0, 99) < special_move.status_chance
            && target.apply_status(status, status_duration(status))
        {
            println!("{target_name} est maintenant {}.", status.name());
        }
        return;
    }

    let attack_skills: Vec<usize> = enemy
        .available_skills()
        .into_iter()
        .filter(|(_, skill)| {
            skill.kind() == combat::SkillKind::Attack && skill.mana_cost() <= enemy.mp()
        })
        .map(|(index, _)| index)
        .collect();

    if !attack_skills.is_empty() && rng.range(0, 99) < 25 {
        let choice = rng.range(0, attack_skills.len() as u32 - 1) as usize;
        let skill_index = attack_skills[choice];
        let skill_name = enemy.skills()[skill_index].name().to_owned();
        let result = if target_index == 0 {
            enemy.use_skill(skill_index, hero, rng)
        } else {
            enemy.use_skill(skill_index, &mut companions[target_index - 1], rng)
        };
        if let Ok(result) = result
            && let Some(outcome) = result.attack_outcome()
        {
            println!("{} utilise {}.", enemy.name(), skill_name);
            show_attack_result(enemy.name(), &target_name, outcome);
            return;
        }
    }

    let outcome = if target_index == 0 {
        enemy.attack(hero, rng)
    } else {
        enemy.attack(&mut companions[target_index - 1], rng)
    };
    show_attack_result(enemy.name(), &target_name, outcome);
}

// Renvoie la durée d’une altération de statut.
fn status_duration(status: combat::StatusKind) -> u8 {
    match status {
        combat::StatusKind::Stunned => 1,
        combat::StatusKind::Poison | combat::StatusKind::Burning => 3,
    }
}

// Renvoie les dégâts effectivement causés par le résultat de l’attaque.
fn outcome_damage(outcome: AttackOutcome) -> i32 {
    match outcome {
        AttackOutcome::Missed => 0,
        AttackOutcome::Blocked { damage }
        | AttackOutcome::Hit { damage }
        | AttackOutcome::Critical { damage } => damage,
    }
}
// Demande au joueur quel membre de l’équipe doit recevoir l’effet.
fn choose_party_target(
    hero: &mut Character,
    companions: &mut [Character],
    rng: &mut GameRng,
) -> Option<usize> {
    let mut living_targets = Vec::new();
    if hero.is_alive() {
        living_targets.push(0);
    }
    for (index, companion) in companions.iter().enumerate() {
        if companion.is_alive() {
            living_targets.push(index + 1);
        }
    }
    if living_targets.is_empty() {
        return None;
    }

    let selected = living_targets[rng.range(0, living_targets.len() as u32 - 1) as usize];
    if selected != 0 {
        if hero.is_protecting_party() {
            println!("{} s'interpose pour protéger le groupe.", hero.name());
            return Some(0);
        }
        if let Some(index) = companions
            .iter()
            .position(|ally| ally.is_alive() && ally.is_protecting_party())
        {
            println!(
                "{} s'interpose pour protéger le groupe.",
                companions[index].name()
            );
            return Some(index + 1);
        }
    }
    Some(selected)
}
// Vérifie si le personnage possède une compétence permettant de soigner un allié.
fn can_heal_allies(character: &Character) -> bool {
    [
        Class::Cleric,
        Class::Apothecary,
        Class::Arcanist,
        Class::Conjurer,
    ]
    .into_iter()
    .any(|job| character.has_class(job))
}
