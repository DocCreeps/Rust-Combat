//! Repos payant de toute l'équipe.

use combat::Character;

pub(in crate::game) fn price(hero_level: u32) -> u32 {
    10_u32.saturating_add(hero_level.saturating_sub(1).saturating_mul(3))
}

pub(in crate::game) fn visit(hero: &mut Character, companions: &mut [Character]) {
    let needs_rest = hero.hp() < hero.stats().max_hp
        || hero.mp() < hero.stats().max_mp
        || companions.iter().any(|member| {
            !member.is_alive()
                || member.hp() < member.stats().max_hp
                || member.mp() < member.stats().max_mp
        });
    if !needs_rest {
        println!("Ton groupe est déjà reposé.");
        return;
    }

    match hero.spend_gold(price(hero.level())) {
        Ok(()) => {
            let (hero_hp, hero_mp) = hero.rest();
            let (companion_hp, companion_mp) = companions
                .iter_mut()
                .map(Character::rest)
                .fold((0, 0), |total, restored| {
                    (total.0 + restored.0, total.1 + restored.1)
                });
            println!(
                "Repos du groupe : +{hero_hp} HP, +{hero_mp} MP; compagnons : +{companion_hp} HP, +{companion_mp} MP."
            );
        }
        Err(error) => println!("Impossible : {error}."),
    }
}
