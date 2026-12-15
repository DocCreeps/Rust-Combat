//! Affichage et saisie du terminal, sans règles de progression.

use std::io::{self, Write};

use combat::{AttackOutcome, Character, Class, Item, MAX_CHARACTER_LEVEL, Skill, SkillEffect};

pub(in crate::game) fn show_attack_result(attacker: &str, target: &str, outcome: AttackOutcome) {
    match outcome {
        AttackOutcome::Missed => println!("{attacker} rate son attaque."),
        AttackOutcome::Blocked { damage } => {
            println!("{target} bloque une partie du coup et subit {damage} dégâts.")
        }
        AttackOutcome::Hit { damage } => println!("{attacker} touche {target} : {damage} dégâts."),
        AttackOutcome::Critical { damage } => {
            println!("Coup critique de {attacker} sur {target} : {damage} dégâts !")
        }
    }
}

pub(in crate::game) fn show_skill_result(
    attacker: &str,
    target: &str,
    skill: &Skill,
    effect: SkillEffect,
) {
    match effect {
        SkillEffect::Attack(outcome) => {
            println!("{attacker} lance {}.", skill.name());
            show_attack_result(attacker, target, outcome);
        }
        SkillEffect::Heal(amount) => println!("{} soigne {target} de {amount} HP.", skill.name()),
        SkillEffect::Analyzed { hp, max_hp } => {
            println!("{} analyse {target} : {hp}/{max_hp} HP.", skill.name());
        }
        SkillEffect::HpDrained { outcome, restored } => {
            println!("{attacker} lance {}.", skill.name());
            show_attack_result(attacker, target, outcome);
            println!("{attacker} récupère {restored} HP.");
        }
        SkillEffect::MpDrained { outcome, restored } => {
            println!("{attacker} lance {}.", skill.name());
            show_attack_result(attacker, target, outcome);
            println!("{attacker} récupère {restored} MP.");
        }
        SkillEffect::Restored { hp, mp } => {
            println!("{} restaure {hp} HP et {mp} MP à {target}.", skill.name());
        }
        SkillEffect::ManaRestored(amount) => {
            println!("{} rend {amount} MP à {target}.", skill.name());
        }
        SkillEffect::AllyRestored { hp, mp } => {
            println!("{} restaure {hp} HP et {mp} MP à {target}.", skill.name());
        }
        SkillEffect::AttackAndHeal { outcome, restored } => {
            println!("{attacker} lance {}.", skill.name());
            show_attack_result(attacker, target, outcome);
            println!("{attacker} récupère {restored} HP.");
        }
        SkillEffect::AttackAndRestoreMana { outcome, restored } => {
            println!("{attacker} lance {}.", skill.name());
            show_attack_result(attacker, target, outcome);
            println!("{attacker} récupère {restored} MP.");
        }
        SkillEffect::GoldCollected(amount) => {
            println!(
                "{} utilise {} et récupère {amount} pièces d'or.",
                attacker,
                skill.name()
            );
        }
        SkillEffect::AttackAndCollectedGold { outcome, amount } => {
            println!("{attacker} lance {}.", skill.name());
            show_attack_result(attacker, target, outcome);
            println!("{attacker} récupère {amount} pièces d'or.");
        }
        SkillEffect::Guarded { reduction_percent } => println!(
            "{} adopte une garde : les dégâts du prochain coup seront réduits de {reduction_percent}%.",
            skill.name()
        ),
        SkillEffect::Shielded { reduction_percent } => println!(
            "{} protège {target} : la prochaine attaque est réduite de {reduction_percent}%.",
            skill.name()
        ),
        SkillEffect::Marked { bonus_percent } => println!(
            "{} marque {target} : la prochaine touche de l'équipe inflige {bonus_percent}% de dégâts supplémentaires.",
            skill.name()
        ),
    }
}
pub(in crate::game) fn print_party(companions: &[Character]) {
    println!("Compagnons ({}/3) :", companions.len());
    if companions.is_empty() {
        println!("Aucun compagnon recruté.");
        return;
    }
    for companion in companions {
        let state = if companion.is_alive() { "" } else { " — KO" };
        println!(
            "- {} — {} niv. {} — {} — {}/{} HP, {}/{} MP, Vit. {}{state}",
            companion.name(),
            companion.class().name(),
            companion.level(),
            experience_label(companion),
            companion.hp(),
            companion.stats().max_hp,
            companion.mp(),
            companion.stats().max_mp,
            companion.stats().speed,
        );
    }
}
pub(in crate::game) fn print_character(character: &Character) {
    let stats = character.stats();
    let secondary_class = character
        .secondary_class()
        .map(Class::name)
        .unwrap_or("aucune");
    let weapon = character
        .equipped_weapon()
        .map(Item::name)
        .unwrap_or("aucune");
    let armor = character
        .equipped_armor()
        .map(Item::name)
        .unwrap_or("aucune");
    let accessory = character
        .equipped_accessory()
        .map(Item::name)
        .unwrap_or("aucun");
    let status = character
        .active_status()
        .map(|status| {
            format!(
                "{} ({} tours)",
                status.kind().name(),
                status.turns_remaining()
            )
        })
        .unwrap_or_else(|| "aucun".to_owned());
    println!(
        "{} — {} / {} | {} | {} or",
        character.name(),
        character.class().name(),
        secondary_class,
        experience_label(character),
        character.gold(),
    );
    println!(
        "HP {}/{}, MP {}/{}, ATK {}, DEF {}, VIT {} | Arme : {} | Armure : {} | Accessoire : {} | État : {}",
        character.hp(),
        stats.max_hp,
        character.mp(),
        stats.max_mp,
        stats.attack,
        stats.defense,
        stats.speed,
        weapon,
        armor,
        accessory,
        status,
    );
}

pub(in crate::game) fn experience_label(character: &Character) -> String {
    if character.level() >= MAX_CHARACTER_LEVEL {
        format!("niv. {} (MAX)", character.level())
    } else {
        format!(
            "niv. {} | XP {}/{}",
            character.level(),
            character.experience(),
            character.experience_to_next_level()
        )
    }
}

pub(in crate::game) fn print_combat_status(
    hero: &Character,
    companions: &[Character],
    enemy: &Character,
) {
    println!("ÉQUIPE");
    print_combatant_status(hero);
    for companion in companions {
        print_combatant_status(companion);
    }
    println!("ENNEMI");
    print_combatant_status(enemy);
}

fn print_combatant_status(character: &Character) {
    let stats = character.stats();
    let hp_bar = resource_bar(character.hp(), stats.max_hp, 12);
    let mp_bar = resource_bar(character.mp(), stats.max_mp, 8);
    let status = character
        .active_status()
        .map(|status| {
            format!(
                " | {} ({} tour{})",
                status.kind().name(),
                status.turns_remaining(),
                if status.turns_remaining() > 1 {
                    "s"
                } else {
                    ""
                }
            )
        })
        .unwrap_or_default();
    let knockout = if character.is_alive() { "" } else { " | KO" };
    println!(
        "{:<18} HP {hp_bar} {:>4}/{:<4} MP {mp_bar} {:>3}/{:<3}{status}{knockout}",
        character.name(),
        character.hp(),
        stats.max_hp,
        character.mp(),
        stats.max_mp,
    );
}

fn resource_bar(current: i32, maximum: i32, width: usize) -> String {
    let maximum = maximum.max(1);
    let current = current.clamp(0, maximum) as usize;
    let filled = current * width / maximum as usize;
    format!("[{}{}]", "#".repeat(filled), ".".repeat(width - filled))
}
pub(in crate::game) fn show_items(items: &[(usize, &Item)]) {
    for (display_index, (_, item)) in items.iter().enumerate() {
        println!(
            "{}. {} ×{} — {}",
            display_index + 1,
            item.name(),
            item.quantity(),
            item.category().label()
        );
    }
}

pub(in crate::game) fn show_skills(skills: &[(usize, &Skill)]) {
    println!("Compétences actives disponibles :");
    for (display_index, (_, skill)) in skills.iter().enumerate() {
        let battle_limit = if skill.is_once_per_battle() {
            " — une fois par combat"
        } else {
            ""
        };
        let rank_progress = match skill.rank_progress() {
            Some((used, required)) => format!(" — maîtrise {used}/{required}"),
            None => " — maîtrise maximale".to_owned(),
        };
        println!(
            "{}. {} — rang {}, coût {} MP{}{}",
            display_index + 1,
            skill.name(),
            skill.level(),
            skill.mana_cost(),
            battle_limit,
            rank_progress,
        );
    }
}

pub(in crate::game) fn show_character_skills(character: &Character) {
    println!("Compétences de {} :", character.name());
    show_skills(&character.available_skills());
}

pub(in crate::game) fn read_index(prompt: &str, item_count: usize) -> Option<usize> {
    if item_count == 0 {
        println!("Aucun choix disponible.");
        return None;
    }
    loop {
        let number = read_number(prompt)?;
        if let Some(index) = number.checked_sub(1).filter(|index| *index < item_count) {
            return Some(index);
        }
        println!("Choisis un numéro de 1 à {item_count}.");
    }
}

pub(in crate::game) fn read_number(prompt: &str) -> Option<usize> {
    loop {
        print!("{prompt}");
        io::stdout().flush().ok()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input).ok()? == 0 {
            return None;
        }
        match input.trim().parse() {
            Ok(number) => return Some(number),
            Err(_) => println!("Entre un numéro valide."),
        }
    }
}
