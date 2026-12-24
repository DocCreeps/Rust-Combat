use super::items::{ItemCategory, ItemId, create_item, item_for_level, item_from_code};
use crate::StatusKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemKind {
    Weapon { attack: i32 },
    Armor { defense: i32 },
    Accessory { bonus: crate::Stats },
    HealthPotion { healing: i32 },
    ManaPotion { mana: i32 },
    Revival { hp_percent: u32 },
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
    // Crée l’objet « starter weapon » avec sa définition commune.
    pub fn starter_weapon() -> Self {
        create_item(ItemId::StarterWeapon)
    }

    // Crée l’objet « iron sword » avec sa définition commune.
    pub fn iron_sword() -> Self {
        create_item(ItemId::IronSword)
    }

    // Crée l’objet « steel sword » avec sa définition commune.
    pub fn steel_sword() -> Self {
        create_item(ItemId::SteelSword)
    }

    // Crée l’objet « mithril sword » avec sa définition commune.
    pub fn mithril_sword() -> Self {
        create_item(ItemId::MithrilSword)
    }

    // Crée l’objet « runic blade » avec sa définition commune.
    pub fn runic_blade() -> Self {
        create_item(ItemId::RunicBlade)
    }

    // Crée l’objet « dragon blade » avec sa définition commune.
    pub fn dragon_blade() -> Self {
        create_item(ItemId::DragonBlade)
    }

    // Crée l’objet « relic blade » avec sa définition commune.
    pub fn relic_blade() -> Self {
        create_item(ItemId::RelicBlade)
    }

    // Crée l’objet « celestial blade » avec sa définition commune.
    pub fn celestial_blade() -> Self {
        create_item(ItemId::CelestialBlade)
    }

    // Crée l’objet « leather armor » avec sa définition commune.
    pub fn leather_armor() -> Self {
        create_item(ItemId::LeatherArmor)
    }

    // Crée l’objet « chainmail » avec sa définition commune.
    pub fn chainmail() -> Self {
        create_item(ItemId::Chainmail)
    }

    // Crée l’objet « mithril armor » avec sa définition commune.
    pub fn mithril_armor() -> Self {
        create_item(ItemId::MithrilArmor)
    }

    // Crée l’objet « runic armor » avec sa définition commune.
    pub fn runic_armor() -> Self {
        create_item(ItemId::RunicArmor)
    }

    // Crée l’objet « dragon armor » avec sa définition commune.
    pub fn dragon_armor() -> Self {
        create_item(ItemId::DragonArmor)
    }

    // Crée l’objet « relic armor » avec sa définition commune.
    pub fn relic_armor() -> Self {
        create_item(ItemId::RelicArmor)
    }

    // Crée l’objet « celestial armor » avec sa définition commune.
    pub fn celestial_armor() -> Self {
        create_item(ItemId::CelestialArmor)
    }

    // Crée l’objet « health potion » avec sa définition commune.
    pub fn health_potion() -> Self {
        create_item(ItemId::HealthPotion)
    }

    // Crée l’objet « mana potion » avec sa définition commune.
    pub fn mana_potion() -> Self {
        create_item(ItemId::ManaPotion)
    }

    // Crée l’objet « greater health potion » avec sa définition commune.
    pub fn greater_health_potion() -> Self {
        create_item(ItemId::GreaterHealthPotion)
    }

    // Crée l’objet « greater mana potion » avec sa définition commune.
    pub fn greater_mana_potion() -> Self {
        create_item(ItemId::GreaterManaPotion)
    }

    // Crée l’objet « major health potion » avec sa définition commune.
    pub fn major_health_potion() -> Self {
        create_item(ItemId::MajorHealthPotion)
    }

    // Crée l’objet « major mana potion » avec sa définition commune.
    pub fn major_mana_potion() -> Self {
        create_item(ItemId::MajorManaPotion)
    }

    // Crée l’objet « ether vial » avec sa définition commune.
    pub fn ether_vial() -> Self {
        create_item(ItemId::EtherVial)
    }

    // Crée l’objet « concentrated ether » avec sa définition commune.
    pub fn concentrated_ether() -> Self {
        create_item(ItemId::ConcentratedEther)
    }

    // Crée l’objet « phoenix feather » avec sa définition commune.
    pub fn phoenix_feather() -> Self {
        create_item(ItemId::PhoenixFeather)
    }

    // Crée l’objet « vitality ring » avec sa définition commune.
    pub fn vitality_ring() -> Self {
        create_item(ItemId::VitalityRing)
    }

    // Crée l’objet « guard charm » avec sa définition commune.
    pub fn guard_charm() -> Self {
        create_item(ItemId::GuardCharm)
    }

    // Crée l’objet « swift amulet » avec sa définition commune.
    pub fn swift_amulet() -> Self {
        create_item(ItemId::SwiftAmulet)
    }

    // Crée l’objet « antidote » avec sa définition commune.
    pub fn antidote() -> Self {
        create_item(ItemId::Antidote)
    }

    // Crée l’objet « cooling balm » avec sa définition commune.
    pub fn cooling_balm() -> Self {
        create_item(ItemId::CoolingBalm)
    }

    // Crée l’objet « awakening salts » avec sa définition commune.
    pub fn awakening_salts() -> Self {
        create_item(ItemId::AwakeningSalts)
    }

    // Crée l’objet « seal fragment » avec sa définition commune.
    pub fn seal_fragment() -> Self {
        create_item(ItemId::SealFragment)
    }

    // Crée l’objet « wolf pelt » avec sa définition commune.
    pub fn wolf_pelt() -> Self {
        create_item(ItemId::WolfPelt)
    }

    // Crée l’objet « goblin pouch » avec sa définition commune.
    pub fn goblin_pouch() -> Self {
        create_item(ItemId::GoblinPouch)
    }

    // Crée l’objet « slime gel » avec sa définition commune.
    pub fn slime_gel() -> Self {
        create_item(ItemId::SlimeGel)
    }

    // Crée l’objet « boar tusk » avec sa définition commune.
    pub fn boar_tusk() -> Self {
        create_item(ItemId::BoarTusk)
    }

    // Crée l’objet « old bone » avec sa définition commune.
    pub fn old_bone() -> Self {
        create_item(ItemId::OldBone)
    }

    // Crée l’objet « harpy feather » avec sa définition commune.
    pub fn harpy_feather() -> Self {
        create_item(ItemId::HarpyFeather)
    }

    // Crée l’objet « basilisk scale » avec sa définition commune.
    pub fn basilisk_scale() -> Self {
        create_item(ItemId::BasiliskScale)
    }

    // Crée l’objet « ogre fang » avec sa définition commune.
    pub fn ogre_fang() -> Self {
        create_item(ItemId::OgreFang)
    }

    // Crée l’objet « rune core » avec sa définition commune.
    pub fn rune_core() -> Self {
        create_item(ItemId::RuneCore)
    }

    // Crée l’objet « dragon scale » avec sa définition commune.
    pub fn dragon_scale() -> Self {
        create_item(ItemId::DragonScale)
    }

    // Crée l’objet « health potion for level » avec sa définition commune.
    pub fn health_potion_for_level(level: u32) -> Self {
        item_for_level(ItemCategory::HealthPotion, level)
            .expect("the health potion is available from level one")
    }

    // Crée l’objet « mana potion for level » avec sa définition commune.
    pub fn mana_potion_for_level(level: u32) -> Self {
        item_for_level(ItemCategory::ManaPotion, level)
            .expect("the mana potion is available from level one")
    }

    // Construit un objet à partir de sa définition et initialise sa quantité.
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

    // Prête le nom de l’objet sans copier la chaîne de caractères.
    pub fn name(&self) -> &str {
        &self.name
    }

    // Renvoie le niveau minimal requis pour cet objet.
    pub fn required_level(&self) -> u32 {
        self.required_level
    }

    // Renvoie la catégorie à laquelle appartient cet objet.
    pub fn category(&self) -> ItemCategory {
        self.category
    }

    // Renvoie le résumé textuel de l’effet de cet objet.
    pub fn effect_summary(&self) -> String {
        Self::summary_for_kind(self.kind)
    }

    // Crée le résumé de l’effet à afficher pour cette catégorie d’objet.
    pub(crate) fn summary_for_kind(kind: ItemKind) -> String {
        match kind {
            ItemKind::Weapon { attack } => format!("+{attack} ATQ"),
            ItemKind::Armor { defense } => format!("+{defense} DÉF"),
            ItemKind::Accessory { bonus } => format!(
                "+{} PV max · +{} PM max · +{} ATQ · +{} DÉF · +{} VIT",
                bonus.max_hp, bonus.max_mp, bonus.attack, bonus.defense, bonus.speed
            ),
            ItemKind::HealthPotion { healing } => format!("Restaure jusqu'à {healing} PV"),
            ItemKind::ManaPotion { mana } => format!("Restaure jusqu'à {mana} PM"),
            ItemKind::Revival { hp_percent } => {
                format!("Ranime une cible avec {hp_percent} % de ses PV")
            }
            ItemKind::Remedy { .. } => "Soigne un état correspondant".to_owned(),
            ItemKind::QuestMaterial => "Objet de quête ou matériau".to_owned(),
        }
    }

    // Renvoie le nombre d’exemplaires représentés par cette pile.
    pub fn quantity(&self) -> u32 {
        self.quantity
    }

    // Renvoie l’identifiant qui permet de retrouver cet objet dans le catalogue.
    pub fn catalog_id(&self) -> u8 {
        self.id
    }

    // Modifie la quantité de l’objet possédé puis le rend à l’appelant.
    pub fn with_quantity(mut self, quantity: u32) -> Self {
        self.quantity = quantity.max(1);
        if !self.is_stackable() {
            self.quantity = 1;
        }
        self
    }

    // Retrouve la définition d’objet correspondant à cet identifiant, si elle existe.
    pub fn from_catalog_id(id: u8) -> Option<Self> {
        item_from_code(id)
    }

    // Indique si plusieurs exemplaires de cet objet peuvent former une pile.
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
