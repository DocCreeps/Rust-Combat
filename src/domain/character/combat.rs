use crate::{AttackOutcome, Character, GameRng};

impl Character {
    // Effectue une attaque normale contre la cible et renvoie le résultat obtenu.
    pub fn attack(&mut self, target: &mut Character, rng: &mut GameRng) -> AttackOutcome {
        let attack_power = self.stats().attack;
        self.resolve_attack(target, attack_power, rng)
    }

    // Effectue une attaque avec un bonus de dégâts exprimé en pourcentage.
    pub fn attack_with_bonus_percent(
        &mut self,
        target: &mut Character,
        bonus_percent: i32,
        rng: &mut GameRng,
    ) -> AttackOutcome {
        let attack_power = self.stats().attack * (100 + bonus_percent.clamp(0, 100)) / 100;
        self.resolve_attack(target, attack_power, rng)
    }

    // Active la garde pour réduire les dégâts de la prochaine attaque reçue.
    pub fn defend(&mut self) {
        self.set_guard(50);
    }

    /// Le guerrier attire la prochaine attaque sur lui et en réduit les dégâts.

    pub fn protect_party(&mut self) {
        self.set_guard(50);
        self.effects.protecting_party = true;
    }

    // Indique si le personnage protège actuellement ses alliés.
    pub fn is_protecting_party(&self) -> bool {
        self.effects.protecting_party
    }

    // Tire le résultat aléatoire (raté, bloqué, normal ou critique) puis calcule les dégâts.
    pub(super) fn resolve_attack(
        &mut self,
        target: &mut Character,
        attack_power: i32,
        rng: &mut GameRng,
    ) -> AttackOutcome {
        if !self.is_alive() || !target.is_alive() {
            return AttackOutcome::Missed;
        }
        if rng.range(0, 99) < 10 {
            return AttackOutcome::Missed;
        }

        let target_stats = target.stats();
        let variation = rng.range(85, 115) as i32;
        let mut damage = (attack_power * variation / 100 - target_stats.defense).max(1);
        let mark_bonus_percent = target.effects.marked_bonus_percent;
        damage += damage * i32::from(mark_bonus_percent) / 100;
        let critical = rng.range(0, 99) < 8;
        if critical {
            damage *= 2;
        }

        let normal_block_chance = (5 + target_stats.defense * 2).clamp(5, 40) as u32;
        let block_chance = if target.effects.guarding {
            normal_block_chance.max(75)
        } else {
            normal_block_chance
        };
        if rng.range(0, 99) < block_chance {
            if mark_bonus_percent > 0 {
                target.effects.marked_bonus_percent = 0;
            }
            let blocked_damage = if target.effects.guarding {
                target.receive_damage(damage)
            } else {
                target.receive_damage((damage / 2).max(1))
            };
            return AttackOutcome::Blocked {
                damage: blocked_damage,
            };
        }

        let dealt = target.receive_damage(damage);
        if mark_bonus_percent > 0 {
            target.effects.marked_bonus_percent = 0;
        }
        if critical {
            AttackOutcome::Critical { damage: dealt }
        } else {
            AttackOutcome::Hit { damage: dealt }
        }
    }

    // Rend des PV sans dépasser le maximum et renvoie la quantité réellement restaurée.
    pub(super) fn restore_hp(&mut self, amount: i32) -> i32 {
        let restored = amount.max(0).min(self.stats().max_hp - self.hp);
        self.hp += restored;
        restored
    }

    // Rend des PM sans dépasser le maximum et renvoie la quantité réellement restaurée.
    pub(super) fn restore_mp(&mut self, amount: i32) -> i32 {
        let restored = amount.max(0).min(self.stats().max_mp - self.mp);
        self.mp += restored;
        restored
    }

    // Applique les réductions et retire les dégâts des PV de la cible.
    pub(crate) fn receive_damage(&mut self, amount: i32) -> i32 {
        if !self.is_alive() {
            return 0;
        }
        let reduced = if self.effects.guarding {
            (amount * i32::from(100 - self.effects.guard_reduction_percent) + 99) / 100
        } else {
            amount
        };
        self.effects.guarding = false;
        self.effects.guard_reduction_percent = 0;
        self.effects.protecting_party = false;
        let damage = reduced.max(0).min(self.hp);
        self.hp -= damage;
        damage
    }
}

// Extrait la quantité de dégâts réellement infligée depuis le résultat d’attaque.
pub(super) fn attack_outcome_damage(outcome: AttackOutcome) -> i32 {
    match outcome {
        AttackOutcome::Missed => 0,
        AttackOutcome::Blocked { damage }
        | AttackOutcome::Hit { damage }
        | AttackOutcome::Critical { damage } => damage,
    }
}
