use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::WeaponMastery, SupportSkill::Unyielding];

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 115,
        max_mp: 24,
        attack: 17,
        defense: 10,
        healing: 7,
        speed: 6,
    }
}

// Construit la liste des compétences propres à ce métier.
pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(
            Class::Armsmaster,
            "Éclosion armée",
            SkillKind::Attack,
            14,
            20,
            1,
        ),
        Skill::new(
            Class::Armsmaster,
            "Bouclier vengeur",
            SkillKind::Shield,
            18,
            16,
            1,
        ),
        Skill::new(
            Class::Armsmaster,
            "Rugissement céleste",
            SkillKind::Attack,
            21,
            22,
            3,
        ),
        Skill::new(
            Class::Armsmaster,
            "Percée tournante",
            SkillKind::Attack,
            20,
            22,
            3,
        ),
        Skill::new(
            Class::Armsmaster,
            "Danse folâtre",
            SkillKind::Attack,
            24,
            24,
            5,
        ),
        Skill::new(
            Class::Armsmaster,
            "Délivrance",
            SkillKind::Attack,
            40,
            30,
            8,
        ),
    ]
}
