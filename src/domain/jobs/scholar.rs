use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::ScholarReserve, SupportSkill::ElementalFocus];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 75,
        max_mp: 42,
        attack: 12,
        defense: 5,
        healing: 14,
        speed: 8,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(Class::Scholar, "Boule de feu", SkillKind::Attack, 11, 14, 1),
        Skill::new(Class::Scholar, "Analyse", SkillKind::Analyze, 0, 1, 1),
        Skill::new(Class::Scholar, "Éclair de génie", SkillKind::Guard, 8, 5, 3),
        Skill::new(Class::Scholar, "Vent glacial", SkillKind::Attack, 14, 14, 3),
        Skill::new(Class::Scholar, "Éclair", SkillKind::Attack, 19, 14, 5),
        Skill::new(
            Class::Scholar,
            "Déchaînement élémentaire",
            SkillKind::Attack,
            30,
            10,
            8,
        ),
    ]
}
