//! Modèles et règles stables du RPG, sans menus ni entrées terminal.

mod character;
mod class;
mod combat;
mod error;
mod item;
mod items;
pub(crate) mod jobs;
mod rng;
mod skill;
mod stats;
mod status;
mod support_skill;

pub use character::Character;
pub use class::{Class, ClassProfile};
pub use combat::{AttackOutcome, EffectRecipient, SkillEffect, SkillUseResult};
pub use error::CombatError;
pub use item::Item;
pub use items::{ItemCategory, ItemDefinition, item_catalog, item_for_level};
pub use rng::GameRng;
pub use skill::{Skill, SkillKind};
pub use stats::Stats;
pub use status::{ActiveStatus, StatusKind, TurnStatus};
pub use support_skill::SupportSkill;
