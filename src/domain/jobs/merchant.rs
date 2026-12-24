use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::MerchantInstinct, SupportSkill::DeepPockets];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 96,
        max_mp: 30,
        attack: 13,
        defense: 8,
        healing: 9,
        speed: 8,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(
            Class::Merchant,
            "Flèche chanceuse",
            SkillKind::Attack,
            9,
            8,
            1,
        ),
        Skill::new(Class::Merchant, "Repos", SkillKind::Restore, 35, 0, 1).once_per_battle(),
        Skill::new(
            Class::Merchant,
            "Collecte",
            SkillKind::CollectGold,
            12,
            2,
            3,
        ),
        Skill::new(Class::Merchant, "Feinte", SkillKind::Guard, 10, 8, 3),
        Skill::new(
            Class::Merchant,
            "Artifice infernal",
            SkillKind::Attack,
            20,
            7,
            5,
        ),
        Skill::new(
            Class::Merchant,
            "Largesse de Bifelgan",
            SkillKind::AttackAndCollectGold,
            26,
            20,
            8,
        ),
    ]
}
