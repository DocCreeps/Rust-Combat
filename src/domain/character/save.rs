//! Format de sauvegarde texte, versionné par le module `game::save`.

use std::rc::Rc;

use crate::{Class, ClassProfile, Item, MAX_CHARACTER_LEVEL, SupportSkill};

use super::Character;

impl Character {
    // Convertit les champs du personnage en texte pour les sauvegarder.
    pub fn to_save_record(&self) -> String {
        let advanced = encode_list(
            self.unlocked_advanced_jobs
                .iter()
                .map(|job| job.save_code()),
        );
        let support = encode_list(
            self.equipped_support_skills
                .iter()
                .map(|skill| skill.save_code()),
        );
        let unlocked_support = encode_list(
            self.unlocked_support_skills
                .iter()
                .map(|skill| skill.save_code()),
        );
        let skills = self
            .skills
            .iter()
            .map(|skill| format!("{}:{}", skill.level, skill.uses_toward_next_level))
            .collect::<Vec<_>>()
            .join(",");
        let inventory = self
            .inventory
            .iter()
            .map(|item| format!("{}:{}", item.catalog_id(), item.quantity()))
            .collect::<Vec<_>>()
            .join(",");
        let slot = |item: Option<&Item>| {
            item.map(|item| item.catalog_id().to_string())
                .unwrap_or_else(|| "-".to_owned())
        };
        let secondary = self
            .secondary_class
            .map(|class| class.save_code().to_string())
            .unwrap_or_else(|| "-".to_owned());

        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.name,
            self.class().save_code(),
            self.level,
            self.experience,
            self.gold,
            self.hp,
            self.mp,
            secondary,
            advanced,
            unlocked_support,
            support,
            skills,
            inventory,
            slot(self.weapon.as_ref()),
            slot(self.armor.as_ref()),
            slot(self.accessory.as_ref()),
        )
    }

    // Analyse une ligne de sauvegarde et reconstruit un personnage, ou renvoie une erreur.
    pub fn from_save_record(record: &str) -> Result<Self, String> {
        let fields: Vec<_> = record.trim_end().split('|').collect();
        if fields.len() != 16 || fields[0].is_empty() || fields[0].contains('|') {
            return Err("fiche de personnage invalide".to_owned());
        }
        let class_code = parse::<u8>(fields[1], "classe")?;
        let class = Class::from_save_code(class_code)
            .ok_or_else(|| "classe inconnue dans la sauvegarde".to_owned())?;
        if !Class::BASIC.contains(&class) {
            return Err("un personnage principal doit avoir une classe de base".to_owned());
        }
        let level = parse::<u32>(fields[2], "niveau")?;
        if !(1..=MAX_CHARACTER_LEVEL).contains(&level) {
            return Err("niveau de personnage invalide".to_owned());
        }
        let experience = parse::<u32>(fields[3], "expérience")?;
        if level == MAX_CHARACTER_LEVEL && experience != 0 {
            return Err("un personnage au niveau maximum ne garde pas d'XP".to_owned());
        }
        let gold = parse::<u32>(fields[4], "or")?;
        let hp = parse::<i32>(fields[5], "PV")?;
        let mp = parse::<i32>(fields[6], "PM")?;
        if hp < 0 || mp < 0 {
            return Err("ressources négatives dans la sauvegarde".to_owned());
        }

        let mut character = Self::new(fields[0], Rc::new(ClassProfile::new(class)));
        while character.level() < level {
            let needed = character.experience_to_next_level();
            character.gain_experience(needed);
        }
        if experience >= character.experience_to_next_level() && level < MAX_CHARACTER_LEVEL {
            return Err("expérience incohérente avec le niveau".to_owned());
        }
        character.gain_experience(experience);
        character.gold = gold;

        for code in decode_list(fields[8], "licences")? {
            let job = Class::from_save_code(code)
                .ok_or_else(|| "licence inconnue dans la sauvegarde".to_owned())?;
            character
                .unlock_advanced_job(job)
                .map_err(|error| error.to_string())?;
        }
        if fields[7] != "-" {
            let code = parse::<u8>(fields[7], "métier secondaire")?;
            let secondary = Class::from_save_code(code)
                .ok_or_else(|| "métier secondaire inconnu".to_owned())?;
            character
                .change_secondary_class(Some(secondary))
                .map_err(|error| error.to_string())?;
        }
        for code in decode_list(fields[9], "compétences de soutien apprises")? {
            let skill = SupportSkill::from_save_code(code)
                .ok_or_else(|| "compétence de soutien inconnue".to_owned())?;
            if skill.required_level() > character.level {
                return Err("compétence de soutien incompatible avec le niveau".to_owned());
            }
            if !character.unlocked_support_skills.contains(&skill) {
                character.unlocked_support_skills.push(skill);
            }
        }
        for code in decode_list(fields[10], "compétences de soutien équipées")? {
            let skill = SupportSkill::from_save_code(code)
                .ok_or_else(|| "compétence de soutien inconnue".to_owned())?;
            character
                .equip_support_skill(skill)
                .map_err(|error| error.to_string())?;
        }

        let skill_states: Vec<_> = fields[11].split(',').collect();
        if skill_states.len() != character.skills.len() {
            return Err("progression des compétences invalide".to_owned());
        }
        for (skill, state) in character.skills.iter_mut().zip(skill_states) {
            let (rank, uses) = state
                .split_once(':')
                .ok_or_else(|| "rang de compétence invalide".to_owned())?;
            let rank = parse::<u8>(rank, "rang de compétence")?;
            let uses = parse::<u8>(uses, "utilisations de compétence")?;
            if !(1..=10).contains(&rank)
                || (rank == 10 && uses != 0)
                || (rank < 10 && uses >= rank * 2 + 3)
            {
                return Err("progression de compétence hors limites".to_owned());
            }
            skill.level = rank;
            skill.uses_toward_next_level = uses;
        }

        for item_record in split_non_empty(fields[12]) {
            let (id, quantity) = item_record
                .split_once(':')
                .ok_or_else(|| "pile d'objets invalide".to_owned())?;
            let id = parse::<u8>(id, "identifiant d'objet")?;
            let quantity = parse::<u32>(quantity, "quantité d'objet")?;
            if quantity == 0 || quantity > 1_000_000 {
                return Err("quantité d'objet hors limites".to_owned());
            }
            let item = Item::from_catalog_id(id)
                .ok_or_else(|| "objet inconnu dans la sauvegarde".to_owned())?
                .with_quantity(quantity);
            if !item.is_stackable() && quantity != 1 {
                return Err("objet non empilable avec une quantité invalide".to_owned());
            }
            character.add_item(item);
        }

        character.equip_saved_item(fields[13], ItemSlot::Weapon)?;
        character.equip_saved_item(fields[14], ItemSlot::Armor)?;
        character.equip_saved_item(fields[15], ItemSlot::Accessory)?;
        let stats = character.stats();
        character.hp = hp.min(stats.max_hp);
        character.mp = mp.min(stats.max_mp);
        Ok(character)
    }

    // Retrouve un objet sauvegardé et le replace dans son emplacement d’équipement.
    fn equip_saved_item(&mut self, field: &str, slot: ItemSlot) -> Result<(), String> {
        if field == "-" {
            return Ok(());
        }
        let code = parse::<u8>(field, "équipement")?;
        let item = Item::from_catalog_id(code)
            .ok_or_else(|| "objet équipé inconnu dans la sauvegarde".to_owned())?;
        self.add_item(item);
        let position = self.inventory.len() - 1;
        self.equip_item(position)
            .map_err(|error| error.to_string())?;
        let equipped = match slot {
            ItemSlot::Weapon => self.weapon.as_ref(),
            ItemSlot::Armor => self.armor.as_ref(),
            ItemSlot::Accessory => self.accessory.as_ref(),
        };
        if equipped.is_some_and(|item| item.catalog_id() == code) {
            Ok(())
        } else {
            Err("objet rangé dans le mauvais emplacement".to_owned())
        }
    }
}

#[derive(Clone, Copy)]
enum ItemSlot {
    Weapon,
    Armor,
    Accessory,
}

// Convertit une liste de codes en texte compact pour la sauvegarde.
fn encode_list(values: impl Iterator<Item = u8>) -> String {
    let encoded = values
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(",");
    if encoded.is_empty() {
        "-".to_owned()
    } else {
        encoded
    }
}

// Convertit le texte sauvegardé en liste de codes ou signale un format invalide.
fn decode_list(field: &str, label: &str) -> Result<Vec<u8>, String> {
    if field == "-" || field.is_empty() {
        return Ok(Vec::new());
    }
    field
        .split(',')
        .map(|value| parse::<u8>(value, label))
        .collect()
}

// Découpe le champ sauvegardé et ignore les éléments vides.
fn split_non_empty(field: &str) -> impl Iterator<Item = &str> {
    field.split(',').filter(|value| !value.is_empty())
}

// Analyse un champ texte dans le type demandé et décrit l’erreur en cas d’échec.
fn parse<T: std::str::FromStr>(field: &str, label: &str) -> Result<T, String> {
    field
        .parse()
        .map_err(|_| format!("valeur invalide pour {label}"))
}
