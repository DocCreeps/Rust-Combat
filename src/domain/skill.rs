use crate::Class;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillKind {
    Attack,
    Heal,
    Guard,
    Shield,
    Mark,
    Analyze,
    DrainHp,
    DrainMp,
    Restore,
    RestoreMana,
    RestoreAlly,
    AttackAndHeal,
    AttackAndRestoreMana,
    CollectGold,
    AttackAndCollectGold,
}

#[derive(Debug)]
pub struct Skill {
    pub(crate) name: String,
    pub(crate) job: Class,
    pub(crate) kind: SkillKind,
    pub(crate) power: i32,
    pub(crate) mana_cost: i32,
    pub(crate) required_level: u32,
    pub(crate) level: u8,
    pub(crate) uses_toward_next_level: u8,
    pub(crate) once_per_battle: bool,
    pub(crate) used_this_battle: bool,
}

impl Skill {
    pub(crate) fn new(
        job: Class,
        name: &str,
        kind: SkillKind,
        power: i32,
        mana_cost: i32,
        required_level: u32,
    ) -> Self {
        Self {
            name: name.to_owned(),
            job,
            kind,
            power,
            mana_cost,
            required_level,
            level: 1,
            uses_toward_next_level: 0,
            once_per_battle: false,
            used_this_battle: false,
        }
    }

    pub(crate) fn once_per_battle(mut self) -> Self {
        self.once_per_battle = true;
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn job(&self) -> Class {
        self.job
    }

    pub fn kind(&self) -> SkillKind {
        self.kind
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn mana_cost(&self) -> i32 {
        self.mana_cost
    }

    pub fn required_level(&self) -> u32 {
        self.required_level
    }

    pub fn is_once_per_battle(&self) -> bool {
        self.once_per_battle
    }

    /// Progression vers le prochain rang : utilisations déjà faites / nécessaires.
    pub fn rank_progress(&self) -> Option<(u8, u8)> {
        (self.level < 10).then_some((
            self.uses_toward_next_level,
            self.uses_required_for_next_rank(),
        ))
    }

    fn uses_required_for_next_rank(&self) -> u8 {
        self.level * 2 + 3
    }

    pub(crate) fn record_use(&mut self) -> Option<u8> {
        if self.level >= 10 {
            return None;
        }
        self.uses_toward_next_level += 1;
        let uses_required = self.uses_required_for_next_rank();
        if self.uses_toward_next_level >= uses_required {
            self.uses_toward_next_level = 0;
            self.level += 1;
            Some(self.level)
        } else {
            None
        }
    }
}
