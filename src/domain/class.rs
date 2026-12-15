use crate::{Stats, SupportSkill, jobs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Warrior,
    Cleric,
    Dancer,
    Merchant,
    Scholar,
    Thief,
    Apothecary,
    Hunter,
    Inventor,
    Armsmaster,
    Arcanist,
    Conjurer,
}

impl Class {
    pub const BASIC: [Class; 8] = [
        Self::Warrior,
        Self::Cleric,
        Self::Dancer,
        Self::Merchant,
        Self::Scholar,
        Self::Thief,
        Self::Apothecary,
        Self::Hunter,
    ];
    pub const ADVANCED: [Class; 4] = [
        Self::Inventor,
        Self::Armsmaster,
        Self::Arcanist,
        Self::Conjurer,
    ];
    pub const ALL: [Class; 12] = [
        Self::Warrior,
        Self::Cleric,
        Self::Dancer,
        Self::Merchant,
        Self::Scholar,
        Self::Thief,
        Self::Apothecary,
        Self::Hunter,
        Self::Inventor,
        Self::Armsmaster,
        Self::Arcanist,
        Self::Conjurer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Warrior => "Épéiste",
            Self::Cleric => "Prêtre",
            Self::Dancer => "Danseur",
            Self::Merchant => "Marchand",
            Self::Scholar => "Érudit",
            Self::Thief => "Voleur",
            Self::Apothecary => "Apothicaire",
            Self::Hunter => "Chasseur",
            Self::Inventor => "Inventeur",
            Self::Armsmaster => "Maître d'armes",
            Self::Arcanist => "Mage",
            Self::Conjurer => "Chaman",
        }
    }

    pub fn save_code(self) -> u8 {
        Self::ALL
            .iter()
            .position(|class| *class == self)
            .expect("every class is present in Class::ALL") as u8
    }

    pub fn from_save_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    pub fn is_advanced(self) -> bool {
        Self::ADVANCED.contains(&self)
    }

    pub fn advanced_license(self) -> Option<u32> {
        match self {
            Self::Inventor => Some(12),
            Self::Armsmaster => Some(16),
            Self::Arcanist => Some(20),
            Self::Conjurer => Some(24),
            _ => None,
        }
    }

    pub fn support_skills(self) -> &'static [SupportSkill] {
        jobs::support_skills(self)
    }
}

/// Données immuables propres à une classe, partagées avec `Rc`.
#[derive(Debug)]
pub struct ClassProfile {
    pub(crate) class: Class,
    pub(crate) starting_stats: Stats,
}

impl ClassProfile {
    pub fn new(class: Class) -> Self {
        Self {
            class,
            starting_stats: jobs::starting_stats(class),
        }
    }

    pub fn class(&self) -> Class {
        self.class
    }
}
