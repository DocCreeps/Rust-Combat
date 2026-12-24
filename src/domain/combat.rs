#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackOutcome {
    Missed,
    Blocked { damage: i32 },
    Hit { damage: i32 },
    Critical { damage: i32 },
}

/// Indique à qui un effet de soin ou de protection s’applique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectRecipient {
    Caster,
    Target,
}

/// Un événement produit par l’utilisation d’une compétence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillEffect {
    Attack(AttackOutcome),
    HpRestored {
        recipient: EffectRecipient,
        amount: i32,
    },
    MpRestored {
        recipient: EffectRecipient,
        amount: i32,
    },
    Analyzed {
        hp: i32,
        max_hp: i32,
    },
    GoldCollected(u32),
    Guarded {
        reduction_percent: u8,
    },
    Shielded {
        recipient: EffectRecipient,
        reduction_percent: u8,
    },
    Marked {
        bonus_percent: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillUseResult {
    pub effects: Vec<SkillEffect>,
    pub reached_level: Option<u8>,
}

impl SkillUseResult {
    /// Renvoie le résultat d’attaque produit par la compétence, s’il existe.
    pub fn attack_outcome(&self) -> Option<AttackOutcome> {
        self.effects.iter().find_map(|effect| match effect {
            SkillEffect::Attack(outcome) => Some(*outcome),
            _ => None,
        })
    }

    /// Renvoie les PV restaurés au destinataire indiqué, s’il y a un effet correspondant.
    pub fn hp_restored_for(&self, recipient: EffectRecipient) -> Option<i32> {
        self.effects.iter().find_map(|effect| match effect {
            SkillEffect::HpRestored {
                recipient: effect_recipient,
                amount,
            } if *effect_recipient == recipient => Some(*amount),
            _ => None,
        })
    }

    /// Renvoie les PM restaurés au destinataire indiqué, s’il y a un effet correspondant.
    pub fn mp_restored_for(&self, recipient: EffectRecipient) -> Option<i32> {
        self.effects.iter().find_map(|effect| match effect {
            SkillEffect::MpRestored {
                recipient: effect_recipient,
                amount,
            } if *effect_recipient == recipient => Some(*amount),
            _ => None,
        })
    }
}
