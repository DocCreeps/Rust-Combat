use super::combat::attack_outcome_damage;
use crate::{
    Character, Class, CombatError, EffectRecipient, GameRng, MAX_EQUIPPED_SKILLS, Skill,
    SkillEffect, SkillKind, SkillUseResult, SupportSkill,
};

impl Character {
    // Construit la liste de compétences définie pour cette classe.
    pub fn skills(&self) -> &[Skill] {
        &self.skills
    }

    /// Compétences déjà débloquées et leur index dans le livre de compétences.

    pub fn available_skills(&self) -> Vec<(usize, &Skill)> {
        self.skills
            .iter()
            .enumerate()
            .filter(|(_, skill)| {
                skill.required_level <= self.level
                    && self.has_class(skill.job)
                    && !(skill.once_per_battle && skill.used_this_battle)
            })
            .collect()
    }

    /// Compétences déverrouillées que le personnage peut payer maintenant.
    pub fn usable_skills(&self) -> Vec<(usize, &Skill)> {
        self.available_skills()
            .into_iter()
            .filter(|(_, skill)| skill.mana_cost <= self.mp)
            .collect()
    }

    // Prête les compétences de soutien déjà débloquées par le niveau.
    pub fn unlocked_support_skills(&self) -> &[SupportSkill] {
        &self.unlocked_support_skills
    }

    // Prête la liste des compétences de soutien actuellement équipées.
    pub fn equipped_support_skills(&self) -> &[SupportSkill] {
        &self.equipped_support_skills
    }

    // Vérifie si cette compétence de soutien occupe déjà un emplacement.
    pub fn is_support_skill_equipped(&self, support_skill: SupportSkill) -> bool {
        self.equipped_support_skills.contains(&support_skill)
    }

    // Vérifie le déblocage et les emplacements disponibles avant d’équiper le passif.
    pub fn equip_support_skill(&mut self, support_skill: SupportSkill) -> Result<(), CombatError> {
        if !self.unlocked_support_skills.contains(&support_skill) {
            return Err(CombatError::SupportSkillLocked {
                required_level: support_skill.required_level(),
            });
        }
        if self.is_support_skill_equipped(support_skill) {
            return Err(CombatError::SkillAlreadyEquipped);
        }
        if self.equipped_support_skills.len() >= MAX_EQUIPPED_SKILLS {
            return Err(CombatError::SkillSlotsFull);
        }
        self.equipped_support_skills.push(support_skill);
        self.clamp_resources();
        Ok(())
    }

    // Retire la compétence de soutien des emplacements équipés.
    pub fn unequip_support_skill(&mut self, support_skill: SupportSkill) -> bool {
        let Some(position) = self
            .equipped_support_skills
            .iter()
            .position(|equipped| *equipped == support_skill)
        else {
            return false;
        };
        self.equipped_support_skills.remove(position);
        self.clamp_resources();
        true
    }

    // Ramène les PV et PM dans leurs limites après un changement de statistiques.
    fn clamp_resources(&mut self) {
        let stats = self.stats();
        self.hp = self.hp.min(stats.max_hp);
        self.mp = self.mp.min(stats.max_mp);
    }

    // Ajoute les passifs du métier que le personnage vient de débloquer.
    pub(super) fn unlock_support_skills_for_job(&mut self, job: Class) {
        for support_skill in job.support_skills() {
            if support_skill.required_level() <= self.level
                && !self.unlocked_support_skills.contains(support_skill)
            {
                self.unlocked_support_skills.push(*support_skill);
            }
        }
    }

    // Vérifie les conditions, dépense les PM, applique l’effet et enregistre l’utilisation.
    pub fn use_skill(
        &mut self,
        skill_index: usize,
        target: &mut Character,
        rng: &mut GameRng,
    ) -> Result<SkillUseResult, CombatError> {
        let skill = self
            .skills
            .get(skill_index)
            .ok_or(CombatError::InvalidIndex)?;
        if !self.has_class(skill.job) {
            return Err(CombatError::SkillJobUnavailable { job: skill.job });
        }
        if self.level < skill.required_level {
            return Err(CombatError::SkillLocked {
                required_level: skill.required_level,
            });
        }
        let kind = skill.kind;
        let level = skill.level;
        let power = skill.power + (i32::from(level) - 1) * 3;
        let mana_cost = skill.mana_cost;

        if self.mp < mana_cost {
            return Err(CombatError::NotEnoughMana);
        }
        if skill.once_per_battle && skill.used_this_battle {
            return Err(CombatError::SkillAlreadyUsed);
        }
        if kind == SkillKind::Shield && !target.is_alive() {
            return Err(CombatError::TargetUnavailable);
        }
        self.mp -= mana_cost;

        let mut effects = Vec::with_capacity(2);
        match kind {
            SkillKind::Attack => {
                let attack_power = self.stats().attack + power;
                effects.push(SkillEffect::Attack(self.resolve_attack(
                    target,
                    attack_power,
                    rng,
                )));
            }
            SkillKind::Heal => {
                let healing = self.healing_amount(power);
                let restored = self.restore_hp(healing);
                effects.push(SkillEffect::HpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: restored,
                });
            }
            SkillKind::Analyze => effects.push(SkillEffect::Analyzed {
                hp: target.hp(),
                max_hp: target.stats().max_hp,
            }),
            SkillKind::DrainHp => {
                let outcome = self.resolve_attack(target, (self.stats().attack + power) * 2, rng);
                let restored = self.restore_hp(attack_outcome_damage(outcome) / 2);
                effects.push(SkillEffect::Attack(outcome));
                effects.push(SkillEffect::HpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: restored,
                });
            }
            SkillKind::DrainMp => {
                let outcome = self.resolve_attack(target, (self.stats().attack + power) * 2, rng);
                let damage = attack_outcome_damage(outcome);
                let restored = self.restore_mp(if damage > 0 { (damage / 10).max(1) } else { 0 });
                effects.push(SkillEffect::Attack(outcome));
                effects.push(SkillEffect::MpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: restored,
                });
            }
            SkillKind::Restore => {
                let hp_percent = power.clamp(1, 60);
                let mp_percent = (power * 2 / 3).clamp(1, 40);
                let hp = self.restore_hp(self.stats().max_hp * hp_percent / 100);
                let mp = self.restore_mp(self.stats().max_mp * mp_percent / 100);
                effects.push(SkillEffect::HpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: hp,
                });
                effects.push(SkillEffect::MpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: mp,
                });
            }
            SkillKind::RestoreMana => {
                let restored = self.restore_mp(self.stats().max_mp * power.clamp(1, 40) / 100);
                effects.push(SkillEffect::MpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: restored,
                });
            }
            SkillKind::RestoreAlly => {
                let percent = power.clamp(1, 75);
                let hp = self.restore_hp(self.stats().max_hp * percent / 100);
                let mp = self.restore_mp(self.stats().max_mp * percent / 100);
                effects.push(SkillEffect::HpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: hp,
                });
                effects.push(SkillEffect::MpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: mp,
                });
            }
            SkillKind::AttackAndHeal => {
                let outcome = self.resolve_attack(target, self.stats().attack + power, rng);
                let restored = self.restore_hp(attack_outcome_damage(outcome) / 2);
                effects.push(SkillEffect::Attack(outcome));
                effects.push(SkillEffect::HpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: restored,
                });
            }
            SkillKind::AttackAndRestoreMana => {
                let outcome = self.resolve_attack(target, self.stats().attack + power, rng);
                let damage = attack_outcome_damage(outcome);
                let restored = self.restore_mp(if damage > 0 { (damage / 4).max(1) } else { 0 });
                effects.push(SkillEffect::Attack(outcome));
                effects.push(SkillEffect::MpRestored {
                    recipient: EffectRecipient::Caster,
                    amount: restored,
                });
            }
            SkillKind::CollectGold => {
                let amount = power.max(1) as u32;
                self.gain_gold(amount);
                effects.push(SkillEffect::GoldCollected(amount));
            }
            SkillKind::AttackAndCollectGold => {
                let outcome = self.resolve_attack(target, self.stats().attack + power, rng);
                let amount = (attack_outcome_damage(outcome) / 4).max(0) as u32;
                self.gain_gold(amount);
                effects.push(SkillEffect::Attack(outcome));
                effects.push(SkillEffect::GoldCollected(amount));
            }
            SkillKind::Guard => {
                let reduction_percent = (50 + power).clamp(50, 85) as u8;
                self.set_guard(reduction_percent);
                effects.push(SkillEffect::Guarded { reduction_percent });
            }
            SkillKind::Shield => effects.push(self.apply_shield(target, 50 + power)?),
            SkillKind::Mark => {
                let bonus_percent = 20;
                target.effects.marked_bonus_percent = bonus_percent;
                effects.push(SkillEffect::Marked { bonus_percent });
            }
        }
        if self.skills[skill_index].once_per_battle {
            self.skills[skill_index].used_this_battle = true;
        }
        let reached_level = self.skills[skill_index].record_use();
        Ok(SkillUseResult {
            effects,
            reached_level,
        })
    }

    /// La Bobine d'Arkar restaure une partie des PV et des MP d'un allié, même s'il est K.O.

    pub fn use_restore_on(
        &mut self,
        skill_index: usize,
        ally: &mut Character,
    ) -> Result<SkillUseResult, CombatError> {
        let skill = self
            .skills
            .get(skill_index)
            .ok_or(CombatError::InvalidIndex)?;
        if !self.has_class(skill.job) {
            return Err(CombatError::SkillJobUnavailable { job: skill.job });
        }
        if skill.kind != SkillKind::RestoreAlly {
            return Err(CombatError::NotSupportSkill);
        }
        if self.level < skill.required_level {
            return Err(CombatError::SkillLocked {
                required_level: skill.required_level,
            });
        }
        if self.mp < skill.mana_cost {
            return Err(CombatError::NotEnoughMana);
        }
        if skill.once_per_battle && skill.used_this_battle {
            return Err(CombatError::SkillAlreadyUsed);
        }

        let percent = (skill.power + (i32::from(skill.level) - 1) * 3).clamp(1, 75);
        self.mp -= skill.mana_cost;
        let hp = ally.restore_hp(ally.stats().max_hp * percent / 100);
        let mp = ally.restore_mp(ally.stats().max_mp * percent / 100);
        self.skills[skill_index].used_this_battle = skill.once_per_battle;
        let reached_level = self.skills[skill_index].record_use();
        Ok(SkillUseResult {
            effects: vec![
                SkillEffect::HpRestored {
                    recipient: EffectRecipient::Target,
                    amount: hp,
                },
                SkillEffect::MpRestored {
                    recipient: EffectRecipient::Target,
                    amount: mp,
                },
            ],
            reached_level,
        })
    }

    /// La Prière pour la pluie rend des MP à un allié (version simplifiée de l'effet de groupe).

    pub fn use_mana_restore_on(
        &mut self,
        skill_index: usize,
        ally: &mut Character,
    ) -> Result<SkillUseResult, CombatError> {
        let skill = self
            .skills
            .get(skill_index)
            .ok_or(CombatError::InvalidIndex)?;
        if !self.has_class(skill.job) {
            return Err(CombatError::SkillJobUnavailable { job: skill.job });
        }
        if skill.kind != SkillKind::RestoreMana {
            return Err(CombatError::NotSupportSkill);
        }
        if self.level < skill.required_level {
            return Err(CombatError::SkillLocked {
                required_level: skill.required_level,
            });
        }
        if self.mp < skill.mana_cost {
            return Err(CombatError::NotEnoughMana);
        }
        if skill.once_per_battle && skill.used_this_battle {
            return Err(CombatError::SkillAlreadyUsed);
        }
        if !ally.is_alive() {
            return Err(CombatError::TargetUnavailable);
        }

        let percent = (skill.power + (i32::from(skill.level) - 1) * 3).clamp(1, 40);
        self.mp -= skill.mana_cost;
        let restored = ally.restore_mp(ally.stats().max_mp * percent / 100);
        self.skills[skill_index].used_this_battle = skill.once_per_battle;
        let reached_level = self.skills[skill_index].record_use();
        Ok(SkillUseResult {
            effects: vec![SkillEffect::MpRestored {
                recipient: EffectRecipient::Target,
                amount: restored,
            }],
            reached_level,
        })
    }

    /// Les métiers de soin peuvent appliquer une compétence à un autre personnage.

    pub fn use_heal_on(
        &mut self,
        skill_index: usize,
        ally: &mut Character,
    ) -> Result<SkillUseResult, CombatError> {
        let skill = self
            .skills
            .get(skill_index)
            .ok_or(CombatError::InvalidIndex)?;
        if !self.has_class(skill.job) {
            return Err(CombatError::SkillJobUnavailable { job: skill.job });
        }
        if skill.kind != SkillKind::Heal {
            return Err(CombatError::NotHealingSkill);
        }
        if ![
            Class::Cleric,
            Class::Apothecary,
            Class::Arcanist,
            Class::Conjurer,
        ]
        .into_iter()
        .any(|job| self.has_class(job))
        {
            return Err(CombatError::NotHealingSkill);
        }
        if self.level < skill.required_level {
            return Err(CombatError::SkillLocked {
                required_level: skill.required_level,
            });
        }
        if self.mp < skill.mana_cost {
            return Err(CombatError::NotEnoughMana);
        }

        let healing = self.healing_amount(skill.power + (i32::from(skill.level) - 1) * 3);
        self.mp -= skill.mana_cost;
        let restored = ally.restore_hp(healing);
        let reached_level = self.skills[skill_index].record_use();
        Ok(SkillUseResult {
            effects: vec![SkillEffect::HpRestored {
                recipient: EffectRecipient::Target,
                amount: restored,
            }],
            reached_level,
        })
    }

    /// Pose une garde sur soi sans emprunter deux fois le même personnage.

    pub fn use_shield_on_self(
        &mut self,
        skill_index: usize,
    ) -> Result<SkillUseResult, CombatError> {
        let skill = self
            .skills
            .get(skill_index)
            .ok_or(CombatError::InvalidIndex)?;
        if !self.has_class(skill.job) {
            return Err(CombatError::SkillJobUnavailable { job: skill.job });
        }
        if skill.kind != SkillKind::Shield {
            return Err(CombatError::NotSupportSkill);
        }
        if self.level < skill.required_level {
            return Err(CombatError::SkillLocked {
                required_level: skill.required_level,
            });
        }
        if self.mp < skill.mana_cost {
            return Err(CombatError::NotEnoughMana);
        }
        let reduction_percent =
            (50 + skill.power + (i32::from(skill.level) - 1) * 3).clamp(50, 85) as u8;
        self.mp -= skill.mana_cost;
        let effect = self.apply_shield_to_self(reduction_percent);
        let reached_level = self.skills[skill_index].record_use();
        Ok(SkillUseResult {
            effects: vec![effect],
            reached_level,
        })
    }

    /// Une protection coûte un tour et des MP; le personnage choisit un allié en cible.

    pub fn use_shield_on(
        &mut self,
        skill_index: usize,
        ally: &mut Character,
    ) -> Result<SkillUseResult, CombatError> {
        let skill = self
            .skills
            .get(skill_index)
            .ok_or(CombatError::InvalidIndex)?;
        if !self.has_class(skill.job) {
            return Err(CombatError::SkillJobUnavailable { job: skill.job });
        }
        if skill.kind != SkillKind::Shield {
            return Err(CombatError::NotSupportSkill);
        }
        if self.level < skill.required_level {
            return Err(CombatError::SkillLocked {
                required_level: skill.required_level,
            });
        }
        if self.mp < skill.mana_cost {
            return Err(CombatError::NotEnoughMana);
        }
        if !ally.is_alive() {
            return Err(CombatError::TargetUnavailable);
        }

        let reduction_percent = (50 + skill.power + (i32::from(skill.level) - 1) * 3).clamp(50, 85);
        self.mp -= skill.mana_cost;
        let effect = self.apply_shield(ally, reduction_percent)?;
        let reached_level = self.skills[skill_index].record_use();
        Ok(SkillUseResult {
            effects: vec![effect],
            reached_level,
        })
    }

    // Calcule la puissance d’un soin à partir de la statistique de soin du personnage.
    fn healing_amount(&self, power: i32) -> i32 {
        let base = self.stats().healing + power;
        base
    }

    // Applique l’effet de bouclier et consomme les PM requis.
    fn apply_shield(
        &mut self,
        ally: &mut Character,
        reduction_percent: i32,
    ) -> Result<SkillEffect, CombatError> {
        if !ally.is_alive() {
            return Err(CombatError::TargetUnavailable);
        }

        ally.set_guard(reduction_percent as u8);
        Ok(SkillEffect::Shielded {
            recipient: EffectRecipient::Target,
            reduction_percent: ally.effects.guard_reduction_percent,
        })
    }

    // Applique un bouclier au personnage et mémorise sa réduction de dégâts.
    fn apply_shield_to_self(&mut self, reduction_percent: u8) -> SkillEffect {
        self.set_guard(reduction_percent);
        SkillEffect::Shielded {
            recipient: EffectRecipient::Caster,
            reduction_percent: self.effects.guard_reduction_percent,
        }
    }

    // Enregistre le pourcentage de dégâts absorbé par la garde.
    pub(super) fn set_guard(&mut self, reduction_percent: u8) {
        let reduction_percent = if self.effects.guarding {
            self.effects.guard_reduction_percent.max(reduction_percent)
        } else {
            reduction_percent
        };
        self.effects.guarding = true;
        self.effects.guard_reduction_percent = reduction_percent.clamp(50, 85);
    }
}
