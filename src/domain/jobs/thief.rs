use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::QuickHands, SupportSkill::EagleEye];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 85,
        max_mp: 22,
        attack: 14,
        defense: 6,
        healing: 7,
        speed: 14,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(Class::Thief, "Nuit noire", SkillKind::Attack, 9, 7, 1),
        Skill::new(Class::Thief, "Vif pas", SkillKind::Guard, 10, 4, 1),
        Skill::new(Class::Thief, "Vitriol de hibou", SkillKind::Mark, 0, 4, 3),
        Skill::new(Class::Thief, "Vol de PV", SkillKind::DrainHp, 12, 6, 3),
        Skill::new(
            Class::Thief,
            "Attaque sournoise",
            SkillKind::Attack,
            19,
            12,
            5,
        ),
        Skill::new(
            Class::Thief,
            "Jugement d'Aeber",
            SkillKind::Attack,
            30,
            24,
            8,
        ),
    ]
}
