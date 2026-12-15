//! Achats pour un membre choisi, à partir du catalogue partagé des objets.

use combat::{Character, ItemDefinition, item_catalog};

use super::super::battle::party::{party_member, party_member_mut};
use super::super::menus::ui::read_index;

fn unlocked_offers(hero: &Character) -> Vec<ItemDefinition> {
    item_catalog()
        .iter()
        .copied()
        .filter(|item| item.sold_in_shop() && item.required_level() <= hero.level())
        .collect()
}

pub(in crate::game) fn visit(hero: &mut Character, companions: &mut [Character]) {
    loop {
        let offers = unlocked_offers(hero);
        if offers.is_empty() {
            println!("Aucun article n'est encore débloqué à ton niveau.");
            return;
        }
        println!("\nBoutique — {} or", hero.gold());
        for (index, offer) in offers.iter().enumerate() {
            let affordability = if hero.gold() < offer.price() {
                " — or insuffisant"
            } else {
                ""
            };
            println!(
                "{}. {} — {} or{affordability}",
                index + 1,
                offer.name(),
                offer.price()
            );
        }
        println!("{}. Retour", offers.len() + 1);
        let Some(choice) = read_index("Achat : ", offers.len() + 1) else {
            return;
        };
        if choice == offers.len() {
            return;
        }

        let offer = offers[choice];
        let eligible_recipients: Vec<_> = (0..=companions.len())
            .filter(|index| {
                party_member(hero, companions, *index).level() >= offer.required_level()
            })
            .collect();
        println!("Acheter {} pour qui ?", offer.name());
        for (display_index, recipient_index) in eligible_recipients.iter().enumerate() {
            let member = party_member(hero, companions, *recipient_index);
            println!(
                "{}. {} — niveau {}",
                display_index + 1,
                member.name(),
                member.level()
            );
        }
        println!("{}. Annuler", eligible_recipients.len() + 1);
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
