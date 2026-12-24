use crate::{ActiveStatus, Character, StatusKind, TurnStatus};

impl Character {
    // Prête l’altération de statut active, s’il y en a une.
    pub fn active_status(&self) -> Option<ActiveStatus> {
        self.effects.status
    }

    // Applique une altération pendant la durée demandée si la cible peut la recevoir.
    pub fn apply_status(&mut self, kind: StatusKind, turns: u8) -> bool {
        if !self.is_alive() || self.effects.status.is_some() || turns == 0 {
            return false;
        }
        self.effects.status = Some(ActiveStatus {
            kind,
            turns_remaining: turns,
        });
        true
    }

    // Retire l’altération demandée et indique si elle était présente.
    pub fn cure_status(&mut self, kind: StatusKind) -> bool {
        if self
            .effects
            .status
            .is_some_and(|status| status.kind() == kind)
        {
            self.effects.status = None;
            true
        } else {
            false
        }
    }

    // Retire toute altération de statut du personnage.
    pub fn clear_status(&mut self) {
        self.effects.status = None;
    }

    // Applique les effets du statut pour ce tour et met à jour sa durée.
    pub fn process_turn_status(&mut self) -> TurnStatus {
        if !self.is_alive() {
            return TurnStatus::None;
        }
        let Some(mut status) = self.effects.status else {
            return TurnStatus::None;
        };
        let result = match status.kind() {
            StatusKind::Poison => {
                let damage = (self.stats().max_hp / 20).max(1);
                let hp_before = self.hp();
                self.receive_damage(damage);
                TurnStatus::Damage {
                    kind: StatusKind::Poison,
                    amount: hp_before - self.hp(),
                }
            }
            StatusKind::Burning => {
                let damage = (self.stats().max_hp / 12).max(1);
                let hp_before = self.hp();
                self.receive_damage(damage);
                TurnStatus::Damage {
                    kind: StatusKind::Burning,
                    amount: hp_before - self.hp(),
                }
            }
            StatusKind::Stunned => TurnStatus::Stunned,
        };

        status.turns_remaining -= 1;
        self.effects.status = (status.turns_remaining > 0).then_some(ActiveStatus {
            turns_remaining: status.turns_remaining,
            ..status
        });
        result
    }
}
