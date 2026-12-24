use std::fmt;

use crate::Class;

#[derive(Debug, PartialEq, Eq)]
pub enum CombatError {
    InvalidIndex,
    NotEquipable,
    NotConsumable,
    NotEnoughMana,
    NotEnoughGold,
    SkillAlreadyUsed,
    NotAnAdvancedJob,
    AdvancedJobAlreadyUnlocked,
    AdvancedJobLocked { required_level: u32 },
    AdvancedJobLicenseRequired,
    NotHealingSkill,
    NotSupportSkill,
    SkillJobUnavailable { job: Class },
    TargetUnavailable,
    SkillSlotsFull,
    SkillAlreadyEquipped,
    SkillLocked { required_level: u32 },
    SupportSkillLocked { required_level: u32 },
    SecondaryClassLocked,
    PrimaryClassCannotBeSecondary,
    ItemLevelLocked { required_level: u32 },
    ResourceAlreadyFull,
    NoMatchingStatus,
    NotEnoughItems,
}

impl fmt::Display for CombatError {
    // Écrit le message d’erreur dans le formateur fourni par Rust.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidIndex => "choix invalide",
            Self::NotEquipable => "cet objet ne peut pas être équipé",
            Self::NotConsumable => "cet objet ne peut pas être consommé",
            Self::NotEnoughMana => "pas assez de mana",
            Self::NotEnoughGold => "pas assez d'or",
            Self::SkillAlreadyUsed => "cette compétence a déjà été utilisée pendant ce combat",
            Self::NotAnAdvancedJob => "ce métier ne nécessite pas de licence avancée",
            Self::AdvancedJobAlreadyUnlocked => "cette licence est déjà débloquée",
            Self::AdvancedJobLocked { required_level } => {
                return write!(formatter, "licence disponible au niveau {required_level}");
            }
            Self::AdvancedJobLicenseRequired => "cette licence doit être obtenue à la Guilde",
            Self::NotHealingSkill => "cette compétence ne peut pas soigner un allié",
            Self::NotSupportSkill => "cette compétence ne peut pas soutenir un allié",
            Self::SkillJobUnavailable { job } => {
                return write!(formatter, "le métier {} n'est pas actif", job.name());
            }
            Self::TargetUnavailable => "cette cible ne peut pas recevoir cet effet",
            Self::SkillSlotsFull => {
                "les quatre emplacements de compétence de soutien sont déjà occupés"
            }
            Self::SkillAlreadyEquipped => "cette compétence est déjà équipée",
            Self::SkillLocked { required_level } => {
                return write!(formatter, "compétence débloquée au niveau {required_level}");
            }
            Self::SupportSkillLocked { required_level } => {
                return write!(
                    formatter,
                    "compétence de soutien débloquée au niveau {required_level}"
                );
            }
            Self::SecondaryClassLocked => "le métier secondaire se débloque au niveau 10",
            Self::PrimaryClassCannotBeSecondary => {
                "le métier principal ne peut pas aussi être son métier secondaire"
            }
            Self::ItemLevelLocked { required_level } => {
                return write!(formatter, "objet disponible au niveau {required_level}");
            }
            Self::ResourceAlreadyFull => "les PV et les PM sont déjà au maximum",
            Self::NoMatchingStatus => "aucun effet correspondant à soigner",
            Self::NotEnoughItems => "quantité insuffisante dans l'inventaire",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for CombatError {}
