//! Récupération partielle et payante de l'équipe.

use combat::{Character, GameRng};

use super::super::menus::ui::render_page;

// Calcule le prix du repos à partir du niveau du héros.
pub(in crate::game) fn price(hero_level: u32) -> u32 {
    10_u32.saturating_add(hero_level.saturating_sub(1).saturating_mul(3))
}

// Rend une part aléatoire des PV et PM manquants d’un membre vivant.
pub(in crate::game) fn recover_member(
    member: &mut Character,
    rng: &mut GameRng,
) -> (u32, u32, i32, i32) {
    let hp_percent = rng.range(25, 50);
    let mp_percent = rng.range(80, 100);
    let (hp, mp) = member.recover_partially(hp_percent, mp_percent);
    (hp_percent, mp_percent, hp, mp)
}

// Fait payer le repos puis récupère partiellement les ressources de l’équipe.
pub(in crate::game) fn visit(
    hero: &mut Character,
    companions: &mut [Character],
    rng: &mut GameRng,
) {
    render_page(
        "AUBERGE",
        "REPOS DU GROUPE",
        Some(hero),
        companions,
        &[format!(
            "La chambre rend 25 à 50 % des PV manquants et 80 à 100 % des PM manquants pour {} or.",
            price(hero.level())
        )],
    );
    let needs_rest = std::iter::once(&*hero)
        .chain(companions.iter())
        .any(|member| {
            member.is_alive()
                && (member.hp() < member.stats().max_hp || member.mp() < member.stats().max_mp)
        });
    if !needs_rest {
        if std::iter::once(&*hero)
            .chain(companions.iter())
            .any(|member| !member.is_alive())
        {
            println!("L'auberge ne ranime pas les K.O. Va à l'église.");
        } else {
            println!("Ton groupe est déjà reposé.");
        }
        return;
    }

    match hero.spend_gold(price(hero.level())) {
        Ok(()) => {
            let (_, _, hero_hp, hero_mp) = recover_member(hero, rng);
            let (companion_hp, companion_mp) = companions
                .iter_mut()
                .map(|member| {
                    let (_, _, hp, mp) = recover_member(member, rng);
                    (hp, mp)
                })
                .fold((0, 0), |total, restored| {
                    (total.0 + restored.0, total.1 + restored.1)
                });
            println!(
                "Repos partiel : +{hero_hp} PV, +{hero_mp} PM; compagnons : +{companion_hp} PV, +{companion_mp} PM."
            );
            if companions.iter().any(|member| !member.is_alive()) || !hero.is_alive() {
                println!("Les K.O. doivent être ranimés à l'église.");
            }
        }
        Err(error) => println!("Impossible : {error}."),
    }
}
