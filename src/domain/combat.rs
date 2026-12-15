#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackOutcome {
    Missed,
    Blocked { damage: i32 },
    Hit { damage: i32 },
    Critical { damage: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillEffect {
    Attack(AttackOutcome),
    Heal(i32),
    Analyzed {
        hp: i32,
        max_hp: i32,
    },
    HpDrained {
        outcome: AttackOutcome,
        restored: i32,
    },
    MpDrained {
        outcome: AttackOutcome,
        restored: i32,
    },
    Restored {
        hp: i32,
        mp: i32,
    },
    ManaRestored(i32),
    AllyRestored {
        hp: i32,
        mp: i32,
    },
    AttackAndHeal {
        outcome: AttackOutcome,
        restored: i32,
    },
    AttackAndRestoreMana {
        outcome: AttackOutcome,
        restored: i32,
    },
    GoldCollected(u32),
    AttackAndCollectedGold {
        outcome: AttackOutcome,
        amount: u32,
    },
    Guarded {
        reduction_percent: u8,
    },
    Shielded {
        reduction_percent: u8,
    },
    Marked {
        bonus_percent: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillUseResult {
    pub effect: SkillEffect,
    pub reached_level: Option<u8>,
}
