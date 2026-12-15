use crate::{Class, Skill, SkillKind, Stats, SupportSkill};

pub(super) const SUPPORT_SKILLS: &[SupportSkill] =
    &[SupportSkill::DancerGrace, SupportSkill::Encore];

pub(super) fn starting_stats() -> Stats {
    Stats {
        max_hp: 82,
        max_mp: 30,
        attack: 10,
        defense: 6,
        healing: 13,
        speed: 12,
    }
}

pub(super) fn skills() -> Vec<Skill> {
    vec![
        Skill::new(Class::Dancer, "Danse du lion", SkillKind::Mark, 0, 4, 1),
        Skill::new(Class::Dancer, "Ruade fatale", SkillKind::Attack, 11, 10, 1),
        Skill::new(Class::Dancer, "Parade du paon", SkillKind::Mark, 0, 4, 3),
        Skill::new(
            Class::Dancer,
            "Vent tourbillonnant",
            SkillKind::Attack,
            13,
            7,
            3,
        ),
        Skill::new(
            Class::Dancer,
            "Danse du kodachi",
            SkillKind::Attack,
            17,
            9,
            5,
        ),
        Skill::new(
            Class::Dancer,
            "Grâce déroutante",
            SkillKind::Attack,
            22,
            18,
            8,
        ),
    ]
}
