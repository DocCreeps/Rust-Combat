use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::HerbalWisdom, SupportSkill::SecondWind];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 105,
        max_mp: 26,
        attack: 13,
        defense: 9,
        healing: 15,
        speed: 6,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(Class::Apothecary, "Art curatif", SkillKind::Heal, 20, 6, 1),
        Skill::new(Class::Apothecary, "Glaçon", SkillKind::Attack, 9, 7, 1),
        Skill::new(Class::Apothecary, "Thérapie", SkillKind::Shield, 10, 10, 3),
        Skill::new(
            Class::Apothecary,
            "Hache-éclair",
            SkillKind::Attack,
            15,
            9,
            3,
        ),
        Skill::new(Class::Apothecary, "Arsenic", SkillKind::Attack, 20, 12, 5),
        Skill::new(
            Class::Apothecary,
            "Soins continus",
            SkillKind::Heal,
            26,
            9,
            8,
        ),
    ]
}
