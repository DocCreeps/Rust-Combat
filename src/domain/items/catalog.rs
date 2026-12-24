//! Tableau unique des caractéristiques, prix et niveaux des objets.

use crate::{Stats, StatusKind};

use super::super::item::{Item, ItemKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemCategory {
    Weapon,
    Armor,
    Accessory,
    HealthPotion,
    ManaPotion,
    Revival,
    StatusRemedy,
    Quest,
    MonsterMaterial,
}

impl ItemCategory {
    // Renvoie le libellé français de cette catégorie d’objet.
    pub fn label(self) -> &'static str {
        match self {
            Self::Weapon => "arme",
            Self::Armor => "armure",
            Self::Accessory => "accessoire",
            Self::HealthPotion => "potion de vie",
            Self::ManaPotion => "potion de mana",
            Self::Revival => "résurrection",
            Self::StatusRemedy => "remède",
            Self::Quest => "quête",
            Self::MonsterMaterial => "matériau de monstre",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ItemDefinition {
    id: ItemId,
    name: &'static str,
    category: ItemCategory,
    kind: ItemKind,
    required_level: u32,
    price: u32,
    sold_in_shop: bool,
    can_drop: bool,
}

impl ItemDefinition {
    // Renvoie le nom affiché défini pour cet objet du catalogue.
    pub fn name(self) -> &'static str {
        self.name
    }

    // Renvoie la catégorie de cet objet (arme, armure, consommable, etc.).
    pub fn category(self) -> ItemCategory {
        self.category
    }

    // Renvoie le niveau minimal requis pour acheter ou utiliser cet objet.
    pub fn required_level(self) -> u32 {
        self.required_level
    }

    // Renvoie le prix défini dans le catalogue pour cet objet.
    pub fn price(self) -> u32 {
        self.price
    }

    // Indique si cet objet peut être acheté à la boutique.
    pub fn sold_in_shop(self) -> bool {
        self.sold_in_shop
    }

    // Indique si cet objet peut être obtenu comme butin.
    pub fn can_drop(self) -> bool {
        self.can_drop
    }

    // Renvoie le texte qui résume l’effet défini pour cet objet.
    pub fn effect_summary(self) -> String {
        Item::summary_for_kind(self.kind)
    }

    // Crée un objet possédé à partir de cette définition du catalogue.
    pub fn create_item(self) -> Item {
        item_from_definition(self)
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemId {
    StarterWeapon = 0,
    IronSword = 1,
    SteelSword = 2,
    MithrilSword = 3,
    RunicBlade = 4,
    DragonBlade = 5,
    RelicBlade = 6,
    CelestialBlade = 7,
    LeatherArmor = 8,
    Chainmail = 9,
    MithrilArmor = 10,
    RunicArmor = 11,
    DragonArmor = 12,
    RelicArmor = 13,
    CelestialArmor = 14,
    HealthPotion = 15,
    ManaPotion = 16,
    GreaterHealthPotion = 17,
    GreaterManaPotion = 18,
    MajorHealthPotion = 19,
    MajorManaPotion = 20,
    PhoenixFeather = 38,
    EtherVial = 39,
    ConcentratedEther = 40,
    VitalityRing = 21,
    GuardCharm = 22,
    SwiftAmulet = 23,
    Antidote = 24,
    CoolingBalm = 25,
    AwakeningSalts = 26,
    SealFragment = 27,
    WolfPelt = 28,
    GoblinPouch = 29,
    SlimeGel = 30,
    BoarTusk = 31,
    OldBone = 32,
    HarpyFeather = 33,
    BasiliskScale = 34,
    OgreFang = 35,
    RuneCore = 36,
    DragonScale = 37,
}

const ITEMS: [ItemDefinition; 41] = [
    definition(
        ItemId::StarterWeapon,
        "Arme d'entraînement",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 1 },
        1,
        0,
        false,
        false,
    ),
    definition(
        ItemId::IronSword,
        "Épée de fer",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 4 },
        2,
        65,
        true,
        true,
    ),
    definition(
        ItemId::SteelSword,
        "Épée d'acier",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 8 },
        5,
        150,
        true,
        true,
    ),
    definition(
        ItemId::MithrilSword,
        "Épée de mithril",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 12 },
        10,
        350,
        true,
        true,
    ),
    definition(
        ItemId::RunicBlade,
        "Lame runique",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 18 },
        20,
        750,
        true,
        true,
    ),
    definition(
        ItemId::DragonBlade,
        "Lame draconique",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 25 },
        35,
        1_500,
        true,
        true,
    ),
    definition(
        ItemId::RelicBlade,
        "Lame antique",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 32 },
        50,
        2_700,
        true,
        true,
    ),
    definition(
        ItemId::CelestialBlade,
        "Lame céleste",
        ItemCategory::Weapon,
        ItemKind::Weapon { attack: 40 },
        75,
        4_500,
        true,
        true,
    ),
    definition(
        ItemId::LeatherArmor,
        "Armure de cuir",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 3 },
        2,
        60,
        true,
        true,
    ),
    definition(
        ItemId::Chainmail,
        "Cotte de mailles",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 6 },
        5,
        135,
        true,
        true,
    ),
    definition(
        ItemId::MithrilArmor,
        "Armure de mithril",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 10 },
        10,
        320,
        true,
        true,
    ),
    definition(
        ItemId::RunicArmor,
        "Armure runique",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 16 },
        20,
        700,
        true,
        true,
    ),
    definition(
        ItemId::DragonArmor,
        "Armure draconique",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 22 },
        35,
        1_400,
        true,
        true,
    ),
    definition(
        ItemId::RelicArmor,
        "Armure antique",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 29 },
        50,
        2_500,
        true,
        true,
    ),
    definition(
        ItemId::CelestialArmor,
        "Armure céleste",
        ItemCategory::Armor,
        ItemKind::Armor { defense: 36 },
        75,
        4_200,
        true,
        true,
    ),
    definition(
        ItemId::HealthPotion,
        "Potion de vie",
        ItemCategory::HealthPotion,
        ItemKind::HealthPotion { healing: 30 },
        1,
        25,
        true,
        true,
    ),
    definition(
        ItemId::ManaPotion,
        "Potion de mana",
        ItemCategory::ManaPotion,
        ItemKind::ManaPotion { mana: 25 },
        1,
        25,
        true,
        true,
    ),
    definition(
        ItemId::GreaterHealthPotion,
        "Grande potion de vie",
        ItemCategory::HealthPotion,
        ItemKind::HealthPotion { healing: 120 },
        20,
        80,
        true,
        true,
    ),
    definition(
        ItemId::GreaterManaPotion,
        "Grande potion de mana",
        ItemCategory::ManaPotion,
        ItemKind::ManaPotion { mana: 60 },
        20,
        80,
        true,
        true,
    ),
    definition(
        ItemId::MajorHealthPotion,
        "Élixir de vie",
        ItemCategory::HealthPotion,
        ItemKind::HealthPotion { healing: 400 },
        50,
        240,
        true,
        true,
    ),
    definition(
        ItemId::MajorManaPotion,
        "Élixir de mana",
        ItemCategory::ManaPotion,
        ItemKind::ManaPotion { mana: 125 },
        50,
        200,
        true,
        true,
    ),
    definition(
        ItemId::VitalityRing,
        "Anneau de vigueur",
        ItemCategory::Accessory,
        ItemKind::Accessory {
            bonus: bonus_stats(45, 0, 2, 0, 0, 0),
        },
        5,
        180,
        true,
        true,
    ),
    definition(
        ItemId::GuardCharm,
        "Talisman de garde",
        ItemCategory::Accessory,
        ItemKind::Accessory {
            bonus: bonus_stats(0, 0, 0, 5, 0, 0),
        },
        20,
        550,
        true,
        true,
    ),
    definition(
        ItemId::SwiftAmulet,
        "Amulette vive",
        ItemCategory::Accessory,
        ItemKind::Accessory {
            bonus: bonus_stats(0, 0, 2, 0, 0, 4),
        },
        35,
        1_100,
        true,
        true,
    ),
    definition(
        ItemId::Antidote,
        "Antidote",
        ItemCategory::StatusRemedy,
        ItemKind::Remedy {
            cures: StatusKind::Poison,
        },
        1,
        30,
        true,
        true,
    ),
    definition(
        ItemId::CoolingBalm,
        "Baume apaisant",
        ItemCategory::StatusRemedy,
        ItemKind::Remedy {
            cures: StatusKind::Burning,
        },
        1,
        35,
        true,
        true,
    ),
    definition(
        ItemId::AwakeningSalts,
        "Sels de réveil",
        ItemCategory::StatusRemedy,
        ItemKind::Remedy {
            cures: StatusKind::Stunned,
        },
        1,
        40,
        true,
        true,
    ),
    definition(
        ItemId::SealFragment,
        "Fragment de sceau",
        ItemCategory::Quest,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::WolfPelt,
        "Fourrure de loup",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::GoblinPouch,
        "Bourse gobeline",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::SlimeGel,
        "Gelée d'émeraude",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::BoarTusk,
        "Défense de sanglier",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::OldBone,
        "Os ancien",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::HarpyFeather,
        "Plume de harpie",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::BasiliskScale,
        "Écaille de basilic",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::OgreFang,
        "Croc d'ogre",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::RuneCore,
        "Noyau runique",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::DragonScale,
        "Écaille de dragon ancien",
        ItemCategory::MonsterMaterial,
        ItemKind::QuestMaterial,
        1,
        0,
        false,
        true,
    ),
    definition(
        ItemId::PhoenixFeather,
        "Plume de phénix",
        ItemCategory::Revival,
        ItemKind::Revival { hp_percent: 25 },
        20,
        1_800,
        true,
        false,
    ),
    definition(
        ItemId::EtherVial,
        "Fiole d'éther",
        ItemCategory::ManaPotion,
        ItemKind::ManaPotion { mana: 90 },
        35,
        180,
        true,
        true,
    ),
    definition(
        ItemId::ConcentratedEther,
        "Éther concentré",
        ItemCategory::ManaPotion,
        ItemKind::ManaPotion { mana: 250 },
        75,
        650,
        true,
        true,
    ),
];

const fn definition(
    id: ItemId,
    name: &'static str,
    category: ItemCategory,
    kind: ItemKind,
    required_level: u32,
    price: u32,
    sold_in_shop: bool,
    can_drop: bool,
) -> ItemDefinition {
    ItemDefinition {
        id,
        name,
        category,
        kind,
        required_level,
        price,
        sold_in_shop,
        can_drop,
    }
}

const fn bonus_stats(
    max_hp: i32,
    max_mp: i32,
    attack: i32,
    defense: i32,
    healing: i32,
    speed: i32,
) -> Stats {
    Stats {
        max_hp,
        max_mp,
        attack,
        defense,
        healing,
        speed,
    }
}

// Prête le catalogue partagé des définitions d’objets.
pub fn item_catalog() -> &'static [ItemDefinition] {
    &ITEMS
}

// Crée l’objet de la catégorie qui correspond au niveau demandé.
pub fn item_for_level(category: ItemCategory, level: u32) -> Option<Item> {
    ITEMS
        .iter()
        .copied()
        .filter(|item| item.category == category && item.can_drop && item.required_level <= level)
        .max_by_key(|item| item.required_level)
        .map(item_from_definition)
}

// Construit un objet à partir de son identifiant de catalogue.
pub(crate) fn create_item(id: ItemId) -> Item {
    let definition = ITEMS
        .iter()
        .copied()
        .find(|item| item.id == id)
        .expect("every item ID has a catalog entry");
    item_from_definition(definition)
}

// Retrouve l’objet correspondant au code compact de la sauvegarde.
pub(crate) fn item_from_code(code: u8) -> Option<Item> {
    ITEMS
        .iter()
        .copied()
        .find(|item| item.id as u8 == code)
        .map(item_from_definition)
}

// Construit un objet possédé à partir d’une définition du catalogue.
fn item_from_definition(definition: ItemDefinition) -> Item {
    Item::from_definition(
        definition.id,
        definition.name,
        definition.kind,
        definition.category,
        definition.required_level,
    )
}
