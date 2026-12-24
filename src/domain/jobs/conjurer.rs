use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::ElementalAffinity, SupportSkill::RitualMastery];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 92,
        max_mp: 38,
        attack: 12,
        defense: 7,
        healing: 15,
        speed: 7,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(
            Class::Conjurer,
            "Oraison du feu maudit",
            SkillKind::Mark,
            0,
            10,
            1,
        ),
        Skill::new(
            Class::Conjurer,
            "Oraison du blizzard",
            SkillKind::Mark,
            0,
            10,
            1,
        ),
        Skill::new(
            Class::Conjurer,
            "Prière pour la pluie",
            SkillKind::RestoreMana,
            25,
            6,
            3,
        )
        .once_per_battle(),
        Skill::new(
            Class::Conjurer,
            "Danse épurative",
            SkillKind::Guard,
            10,
            8,
            3,
        ),
        Skill::new(
            Class::Conjurer,
            "Oraison d'éclair",
            SkillKind::Mark,
            0,
            10,
            5,
        ),
        Skill::new(
            Class::Conjurer,
            "Rituel sacrificiel",
            SkillKind::Heal,
            34,
            1,
            8,
        ),
    ]
}
