use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] = &[
    SupportSkill::PredatorInstinct,
    SupportSkill::EvasiveManeuvers,
];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 90,
        max_mp: 26,
        attack: 16,
        defense: 7,
        healing: 8,
        speed: 11,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(Class::Hunter, "Tir acéré", SkillKind::Attack, 10, 6, 1),
        Skill::new(Class::Hunter, "Ciblage", SkillKind::Mark, 0, 8, 1),
        Skill::new(
            Class::Hunter,
            "Oiseau de foudre",
            SkillKind::Attack,
            14,
            7,
            3,
        ),
        Skill::new(Class::Hunter, "Piège", SkillKind::Shield, 10, 10, 3),
        Skill::new(Class::Hunter, "Dissection", SkillKind::Attack, 20, 12, 5),
        Skill::new(
            Class::Hunter,
            "Flèche de Draefendi",
            SkillKind::Attack,
            31,
            24,
            8,
        ),
    ]
}
