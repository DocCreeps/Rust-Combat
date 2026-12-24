use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::AstralReserve, SupportSkill::ExpandedRecovery];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 82,
        max_mp: 46,
        attack: 11,
        defense: 6,
        healing: 16,
        speed: 8,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(Class::Arcanist, "Ire", SkillKind::AttackAndHeal, 12, 15, 1),
        Skill::new(
            Class::Arcanist,
            "Ardeur",
            SkillKind::AttackAndRestoreMana,
            12,
            15,
            1,
        ),
        Skill::new(Class::Arcanist, "Sort", SkillKind::Mark, 0, 12, 3),
        Skill::new(
            Class::Arcanist,
            "Sceau d'immortalité",
            SkillKind::Shield,
            14,
            15,
            3,
        ),
        Skill::new(
            Class::Arcanist,
            "Barrière réflective",
            SkillKind::Shield,
            14,
            15,
            5,
        ),
        Skill::new(
            Class::Arcanist,
            "Sceau d'infinité",
            SkillKind::Guard,
            18,
            20,
            8,
        ),
    ]
}
