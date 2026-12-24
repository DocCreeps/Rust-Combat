use crate::{Character, Class, CombatError, MAX_CHARACTER_LEVEL};

impl Character {
    // Prête la liste des métiers avancés déjà débloqués.
    pub fn unlocked_advanced_jobs(&self) -> &[Class] {
        &self.unlocked_advanced_jobs
    }

    // Ajoute un métier avancé aux choix disponibles après validation du niveau requis.
    pub fn unlock_advanced_job(&mut self, job: Class) -> Result<(), CombatError> {
        let Some(required_level) = job.advanced_license() else {
            return Err(CombatError::NotAnAdvancedJob);
        };
        if self.level < required_level {
            return Err(CombatError::AdvancedJobLocked { required_level });
        }
        if self.unlocked_advanced_jobs.contains(&job) {
            return Err(CombatError::AdvancedJobAlreadyUnlocked);
        }
        self.unlocked_advanced_jobs.push(job);
        Ok(())
    }

    // Renvoie le niveau actuel du personnage.
    pub fn level(&self) -> u32 {
        self.level
    }

    // Renvoie l’expérience accumulée vers le prochain niveau.
    pub fn experience(&self) -> u32 {
        self.experience
    }

    // Calcule l’expérience encore nécessaire pour atteindre le niveau suivant.
    pub fn experience_to_next_level(&self) -> u32 {
        if self.level >= MAX_CHARACTER_LEVEL {
            0
        } else {
            100_u32.saturating_add(self.level.saturating_sub(1).saturating_mul(125))
        }
    }

    // Change le métier secondaire et ajuste les statistiques du personnage.
    pub fn change_secondary_class(
        &mut self,
        secondary_class: Option<Class>,
    ) -> Result<(), CombatError> {
        if self.level < 10 {
            return Err(CombatError::SecondaryClassLocked);
        }
        if secondary_class == Some(self.class()) {
            return Err(CombatError::PrimaryClassCannotBeSecondary);
        }
        if let Some(job) = secondary_class {
            if job.is_advanced() && !self.unlocked_advanced_jobs.contains(&job) {
                return Err(CombatError::AdvancedJobLicenseRequired);
            }
        }
        self.secondary_class = secondary_class;
        if let Some(job) = secondary_class {
            self.unlock_support_skills_for_job(job);
        }
        let stats = self.stats();
        self.hp = self.hp.min(stats.max_hp);
        self.mp = self.mp.min(stats.max_mp);
        Ok(())
    }

    // Ajoute l’expérience et applique tous les niveaux gagnés.
    pub fn gain_experience(&mut self, amount: u32) -> u32 {
        if self.level >= MAX_CHARACTER_LEVEL {
            self.experience = 0;
            return 0;
        }
        self.experience = self.experience.saturating_add(amount);
        let mut levels_gained = 0;
        loop {
            if self.level >= MAX_CHARACTER_LEVEL {
                self.experience = 0;
                break;
            }
            let requirement = self.experience_to_next_level();
            if self.experience < requirement {
                break;
            }
            self.experience -= requirement;
            self.level += 1;
            self.stats.max_hp += 10;
            self.stats.max_mp += 2;
            self.stats.attack += 2;
            self.stats.defense += 1;
            self.stats.healing += 2;
            self.stats.speed += 1;
            self.hp = (self.hp + 10).min(self.stats().max_hp);
            self.mp = (self.mp + 2).min(self.stats().max_mp);
            let primary = self.class();
            self.unlock_support_skills_for_job(primary);
            if let Some(secondary) = self.secondary_class {
                self.unlock_support_skills_for_job(secondary);
            }
            levels_gained += 1;
        }
        levels_gained
    }
}
