//! Achats pour un membre choisi, à partir du catalogue partagé des objets.

use combat::{Character, ItemDefinition, item_catalog};

use super::super::battle::party::{party_member, party_member_mut};
use super::super::menus::ui::{read_index, render_page};

// Filtre le catalogue pour ne montrer que les objets accessibles au groupe.
fn unlocked_offers(hero: &Character) -> Vec<ItemDefinition> {
    item_catalog()
        .iter()
        .copied()
        .filter(|item| item.sold_in_shop() && item.required_level() <= hero.level())
        .collect()
}

// Affiche la boutique et achète l’article choisi pour un membre éligible.
pub(in crate::game) fn visit(hero: &mut Character, companions: &mut [Character]) {
    loop {
        let offers = unlocked_offers(hero);
        if offers.is_empty() {
            render_page(
                "BOUTIQUE",
                "ARTICLES",
                Some(hero),
                companions,
                &["Aucun article n'est encore débloqué à ton niveau.".to_owned()],
            );
            return;
        }
        let mut content = vec![format!("Bourse : {} or", hero.gold())];
        for (index, offer) in offers.iter().enumerate() {
            let affordability = if hero.gold() < offer.price() {
                " — or insuffisant"
            } else {
                ""
            };
            content.push(format!(
                "{}. {} — {} or · {}{affordability}",
                index + 1,
                offer.name(),
                offer.price(),
                offer.effect_summary()
            ));
        }
        content.push(format!("{}. Retour", offers.len() + 1));
        render_page("BOUTIQUE", "ACHATS", Some(hero), companions, &content);
        let Some(choice) = read_index("Achat : ", offers.len() + 1) else {
            return;
        };
        if choice == offers.len() {
            return;
        }

        let offer = offers[choice];
        let eligible_recipients: Vec<_> = (0..=companions.len())
            .filter(|index| {
                offer.category() == combat::ItemCategory::Revival
                    || party_member(hero, companions, *index).level() >= offer.required_level()
            })
            .collect();
        let mut recipients = vec![format!("Acheter {} pour qui ?", offer.name())];
        for (display_index, recipient_index) in eligible_recipients.iter().enumerate() {
            let member = party_member(hero, companions, *recipient_index);
            recipients.push(format!(
                "{}. {} — niveau {}",
                display_index + 1,
                member.name(),
                member.level()
            ));
        }
        recipients.push(format!("{}. Annuler", eligible_recipients.len() + 1));
        render_page(
            "BOUTIQUE",
            "ACHAT POUR UN MEMBRE",
            Some(hero),
            companions,
            &recipients,
        );
        let Some(recipient_choice) = read_index("Destinataire : ", eligible_recipients.len() + 1)
        else {
            return;
        };
        if recipient_choice == eligible_recipients.len() {
            continue;
        }
        let recipient_index = eligible_recipients[recipient_choice];
        let item = offer.create_item();
        match hero.spend_gold(offer.price()) {
            Ok(()) => {
                party_member_mut(hero, companions, recipient_index).add_item(item);
                println!(
                    "{} ajouté à l'inventaire de {}.",
                    offer.name(),
                    party_member(hero, companions, recipient_index).name()
                );
            }
            Err(error) => println!("Achat impossible : {error}."),
        }
    }
}
