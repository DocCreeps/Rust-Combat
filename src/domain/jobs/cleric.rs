use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::Resilience, SupportSkill::Devotion];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 90,
        max_mp: 34,
        attack: 9,
        defense: 8,
        healing: 18,
        speed: 7,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(
            Class::Cleric,
            "Soin des blessures",
            SkillKind::Heal,
            22,
            10,
            1,
        ),
        Skill::new(Class::Cleric, "Lumière sacrée", SkillKind::Attack, 7, 6, 1),
        Skill::new(
            Class::Cleric,
            "Prière à la Flamme",
            SkillKind::Shield,
            8,
            8,
            3,
        ),
        Skill::new(
            Class::Cleric,
            "Sceptre magique",
            SkillKind::DrainMp,
            8,
            6,
            3,
        ),
        Skill::new(
            Class::Cleric,
            "Bouclier protecteur",
            SkillKind::Shield,
            15,
            10,
            5,
        ),
        Skill::new(Class::Cleric, "Résurrection", SkillKind::Heal, 34, 24, 8),
    ]
}
