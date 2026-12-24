use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::RapidAssembly, SupportSkill::SpareParts];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 88,
        max_mp: 32,
        attack: 12,
        defense: 8,
        healing: 10,
        speed: 9,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(
            Class::Inventor,
            "Catapulte modulable",
            SkillKind::Attack,
            12,
            6,
            1,
        ),
        Skill::new(
            Class::Inventor,
            "Bottes à ressort",
            SkillKind::Guard,
            12,
            4,
            1,
        ),
        Skill::new(Class::Inventor, "Viseur critique", SkillKind::Mark, 0, 8, 3),
        Skill::new(
            Class::Inventor,
            "Flacon explosif",
            SkillKind::Attack,
            18,
            10,
            3,
        ),
        Skill::new(
            Class::Inventor,
            "Bobine d'Arkar",
            SkillKind::RestoreAlly,
            40,
            0,
            5,
        )
        .once_per_battle(),
        Skill::new(
            Class::Inventor,
            "Marteau accélérateur",
            SkillKind::Attack,
            32,
            12,
            8,
        ),
    ]
}
