use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::IronWill, SupportSkill::CombatInstinct];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 100,
        max_mp: 24,
        attack: 15,
        defense: 9,
        healing: 8,
        speed: 7,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(
            Class::Warrior,
            "Taillade agressive",
            SkillKind::Attack,
            10,
            9,
            1,
        ),
        Skill::new(Class::Warrior, "Rempart", SkillKind::Guard, 12, 4, 1),
        Skill::new(
            Class::Warrior,
            "Katana apathique",
            SkillKind::Attack,
            14,
            7,
            3,
        ),
        Skill::new(Class::Warrior, "Incitation", SkillKind::Shield, 10, 4, 3),
        Skill::new(
            Class::Warrior,
            "Katana revanchard",
            SkillKind::Shield,
            16,
            8,
            5,
        ),
        Skill::new(
            Class::Warrior,
            "Lame de Brand",
            SkillKind::Attack,
            30,
            24,
            8,
        ),
    ]
}
