//! Façade publique du modèle et des règles du RPG.
//!
//! Les modèles sont rangés par concept; l'interface terminal vit dans `game/`.

mod domain;

pub(crate) use domain::jobs;
pub use domain::{
    ActiveStatus, AttackOutcome, Character, Class, ClassProfile, CombatError, EffectRecipient,
    GameRng, Item, ItemCategory, ItemDefinition, Skill, SkillEffect, SkillKind, SkillUseResult,
    Stats, StatusKind, SupportSkill, TurnStatus, item_catalog, item_for_level,
};

pub const MAX_EQUIPPED_SKILLS: usize = 4;
pub const MAX_CHARACTER_LEVEL: u32 = 100;

/// XP de groupe accordée à chaque membre après une victoire.
pub fn experience_reward(enemy_level: u32) -> u32 {
    25 + enemy_level * 18
}

#[cfg(test)]
mod tests;
