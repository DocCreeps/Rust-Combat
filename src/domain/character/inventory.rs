use crate::domain::item::ItemKind;
use crate::{Character, CombatError, Item};

impl Character {
    pub fn gold(&self) -> u32 {
        self.gold
    }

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
                    ItemKind::HealthPotion { .. } if self.hp < self.stats().max_hp
                )
                    || matches!(item.kind, ItemKind::ManaPotion { .. } if self.mp < self.stats().max_mp)
                    || matches!(item.kind, ItemKind::Remedy { cures } if self.active_status().is_some_and(|status| status.kind() == cures))
            })
            .collect()
    }

    pub fn equipped_weapon(&self) -> Option<&Item> {
        self.weapon.as_ref()
    }

    pub fn equipped_armor(&self) -> Option<&Item> {
        self.armor.as_ref()
    }

    pub fn equipped_accessory(&self) -> Option<&Item> {
        self.accessory.as_ref()
    }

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

    pub fn gain_gold(&mut self, amount: u32) {
        self.gold = self.gold.saturating_add(amount);
    }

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

    pub fn spend_gold(&mut self, amount: u32) -> Result<(), CombatError> {
        if self.gold < amount {
            return Err(CombatError::NotEnoughGold);
        }
        self.gold -= amount;
        Ok(())
    }

    pub fn rest(&mut self) -> (i32, i32) {
        let stats = self.stats();
        let hp_restored = stats.max_hp - self.hp;
        let mp_restored = stats.max_mp - self.mp;
        self.hp = stats.max_hp;
        self.mp = stats.max_mp;
        (hp_restored, mp_restored)
    }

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
            | ItemKind::Remedy { .. }
            | ItemKind::QuestMaterial => {
                return Err(CombatError::NotEquipable);
            }
        }
        Ok(())
    }

    pub fn use_item(&mut self, item_index: usize) -> Result<i32, CombatError> {
        let item = self
            .inventory
            .get(item_index)
            .ok_or(CombatError::InvalidIndex)?;
        let kind = item.kind;
        match kind {
            ItemKind::HealthPotion { healing } => {
                if self.hp >= self.stats().max_hp {
                    return Err(CombatError::ResourceAlreadyFull);
                }
                self.consume_inventory_unit(item_index);
                Ok(self.restore_hp(healing))
            }
            ItemKind::ManaPotion { mana } => {
                if self.mp >= self.stats().max_mp {
                    return Err(CombatError::ResourceAlreadyFull);
                }
                self.consume_inventory_unit(item_index);
                let restored = mana.min(self.stats().max_mp - self.mp);
                self.mp += restored;
                Ok(restored)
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

    fn consume_inventory_unit(&mut self, item_index: usize) {
        if self.inventory[item_index].quantity > 1 {
            self.inventory[item_index].quantity -= 1;
        } else {
            self.inventory.remove(item_index);
        }
    }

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
