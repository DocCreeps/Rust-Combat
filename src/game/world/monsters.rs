//! Tableau des monstres : stats de base, technique et butin propre à chaque espèce.

use combat::{Class, Item, Stats, StatusKind};

#[derive(Debug, Clone, Copy)]
pub(in crate::game) struct MonsterMove {
    pub(in crate::game) name: &'static str,
    pub(in crate::game) bonus_percent: i32,
    pub(in crate::game) use_chance: u32,
    pub(in crate::game) status: Option<StatusKind>,
    pub(in crate::game) status_chance: u32,
    pub(in crate::game) guard_when_low: bool,
}

#[derive(Debug, Clone, Copy)]
pub(in crate::game) enum MonsterDrop {
    WolfPelt,
    GoblinPouch,
    SlimeGel,
    BoarTusk,
    OldBone,
    HarpyFeather,
    BasiliskScale,
    OgreFang,
    RuneCore,
    DragonScale,
}

impl MonsterDrop {
    // Construit un objet à partir de son identifiant de catalogue.
    pub(in crate::game) fn create_item(self) -> Item {
        match self {
            Self::WolfPelt => Item::wolf_pelt(),
            Self::GoblinPouch => Item::goblin_pouch(),
            Self::SlimeGel => Item::slime_gel(),
            Self::BoarTusk => Item::boar_tusk(),
            Self::OldBone => Item::old_bone(),
            Self::HarpyFeather => Item::harpy_feather(),
            Self::BasiliskScale => Item::basilisk_scale(),
            Self::OgreFang => Item::ogre_fang(),
            Self::RuneCore => Item::rune_core(),
            Self::DragonScale => Item::dragon_scale(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(in crate::game) struct MonsterTemplate {
    pub(in crate::game) name: &'static str,
    pub(in crate::game) archetype: Class,
    pub(in crate::game) base_level: u32,
    pub(in crate::game) description: &'static str,
    pub(in crate::game) special_move: MonsterMove,
    pub(in crate::game) quest_drop_chance: u32,
    pub(in crate::game) specific_drop: MonsterDrop,
    pub(in crate::game) specific_drop_chance: u32,
    base_stats: Stats,
}

impl MonsterTemplate {
    // Ajuste les statistiques de base du monstre à son niveau de combat.
    pub(in crate::game) fn stats_at_level(self, level: u32) -> Stats {
        let gained_levels = level.saturating_sub(self.base_level) as i32;
        Stats {
            max_hp: self.base_stats.max_hp + gained_levels * 12,
            max_mp: self.base_stats.max_mp + gained_levels,
            attack: self.base_stats.attack + gained_levels * 2,
            defense: self.base_stats.defense + gained_levels,
            healing: self.base_stats.healing + gained_levels,
            speed: self.base_stats.speed + gained_levels,
        }
    }
}

pub(in crate::game) const MONSTERS: [MonsterTemplate; 10] = [
    monster(
        "Loup des plaines",
        Class::Hunter,
        1,
        "rapide, mord et peut empoisonner",
        stats(68, 12, 14, 5, 0, 13),
        move_data(
            "Morsure venimeuse",
            20,
            30,
            Some(StatusKind::Poison),
            18,
            false,
        ),
        3,
        MonsterDrop::WolfPelt,
        25,
    ),
    monster(
        "Gobelin pillard",
        Class::Thief,
        1,
        "vif, peut étourdir avec un coup fourré",
        stats(75, 20, 13, 5, 0, 11),
        move_data("Coup fourré", 30, 22, Some(StatusKind::Stunned), 10, false),
        8,
        MonsterDrop::GoblinPouch,
        30,
    ),
    monster(
        "Slime d'émeraude",
        Class::Apothecary,
        1,
        "lent, résistant et corrosif",
        stats(65, 18, 10, 5, 3, 5),
        move_data(
            "Crachat corrosif",
            15,
            28,
            Some(StatusKind::Poison),
            30,
            false,
        ),
        12,
        MonsterDrop::SlimeGel,
        35,
    ),
    monster(
        "Sanglier furieux",
        Class::Warrior,
        5,
        "charge et encaisse les coups",
        stats(180, 18, 25, 14, 0, 9),
        move_data("Charge dévastatrice", 50, 35, None, 0, false),
        6,
        MonsterDrop::BoarTusk,
        28,
    ),
    monster(
        "Squelette sentinelle",
        Class::Warrior,
        10,
        "défend les ruines avec son bouclier",
        stats(255, 24, 34, 21, 0, 8),
        move_data(
            "Frappe osseuse",
            25,
            30,
            Some(StatusKind::Stunned),
            15,
            true,
        ),
        10,
        MonsterDrop::OldBone,
        35,
    ),
    monster(
        "Harpie des vents",
        Class::Dancer,
        15,
        "rapide, son cri peut étourdir",
        stats(285, 42, 40, 16, 8, 24),
        move_data("Cri strident", 10, 30, Some(StatusKind::Stunned), 25, false),
        12,
        MonsterDrop::HarpyFeather,
        35,
    ),
    monster(
        "Basilic cendré",
        Class::Hunter,
        25,
        "empoisonne sa proie avec son venin",
        stats(430, 52, 59, 32, 4, 16),
        move_data(
            "Venin pétrifiant",
            30,
            28,
            Some(StatusKind::Poison),
            40,
            false,
        ),
        25,
        MonsterDrop::BasiliskScale,
        40,
    ),
    monster(
        "Ogre des brumes",
        Class::Warrior,
        35,
        "frappe lentement mais très fort",
        stats(640, 32, 83, 47, 0, 8),
        move_data(
            "Coup écrasant",
            60,
            35,
            Some(StatusKind::Stunned),
            12,
            false,
        ),
        18,
        MonsterDrop::OgreFang,
        40,
    ),
    monster(
        "Golem runique",
        Class::Scholar,
        50,
        "résiste aux coups et canalise la magie",
        stats(880, 86, 112, 72, 18, 7),
        move_data("Onde runique", 30, 30, Some(StatusKind::Burning), 25, true),
        35,
        MonsterDrop::RuneCore,
        45,
    ),
    monster(
        "Dragon ancien",
        Class::Scholar,
        75,
        "boss puissant aux attaques élémentaires",
        stats(1_250, 140, 162, 96, 25, 22),
        move_data(
            "Souffle ardent",
            70,
            45,
            Some(StatusKind::Burning),
            40,
            false,
        ),
        100,
        MonsterDrop::DragonScale,
        55,
    ),
];

const fn monster(
    name: &'static str,
    archetype: Class,
    base_level: u32,
    description: &'static str,
    base_stats: Stats,
    special_move: MonsterMove,
    quest_drop_chance: u32,
    specific_drop: MonsterDrop,
    specific_drop_chance: u32,
) -> MonsterTemplate {
    MonsterTemplate {
        name,
        archetype,
        base_level,
        description,
        base_stats,
        special_move,
        quest_drop_chance,
        specific_drop,
        specific_drop_chance,
    }
}

const fn move_data(
    name: &'static str,
    bonus_percent: i32,
    use_chance: u32,
    status: Option<StatusKind>,
    status_chance: u32,
    guard_when_low: bool,
) -> MonsterMove {
    MonsterMove {
        name,
        bonus_percent,
        use_chance,
        status,
        status_chance,
        guard_when_low,
    }
}

const fn stats(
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
