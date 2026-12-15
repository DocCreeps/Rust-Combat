use std::rc::Rc;

use combat::{Character, Class, ClassProfile, GameRng};

mod battle;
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

    'game: while let Some(mode) = choose_mode() {
        loop {
            let enemy = match mode {
                GameMode::Adventure => {
                    world::encounters::random_adventure_enemy(hero.level(), &profiles, &mut rng)
                }
                GameMode::Arena => world::encounters::choose_arena_enemy(hero.level(), &profiles),
            };
            let Some(mut encounter) = enemy else {
                break 'game;
            };
            if !menus::preparation::preparation_menu(&mut hero, &mut companions, &profiles) {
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
                    save_session(&hero, &companions, true);
                    if hero.level() >= 10 && hero.secondary_class().is_none() {
                        println!(
                            "\nNiveau 10 atteint : un métier secondaire est disponible à la Guilde."
                        );
                    }
                    if !ask_to_continue(mode) {
                        break;
                    }
                }
                battle::BattleResult::Defeat => {
                    println!(
                        "\n{} tombe au combat. Son aventure s'arrête ici.",
                        hero.name()
                    );
                    break 'game;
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

fn choose_start(profiles: &[Rc<ClassProfile>]) -> Option<(Character, Vec<Character>)> {
    if !save::exists() {
        println!("RUST COMBAT — Les routes de Valdorne\n");
        println!("Nouvelle partie : choisis un aventurier.\n");
        return menus::setup::create_character(profiles).map(|hero| (hero, Vec::new()));
    }

    loop {
        println!("RUST COMBAT — Les routes de Valdorne\n");
        println!("1. Continuer la partie sauvegardée");
        println!("2. Commencer une nouvelle partie");
        println!("3. Quitter");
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

fn save_session(hero: &Character, companions: &[Character], announce: bool) {
    match save::save(hero, companions) {
        Ok(()) if announce => println!("Partie sauvegardée dans rpg_combat.sav."),
        Ok(()) => {}
        Err(error) => println!("Échec de la sauvegarde : {error}."),
    }
}

fn choose_mode() -> Option<GameMode> {
    loop {
        println!("\nQue veux-tu faire ?");
        println!("1. Partir à l'aventure — adversaires aléatoires");
        println!("2. Entrer dans l'arène — choisir adversaire et niveau");
        println!("3. Quitter");
        match menus::ui::read_number("Choix : ") {
            Some(1) => return Some(GameMode::Adventure),
            Some(2) => return Some(GameMode::Arena),
            Some(3) | None => return None,
            Some(_) => println!("Choisis une option de 1 à 3."),
        }
    }
}

fn ask_to_continue(mode: GameMode) -> bool {
    loop {
        match mode {
            GameMode::Adventure => {
                println!("\n1. Continuer l'aventure (prochain adversaire aléatoire)")
            }
            GameMode::Arena => println!("\n1. Choisir un autre combat d'arène"),
        }
        println!("2. Revenir au menu principal");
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
