use std::rc::Rc;

use combat::{Character, Class, ClassProfile, GameRng, ItemCategory};

mod battle;
mod desktop;
mod locations;
mod menus;
mod progression;
mod save;
mod world;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GameMode {
    Adventure,
    Arena,
}

// Lance la boucle du jeu en mode terminal.
pub(crate) fn run() {
    let profiles: Vec<_> = Class::BASIC
        .into_iter()
        .map(|class| Rc::new(ClassProfile::new(class)))
        .collect();
    let Some((mut hero, mut companions)) = choose_start(&profiles) else {
        println!("À bientôt, aventurier.");
        return;
    };
    let mut rng = GameRng::from_entropy();

    'game: while let Some(mode) = choose_mode(&hero, &companions) {
        loop {
            let enemy = match mode {
                GameMode::Adventure => {
                    world::encounters::random_adventure_enemy(hero.level(), &profiles, &mut rng)
                }
                GameMode::Arena => {
                    world::encounters::choose_arena_enemy(&hero, &companions, &profiles)
                }
            };
            let Some(mut encounter) = enemy else {
                if mode == GameMode::Arena {
                    break;
                }
                break 'game;
            };
            if !menus::preparation::preparation_menu(
                &mut hero,
                &mut companions,
                &profiles,
                &mut rng,
            ) {
                break 'game;
            }
            save_session(&hero, &companions, false);

            println!(
                "\n{} — niveau {} — bloque la route !",
                encounter.character.name(),
                encounter.character.level()
            );
            let result = battle::run_battle(
                &mut hero,
                &mut companions,
                &mut encounter.character,
                encounter.special_move,
                &mut rng,
            );
            hero.clear_combat_effects();
            for companion in &mut companions {
                companion.clear_combat_effects();
            }
            encounter.character.clear_combat_effects();
            match result {
                battle::BattleResult::Victory => {
                    progression::rewards::reward_after_battle(
                        &mut hero,
                        &mut companions,
                        &encounter.character,
                        encounter.quest_drop_chance,
                        encounter.specific_drop,
                        encounter.specific_drop_chance,
                        &mut rng,
                    );
                    if !hero.is_alive() && !restore_hero_after_combat(&mut hero, &mut companions) {
                        println!("\nGAME OVER — aucune résurrection n'est disponible.");
                        save_session(&hero, &companions, true);
                        break 'game;
                    }
                    save_session(&hero, &companions, true);
                    if hero.level() >= 10 && hero.secondary_class().is_none() {
                        println!(
                            "\nNiveau 10 atteint : un métier secondaire est disponible à la Guilde."
                        );
                    }
                    if !ask_to_continue(mode, &hero, &companions) {
                        break;
                    }
                }
                battle::BattleResult::Defeat => {
                    if restore_hero_after_combat(&mut hero, &mut companions) {
                        save_session(&hero, &companions, true);
                        continue;
                    }
                    println!(
                        "\nGAME OVER — {} est tombé et aucune résurrection n'est disponible.",
                        hero.name()
                    );
                    save_session(&hero, &companions, true);
                    break 'game;
                }
                battle::BattleResult::Fled => {
                    if !hero.is_alive() && !restore_hero_after_combat(&mut hero, &mut companions) {
                        println!("\nGAME OVER — aucune résurrection n'est disponible.");
                        save_session(&hero, &companions, true);
                        break 'game;
                    }
                    println!("Le groupe s'est enfui. Aucun XP, or ou butin n'est gagné.");
                    save_session(&hero, &companions, true);
                    break;
                }
                battle::BattleResult::Quit => break 'game,
            }
        }
    }

    println!(
        "\nFin de l'aventure de {} — niveau {}, {} or.",
        hero.name(),
        hero.level(),
        hero.gold()
    );
    save_session(&hero, &companions, true);
}

// Réinitialise les effets temporaires à la fin du combat.
fn restore_hero_after_combat(hero: &mut Character, companions: &mut [Character]) -> bool {
    if hero.is_alive() {
        return true;
    }

    let fallen = 1 + companions
        .iter()
        .filter(|member| !member.is_alive())
        .count();
    let church_price = locations::church::price(hero.level(), fallen);
    if hero.gold() >= church_price {
        println!("Résurrection à l'église pour {church_price} or.");
        locations::church::visit(hero, companions);
        return hero.is_alive();
    }

    if let Some(item_index) = hero
        .inventory()
        .iter()
        .position(|item| item.category() == ItemCategory::Revival)
    {
        let item_name = hero.inventory()[item_index].name().to_owned();
        if let Ok(restored) = hero.use_item(item_index) {
            println!("{item_name} ranime {} avec {restored} PV.", hero.name());
            return hero.is_alive();
        }
    }

    for companion in companions {
        if let Some(item_index) = companion
            .inventory()
            .iter()
            .position(|item| item.category() == ItemCategory::Revival)
        {
            let item_name = companion.inventory()[item_index].name().to_owned();
            let owner_name = companion.name().to_owned();
            if let Ok(restored) = companion.use_item_on(item_index, hero) {
                println!(
                    "{owner_name} utilise {item_name} et ranime {} avec {restored} PV.",
                    hero.name()
                );
                return hero.is_alive();
            }
        }
    }

    false
}

// Démarre la fenêtre de jeu native.
pub(crate) fn run_desktop() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1_280.0, 820.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Les Routes de Valdorne",
        options,
        Box::new(|context| Ok(Box::new(desktop::DesktopApp::new(context)))),
    )
}

// Demande au joueur le héros et le groupe de départ.
fn choose_start(profiles: &[Rc<ClassProfile>]) -> Option<(Character, Vec<Character>)> {
    if !save::exists() {
        return menus::setup::create_character(profiles).map(|hero| (hero, Vec::new()));
    }

    loop {
        menus::ui::render_page(
            "ACCUEIL",
            "SAUVEGARDE",
            None,
            &[],
            &[
                "1. Continuer la partie sauvegardée".to_owned(),
                "2. Commencer une nouvelle partie".to_owned(),
                "3. Quitter".to_owned(),
            ],
        );
        match menus::ui::read_number("Choix : ") {
            Some(1) => match save::load() {
                Ok(party) => return Some(party),
                Err(error) => {
                    println!("Sauvegarde illisible : {error}. Choisis une nouvelle partie.")
                }
            },
            Some(2) => {
                return menus::setup::create_character(profiles).map(|hero| (hero, Vec::new()));
            }
            Some(3) | None => return None,
            Some(_) => println!("Choisis une option de 1 à 3."),
        }
    }
}

// Enregistre la partie et affiche le résultat si demandé.
fn save_session(hero: &Character, companions: &[Character], announce: bool) {
    match save::save(hero, companions) {
        Ok(()) if announce => println!("Partie sauvegardée dans rpg_combat.sav."),
        Ok(()) => {}
        Err(error) => println!("Échec de la sauvegarde : {error}."),
    }
}

// Propose les activités accessibles depuis l’écran de préparation.
fn choose_mode(hero: &Character, companions: &[Character]) -> Option<GameMode> {
    loop {
        menus::ui::render_page(
            "CARTE",
            "PROCHAINE ÉTAPE",
            Some(hero),
            companions,
            &[
                "1. Voir l'équipe".to_owned(),
                "2. Partir à l'aventure — rencontre aléatoire".to_owned(),
                "3. Entrer dans l'arène — choisir un adversaire".to_owned(),
                "4. Quitter".to_owned(),
            ],
        );
        match menus::ui::read_number("Choix : ") {
            Some(1) => {
                let mut details = vec![format!("Bourse de l'équipe : {} or", hero.gold())];
                for member in std::iter::once(hero).chain(companions.iter()) {
                    let secondary = member
                        .secondary_class()
                        .map(Class::name)
                        .unwrap_or("aucune");
                    let weapon = member
                        .equipped_weapon()
                        .map(combat::Item::name)
                        .unwrap_or("aucune");
                    let armor = member
                        .equipped_armor()
                        .map(combat::Item::name)
                        .unwrap_or("aucune");
                    let accessory = member
                        .equipped_accessory()
                        .map(combat::Item::name)
                        .unwrap_or("aucun");
                    details.push(format!(
                        "{} — {} / {} niv. {}",
                        member.name(),
                        member.class().name(),
                        secondary,
                        member.level()
                    ));
                    details.push(format!(
                        "ATK {} DEF {} VIT {}",
                        member.stats().attack,
                        member.stats().defense,
                        member.stats().speed
                    ));
                    details.push(format!(
                        "Arme {weapon} · Armure {armor} · Accessoire {accessory}"
                    ));
                }
                menus::ui::render_page(
                    "ÉQUIPE",
                    "FICHES DES AVENTURIERS",
                    Some(hero),
                    companions,
                    &details,
                );
                menus::ui::wait_for_enter("Entrée pour revenir à la carte...");
            }
            Some(2) => return Some(GameMode::Adventure),
            Some(3) => return Some(GameMode::Arena),
            Some(4) | None => return None,
            Some(_) => println!("Choisis une option de 1 à 4."),
        }
    }
}

// Demande si le joueur souhaite poursuivre après l’activité.
fn ask_to_continue(mode: GameMode, hero: &Character, companions: &[Character]) -> bool {
    loop {
        let next_action = match mode {
            GameMode::Adventure => "1. Continuer l'aventure (prochain adversaire aléatoire)",
            GameMode::Arena => "1. Choisir un autre combat d'arène",
        };
        menus::ui::render_page(
            "APRÈS LE COMBAT",
            "SUITE DE L'AVENTURE",
            Some(hero),
            companions,
            &[
                next_action.to_owned(),
                "2. Revenir au menu principal".to_owned(),
            ],
        );
        match menus::ui::read_number("Choix : ") {
            Some(1) => return true,
            Some(2) => return false,
            Some(_) => println!("Choisis 1 ou 2."),
            None => return false,
        }
    }
}

#[cfg(test)]
mod tests;
