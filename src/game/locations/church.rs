//! Guérison complète et résurrection à l'église.

use combat::Character;

use super::super::menus::ui::render_page;

// Calcule le tarif des soins et des résurrections selon le niveau et les membres K.O.
pub(in crate::game) fn price(hero_level: u32, fallen_members: usize) -> u32 {
    let level = hero_level.max(1);
    20_u32
        .saturating_add(level.saturating_mul(4))
        .saturating_add(
            (fallen_members as u32).saturating_mul(25_u32.saturating_add(level.saturating_mul(8))),
        )
}

// Soigne et ranime les membres sélectionnés après vérification et paiement du tarif.
pub(in crate::game) fn visit(hero: &mut Character, companions: &mut [Character]) {
    let fallen: Vec<_> = std::iter::once(&*hero)
        .chain(companions.iter())
        .filter(|member| !member.is_alive())
        .map(|member| member.name().to_owned())
        .collect();
    let cost = price(hero.level(), fallen.len());
    let needs_recovery = !fallen.is_empty()
        || std::iter::once(&*hero)
            .chain(companions.iter())
            .any(|member| {
                member.hp() < member.stats().max_hp || member.mp() < member.stats().max_mp
            });

    render_page(
        "ÉGLISE",
        "GUÉRISON ET RÉSURRECTION",
        Some(hero),
        companions,
        &[
            "Les soins restaurent les PV et les PM au maximum.".to_owned(),
            format!(
                "Résurrections : {} · Coût du service : {cost} or.",
                fallen.len()
            ),
            if fallen.is_empty() {
                "Aucun membre n'est K.O.".to_owned()
            } else {
                format!("À ranimer : {}.", fallen.join(", "))
            },
        ],
    );

    if !needs_recovery {
        println!("Toute l'équipe est déjà en pleine forme.");
        return;
    }

    match hero.spend_gold(cost) {
        Ok(()) => {
            hero.revive_and_restore();
            for companion in companions {
                companion.revive_and_restore();
            }
            println!(
                "La bénédiction restaure toute l'équipe. {} membre(s) ont été ramené(s) à la vie.",
                fallen.len()
            );
        }
        Err(error) => println!("Impossible de payer les soins : {error}."),
    }
}
