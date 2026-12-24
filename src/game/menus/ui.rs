//! Affichage et saisie du terminal, sans règles de progression.

use std::io::{self, IsTerminal, Write};

use combat::{AttackOutcome, Character, Class, Item, MAX_CHARACTER_LEVEL, Skill, SkillEffect};

const TEAM_WIDTH: usize = 42;
const CONTENT_WIDTH: usize = 34;

/// Affiche un écran en deux panneaux : l'équipe reste visible pendant les choix.
pub(in crate::game) fn render_page(
    title: &str,
    section: &str,
    hero: Option<&Character>,
    companions: &[Character],
    content: &[String],
) {
    if io::stdout().is_terminal() {
        print!("\x1b[2J\x1b[H");
    }

    println!("┌{}┬{}┐", "─".repeat(TEAM_WIDTH), "─".repeat(CONTENT_WIDTH));
    panel_row(&format!("RPG COMBAT · {title}"), section);
    panel_row("ÉQUIPE", "");
    println!("├{}┼{}┤", "─".repeat(TEAM_WIDTH), "─".repeat(CONTENT_WIDTH));

    let team_lines = team_panel_lines(hero, companions);
    let content_lines = wrap_lines(content, CONTENT_WIDTH);
    let row_count = team_lines.len().max(content_lines.len());
    for row in 0..row_count {
        let team_line = team_lines.get(row).map(String::as_str).unwrap_or("");
        let content_line = content_lines.get(row).map(String::as_str).unwrap_or("");
        panel_row(team_line, content_line);
    }
    println!("└{}┴{}┘", "─".repeat(TEAM_WIDTH), "─".repeat(CONTENT_WIDTH));
    println!("Entre un numéro puis appuie sur Entrée. Ctrl+C quitte.");
    let _ = io::stdout().flush();
}

// Attend que le joueur appuie sur Entrée avant de continuer.
pub(in crate::game) fn wait_for_enter(prompt: &str) {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}

// Prépare les lignes de texte qui résument le héros et ses compagnons.
fn team_panel_lines(hero: Option<&Character>, companions: &[Character]) -> Vec<String> {
    let Some(hero) = hero else {
        return vec!["Aucun aventurier sélectionné.".to_owned()];
    };

    let mut lines = vec![format!(
        "Groupe {}/4 · Bourse {} or",
        companions.len() + 1,
        hero.gold()
    )];
    append_member_lines(&mut lines, hero);
    for companion in companions {
        append_member_lines(&mut lines, companion);
    }
    lines
}

// Ajoute les statistiques et ressources d’un personnage au panneau d’équipe.
fn append_member_lines(lines: &mut Vec<String>, member: &Character) {
    let stats = member.stats();
    lines.push(format!(
        "{} — {} niv. {}",
        member.name(),
        member.class().name(),
        member.level()
    ));
    lines.push(format!(
        "PV {} {}/{} · PM {} {}/{}",
        resource_bar(member.hp(), stats.max_hp, 6),
        member.hp(),
        stats.max_hp,
        resource_bar(member.mp(), stats.max_mp, 6),
        member.mp(),
        stats.max_mp
    ));
    let status = member
        .active_status()
        .map(|status| format!("{} · {}t", status.kind().name(), status.turns_remaining()))
        .unwrap_or_else(|| if member.is_alive() { "prêt" } else { "KO" }.to_owned());
    lines.push(format!(
        "ATK {} DEF {} · {status}",
        stats.attack, stats.defense
    ));
}

// Affiche une ligne de panneau avec une colonne gauche et une colonne droite.
fn panel_row(left: &str, right: &str) {
    println!(
        "│{}│{}│",
        fit_text(left, TEAM_WIDTH),
        fit_text(right, CONTENT_WIDTH)
    );
}

// Raccourcit ou complète le texte pour qu’il respecte la largeur demandée.
fn fit_text(text: &str, width: usize) -> String {
    let text: String = text.chars().take(width).collect();
    format!("{text:<width$}")
}

// Découpe les lignes trop longues pour respecter la largeur du panneau.
fn wrap_lines(lines: &[String], width: usize) -> Vec<String> {
    let mut wrapped = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            wrapped.push(String::new());
            continue;
        }

        let mut current = String::new();
        for word in line.split_whitespace() {
            let word_length = word.chars().count();
            if !current.is_empty() && current.chars().count() + 1 + word_length > width {
                wrapped.push(std::mem::take(&mut current));
            }
            if word_length > width {
                if !current.is_empty() {
                    wrapped.push(std::mem::take(&mut current));
                }
                wrapped.extend(
                    word.chars()
                        .collect::<Vec<_>>()
                        .chunks(width)
                        .map(|part| part.iter().collect()),
                );
            } else {
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            wrapped.push(current);
        }
    }
    wrapped
}

// Affiche le résultat d’attaque et ses dégâts dans le journal.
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

// Affiche le résultat et les effets de la compétence utilisée.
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
// Affiche les statistiques et la progression d’un personnage.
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

// Formate le niveau et l’expérience restante avant le prochain niveau.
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

// Affiche les combattants, leurs PV/PM et les effets actifs.
pub(in crate::game) fn print_combat_status(
    round: u32,
    hero: &Character,
    companions: &[Character],
    enemy: &Character,
    enemy_special: &str,
    initiative: &str,
) {
    let stats = enemy.stats();
    let status = enemy
        .active_status()
        .map(|status| {
            format!(
                "{} ({} tours)",
                status.kind().name(),
                status.turns_remaining()
            )
        })
        .unwrap_or_else(|| if enemy.is_alive() { "prêt" } else { "KO" }.to_owned());
    let content = vec![
        format!("TOUR {round}"),
        format!("Ordre : {initiative}"),
        format!("ADVERSAIRE : {} — niv. {}", enemy.name(), enemy.level()),
        format!("Technique connue : {enemy_special}"),
        format!(
            "PV {} {}/{}",
            resource_bar(enemy.hp(), stats.max_hp, 8),
            enemy.hp(),
            stats.max_hp
        ),
        format!(
            "PM {} {}/{}",
            resource_bar(enemy.mp(), stats.max_mp, 6),
            enemy.mp(),
            stats.max_mp
        ),
        format!("ATK {} DEF {} · {status}", stats.attack, stats.defense),
        "Les actions s'affichent au tour de chacun.".to_owned(),
    ];
    render_page("COMBAT", "AFFRONTEMENT", Some(hero), companions, &content);
}

// Construit une jauge textuelle proportionnelle à la ressource actuelle.
pub(in crate::game) fn resource_bar(current: i32, maximum: i32, width: usize) -> String {
    let maximum = maximum.max(1);
    let current = current.clamp(0, maximum) as usize;
    let filled = current * width / maximum as usize;
    format!("[{}{}]", "#".repeat(filled), ".".repeat(width - filled))
}
// Liste les objets disponibles et leur numéro de sélection.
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

// Liste les compétences disponibles, leur coût et leur niveau.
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

// Affiche les compétences apprises par ce personnage.
pub(in crate::game) fn show_character_skills(character: &Character) {
    println!("Compétences de {} :", character.name());
    show_skills(&character.available_skills());
}

// Lit un choix numéroté et vérifie qu’il correspond à un élément de la liste.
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

// Lit un nombre saisi et renvoie `None` si l’entrée n’est pas valide.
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
