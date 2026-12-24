use crate::domain::item::ItemKind;
use crate::{Character, CombatError, Item};

impl Character {
    // Renvoie la quantité d’or possédée par le personnage.
    pub fn gold(&self) -> u32 {
        self.gold
    }

    // Prête une vue en lecture seule sur les objets du sac. `&self` emprunte l’objet sans modifier son inventaire.
    pub fn inventory(&self) -> &[Item] {
        &self.inventory
    }

    /// Équipement possédé et déjà accessible au niveau courant.

    pub fn equippable_items(&self) -> Vec<(usize, &Item)> {
        self.inventory
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                item.required_level <= self.level
                    && matches!(
                        item.kind,
                        ItemKind::Weapon { .. }
                            | ItemKind::Armor { .. }
                            | ItemKind::Accessory { .. }
                    )
            })
            .collect()
    }

    /// Potions présentes dans le sac; les armes et armures ne sont pas proposées à l'usage.

    pub fn usable_items(&self) -> Vec<(usize, &Item)> {
        self.inventory
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                matches!(
                    item.kind,
                    ItemKind::HealthPotion { .. }
                        if self.is_alive() && self.hp < self.stats().max_hp
                )
                    || matches!(item.kind, ItemKind::ManaPotion { .. } if self.is_alive() && self.mp < self.stats().max_mp)
                    || matches!(item.kind, ItemKind::Revival { .. } if !self.is_alive())
                    || matches!(item.kind, ItemKind::Remedy { cures } if self.active_status().is_some_and(|status| status.kind() == cures))
            })
            .collect()
    }

    // Prête en lecture l’arme actuellement équipée, si le personnage en a une.
    pub fn equipped_weapon(&self) -> Option<&Item> {
        self.weapon.as_ref()
    }

    // Prête en lecture l’armure actuellement équipée, si le personnage en a une.
    pub fn equipped_armor(&self) -> Option<&Item> {
        self.armor.as_ref()
    }

    // Prête en lecture l’accessoire actuellement équipé, si le personnage en a un.
    pub fn equipped_accessory(&self) -> Option<&Item> {
        self.accessory.as_ref()
    }

    // Ajoute l’objet au sac ou augmente la quantité d’une pile existante.
    pub fn add_item(&mut self, mut item: Item) {
        if item.is_stackable()
            && let Some(existing) = self.inventory.iter_mut().find(|existing| {
                existing.is_stackable() && existing.catalog_id() == item.catalog_id()
            })
        {
            existing.quantity = existing.quantity.saturating_add(item.quantity);
            return;
        }
        item.quantity = item.quantity.max(1);
        self.inventory.push(item);
    }

    // Ajoute l’or gagné à la bourse du personnage.
    pub fn gain_gold(&mut self, amount: u32) {
        self.gold = self.gold.saturating_add(amount);
    }

    // Vérifie le prix, dépense l’or puis place l’objet acheté dans le sac.
    pub fn buy_item(&mut self, item: Item, price: u32) -> Result<(), CombatError> {
        if self.level < item.required_level {
            return Err(CombatError::ItemLevelLocked {
                required_level: item.required_level,
            });
        }
        if self.gold < price {
            return Err(CombatError::NotEnoughGold);
        }
        self.gold -= price;
        self.inventory.push(item);
        Ok(())
    }

    // Retire l’or demandé ou renvoie une erreur si le personnage n’en a pas assez.
    pub fn spend_gold(&mut self, amount: u32) -> Result<(), CombatError> {
        if self.gold < amount {
            return Err(CombatError::NotEnoughGold);
        }
        self.gold -= amount;
        Ok(())
    }

    // Récupère une partie des PV et PM du personnage.
    pub fn rest(&mut self) -> (i32, i32) {
        let stats = self.stats();
        let hp_restored = stats.max_hp - self.hp;
        let mp_restored = stats.max_mp - self.mp;
        self.hp = stats.max_hp;
        self.mp = stats.max_mp;
        (hp_restored, mp_restored)
    }

    /// L'auberge rend une part variable des PV/PM manquants sans ranimer un personnage.
    pub fn recover_partially(&mut self, hp_percent: u32, mp_percent: u32) -> (i32, i32) {
        if !self.is_alive() {
            return (0, 0);
        }
        let stats = self.stats();
        let hp_missing = stats.max_hp - self.hp;
        let mp_missing = stats.max_mp - self.mp;
        let hp_amount = recovery_amount(hp_missing, hp_percent);
        let mp_amount = recovery_amount(mp_missing, mp_percent);
        let hp = self.restore_hp(hp_amount);
        let mp = self.restore_mp(mp_amount);
        (hp, mp)
    }

    /// L'église restaure complètement un personnage, y compris s'il est K.O.
    pub fn revive_and_restore(&mut self) {
        let stats = self.stats();
        self.hp = stats.max_hp;
        self.mp = stats.max_mp;
        self.clear_combat_effects();
    }

    // Déplace un objet du sac de ce personnage vers celui du destinataire.
    pub fn transfer_item_to(
        &mut self,
        recipient: &mut Character,
        item_index: usize,
    ) -> Result<(), CombatError> {
        if item_index >= self.inventory.len() {
            return Err(CombatError::InvalidIndex);
        }
        let item = self.inventory.remove(item_index);
        recipient.add_item(item);
        Ok(())
    }

    // Déplace un objet du sac vers son emplacement d’équipement.
    pub fn equip_item(&mut self, item_index: usize) -> Result<(), CombatError> {
        let item = self
            .inventory
            .get(item_index)
            .ok_or(CombatError::InvalidIndex)?;
        if self.level < item.required_level {
            return Err(CombatError::ItemLevelLocked {
                required_level: item.required_level,
            });
        }
        let kind = item.kind;
        match kind {
            ItemKind::Weapon { .. } => {
                let new_item = self.inventory.remove(item_index);
                if let Some(old_item) = self.weapon.replace(new_item) {
                    self.inventory.push(old_item);
                }
            }
            ItemKind::Armor { .. } => {
                let new_item = self.inventory.remove(item_index);
                if let Some(old_item) = self.armor.replace(new_item) {
                    self.inventory.push(old_item);
                }
            }
            ItemKind::Accessory { .. } => {
                let new_item = self.inventory.remove(item_index);
                if let Some(old_item) = self.accessory.replace(new_item) {
                    self.inventory.push(old_item);
                }
            }
            ItemKind::HealthPotion { .. }
            | ItemKind::ManaPotion { .. }
            | ItemKind::Revival { .. }
            | ItemKind::Remedy { .. }
            | ItemKind::QuestMaterial => {
                return Err(CombatError::NotEquipable);
            }
        }
        Ok(())
    }

    // Utilise un objet sur ce personnage puis retire une unité du sac.
    pub fn use_item(&mut self, item_index: usize) -> Result<i32, CombatError> {
        let item = self
            .inventory
            .get(item_index)
            .ok_or(CombatError::InvalidIndex)?;
        let kind = item.kind;
        match kind {
            ItemKind::HealthPotion { healing } => {
                if !self.is_alive() {
                    return Err(CombatError::TargetUnavailable);
                }
                if self.hp >= self.stats().max_hp {
                    return Err(CombatError::ResourceAlreadyFull);
                }
                self.consume_inventory_unit(item_index);
                Ok(self.restore_hp(healing))
            }
            ItemKind::ManaPotion { mana } => {
                if !self.is_alive() {
                    return Err(CombatError::TargetUnavailable);
                }
                if self.mp >= self.stats().max_mp {
                    return Err(CombatError::ResourceAlreadyFull);
                }
                self.consume_inventory_unit(item_index);
                let restored = mana.min(self.stats().max_mp - self.mp);
                self.mp += restored;
                Ok(restored)
            }
            ItemKind::Revival { hp_percent } => {
                if self.is_alive() {
                    return Err(CombatError::TargetUnavailable);
                }
                self.consume_inventory_unit(item_index);
                Ok(self.revive_with_hp_percent(hp_percent))
            }
            ItemKind::Remedy { cures } => {
                if !self.cure_status(cures) {
                    return Err(CombatError::NoMatchingStatus);
                }
                self.consume_inventory_unit(item_index);
                Ok(0)
            }
            ItemKind::Weapon { .. }
            | ItemKind::Armor { .. }
            | ItemKind::Accessory { .. }
            | ItemKind::QuestMaterial => Err(CombatError::NotConsumable),
        }
    }

    /// Consomme un objet de son inventaire et l'applique à un autre membre.
    pub fn use_item_on(
        &mut self,
        item_index: usize,
        target: &mut Character,
    ) -> Result<i32, CombatError> {
        let kind = self
            .inventory
            .get(item_index)
            .ok_or(CombatError::InvalidIndex)?
            .kind;
        match kind {
            ItemKind::HealthPotion { healing } => {
                if !target.is_alive() {
                    return Err(CombatError::TargetUnavailable);
                }
                if target.hp >= target.stats().max_hp {
                    return Err(CombatError::ResourceAlreadyFull);
                }
                let restored = target.restore_hp(healing);
                self.consume_inventory_unit(item_index);
                Ok(restored)
            }
            ItemKind::ManaPotion { mana } => {
                if !target.is_alive() {
                    return Err(CombatError::TargetUnavailable);
                }
                if target.mp >= target.stats().max_mp {
                    return Err(CombatError::ResourceAlreadyFull);
                }
                let restored = target.restore_mp(mana);
                self.consume_inventory_unit(item_index);
                Ok(restored)
            }
            ItemKind::Revival { hp_percent } => {
                if target.is_alive() {
                    return Err(CombatError::TargetUnavailable);
                }
                let restored = target.revive_with_hp_percent(hp_percent);
                self.consume_inventory_unit(item_index);
                Ok(restored)
            }
            ItemKind::Remedy { cures } => {
                if !target.cure_status(cures) {
                    return Err(CombatError::NoMatchingStatus);
                }
                self.consume_inventory_unit(item_index);
                Ok(0)
            }
            ItemKind::Weapon { .. }
            | ItemKind::Armor { .. }
            | ItemKind::Accessory { .. }
            | ItemKind::QuestMaterial => Err(CombatError::NotConsumable),
        }
    }

    // Retire une unité de l’objet consommé et enlève la pile si elle est vide.
    fn consume_inventory_unit(&mut self, item_index: usize) {
        if self.inventory[item_index].quantity > 1 {
            self.inventory[item_index].quantity -= 1;
        } else {
            self.inventory.remove(item_index);
        }
    }

    // Retire la quantité demandée d’un objet ou renvoie une erreur si le sac n’en contient pas assez.
    pub fn remove_item_quantity(
        &mut self,
        item_index: usize,
        quantity: u32,
    ) -> Result<(), CombatError> {
        let item = self
            .inventory
            .get_mut(item_index)
            .ok_or(CombatError::InvalidIndex)?;
        if quantity == 0 || item.quantity < quantity {
            return Err(CombatError::NotEnoughItems);
        }
        item.quantity -= quantity;
        if item.quantity == 0 {
            self.inventory.remove(item_index);
        }
        Ok(())
    }

    /// L'expérience augmente automatiquement le niveau et les statistiques.

    pub fn into_inventory(self) -> Vec<Item> {
        self.inventory
    }
}

impl Character {
    // Ranime le personnage avec le pourcentage de PV maximal indiqué.
    pub fn revive_with_hp_percent(&mut self, percent: u32) -> i32 {
        if self.is_alive() {
            return 0;
        }
        let max_hp = self.stats().max_hp.max(1);
        self.hp = recovery_amount(max_hp, percent).clamp(1, max_hp);
        self.mp = 0;
        self.clear_combat_effects();
        self.hp
    }
}

// Calcule combien de points restaurer à partir des points manquants et du pourcentage choisi.
fn recovery_amount(missing: i32, percent: u32) -> i32 {
    let percent = percent.min(100) as i32;
    missing.max(0).saturating_mul(percent).saturating_add(99) / 100
}
