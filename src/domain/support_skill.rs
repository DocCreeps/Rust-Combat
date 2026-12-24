use crate::Stats;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupportSkill {
    IronWill,
    CombatInstinct,
    ScholarReserve,
    ElementalFocus,
    DancerGrace,
    Encore,
    MerchantInstinct,
    DeepPockets,
    QuickHands,
    EagleEye,
    Resilience,
    Devotion,
    HerbalWisdom,
    SecondWind,
    PredatorInstinct,
    EvasiveManeuvers,
    RapidAssembly,
    SpareParts,
    WeaponMastery,
    Unyielding,
    AstralReserve,
    ExpandedRecovery,
    ElementalAffinity,
    RitualMastery,
}

impl SupportSkill {
    const ALL: [SupportSkill; 24] = [
        Self::IronWill,
        Self::CombatInstinct,
        Self::ScholarReserve,
        Self::ElementalFocus,
        Self::DancerGrace,
        Self::Encore,
        Self::MerchantInstinct,
        Self::DeepPockets,
        Self::QuickHands,
        Self::EagleEye,
        Self::Resilience,
        Self::Devotion,
        Self::HerbalWisdom,
        Self::SecondWind,
        Self::PredatorInstinct,
        Self::EvasiveManeuvers,
        Self::RapidAssembly,
        Self::SpareParts,
        Self::WeaponMastery,
        Self::Unyielding,
        Self::AstralReserve,
        Self::ExpandedRecovery,
        Self::ElementalAffinity,
        Self::RitualMastery,
    ];

    // Convertit cette classe ou compétence en petit code stockable dans la sauvegarde.
    pub fn save_code(self) -> u8 {
        Self::ALL
            .iter()
            .position(|skill| *skill == self)
            .expect("every support skill is present in SupportSkill::ALL") as u8
    }

    // Reconstruit la classe ou la compétence depuis son code de sauvegarde.
    pub fn from_save_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    // Renvoie le nom affiché de cette compétence de soutien.
    pub fn name(self) -> &'static str {
        match self {
            Self::IronWill => "Volonté de fer",
            Self::CombatInstinct => "Instinct du combat",
            Self::ScholarReserve => "Réserve érudite",
            Self::ElementalFocus => "Concentration élémentaire",
            Self::DancerGrace => "Grâce du danseur",
            Self::Encore => "Rappel",
            Self::MerchantInstinct => "Instinct du marchand",
            Self::DeepPockets => "Bourse profonde",
            Self::QuickHands => "Mains vives",
            Self::EagleEye => "Œil d'aigle",
            Self::Resilience => "Résilience",
            Self::Devotion => "Dévotion",
            Self::HerbalWisdom => "Sagesse des herbes",
            Self::SecondWind => "Second souffle",
            Self::PredatorInstinct => "Instinct du prédateur",
            Self::EvasiveManeuvers => "Pas insaisissable",
            Self::RapidAssembly => "Montage rapide",
            Self::SpareParts => "Pièces de rechange",
            Self::WeaponMastery => "Maîtrise des armes",
            Self::Unyielding => "Inflexible",
            Self::AstralReserve => "Réserve astrale",
            Self::ExpandedRecovery => "Récupération étendue",
            Self::ElementalAffinity => "Affinité élémentaire",
            Self::RitualMastery => "Maîtrise des rituels",
        }
    }

    // Renvoie le niveau auquel cette compétence de soutien se débloque.
    pub fn required_level(self) -> u32 {
        match self {
            Self::IronWill
            | Self::ScholarReserve
            | Self::DancerGrace
            | Self::MerchantInstinct
            | Self::QuickHands
            | Self::Resilience
            | Self::HerbalWisdom
            | Self::PredatorInstinct
            | Self::RapidAssembly
            | Self::WeaponMastery
            | Self::AstralReserve
            | Self::ElementalAffinity => 5,
            _ => 8,
        }
    }

    // Renvoie les statistiques accordées par cette compétence de soutien.
    pub(crate) fn bonus(self) -> Stats {
        match self {
            Self::IronWill => Stats {
                max_hp: 8,
                max_mp: 0,
                attack: 0,
                defense: 2,
                healing: 0,
                speed: 0,
            },
            Self::CombatInstinct => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 3,
                defense: 0,
                healing: 0,
                speed: 0,
            },
            Self::ScholarReserve => Stats {
                max_hp: 0,
                max_mp: 6,
                attack: 0,
                defense: 0,
                healing: 0,
                speed: 0,
            },
            Self::ElementalFocus => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 2,
                defense: 0,
                healing: 2,
                speed: 0,
            },
            Self::DancerGrace => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 0,
                defense: 0,
                healing: 0,
                speed: 2,
            },
            Self::Encore => Stats {
                max_hp: 0,
                max_mp: 3,
                attack: 0,
                defense: 0,
                healing: 0,
                speed: 0,
            },
            Self::MerchantInstinct => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 1,
                defense: 1,
                healing: 0,
                speed: 0,
            },
            Self::DeepPockets => Stats {
                max_hp: 0,
                max_mp: 4,
                attack: 0,
                defense: 0,
                healing: 0,
                speed: 0,
            },
            Self::QuickHands => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 0,
                defense: 0,
                healing: 0,
                speed: 2,
            },
            Self::EagleEye => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 2,
                defense: 0,
                healing: 0,
                speed: 1,
            },
            Self::Resilience => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 0,
                defense: 0,
                healing: 4,
                speed: 0,
            },
            Self::Devotion => Stats {
                max_hp: 8,
                max_mp: 2,
                attack: 0,
                defense: 1,
                healing: 0,
                speed: 0,
            },
            Self::HerbalWisdom => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 0,
                defense: 0,
                healing: 4,
                speed: 0,
            },
            Self::SecondWind => Stats {
                max_hp: 10,
                max_mp: 0,
                attack: 0,
                defense: 1,
                healing: 0,
                speed: 0,
            },
            Self::PredatorInstinct => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 2,
                defense: 0,
                healing: 0,
                speed: 1,
            },
            Self::EvasiveManeuvers => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 0,
                defense: 2,
                healing: 0,
                speed: 1,
            },
            Self::RapidAssembly => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 2,
                defense: 0,
                healing: 0,
                speed: 1,
            },
            Self::SpareParts => Stats {
                max_hp: 0,
                max_mp: 4,
                attack: 0,
                defense: 1,
                healing: 0,
                speed: 0,
            },
            Self::WeaponMastery => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 3,
                defense: 0,
                healing: 0,
                speed: 0,
            },
            Self::Unyielding => Stats {
                max_hp: 8,
                max_mp: 0,
                attack: 0,
                defense: 2,
                healing: 0,
                speed: 0,
            },
            Self::AstralReserve => Stats {
                max_hp: 0,
                max_mp: 8,
                attack: 0,
                defense: 0,
                healing: 0,
                speed: 0,
            },
            Self::ExpandedRecovery => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 0,
                defense: 0,
                healing: 4,
                speed: 0,
            },
            Self::ElementalAffinity => Stats {
                max_hp: 0,
                max_mp: 0,
                attack: 2,
                defense: 0,
                healing: 0,
                speed: 1,
            },
            Self::RitualMastery => Stats {
                max_hp: 0,
                max_mp: 4,
                attack: 0,
                defense: 1,
                healing: 0,
                speed: 0,
            },
        }
    }
}
