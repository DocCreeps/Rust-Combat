//! Catalogue des objets disponibles dans le jeu.

mod catalog;

pub use catalog::{ItemCategory, ItemDefinition, item_catalog, item_for_level};
pub(crate) use catalog::{ItemId, create_item, item_from_code};
