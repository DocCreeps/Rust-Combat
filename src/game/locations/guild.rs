//! Équipement, compétences de soutien, métiers et transfert d'objets.

use combat::{Character, Class, ItemCategory};

use super::super::battle::party::{party_member, party_member_mut, with_party_member_pair_mut};
use super::super::menus::ui::{read_index, read_number, show_items};

pub(in crate::game) fn visit(hero: &mut Character, companions: &mut [Character]) {
    loop {
        println!("\nGuilde — qui veux-tu préparer ?");
        println!("1. {} (toi)", hero.name());
        for (index, companion) in companions.iter().enumerate() {
            println!("{}. {}", index + 2, companion.name());
        }
        let member_count = companions.len() + 1;
        let has_transfer_option = !companions.is_empty();
        let quest_item_owner = (0..member_count).find(|index| {
            party_member(hero, companions, *index)
                .inventory()
                .iter()
                .any(|item| item.category() == ItemCategory::Quest && item.quantity() >= 3)
        });
        if has_transfer_option {
            println!("{}. Transférer un objet entre membres", member_count + 1);
        }
        if quest_item_owner.is_some() {
            println!(
                "{}. Échanger 3 fragments de sceau contre 500 or",
                member_count + usize::from(has_transfer_option) + 1
            );
        }
        let option_count = member_count
            + usize::from(has_transfer_option)
            + usize::from(quest_item_owner.is_some());
        println!("{}. Retour", option_count + 1);
        let Some(choice) = read_index("Membre ou action : ", option_count + 1) else {
            return;
        };
        if choice == option_count {
            return;
        }
        if has_transfer_option && choice == member_count {
            transfer_item_menu(hero, companions);
        } else if let Some(owner_index) = quest_item_owner
            && choice == member_count + usize::from(has_transfer_option)
        {
            exchange_seal_fragments(hero, companions, owner_index);
        } else {
            let member = if choice == 0 {
                &mut *hero
            } else {
                &mut companions[choice - 1]
            };
            guild_member_menu(member);
        }
    }
}

fn exchange_seal_fragments(hero: &mut Character, companions: &mut [Character], owner_index: usize) {
    let owner = party_member_mut(hero, companions, owner_index);
    let Some(item_index) = owner
        .inventory()
        .iter()
        .position(|item| item.category() == ItemCategory::Quest && item.quantity() >= 3)
    else {
        println!("Aucun fragment de sceau à échanger.");
        return;
    };
    if let Err(error) = owner.remove_item_quantity(item_index, 3) {
        println!("Échange impossible : {error}.");
        return;
    }
    hero.gain_gold(500);
    println!("Trois fragments remis à la Guilde. Le groupe reçoit 500 or.");
}

fn transfer_item_menu(hero: &mut Character, companions: &mut [Character]) {
    let party_size = companions.len() + 1;
    println!("\nTransfert — choisis le propriétaire actuel :");
    for index in 0..party_size {
        println!(
            "{}. {}",
            index + 1,
            party_member(hero, companions, index).name()
        );
    }
    println!("{}. Retour", party_size + 1);
    let Some(source_choice) = read_index("Depuis qui ? ", party_size + 1) else {
        return;
    };
    if source_choice == party_size {
        return;
    }

    let source_items: Vec<_> = party_member(hero, companions, source_choice)
        .inventory()
        .iter()
        .enumerate()
        .collect();
    if source_items.is_empty() {
        println!(
            "{} n'a rien dans son sac.",
            party_member(hero, companions, source_choice).name()
        );
        return;
    }
    println!("Objets à transférer :");
    show_items(&source_items);
    println!("{}. Retour", source_items.len() + 1);
    let Some(item_choice) = read_index("Objet : ", source_items.len() + 1) else {
        return;
    };
    if item_choice == source_items.len() {
        return;
    }
    let item_index = source_items[item_choice].0;
    let item_name = source_items[item_choice].1.name().to_owned();

    let recipients: Vec<_> = (0..party_size)
        .filter(|index| *index != source_choice)
        .collect();
    println!("Transférer {item_name} à :");
    for (display_index, recipient_index) in recipients.iter().enumerate() {
        println!(
            "{}. {}",
            display_index + 1,
            party_member(hero, companions, *recipient_index).name()
        );
    }
    println!("{}. Annuler", recipients.len() + 1);
    let Some(recipient_choice) = read_index("Destinataire : ", recipients.len() + 1) else {
        return;
    };
    if recipient_choice == recipients.len() {
        return;
    }
    let recipient_index = recipients[recipient_choice];
    let result = with_party_member_pair_mut(
        hero,
        companions,
        source_choice,
        recipient_index,
        |source, recipient| source.transfer_item_to(recipient, item_index),
    );
    match result {
        Ok(()) => println!("{item_name} transféré."),
        Err(error) => println!("Transfert impossible : {error}."),
    }
}

fn guild_member_menu(member: &mut Character) {
    loop {
        println!(
            "\nPréparation de {} — niveau {} — métier secondaire : {}",
            member.name(),
            member.level(),
            member
                .secondary_class()
                .map(Class::name)
                .unwrap_or("aucune")
        );
        println!("1. Changer d'équipement");
        println!("2. Configurer les compétences de soutien");
        let can_change_secondary = member.level() >= 10;
        if can_change_secondary {
            println!("3. Choisir ou changer le métier secondaire");
        }
        let can_unlock_advanced = Class::ADVANCED.into_iter().any(|job| {
            job.advanced_license()
                .is_some_and(|level| level <= member.level())
                && !member.unlocked_advanced_jobs().contains(&job)
        });
        if can_unlock_advanced {
            println!("4. Débloquer une licence de métier avancé");
            println!("5. Retour à la guilde");
        } else if can_change_secondary {
            println!("4. Retour à la guilde");
        } else {
            println!("3. Retour à la guilde");
        }
        match read_number("Choix : ") {
            Some(1) => equipment_menu(member),
            Some(2) => support_skill_menu(member),
            Some(3) if can_change_secondary => choose_secondary_class(member),
            Some(3) | None if !can_change_secondary => return,
            Some(4) if can_unlock_advanced => advanced_job_license_menu(member),
            Some(4) if can_change_secondary => return,
            Some(5) if can_unlock_advanced => return,
            None => return,
            Some(_) => println!("Choix invalide."),
        }
    }
}

fn equipment_menu(member: &mut Character) {
    loop {
        let items = member.equippable_items();
        if items.is_empty() {
            println!(
                "{} n'a pas d'équipement disponible dans son sac.",
                member.name()
            );
            return;
        }
        println!("Équipement disponible pour {} :", member.name());
        show_items(&items);
        println!("{}. Retour", items.len() + 1);
        let Some(choice) = read_index("Objet à équiper : ", items.len() + 1) else {
            return;
        };
        if choice == items.len() {
            return;
        }
        let item_index = items[choice].0;
        match member.equip_item(item_index) {
            Ok(()) => println!("Équipement changé."),
            Err(error) => println!("Impossible : {error}."),
        }
    }
}

fn support_skill_menu(member: &mut Character) {
    loop {
        let skills = member.unlocked_support_skills().to_vec();
        if skills.is_empty() {
            println!("Aucune compétence de soutien débloquée pour l'instant.");
            return;
        }
        println!(
            "Compétences de soutien équipées : {}/{}",
            member.equipped_support_skills().len(),
            combat::MAX_EQUIPPED_SKILLS
        );
        for (display_index, skill) in skills.iter().enumerate() {
            let status = if member.is_support_skill_equipped(*skill) {
                "équipée"
            } else if member.equipped_support_skills().len() >= combat::MAX_EQUIPPED_SKILLS {
                "emplacements pleins"
            } else {
                "disponible"
            };
            println!("{}. {} — {status}", display_index + 1, skill.name());
        }
        println!("{}. Retour", skills.len() + 1);
        let Some(choice) = read_index(
            "Compétence de soutien à équiper/retirer : ",
            skills.len() + 1,
        ) else {
            return;
        };
        if choice == skills.len() {
            return;
        }
        let support_skill = skills[choice];
        if member.is_support_skill_equipped(support_skill) {
            member.unequip_support_skill(support_skill);
            println!("Compétence de soutien retirée.");
        } else {
            match member.equip_support_skill(support_skill) {
                Ok(()) => println!("Compétence de soutien équipée."),
                Err(error) => println!("Impossible : {error}."),
            }
        }
    }
}

fn choose_secondary_class(character: &mut Character) {
    let mut options: Vec<Class> = Class::BASIC
        .into_iter()
        .filter(|class| *class != character.class())
        .collect();
    options.extend(character.unlocked_advanced_jobs().iter().copied());
    println!("Métiers secondaires pour {} :", character.name());
    for (index, class) in options.iter().enumerate() {
        println!("{}. {}", index + 1, class.name());
    }
    let remove_index = if character.secondary_class().is_some() {
        println!("{}. Retirer le métier secondaire", options.len() + 1);
        Some(options.len())
    } else {
        None
    };
    println!(
        "{}. Retour",
        options.len() + usize::from(remove_index.is_some()) + 1
    );
    let choice_count = options.len() + usize::from(remove_index.is_some()) + 1;
    if let Some(choice) = read_index("Métier secondaire : ", choice_count) {
        if Some(choice) == remove_index {
            match character.change_secondary_class(None) {
                Ok(()) => println!("Classe secondaire retirée."),
                Err(error) => println!("Changement impossible : {error}."),
            }
            return;
        }
        if choice >= options.len() {
            return;
        }
        match character.change_secondary_class(Some(options[choice])) {
            Ok(()) => println!(
                "{} rejoint {} comme métier secondaire.",
                options[choice].name(),
                character.name()
            ),
            Err(error) => println!("Choix impossible : {error}."),
        }
    }
}

fn advanced_job_license_menu(character: &mut Character) {
    let available: Vec<Class> = Class::ADVANCED
        .into_iter()
        .filter(|job| {
            job.advanced_license()
                .is_some_and(|required_level| required_level <= character.level())
                && !character.unlocked_advanced_jobs().contains(job)
        })
        .collect();
    if available.is_empty() {
        println!("Aucune nouvelle licence avancée n'est disponible.");
        return;
    }
    println!("Licences avancées disponibles pour {} :", character.name());
    for (index, job) in available.iter().enumerate() {
        println!("{}. {}", index + 1, job.name());
    }
    println!("{}. Retour", available.len() + 1);
    let Some(choice) = read_index("Licence : ", available.len() + 1) else {
        return;
    };
    if choice == available.len() {
        return;
    }
    match character.unlock_advanced_job(available[choice]) {
        Ok(()) => println!(
            "Licence de {} obtenue. Le métier est maintenant disponible comme secondaire.",
            available[choice].name()
        ),
        Err(error) => println!("Licence impossible à obtenir : {error}."),
    }
}
