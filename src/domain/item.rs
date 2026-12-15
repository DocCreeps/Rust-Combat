use super::items::{ItemCategory, ItemId, create_item, item_for_level, item_from_code};
use crate::StatusKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemKind {
    Weapon { attack: i32 },
    Armor { defense: i32 },
    Accessory { bonus: crate::Stats },
    HealthPotion { healing: i32 },
    ManaPotion { mana: i32 },
    Remedy { cures: StatusKind },
    QuestMaterial,
}

/// Un objet appartient à un seul inventaire, équipement ou magasin à la fois.
#[derive(Debug)]
pub struct Item {
    pub(crate) id: u8,
    pub(crate) name: String,
    pub(crate) kind: ItemKind,
    pub(crate) category: ItemCategory,
    pub(crate) required_level: u32,
    pub(crate) quantity: u32,
}

impl Item {
    pub fn starter_weapon() -> Self {
        create_item(ItemId::StarterWeapon)
    }

    pub fn iron_sword() -> Self {
        create_item(ItemId::IronSword)
    }

    pub fn steel_sword() -> Self {
        create_item(ItemId::SteelSword)
    }

    pub fn mithril_sword() -> Self {
        create_item(ItemId::MithrilSword)
    }

    pub fn runic_blade() -> Self {
        create_item(ItemId::RunicBlade)
    }

    pub fn dragon_blade() -> Self {
        create_item(ItemId::DragonBlade)
    }

    pub fn relic_blade() -> Self {
        create_item(ItemId::RelicBlade)
    }

    pub fn celestial_blade() -> Self {
        create_item(ItemId::CelestialBlade)
    }

    pub fn leather_armor() -> Self {
        create_item(ItemId::LeatherArmor)
    }

    pub fn chainmail() -> Self {
        create_item(ItemId::Chainmail)
    }

    pub fn mithril_armor() -> Self {
        create_item(ItemId::MithrilArmor)
    }

    pub fn runic_armor() -> Self {
        create_item(ItemId::RunicArmor)
    }

    pub fn dragon_armor() -> Self {
        create_item(ItemId::DragonArmor)
    }

    pub fn relic_armor() -> Self {
        create_item(ItemId::RelicArmor)
    }

    pub fn celestial_armor() -> Self {
        create_item(ItemId::CelestialArmor)
    }

    pub fn health_potion() -> Self {
        create_item(ItemId::HealthPotion)
    }

    pub fn mana_potion() -> Self {
        create_item(ItemId::ManaPotion)
    }

    pub fn greater_health_potion() -> Self {
        create_item(ItemId::GreaterHealthPotion)
    }

    pub fn greater_mana_potion() -> Self {
        create_item(ItemId::GreaterManaPotion)
    }

    pub fn major_health_potion() -> Self {
        create_item(ItemId::MajorHealthPotion)
    }

    pub fn major_mana_potion() -> Self {
        create_item(ItemId::MajorManaPotion)
    }

    pub fn vitality_ring() -> Self {
        create_item(ItemId::VitalityRing)
    }

    pub fn guard_charm() -> Self {
        create_item(ItemId::GuardCharm)
    }

    pub fn swift_amulet() -> Self {
        create_item(ItemId::SwiftAmulet)
    }

    pub fn antidote() -> Self {
        create_item(ItemId::Antidote)
    }

    pub fn cooling_balm() -> Self {
        create_item(ItemId::CoolingBalm)
    }

    pub fn awakening_salts() -> Self {
        create_item(ItemId::AwakeningSalts)
    }

    pub fn seal_fragment() -> Self {
        create_item(ItemId::SealFragment)
    }

    pub fn wolf_pelt() -> Self {
        create_item(ItemId::WolfPelt)
    }

    pub fn goblin_pouch() -> Self {
        create_item(ItemId::GoblinPouch)
    }

    pub fn slime_gel() -> Self {
        create_item(ItemId::SlimeGel)
    }

    pub fn boar_tusk() -> Self {
        create_item(ItemId::BoarTusk)
    }

    pub fn old_bone() -> Self {
        create_item(ItemId::OldBone)
    }

    pub fn harpy_feather() -> Self {
        create_item(ItemId::HarpyFeather)
    }

    pub fn basilisk_scale() -> Self {
        create_item(ItemId::BasiliskScale)
    }

    pub fn ogre_fang() -> Self {
        create_item(ItemId::OgreFang)
    }

    pub fn rune_core() -> Self {
        create_item(ItemId::RuneCore)
    }

    pub fn dragon_scale() -> Self {
        create_item(ItemId::DragonScale)
    }

    pub fn health_potion_for_level(level: u32) -> Self {
        item_for_level(ItemCategory::HealthPotion, level)
            .expect("the health potion is available from level one")
    }

    pub fn mana_potion_for_level(level: u32) -> Self {
        item_for_level(ItemCategory::ManaPotion, level)
            .expect("the mana potion is available from level one")
    }

    pub(crate) fn from_definition(
        id: ItemId,
        name: &'static str,
        kind: ItemKind,
        category: ItemCategory,
        required_level: u32,
    ) -> Self {
        Self {
            id: id as u8,
            name: name.to_owned(),
            kind,
            category,
            required_level,
            quantity: 1,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn required_level(&self) -> u32 {
        self.required_level
    }

    pub fn category(&self) -> ItemCategory {
        self.category
    }

    pub fn quantity(&self) -> u32 {
        self.quantity
    }

    pub fn catalog_id(&self) -> u8 {
        self.id
    }

    pub fn with_quantity(mut self, quantity: u32) -> Self {
        self.quantity = quantity.max(1);
        if !self.is_stackable() {
            self.quantity = 1;
        }
        self
    }

    pub fn from_catalog_id(id: u8) -> Option<Self> {
        item_from_code(id)
    }

    pub(crate) fn is_stackable(&self) -> bool {
        matches!(
            self.kind,
            ItemKind::HealthPotion { .. }
                | ItemKind::ManaPotion { .. }
                | ItemKind::Remedy { .. }
                | ItemKind::QuestMaterial
        )
    }
}
