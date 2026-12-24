use std::rc::Rc;

use super::item::ItemKind;
use crate::{Class, ClassProfile, Item, MAX_CHARACTER_LEVEL, Skill, Stats, SupportSkill, jobs};

mod combat;
mod inventory;
mod progression;
mod save;
mod skills;
mod status;
#[derive(Debug)]
pub struct Character {
    name: String,
    profile: Rc<ClassProfile>,
    level: u32,
    experience: u32,
    gold: u32,
    stats: Stats,
    hp: i32,
    mp: i32,
    secondary_class: Option<Class>,
    unlocked_advanced_jobs: Vec<Class>,
    skills: Vec<Skill>,
    unlocked_support_skills: Vec<SupportSkill>,
    equipped_support_skills: Vec<SupportSkill>,
    inventory: Vec<Item>,
    weapon: Option<Item>,
    armor: Option<Item>,
    accessory: Option<Item>,
    guarding: bool,
    guard_reduction_percent: u8,
    protecting_party: bool,
    marked_bonus_percent: u8,
    status: Option<crate::ActiveStatus>,
}
impl Character {
    // Crée un personnage de niveau 1 et partage son profil de classe avec `Rc`.
    pub fn new(name: impl Into<String>, profile: Rc<ClassProfile>) -> Self {
        let stats = profile.starting_stats;
        let skills = Class::ALL.into_iter().flat_map(jobs::skill_book).collect();

        Self {
            name: name.into(),
            profile,
            level: 1,
            experience: 0,
            gold: 0,
            stats,
            hp: stats.max_hp,
            mp: stats.max_mp,
            secondary_class: None,
            unlocked_advanced_jobs: Vec::new(),
            skills,
            unlocked_support_skills: Vec::new(),
            equipped_support_skills: Vec::new(),
            inventory: Vec::new(),
            weapon: None,
            armor: None,
            accessory: None,
            guarding: false,
            guard_reduction_percent: 0,
            protecting_party: false,
            marked_bonus_percent: 0,
            status: None,
        }
    }

    /// Construit un combattant avec le niveau et les statistiques de son modèle.
    pub fn new_with_stats(
        name: impl Into<String>,
        profile: Rc<ClassProfile>,
        level: u32,
        stats: Stats,
    ) -> Self {
        let mut character = Self::new(name, profile);
        character.level = level.clamp(1, MAX_CHARACTER_LEVEL);
        character.stats = stats;
        character.hp = stats.max_hp;
        character.mp = stats.max_mp;
        character
    }

    // Prête le nom du personnage sans copier la chaîne de caractères.
    pub fn name(&self) -> &str {
        &self.name
    }

    // Renvoie le métier principal du personnage.
    pub fn class(&self) -> Class {
        self.profile.class
    }

    // Renvoie le métier secondaire, ou `None` si aucun n’est choisi.
    pub fn secondary_class(&self) -> Option<Class> {
        self.secondary_class
    }

    // Vérifie si la classe demandée est le métier principal ou secondaire du personnage.
    pub fn has_class(&self, class: Class) -> bool {
        self.class() == class || self.secondary_class == Some(class)
    }

    // Renvoie la valeur de « hp » sans modifier le personnage.
    pub fn hp(&self) -> i32 {
        self.hp
    }

    // Renvoie la valeur de « mp » sans modifier le personnage.
    pub fn mp(&self) -> i32 {
        self.mp
    }

    // Indique si les PV sont supérieurs à zéro.
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    // Indique si le personnage est actuellement en garde.
    pub fn is_guarding(&self) -> bool {
        self.guarding
    }

    // Indique si le personnage est marqué par un effet qui augmente les dégâts reçus.
    pub fn is_marked(&self) -> bool {
        self.marked_bonus_percent > 0
    }

    /// Les effets de combat et les limites « une fois par combat » sont réinitialisés ici.

    pub fn clear_combat_effects(&mut self) {
        self.guarding = false;
        self.guard_reduction_percent = 0;
        self.protecting_party = false;
        self.marked_bonus_percent = 0;
        self.clear_status();
        for skill in &mut self.skills {
            skill.used_this_battle = false;
        }
    }

    // Calcule les statistiques effectives en ajoutant les bonus du métier secondaire, des passifs et de l’équipement.
    pub fn stats(&self) -> Stats {
        let mut current = self.stats;
        if let Some(secondary_class) = self.secondary_class {
            let secondary_stats = ClassProfile::new(secondary_class).starting_stats;
            current.add_portion(secondary_stats, 20);
        }
        for support_skill in &self.equipped_support_skills {
            current.add(support_skill.bonus());
        }
        if let Some(Item {
            kind: ItemKind::Weapon { attack },
            ..
        }) = &self.weapon
        {
            current.attack += attack;
        }
        if let Some(Item {
            kind: ItemKind::Armor { defense },
            ..
        }) = &self.armor
        {
            current.defense += defense;
        }
        if let Some(Item {
            kind: ItemKind::Accessory { bonus },
            ..
        }) = &self.accessory
        {
            current.add(*bonus);
        }
        current
    }
}
