//! Équipement, compétences de soutien, métiers et transfert d'objets.

use combat::{Character, Class, ItemCategory};

use super::super::battle::party::{party_member, party_member_mut, with_party_member_pair_mut};
use super::super::menus::ui::{read_index, read_number, render_page};

// Ouvre les services de la guilde pour équiper, configurer et gérer les membres.
pub(in crate::game) fn visit(hero: &mut Character, companions: &mut [Character]) {
    loop {
        let mut content = vec![format!("1. {} (héros)", hero.name())];
        for (index, companion) in companions.iter().enumerate() {
            content.push(format!("{}. {}", index + 2, companion.name()));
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
            content.push(format!(
                "{}. Transférer un objet entre membres",
                member_count + 1
            ));
        }
        if quest_item_owner.is_some() {
            content.push(format!(
                "{}. Échanger 3 fragments de sceau contre 500 or",
                member_count + usize::from(has_transfer_option) + 1
            ));
        }
        let option_count = member_count
            + usize::from(has_transfer_option)
            + usize::from(quest_item_owner.is_some());
        content.push(format!("{}. Retour", option_count + 1));
        render_page(
            "GUILDE",
            "GESTION DE L'ÉQUIPE",
            Some(hero),
            companions,
            &content,
        );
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

// Échange les fragments de sceau contre de l’or pour le membre sélectionné.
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

// Permet de déplacer un objet entre le héros et ses compagnons.
fn transfer_item_menu(hero: &mut Character, companions: &mut [Character]) {
    let party_size = companions.len() + 1;
    let mut owners = vec!["Choisis le propriétaire actuel :".to_owned()];
    for index in 0..party_size {
        owners.push(format!(
            "{}. {}",
            index + 1,
            party_member(hero, companions, index).name()
        ));
    }
    owners.push(format!("{}. Retour", party_size + 1));
    render_page("GUILDE", "TRANSFERT", Some(hero), companions, &owners);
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
        render_page(
            "GUILDE",
            "TRANSFERT",
            Some(hero),
            companions,
            &[format!(
                "{} n'a rien dans son sac.",
                party_member(hero, companions, source_choice).name()
            )],
        );
        return;
    }
    let mut item_lines = vec!["Choisis un objet à transférer :".to_owned()];
    item_lines.extend(source_items.iter().enumerate().map(|(index, (_, item))| {
        format!(
            "{}. {} ×{} — {}",
            index + 1,
            item.name(),
            item.quantity(),
            item.category().label()
        )
    }));
    item_lines.push(format!("{}. Retour", source_items.len() + 1));
    render_page("GUILDE", "TRANSFERT", Some(hero), companions, &item_lines);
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
    let mut recipient_lines = vec![format!("Transférer {item_name} à :")];
    for (display_index, recipient_index) in recipients.iter().enumerate() {
        recipient_lines.push(format!(
            "{}. {}",
            display_index + 1,
            party_member(hero, companions, *recipient_index).name()
        ));
    }
    recipient_lines.push(format!("{}. Annuler", recipients.len() + 1));
    render_page(
        "GUILDE",
        "TRANSFERT",
        Some(hero),
        companions,
        &recipient_lines,
    );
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

// Affiche les actions de guilde disponibles pour un membre.
fn guild_member_menu(member: &mut Character) {
    loop {
        let secondary = member
            .secondary_class()
            .map(Class::name)
            .unwrap_or("aucune");
        let mut content = vec![format!("Métier secondaire : {secondary}")];
        content.push("1. Changer d'équipement".to_owned());
        content.push("2. Configurer les compétences de soutien".to_owned());
        let can_change_secondary = member.level() >= 10;
        if can_change_secondary {
            content.push("3. Choisir ou changer le métier secondaire".to_owned());
        }
        let can_unlock_advanced = Class::ADVANCED.into_iter().any(|job| {
            job.advanced_license()
                .is_some_and(|level| level <= member.level())
                && !member.unlocked_advanced_jobs().contains(&job)
        });
        if can_unlock_advanced {
            content.push("4. Débloquer une licence de métier avancé".to_owned());
            content.push("5. Retour à la guilde".to_owned());
        } else if can_change_secondary {
            content.push("4. Retour à la guilde".to_owned());
        } else {
            content.push("3. Retour à la guilde".to_owned());
        }
        render_page("GUILDE", "FICHE DU MEMBRE", Some(member), &[], &content);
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

// Affiche et modifie les armes, armures et accessoires équipés.
fn equipment_menu(member: &mut Character) {
    loop {
        let items = member.equippable_items();
        if items.is_empty() {
            render_page(
                "GUILDE",
                "CHANGER D'ÉQUIPEMENT",
                Some(member),
                &[],
                &["Aucun équipement disponible dans son sac.".to_owned()],
            );
            return;
        }
        let mut content: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(index, (_, item))| {
                format!(
                    "{}. {} ×{} — {}",
                    index + 1,
                    item.name(),
                    item.quantity(),
                    item.category().label()
                )
            })
            .collect();
        content.push(format!("{}. Retour", items.len() + 1));
        render_page(
            "GUILDE",
            "CHANGER D'ÉQUIPEMENT",
            Some(member),
            &[],
            &content,
        );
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

// Permet d’équiper ou retirer les compétences de soutien du personnage.
fn support_skill_menu(member: &mut Character) {
    loop {
        let skills = member.unlocked_support_skills().to_vec();
        if skills.is_empty() {
            render_page(
                "GUILDE",
                "COMPÉTENCES DE SOUTIEN",
                Some(member),
                &[],
                &["Aucune compétence de soutien débloquée.".to_owned()],
            );
            return;
        }
        let mut content = vec![format!(
            "Emplacements équipés : {}/{}",
            member.equipped_support_skills().len(),
            combat::MAX_EQUIPPED_SKILLS
        )];
        for (display_index, skill) in skills.iter().enumerate() {
            let status = if member.is_support_skill_equipped(*skill) {
                "équipée"
            } else if member.equipped_support_skills().len() >= combat::MAX_EQUIPPED_SKILLS {
                "emplacements pleins"
            } else {
                "disponible"
            };
            content.push(format!(
                "{}. {} — {status}",
                display_index + 1,
                skill.name()
            ));
        }
        content.push(format!("{}. Retour", skills.len() + 1));
        render_page(
            "GUILDE",
            "COMPÉTENCES DE SOUTIEN",
            Some(member),
            &[],
            &content,
        );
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

// Vérifie les licences puis change le métier secondaire choisi.
fn choose_secondary_class(character: &mut Character) {
    let mut options: Vec<Class> = Class::BASIC
        .into_iter()
        .filter(|class| *class != character.class())
        .collect();
    options.extend(character.unlocked_advanced_jobs().iter().copied());
    let mut content: Vec<_> = options
        .iter()
        .enumerate()
        .map(|(index, class)| format!("{}. {}", index + 1, class.name()))
        .collect();
    let remove_index = if character.secondary_class().is_some() {
        content.push(format!(
            "{}. Retirer le métier secondaire",
            options.len() + 1
        ));
        Some(options.len())
    } else {
        None
    };
    content.push(format!(
        "{}. Retour",
        options.len() + usize::from(remove_index.is_some()) + 1
    ));
    render_page(
        "GUILDE",
        "MÉTIER SECONDAIRE",
        Some(character),
        &[],
        &content,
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

// Achète ou débloque la licence d’un métier avancé accessible.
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
        render_page(
            "GUILDE",
            "LICENCES AVANCÉES",
            Some(character),
            &[],
            &["Aucune nouvelle licence disponible.".to_owned()],
        );
        return;
    }
    let mut content: Vec<_> = available
        .iter()
        .enumerate()
        .map(|(index, job)| format!("{}. {}", index + 1, job.name()))
        .collect();
    content.push(format!("{}. Retour", available.len() + 1));
    render_page(
        "GUILDE",
        "LICENCES AVANCÉES",
        Some(character),
        &[],
        &content,
    );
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
