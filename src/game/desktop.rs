//! Interface native de l'application.

use std::rc::Rc;

use combat::{
    AttackOutcome, Character, Class, ClassProfile, GameRng, Item, ItemCategory, SkillEffect,
    SkillKind, TurnStatus, experience_reward, item_catalog, item_for_level,
};
use eframe::egui::{self, Align, Color32, Layout, RichText, ScrollArea, Vec2};

use super::{
    battle::{
        escape_chance,
        party::{party_member, party_member_mut, with_party_member_pair_mut},
    },
    locations::{
        church, inn,
        roster::{TAVERN_CANDIDATES, TavernCandidate},
        tavern,
    },
    world::{
        encounters::{self, MonsterEncounter},
        monsters::{MONSTERS, MonsterMove},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    NewGame,
    Map,
    Village,
    Team,
    Inventory,
    Guild,
    Church,
    Inn,
    Shop,
    Tavern,
    Arena,
    Preparation,
    Combat,
    Victory,
    Defeat,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Actor {
    Party(usize),
    Enemy,
}

struct CombatState {
    encounter: MonsterEncounter,
    round: u32,
    order: Vec<Actor>,
    cursor: usize,
    current: Option<Actor>,
    log: Vec<String>,
    show_skills: bool,
    show_items: bool,
    target: usize,
    rewards: Vec<String>,
}

impl CombatState {
    // Prépare l’état initial du combat à partir de la rencontre tirée.
    fn new(encounter: MonsterEncounter) -> Self {
        Self {
            encounter,
            round: 0,
            order: Vec::new(),
            cursor: 0,
            current: None,
            log: Vec::new(),
            show_skills: false,
            show_items: false,
            target: 0,
            rewards: Vec::new(),
        }
    }

    // Ajoute un message au journal de combat.
    fn log(&mut self, message: impl Into<String>) {
        self.log.push(message.into());
        if self.log.len() > 80 {
            self.log.remove(0);
        }
    }
}

pub(super) struct DesktopApp {
    profiles: Vec<Rc<ClassProfile>>,
    hero: Option<Character>,
    companions: Vec<Character>,
    rng: GameRng,
    screen: Screen,
    selected_member: usize,
    selected_target: usize,
    selected_monster: Option<usize>,
    new_name: String,
    new_class: Class,
    combat: Option<CombatState>,
    notice: String,
}

impl DesktopApp {
    // Initialise l’état de l’application à partir du contexte de création egui.
    pub(super) fn new(context: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        let background = Color32::from_rgb(11, 17, 25);
        let panel = Color32::from_rgb(19, 29, 40);
        let button = Color32::from_rgb(30, 44, 58);
        let accent = Color32::from_rgb(93, 218, 180);
        let gold = Color32::from_rgb(226, 184, 112);
        visuals.panel_fill = background;
        visuals.window_fill = panel;
        visuals.faint_bg_color = Color32::from_rgb(25, 38, 51);
        visuals.extreme_bg_color = Color32::from_rgb(8, 13, 19);
        visuals.override_text_color = Some(Color32::from_rgb(235, 242, 245));
        visuals.weak_text_color = Some(Color32::from_rgb(160, 177, 190));
        visuals.selection.bg_fill = Color32::from_rgb(24, 73, 65);
        visuals.selection.stroke = egui::Stroke::new(1.0, accent);
        visuals.window_corner_radius = egui::CornerRadius::same(14);
        visuals.menu_corner_radius = egui::CornerRadius::same(10);
        visuals.widgets.noninteractive.bg_fill = panel;
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0, Color32::from_rgb(39, 57, 72));
        visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(220, 231, 236);
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(10);
        visuals.widgets.inactive.weak_bg_fill = button;
        visuals.widgets.inactive.bg_fill = button;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(48, 69, 84));
        visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(226, 236, 240);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(9);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(34, 60, 67);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, accent);
        visuals.widgets.hovered.fg_stroke.color = Color32::WHITE;
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(9);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(24, 73, 65);
        visuals.widgets.active.bg_fill = Color32::from_rgb(24, 73, 65);
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5, accent);
        visuals.widgets.active.fg_stroke.color = Color32::WHITE;
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(9);
        visuals.widgets.open.weak_bg_fill = Color32::from_rgb(31, 50, 61);
        visuals.widgets.open.bg_fill = panel;
        visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, accent);
        visuals.widgets.open.corner_radius = egui::CornerRadius::same(9);
        visuals.warn_fg_color = gold;
        visuals.button_frame = true;
        context.egui_ctx.set_visuals(visuals);
        context.egui_ctx.global_style_mut(|style| {
            style.spacing.item_spacing = Vec2::new(12.0, 10.0);
            style.spacing.button_padding = Vec2::new(14.0, 8.0);
            style.spacing.interact_size.y = 44.0;
        });
        Self {
            profiles: Class::BASIC
                .into_iter()
                .map(|class| Rc::new(ClassProfile::new(class)))
                .collect(),
            hero: None,
            companions: Vec::new(),
            rng: GameRng::from_entropy(),
            screen: Screen::Home,
            selected_member: 0,
            selected_target: 0,
            selected_monster: None,
            new_name: "Aventurier".to_owned(),
            new_class: Class::Warrior,
            combat: None,
            notice: String::new(),
        }
    }

    // Retrouve le profil de classe et clone son `Rc` pour partager les mêmes données.
    fn profile(&self, class: Class) -> Rc<ClassProfile> {
        Rc::clone(
            self.profiles
                .iter()
                .find(|p| p.class() == class)
                .expect("basic class profile"),
        )
    }

    // Donne au nouveau personnage son équipement et ses objets de départ.
    fn starter_kit(member: &mut Character) {
        member.add_item(Item::starter_weapon());
        let _ = member.equip_item(0);
        member.add_item(Item::health_potion());
    }

    // Crée la partie, choisit le héros et ouvre le premier écran de jeu.
    fn start_new_game(&mut self) {
        let mut hero = Character::new(self.new_name.trim(), self.profile(self.new_class));
        Self::starter_kit(&mut hero);
        self.hero = Some(hero);
        self.companions.clear();
        self.selected_member = 0;
        self.selected_target = 0;
        self.screen = Screen::Map;
        self.persist();
    }

    // Charge les personnages sauvegardés puis reprend la partie.
    fn load_game(&mut self) {
        match super::save::load() {
            Ok((hero, companions)) => {
                self.hero = Some(hero);
                self.companions = companions;
                self.selected_member = 0;
                self.selected_target = 0;
                self.screen = if self.hero.as_ref().is_some_and(|hero| !hero.is_alive()) {
                    self.screen_after_dead_hero()
                } else {
                    Screen::Map
                };
                self.notice = "Partie chargée.".to_owned();
            }
            Err(error) => self.notice = format!("Chargement impossible : {error}"),
        }
    }

    // Écrit l’équipe et sa progression dans le fichier de sauvegarde.
    fn persist(&mut self) {
        if let Some(hero) = &self.hero {
            self.notice = match super::save::save(hero, &self.companions) {
                Ok(()) => "Progression sauvegardée.".to_owned(),
                Err(error) => format!("Sauvegarde impossible : {error}"),
            };
        }
    }

    // Tire une rencontre aléatoire et démarre l’aventure.
    fn start_adventure(&mut self) {
        let Some(hero) = self.hero.as_ref() else {
            return;
        };
        if !hero.is_alive() {
            self.screen = self.screen_after_dead_hero();
            return;
        }
        if let Some(encounter) =
            encounters::random_adventure_enemy(hero.level(), &self.profiles, &mut self.rng)
        {
            self.combat = Some(CombatState::new(encounter));
            self.screen = Screen::Preparation;
        }
    }

    // Crée le monstre du défi choisi et ouvre le combat d’arène.
    fn enter_arena(&mut self, index: usize, level: u32) {
        if self.hero.as_ref().is_some_and(|hero| !hero.is_alive()) {
            self.screen = self.screen_after_dead_hero();
            return;
        }
        if let Some(monster) = MONSTERS.get(index) {
            self.combat = Some(CombatState::new(encounters::make_enemy(
                monster,
                level,
                &self.profiles,
            )));
            self.screen = Screen::Preparation;
        }
    }

    // Renvoie le nombre de personnages actuellement dans l’équipe.
    fn party_count(&self) -> usize {
        self.companions.len() + usize::from(self.hero.is_some())
    }
    // Prête en lecture le membre d’équipe à l’indice demandé.
    fn member(&self, index: usize) -> Option<&Character> {
        Some(party_member(self.hero.as_ref()?, &self.companions, index))
    }
    // Prête en écriture le membre d’équipe à l’indice demandé.
    fn member_mut(&mut self, index: usize) -> Option<&mut Character> {
        Some(party_member_mut(
            self.hero.as_mut()?,
            &mut self.companions,
            index,
        ))
    }
    // Vérifie qu’au moins un membre de l’équipe peut encore combattre.
    fn party_alive(&self) -> bool {
        self.hero.as_ref().is_some_and(Character::is_alive)
            || self.companions.iter().any(Character::is_alive)
    }

    // Vérifie si l’équipe peut payer le service de résurrection.
    fn can_pay_for_resurrection(&self) -> bool {
        let Some(hero) = self.hero.as_ref() else {
            return false;
        };
        let fallen = (0..self.party_count())
            .filter(|index| self.member(*index).is_some_and(|member| !member.is_alive()))
            .count();
        hero.gold() >= church::price(hero.level(), fallen)
    }

    // Choisit l’écran de défaite ou de game over selon la possibilité de ranimer le héros.
    fn screen_after_dead_hero(&mut self) -> Screen {
        if self.can_pay_for_resurrection() {
            return Screen::Church;
        }
        if let Some(owner) = (0..self.party_count()).find(|index| {
            self.member(*index).is_some_and(|member| {
                member
                    .inventory()
                    .iter()
                    .any(|item| item.category() == ItemCategory::Revival)
            })
        }) {
            self.selected_member = owner;
            self.selected_target = 0;
            Screen::Inventory
        } else {
            Screen::GameOver
        }
    }
    // Vérifie si le combattant indiqué est encore en vie.
    fn actor_alive(&self, actor: Actor) -> bool {
        match actor {
            Actor::Party(i) => self.member(i).is_some_and(Character::is_alive),
            Actor::Enemy => self
                .combat
                .as_ref()
                .is_some_and(|s| s.encounter.character.is_alive()),
        }
    }
    // Renvoie le nom du héros, d’un compagnon ou de l’ennemi indiqué.
    fn actor_name(&self, actor: Actor) -> String {
        match actor {
            Actor::Party(i) => self
                .member(i)
                .map(|m| m.name().to_owned())
                .unwrap_or_default(),
            Actor::Enemy => self
                .combat
                .as_ref()
                .map(|s| s.encounter.character.name().to_owned())
                .unwrap_or_default(),
        }
    }

    // Construit l’ordre des tours à partir de la vitesse des combattants.
    fn turn_order(&self) -> Vec<Actor> {
        let mut actors: Vec<_> = (0..self.party_count())
            .filter_map(|i| {
                self.member(i)
                    .filter(|m| m.is_alive())
                    .map(|m| (m.stats().speed, Actor::Party(i)))
            })
            .collect();
        if let Some(enemy) = self.combat.as_ref().map(|s| &s.encounter.character)
            && enemy.is_alive()
        {
            actors.push((enemy.stats().speed, Actor::Enemy));
        }
        actors.sort_by(|a, b| b.0.cmp(&a.0));
        actors.into_iter().map(|(_, actor)| actor).collect()
    }

    // Initialise les participants, l’ordre des tours et le journal du combat.
    fn start_combat(&mut self) {
        if let Some(state) = self.combat.as_mut() {
            state.log(format!(
                "{} niveau {} apparaît !",
                state.encounter.character.name(),
                state.encounter.character.level()
            ));
        }
        self.screen = Screen::Combat;
        self.advance_turn();
    }

    // Passe au prochain combattant vivant et lance son tour.
    fn advance_turn(&mut self) {
        loop {
            if self
                .combat
                .as_ref()
                .is_some_and(|s| !s.encounter.character.is_alive())
            {
                self.finish_victory();
                return;
            }
            if !self.party_alive() {
                self.screen = self.screen_after_dead_hero();
                if let Some(s) = self.combat.as_mut() {
                    s.current = None;
                    s.log("L'équipe est vaincue.");
                }
                self.persist();
                return;
            }
            let round_finished = self
                .combat
                .as_ref()
                .is_some_and(|s| s.cursor >= s.order.len());
            if round_finished {
                let order = self.turn_order();
                let s = self.combat.as_mut().expect("combat active");
                s.round += 1;
                s.cursor = 0;
                s.order = order;
                s.log(format!("— Tour {} —", s.round));
                if s.order.is_empty() {
                    self.screen = Screen::Defeat;
                    return;
                }
            }
            let actor = {
                let s = self.combat.as_mut().expect("combat active");
                let actor = s.order[s.cursor];
                s.cursor += 1;
                actor
            };
            if !self.actor_alive(actor) {
                continue;
            }
            let status = match actor {
                Actor::Enemy => self
                    .combat
                    .as_mut()
                    .expect("combat active")
                    .encounter
                    .character
                    .process_turn_status(),
                Actor::Party(i) => self
                    .member_mut(i)
                    .expect("party actor")
                    .process_turn_status(),
            };
            match status {
                TurnStatus::Damage { kind, amount } => self.push_log(format!(
                    "{} subit {amount} dégâts ({})",
                    self.actor_name(actor),
                    kind.name()
                )),
                TurnStatus::Stunned => {
                    self.push_log(format!(
                        "{} est étourdi et perd son tour.",
                        self.actor_name(actor)
                    ));
                    continue;
                }
                TurnStatus::None => {}
            }
            if !self.actor_alive(actor) {
                continue;
            }
            if actor == Actor::Enemy {
                self.enemy_turn();
            } else {
                self.combat.as_mut().expect("combat active").current = Some(actor);
                return;
            }
        }
    }

    // Ajoute une ligne au journal du combat et limite son historique affiché.
    fn push_log(&mut self, message: String) {
        if let Some(state) = self.combat.as_mut() {
            state.log(message);
        }
    }

    // Choisit et applique l’action du monstre pendant son tour.
    fn enemy_turn(&mut self) {
        let living: Vec<_> = (0..self.party_count())
            .filter(|i| self.member(*i).is_some_and(Character::is_alive))
            .collect();
        if living.is_empty() {
            return;
        }
        let healing_skill = self.combat.as_ref().and_then(|state| {
            let enemy = &state.encounter.character;
            (enemy.hp() * 100 < enemy.stats().max_hp * 35)
                .then(|| {
                    enemy
                        .available_skills()
                        .into_iter()
                        .find(|(_, skill)| {
                            skill.kind() == SkillKind::Heal && skill.mana_cost() <= enemy.mp()
                        })
                        .map(|(index, _)| index)
                })
                .flatten()
        });
        if let Some(skill_index) = healing_skill {
            let result = {
                let state = self.combat.as_mut().expect("combat active");
                let hero = self.hero.as_mut().expect("combat requires hero");
                let target = party_member_mut(hero, &mut self.companions, living[0]);
                state
                    .encounter
                    .character
                    .use_skill(skill_index, target, &mut self.rng)
            };
            if let Ok(result) = result
                && let SkillEffect::Heal(amount) = result.effect
            {
                let enemy_name = self.actor_name(Actor::Enemy);
                self.push_log(format!("{enemy_name} se soigne et récupère {amount} PV."));
                return;
            }
        }
        let protected = living
            .iter()
            .copied()
            .find(|i| self.member(*i).is_some_and(Character::is_protecting_party));
        let target_index = protected
            .unwrap_or_else(|| living[self.rng.range(0, living.len() as u32 - 1) as usize]);
        let target_name = self.actor_name(Actor::Party(target_index));
        let state = self.combat.as_mut().expect("combat active");
        let special = state.encounter.special_move;
        let enemy_name = state.encounter.character.name().to_owned();
        if special.guard_when_low
            && state.encounter.character.hp() * 2 <= state.encounter.character.stats().max_hp
            && self.rng.range(0, 99) < 40
        {
            state.encounter.character.defend();
            state.log(format!("{enemy_name} se met en garde."));
            return;
        }
        let use_special = self.rng.range(0, 99) < special.use_chance;
        if !use_special {
            let attack_skills: Vec<_> = state
                .encounter
                .character
                .available_skills()
                .into_iter()
                .filter(|(_, skill)| {
                    skill.kind() == SkillKind::Attack
                        && skill.mana_cost() <= state.encounter.character.mp()
                })
                .map(|(index, _)| index)
                .collect();
            if !attack_skills.is_empty() && self.rng.range(0, 99) < 25 {
                let skill_index =
                    attack_skills[self.rng.range(0, attack_skills.len() as u32 - 1) as usize];
                let skill_name = state.encounter.character.skills()[skill_index]
                    .name()
                    .to_owned();
                let result = {
                    let hero = self.hero.as_mut().expect("combat requires hero");
                    let target = party_member_mut(hero, &mut self.companions, target_index);
                    state
                        .encounter
                        .character
                        .use_skill(skill_index, target, &mut self.rng)
                };
                if let Ok(result) = result
                    && let SkillEffect::Attack(outcome) = result.effect
                {
                    state.log(format!(
                        "{enemy_name} utilise {skill_name} sur {target_name} : {}",
                        attack_text(outcome)
                    ));
                    return;
                }
            }
        }
        let outcome = {
            let hero = self.hero.as_mut().expect("combat requires hero");
            let target = party_member_mut(hero, &mut self.companions, target_index);
            if use_special {
                state.encounter.character.attack_with_bonus_percent(
                    target,
                    special.bonus_percent,
                    &mut self.rng,
                )
            } else {
                state.encounter.character.attack(target, &mut self.rng)
            }
        };
        let mut text = if use_special {
            format!("{enemy_name} utilise {} sur {target_name} : ", special.name)
        } else {
            format!("{enemy_name} attaque {target_name} : ")
        };
        text.push_str(&attack_text(outcome));
        if use_special
            && outcome_damage(outcome) > 0
            && let Some(status) = special.status
            && self.rng.range(0, 99) < special.status_chance
            && let Some(target) = self.member_mut(target_index)
            && target.apply_status(status, 3)
        {
            text.push_str(&format!(" {} est {}.", target_name, status.name()));
        }
        self.push_log(text);
    }

    // Attribue l’expérience, l’or et le butin puis prépare l’écran de victoire.
    fn finish_victory(&mut self) {
        let (enemy_level, quest_chance, drop, drop_chance) = {
            let Some(s) = self.combat.as_ref() else {
                return;
            };
            (
                s.encounter.character.level(),
                s.encounter.quest_drop_chance,
                s.encounter.specific_drop,
                s.encounter.specific_drop_chance,
            )
        };
        let xp = experience_reward(enemy_level);
        let gold = self.rng.range(10, 18) * enemy_level;
        let mut rewards = Vec::new();
        {
            let hero = self.hero.as_mut().expect("combat requires hero");
            let levels = hero.gain_experience(xp);
            rewards.push(format!("{} gagne {xp} XP.", hero.name()));
            if levels > 0 {
                rewards.push(format!("{} passe niveau {}.", hero.name(), hero.level()));
            }
            hero.gain_gold(gold);
        }
        for member in &mut self.companions {
            let levels = member.gain_experience(xp);
            rewards.push(format!("{} gagne {xp} XP.", member.name()));
            if levels > 0 {
                rewards.push(format!(
                    "{} passe niveau {}.",
                    member.name(),
                    member.level()
                ));
            }
        }
        rewards.push(format!("Le groupe reçoit {gold} or."));
        let level = self.hero.as_ref().expect("hero").level();
        let ordinary = match self.rng.range(0, 99) {
            0..=19 => item_for_level(ItemCategory::HealthPotion, level),
            20..=34 => item_for_level(ItemCategory::ManaPotion, level),
            35..=44 => item_for_level(ItemCategory::Weapon, level)
                .or_else(|| item_for_level(ItemCategory::HealthPotion, level)),
            45..=54 => item_for_level(ItemCategory::Armor, level)
                .or_else(|| item_for_level(ItemCategory::HealthPotion, level)),
            55..=59 => item_for_level(ItemCategory::Accessory, level),
            60..=64 => Some(match self.rng.range(0, 2) {
                0 => Item::antidote(),
                1 => Item::cooling_balm(),
                _ => Item::awakening_salts(),
            }),
            _ => None,
        };
        let mut found = false;
        if let Some(item) = ordinary {
            rewards.push(format!("Butin : {} ×{}.", item.name(), item.quantity()));
            self.hero.as_mut().expect("hero").add_item(item);
            found = true;
        }
        if self.rng.range(0, 99) < drop_chance {
            let item = drop.create_item();
            rewards.push(format!("Butin de monstre : {}.", item.name()));
            self.hero.as_mut().expect("hero").add_item(item);
            found = true;
        }
        if self.rng.range(0, 99) < quest_chance {
            let item = Item::seal_fragment();
            rewards.push(format!("Objet de quête : {}.", item.name()));
            self.hero.as_mut().expect("hero").add_item(item);
            found = true;
        }
        if !found {
            rewards.push("Aucun butin cette fois.".to_owned());
        }
        for member in self.hero.iter_mut().chain(self.companions.iter_mut()) {
            member.clear_combat_effects();
        }
        if let Some(s) = self.combat.as_mut() {
            s.encounter.character.clear_combat_effects();
            s.current = None;
            s.log("Victoire !");
            s.rewards = rewards;
        }
        self.screen = if self.hero.as_ref().is_some_and(|hero| !hero.is_alive()) {
            self.screen_after_dead_hero()
        } else {
            Screen::Victory
        };
        self.persist();
    }

    // Effectue une attaque normale et passe au combattant suivant.
    fn perform_attack(&mut self, index: usize) {
        let s = self.combat.as_mut().expect("combat active");
        let enemy_name = s.encounter.character.name().to_owned();
        let outcome = {
            let hero = self.hero.as_mut().expect("hero");
            party_member_mut(hero, &mut self.companions, index)
                .attack(&mut s.encounter.character, &mut self.rng)
        };
        self.push_log(format!(
            "{} attaque {enemy_name} : {}",
            self.actor_name(Actor::Party(index)),
            attack_text(outcome)
        ));
        self.finish_player_action();
    }

    // Active la garde du personnage pour réduire les dégâts reçus.
    fn perform_defend(&mut self, index: usize) {
        if let Some(member) = self.member_mut(index) {
            member.defend();
            let name = member.name().to_owned();
            self.push_log(format!("{name} se met en garde."));
        }
        self.finish_player_action();
    }

    // Fait protéger l’équipe par ce personnage.
    fn perform_protect(&mut self, index: usize) {
        if let Some(member) = self.member_mut(index) {
            member.protect_party();
            let name = member.name().to_owned();
            self.push_log(format!(
                "{name} protège l'équipe et attire la prochaine attaque."
            ));
        }
        self.finish_player_action();
    }

    // Calcule la chance de fuite et termine le combat si elle réussit.
    fn attempt_flee(&mut self, index: usize) {
        let Some(actor_speed) = self.member(index).map(|member| member.stats().speed) else {
            return;
        };
        let Some(enemy_speed) = self
            .combat
            .as_ref()
            .map(|state| state.encounter.character.stats().speed)
        else {
            return;
        };
        let chance = escape_chance(actor_speed, enemy_speed);
        if self.rng.range(0, 99) < chance {
            for member in self.hero.iter_mut().chain(self.companions.iter_mut()) {
                member.clear_combat_effects();
            }
            self.notice = format!("Fuite réussie. Aucun XP, or ou butin gagné ({chance} %).");
            self.combat = None;
            self.screen = if self.hero.as_ref().is_some_and(|hero| !hero.is_alive()) {
                self.screen_after_dead_hero()
            } else {
                Screen::Map
            };
            self.persist();
        } else {
            self.push_log(format!("La fuite échoue ({chance} % de chance)."));
            self.finish_player_action();
        }
    }

    // Consomme l’objet choisi et applique son effet à la cible.
    fn perform_item(&mut self, index: usize, item_index: usize) {
        let result = self.member_mut(index).map(|member| {
            let name = member
                .inventory()
                .get(item_index)
                .map(|item| item.name().to_owned())
                .unwrap_or_else(|| "objet".to_owned());
            member.use_item(item_index).map(|amount| (name, amount))
        });
        match result {
            Some(Ok((name, amount))) => {
                self.push_log(format!(
                    "{} utilise {name} (+{amount}).",
                    self.actor_name(Actor::Party(index))
                ));
                self.finish_player_action();
            }
            Some(Err(error)) => self.notice = format!("Objet inutilisable : {error}."),
            None => {}
        }
    }

    // Vérifie les PM, utilise la compétence et applique son effet à la cible.
    fn perform_skill(&mut self, actor: usize, skill_index: usize, target: usize) {
        let Some(skill) = self.member(actor).and_then(|m| m.skills().get(skill_index)) else {
            return;
        };
        let kind = skill.kind();
        let skill_name = skill.name().to_owned();
        let target_name = self.actor_name(Actor::Party(target));
        let result = if kind == SkillKind::Heal && target != actor {
            self.with_member_pair(actor, target, |a, b| a.use_heal_on(skill_index, b))
        } else if kind == SkillKind::RestoreAlly && target != actor {
            self.with_member_pair(actor, target, |a, b| a.use_restore_on(skill_index, b))
        } else if kind == SkillKind::RestoreMana && target != actor {
            self.with_member_pair(actor, target, |a, b| a.use_mana_restore_on(skill_index, b))
        } else if kind == SkillKind::Shield && target == actor {
            self.member_mut(actor)
                .expect("party member")
                .use_shield_on_self(skill_index)
        } else if kind == SkillKind::Shield {
            self.with_member_pair(actor, target, |a, b| a.use_shield_on(skill_index, b))
        } else {
            let s = self.combat.as_mut().expect("combat active");
            let hero = self.hero.as_mut().expect("hero");
            party_member_mut(hero, &mut self.companions, actor).use_skill(
                skill_index,
                &mut s.encounter.character,
                &mut self.rng,
            )
        };
        match result {
            Ok(result) => {
                let target_text = if target != actor
                    && matches!(
                        kind,
                        SkillKind::Heal
                            | SkillKind::RestoreAlly
                            | SkillKind::RestoreMana
                            | SkillKind::Shield
                    ) {
                    format!(" sur {target_name}")
                } else {
                    String::new()
                };
                let mut text = format!(
                    "{} utilise {skill_name}{target_text} : {}.",
                    self.actor_name(Actor::Party(actor)),
                    skill_text(result.effect)
                );
                if let Some(rank) = result.reached_level {
                    text.push_str(&format!(" La compétence atteint le rang {rank}."));
                }
                self.push_log(text);
                self.finish_player_action();
            }
            Err(error) => self.notice = format!("Compétence impossible : {error}."),
        }
    }

    // Emprunte temporairement deux membres distincts pour les modifier dans la même action.
    fn with_member_pair<T>(
        &mut self,
        actor: usize,
        target: usize,
        action: impl FnOnce(&mut Character, &mut Character) -> T,
    ) -> T {
        with_party_member_pair_mut(
            self.hero.as_mut().expect("hero"),
            &mut self.companions,
            actor,
            target,
            action,
        )
    }

    // Termine l’action du joueur puis avance l’ordre des tours.
    fn finish_player_action(&mut self) {
        if let Some(s) = self.combat.as_mut() {
            s.current = None;
            s.show_items = false;
            s.show_skills = false;
        }
        if self
            .combat
            .as_ref()
            .is_some_and(|s| !s.encounter.character.is_alive())
        {
            self.finish_victory();
        } else {
            self.persist();
            self.advance_turn();
        }
    }
}

impl DesktopApp {
    // Dessine la barre de navigation et les commandes globales de l’application.
    fn draw_header(&mut self, ui: &mut egui::Ui) {
        let context = ui.ctx().clone();
        let can_navigate = !matches!(
            self.screen,
            Screen::Combat | Screen::Preparation | Screen::Defeat | Screen::GameOver
        ) && self.hero.as_ref().is_none_or(Character::is_alive);
        if !context.egui_wants_keyboard_input() {
            let (show_map, show_team, show_inventory, save) = context.input(|input| {
                (
                    input.modifiers.alt && input.key_pressed(egui::Key::Num1),
                    input.modifiers.alt && input.key_pressed(egui::Key::Num2),
                    input.modifiers.alt && input.key_pressed(egui::Key::Num3),
                    input.modifiers.ctrl && input.key_pressed(egui::Key::S),
                )
            });
            if can_navigate {
                if show_map {
                    self.screen = Screen::Map;
                }
                if show_team {
                    self.screen = Screen::Team;
                }
                if show_inventory {
                    self.screen = Screen::Inventory;
                }
            }
            if save {
                self.persist();
            }
        }
        let style = ui.style().clone();
        egui::Frame::group(&style)
            .fill(Color32::from_rgb(19, 29, 40))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("◆")
                            .size(24.0)
                            .color(Color32::from_rgb(93, 218, 180)),
                    );
                    ui.vertical(|ui| {
                        ui.heading(
                            RichText::new("VALDORNE").color(Color32::from_rgb(93, 218, 180)),
                        );
                        ui.label(RichText::new("LES ROUTES DE L'AVENTURE").small().weak());
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button("Sauvegarder")
                            .on_hover_text("Enregistrer la partie · Ctrl+S")
                            .clicked()
                        {
                            self.persist();
                        }
                        for (label, screen, shortcut) in [
                            ("Carte", Screen::Map, "Alt+1"),
                            ("Équipe", Screen::Team, "Alt+2"),
                            ("Sac", Screen::Inventory, "Alt+3"),
                        ] {
                            if ui
                                .add_enabled(
                                    can_navigate,
                                    egui::Button::selectable(self.screen == screen, label)
                                        .min_size(Vec2::new(84.0, 42.0)),
                                )
                                .on_hover_text(format!("{label} · {shortcut}"))
                                .clicked()
                            {
                                self.screen = screen;
                            }
                        }
                    });
                });
            });
    }

    // Dessine le résumé de l’équipe avec PV, PM et statistiques.
    fn draw_party_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("ÉQUIPE");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{}/4", self.party_count()))
                        .small()
                        .weak(),
                );
            });
        });
        ui.label(
            RichText::new("Sélectionne un membre pour le gérer")
                .small()
                .weak(),
        );
        ui.add_space(6.0);
        let style = ui.style().clone();
        let list_height = (ui.available_height() - 145.0).max(120.0);
        ScrollArea::vertical()
            .id_salt("party-sidebar-list")
            .max_height(list_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for index in 0..self.party_count() {
                    let Some(member) = self.member(index) else {
                        continue;
                    };
                    let name = member.name().to_owned();
                    let class = member.class().name();
                    let secondary = member.secondary_class().map(Class::name);
                    let level = member.level();
                    let hp = member.hp();
                    let max_hp = member.stats().max_hp;
                    let mp = member.mp();
                    let max_mp = member.stats().max_mp;
                    let stats = member.stats();
                    let selected = self.selected_member == index;
                    let card_color = if selected {
                        Color32::from_rgb(22, 52, 53)
                    } else {
                        Color32::from_rgb(19, 29, 40)
                    };
                    egui::Frame::group(&style)
                        .fill(card_color)
                        .inner_margin(egui::Margin::same(9))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_sized(
                                        [ui.available_width() - 64.0, 34.0],
                                        egui::Button::selectable(selected, name),
                                    )
                                    .clicked()
                                {
                                    self.selected_member = index;
                                }
                                ui.label(
                                    RichText::new(format!("NIV. {level}"))
                                        .small()
                                        .color(Color32::from_rgb(93, 218, 180)),
                                );
                            });
                            ui.label(match secondary {
                                Some(job) => format!("{class}  /  {job}"),
                                None => class.to_owned(),
                            });
                            ui.add(
                                egui::ProgressBar::new(hp.max(0) as f32 / max_hp.max(1) as f32)
                                    .text(format!("PV  {hp} / {max_hp}"))
                                    .fill(Color32::from_rgb(235, 111, 121)),
                            );
                            ui.add(
                                egui::ProgressBar::new(mp.max(0) as f32 / max_mp.max(1) as f32)
                                    .text(format!("PM  {mp} / {max_mp}"))
                                    .fill(Color32::from_rgb(104, 183, 226)),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "ATQ {}   DÉF {}   VIT {}",
                                    stats.attack, stats.defense, stats.speed
                                ))
                                .small()
                                .weak(),
                            );
                        });
                    ui.add_space(8.0);
                }
            });
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            egui::Frame::group(&style)
                .fill(Color32::from_rgb(26, 38, 48))
                .inner_margin(egui::Margin::same(9))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("◈ OR")
                                .strong()
                                .color(Color32::from_rgb(226, 184, 112)),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{}",
                                    self.hero.as_ref().map(Character::gold).unwrap_or(0)
                                ))
                                .strong(),
                            );
                        });
                    });
                });
            ui.horizontal(|ui| {
                ui.label("Taille du texte");
                let context = ui.ctx().clone();
                if ui.button("A−").on_hover_text("Réduire le texte").clicked() {
                    context.set_zoom_factor((context.zoom_factor() - 0.1).max(0.8));
                }
                if ui.button("A+").on_hover_text("Agrandir le texte").clicked() {
                    context.set_zoom_factor((context.zoom_factor() + 0.1).min(1.6));
                }
                ui.label(format!("{:.0} %", context.zoom_factor() * 100.0));
            });
            if !self.notice.is_empty() {
                ui.label(RichText::new(&self.notice).color(Color32::from_rgb(185, 202, 209)));
            }
        });
    }

    // Dessine l’écran d’accueil et ses choix de sauvegarde ou de nouvelle partie.
    fn home(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(48.0);
            let style = ui.style().clone();
            egui::Frame::group(&style)
                .fill(Color32::from_rgb(19, 29, 40))
                .inner_margin(egui::Margin::same(34))
                .show(ui, |ui| {
                    ui.set_min_width(620.0);
                    ui.label(
                        RichText::new("◆  RPG AU TOUR PAR TOUR")
                            .small()
                            .strong()
                            .color(Color32::from_rgb(93, 218, 180)),
                    );
                    ui.add_space(12.0);
                    ui.heading(
                        RichText::new("Les Routes de Valdorne")
                            .size(40.0)
                            .color(Color32::from_rgb(226, 184, 112)),
                    );
                    ui.add_space(10.0);
                    ui.label("Forme ton équipe, prépare tes métiers et pars explorer.");
                    ui.add_space(26.0);
                    ui.horizontal(|ui| {
                        if super::save::exists()
                            && ui
                                .add_sized([240.0, 52.0], egui::Button::new("Continuer la partie"))
                                .clicked()
                        {
                            self.load_game();
                        }
                        if ui
                            .add_sized([240.0, 52.0], egui::Button::new("Nouvelle partie"))
                            .clicked()
                        {
                            self.screen = Screen::NewGame;
                        }
                    });
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new("8 métiers  ·  4 combattants  ·  aventures et arène")
                            .small()
                            .weak(),
                    );
                });
        });
    }

    // Dessine le formulaire de création du héros.
    fn new_game(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        let style = ui.style().clone();
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            ui.heading(RichText::new("Créer ton aventurier").size(30.0));
            ui.label("Choisis un nom et le métier qui ouvrira la route.");
            ui.add_space(16.0);
            egui::Frame::group(&style)
                .fill(Color32::from_rgb(19, 29, 40))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.set_min_width(820.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("NOM DU HÉROS").small().strong().weak());
                        ui.add_sized(
                            [320.0, 38.0],
                            egui::TextEdit::singleline(&mut self.new_name)
                                .hint_text("Nom de l'aventurier"),
                        );
                    });
                    ui.add_space(14.0);
                    ui.label(RichText::new("MÉTIER PRINCIPAL").small().strong().weak());
                    ui.add_space(6.0);
                    ScrollArea::vertical()
                        .id_salt("new-game-job-list")
                        .max_height(450.0)
                        .show(ui, |ui| {
                            ui.columns(2, |columns| {
                                for (index, candidate) in TAVERN_CANDIDATES.iter().enumerate() {
                                    let active = self.new_class == candidate.class;
                                    let label = format!(
                                        "{}  ·  {}\n{}",
                                        candidate.name,
                                        candidate.class.name(),
                                        candidate.role
                                    );
                                    let fill = if active {
                                        Color32::from_rgb(24, 73, 65)
                                    } else {
                                        Color32::from_rgb(25, 38, 51)
                                    };
                                    let stroke = if active {
                                        egui::Stroke::new(1.5, Color32::from_rgb(93, 218, 180))
                                    } else {
                                        egui::Stroke::new(1.0, Color32::from_rgb(45, 64, 80))
                                    };
                                    if columns[index % 2]
                                        .add_sized(
                                            [columns[index % 2].available_width(), 82.0],
                                            egui::Button::selectable(active, label)
                                                .fill(fill)
                                                .stroke(stroke),
                                        )
                                        .clicked()
                                    {
                                        chosen = Some(candidate.class);
                                    }
                                }
                            });
                        });
                });
            if let Some(class) = chosen {
                self.new_class = class;
                if self.new_name == "Aventurier" {
                    self.new_name = TAVERN_CANDIDATES
                        .iter()
                        .find(|candidate| candidate.class == class)
                        .map(|candidate| candidate.name)
                        .unwrap_or("Aventurier")
                        .to_owned();
                }
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.button("Retour").clicked() {
                    self.screen = Screen::Home;
                }
                if ui
                    .add_enabled(
                        !self.new_name.trim().is_empty(),
                        egui::Button::new("Commencer l'aventure"),
                    )
                    .clicked()
                {
                    self.start_new_game();
                }
            });
        });
    }

    // Dessine la carte et les accès à l’aventure et au village.
    fn map(&mut self, ui: &mut egui::Ui) {
        ui.heading("Carte du Valdorne");
        ui.label("L'aventure choisit le prochain adversaire. Le village rassemble les services et l'arène.");
        ui.add_space(18.0);
        let style = ui.style().clone();
        ui.columns(2, |cols| {
            egui::Frame::group(&style)
                .fill(Color32::from_rgb(20, 42, 42))
                .inner_margin(egui::Margin::same(18))
                .show(&mut cols[0], |ui| {
                    ui.set_min_size(Vec2::new(ui.available_width(), 170.0));
                    ui.heading(RichText::new("EXPLORATION").color(Color32::from_rgb(93, 218, 180)));
                    ui.label(
                        "Rencontres aléatoires adaptées à ton niveau, récompenses et progression.",
                    );
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        if ui.button("Partir à l'aventure").clicked() {
                            self.start_adventure();
                        }
                    });
                });
            egui::Frame::group(&style)
                .fill(Color32::from_rgb(25, 37, 51))
                .inner_margin(egui::Margin::same(18))
                .show(&mut cols[1], |ui| {
                    ui.set_min_size(Vec2::new(ui.available_width(), 170.0));
                    ui.heading(
                        RichText::new("VILLAGE DE VALDORNE")
                            .color(Color32::from_rgb(226, 184, 112)),
                    );
                    ui.label("Guilde, auberge, boutique, taverne et arène sont réunies ici.");
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        if ui
                            .add_sized(
                                [ui.available_width(), 42.0],
                                egui::Button::new("Entrer au village"),
                            )
                            .clicked()
                        {
                            self.screen = Screen::Village;
                        }
                    });
                });
        });
    }

    // Dessine les bâtiments du village et leurs accès.
    fn village(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("← Carte").clicked() {
                self.screen = Screen::Map;
            }
            ui.heading("Village de Valdorne");
        });
        ui.label("Tes services, ton équipement et tes prochaines épreuves.");
        ui.add_space(12.0);
        let places = [
            (
                "Guilde",
                Screen::Guild,
                "Équipement, métiers secondaires et transferts.",
            ),
            (
                "Auberge",
                Screen::Inn,
                "Repos : 25–50 % des PV et 80–100 % des PM manquants.",
            ),
            (
                "Église",
                Screen::Church,
                "Soigner complètement et ranimer les membres K.O.",
            ),
            (
                "Boutique",
                Screen::Shop,
                "Acheter des objets pour un membre précis.",
            ),
            (
                "Taverne",
                Screen::Tavern,
                "Recruter jusqu'à trois compagnons.",
            ),
            (
                "Arène",
                Screen::Arena,
                "Choisir un monstre et régler son niveau.",
            ),
        ];
        let style = ui.style().clone();
        let mut destination = None;
        ui.columns(2, |columns| {
            for (index, (name, screen, description)) in places.into_iter().enumerate() {
                let column = index % 2;
                egui::Frame::group(&style)
                    .fill(Color32::from_rgb(20, 30, 41))
                    .inner_margin(egui::Margin::same(16))
                    .show(&mut columns[column], |ui| {
                        ui.set_min_size(Vec2::new(ui.available_width(), 136.0));
                        ui.heading(RichText::new(name).color(Color32::from_rgb(222, 233, 239)));
                        ui.label(RichText::new(description).weak());
                        if ui
                            .add_sized(
                                [ui.available_width(), 40.0],
                                egui::Button::new(format!("Ouvrir {name}")),
                            )
                            .clicked()
                        {
                            destination = Some(screen);
                        }
                    });
                columns[column].add_space(8.0);
            }
        });
        if let Some(screen) = destination {
            if screen == Screen::Arena {
                self.selected_monster = None;
            }
            self.screen = screen;
        }
    }

    // Dessine les informations et la gestion de l’équipe.
    fn team(&mut self, ui: &mut egui::Ui) {
        ui.heading("Fiche du membre sélectionné");
        let Some(member) = self.member(self.selected_member) else {
            return;
        };
        let name = member.name().to_owned();
        let class = member.class().name();
        let secondary = member
            .secondary_class()
            .map(Class::name)
            .unwrap_or("aucune");
        let level = member.level();
        let xp = member.experience();
        let required = member.experience_to_next_level();
        let stats = member.stats();
        let weapon = member.equipped_weapon().map(Item::name).unwrap_or("aucune");
        let armor = member.equipped_armor().map(Item::name).unwrap_or("aucune");
        let accessory = member
            .equipped_accessory()
            .map(Item::name)
            .unwrap_or("aucun");
        let skills: Vec<_> = member
            .available_skills()
            .into_iter()
            .map(|(_, s)| {
                (
                    s.name().to_owned(),
                    s.job().name(),
                    s.level(),
                    s.mana_cost(),
                    s.rank_progress(),
                )
            })
            .collect();
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.heading(format!("{name} · {class}"));
            ui.label(format!("Métier secondaire : {secondary}"));
            ui.label(format!("Niveau {level} · {xp}/{required} XP"));
            ui.separator();
            ui.label(format!(
                "PV {} · PM {} · ATQ {} · DÉF {} · VIT {}",
                member.hp(),
                member.mp(),
                stats.attack,
                stats.defense,
                stats.speed
            ));
            ui.label(format!("Arme : {weapon}"));
            ui.label(format!("Armure : {armor}"));
            ui.label(format!("Accessoire : {accessory}"));
        });
        ui.add_space(12.0);
        ui.heading("Compétences débloquées");
        ScrollArea::vertical()
            .id_salt("team-skills-list")
            .max_height(340.0)
            .show(ui, |ui| {
                for (name, job, rank, mp, progress) in skills {
                    ui.horizontal(|ui| {
                        ui.strong(name);
                        ui.label(format!("· {job} · rang {rank} · {mp} PM"));
                        if let Some((n, max)) = progress {
                            ui.label(format!("· {n}/{max} usages"));
                        }
                    });
                }
            });
    }

    // Dessine le sac, les objets et le choix de leur cible.
    fn inventory(&mut self, ui: &mut egui::Ui) {
        let source_index = self.selected_member;
        let mut target_index = self
            .selected_target
            .min(self.party_count().saturating_sub(1));
        let source_name = self
            .member(source_index)
            .map(Character::name)
            .unwrap_or("membre sélectionné")
            .to_owned();
        ui.heading(format!("Sac de {source_name}"));
        ui.label("Les consommables sont pris dans ce sac et appliqués à la cible choisie.");
        ui.horizontal(|ui| {
            ui.label("Cible des objets");
            egui::ComboBox::from_id_salt("inventory-item-target")
                .selected_text(
                    self.member(target_index)
                        .map(|member| {
                            format!(
                                "{}{}",
                                member.name(),
                                if member.is_alive() { "" } else { " · K.O." }
                            )
                        })
                        .unwrap_or_else(|| "—".to_owned()),
                )
                .show_ui(ui, |ui| {
                    for index in 0..self.party_count() {
                        if let Some(member) = self.member(index) {
                            ui.selectable_value(
                                &mut target_index,
                                index,
                                format!(
                                    "{}{}",
                                    member.name(),
                                    if member.is_alive() { "" } else { " · K.O." }
                                ),
                            );
                        }
                    }
                });
        });
        self.selected_target = target_index;
        let target_name = self
            .member(target_index)
            .map(Character::name)
            .unwrap_or("membre sélectionné")
            .to_owned();
        let items: Vec<_> = self
            .member(source_index)
            .map(|m| {
                m.inventory()
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        (
                            i,
                            item.name().to_owned(),
                            item.category(),
                            item.effect_summary(),
                            item.quantity(),
                            item.required_level(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        if items.is_empty() {
            ui.label("Sac vide.");
        }
        let mut equip = None;
        let mut use_item = None;
        let style = ui.style().clone();
        ScrollArea::vertical()
            .id_salt("inventory-items-list")
            .show(ui, |ui| {
                for (index, name, category, effect_summary, quantity, level) in items {
                    let can_equip = matches!(
                        category,
                        ItemCategory::Weapon | ItemCategory::Armor | ItemCategory::Accessory
                    );
                    let can_use = matches!(
                        category,
                        ItemCategory::HealthPotion
                            | ItemCategory::ManaPotion
                            | ItemCategory::StatusRemedy
                            | ItemCategory::Revival
                    );
                    let target_can_receive =
                        self.member(target_index)
                            .is_some_and(|target| match category {
                                ItemCategory::HealthPotion => {
                                    target.is_alive() && target.hp() < target.stats().max_hp
                                }
                                ItemCategory::ManaPotion => {
                                    target.is_alive() && target.mp() < target.stats().max_mp
                                }
                                ItemCategory::Revival => !target.is_alive(),
                                ItemCategory::StatusRemedy => target.active_status().is_some(),
                                _ => false,
                            });
                    egui::Frame::group(&style)
                        .fill(Color32::from_rgb(20, 30, 41))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.strong(&name);
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · ×{quantity} · requis niv. {level}",
                                            category.label()
                                        ))
                                        .small()
                                        .weak(),
                                    );
                                    ui.label(
                                        RichText::new(effect_summary)
                                            .small()
                                            .color(Color32::from_rgb(157, 209, 195)),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if can_use
                                        && ui
                                            .add_enabled(
                                                target_can_receive,
                                                egui::Button::new(format!(
                                                    "Utiliser sur {target_name}"
                                                )),
                                            )
                                            .clicked()
                                    {
                                        use_item =
                                            Some((index, name.clone(), category, target_index));
                                    }
                                    if can_equip && ui.button("Équiper").clicked() {
                                        equip = Some((index, name.clone()));
                                    }
                                });
                            });
                        });
                }
            });
        if let Some((index, name)) = equip {
            if let Some(member) = self.member_mut(source_index) {
                self.notice = match member.equip_item(index) {
                    Ok(()) => format!("{name} équipé."),
                    Err(error) => format!("Impossible : {error}."),
                };
                self.persist();
            }
        }
        if let Some((index, name, category, target)) = use_item {
            self.use_inventory_item(source_index, target, index, name, category);
        }
    }

    // Utilise l’objet sélectionné sur la cible choisie et affiche le résultat.
    fn use_inventory_item(
        &mut self,
        source_index: usize,
        target_index: usize,
        item_index: usize,
        item_name: String,
        category: ItemCategory,
    ) {
        let target_name = self
            .member(target_index)
            .map(Character::name)
            .unwrap_or("membre")
            .to_owned();
        let result = if source_index == target_index {
            self.member_mut(source_index)
                .expect("inventory source exists")
                .use_item(item_index)
        } else {
            with_party_member_pair_mut(
                self.hero.as_mut().expect("hero exists"),
                &mut self.companions,
                source_index,
                target_index,
                |source, target| source.use_item_on(item_index, target),
            )
        };
        match result {
            Ok(amount) => {
                let effect = match category {
                    ItemCategory::HealthPotion => format!("+{amount} PV"),
                    ItemCategory::ManaPotion => format!("+{amount} PM"),
                    ItemCategory::Revival => format!("ranime la cible (+{amount} PV)"),
                    ItemCategory::StatusRemedy => "état soigné".to_owned(),
                    _ => "utilisé".to_owned(),
                };
                let message = format!("{item_name} utilisé sur {target_name} : {effect}.");
                if self.hero.as_ref().is_some_and(|hero| !hero.is_alive()) {
                    self.screen = self.screen_after_dead_hero();
                }
                self.persist();
                if self.notice.starts_with("Sauvegarde impossible") {
                    self.notice = format!("{message} · {}", self.notice);
                } else {
                    self.notice = message;
                }
            }
            Err(error) => self.notice = format!("Impossible d'utiliser {item_name} : {error}."),
        }
    }

    // Dessine les choix de monstre et de niveau pour l’arène.
    fn arena(&mut self, ui: &mut egui::Ui) {
        self.village_back(ui, "Arène de Valdorne");
        ui.label("Choisis un adversaire, puis un défi adapté au niveau de ton héros.");
        let level = self.hero.as_ref().map(Character::level).unwrap_or(1);
        if let Some(index) = self.selected_monster {
            if let Some(monster) = MONSTERS.get(index) {
                ui.heading(monster.name);
                ui.label(monster.description);
                ui.label(format!("Technique : {}", monster.special_move.name));
                let choices = encounters::arena_difficulties(level, monster.base_level);
                for (description, enemy_level) in choices {
                    if ui
                        .button(format!("{description} — niveau {enemy_level}"))
                        .clicked()
                    {
                        self.enter_arena(index, enemy_level);
                    }
                }
            }
            if ui.button("Retour aux monstres").clicked() {
                self.selected_monster = None;
            }
        } else {
            ScrollArea::vertical()
                .id_salt("arena-monster-list")
                .show(ui, |ui| {
                    for (index, monster) in MONSTERS.iter().enumerate() {
                        if monster.base_level <= level.saturating_add(5)
                            && ui
                                .add_sized(
                                    [ui.available_width(), 42.0],
                                    egui::Button::new(format!(
                                        "{} · niveau {} · {}",
                                        monster.name, monster.base_level, monster.description
                                    )),
                                )
                                .clicked()
                        {
                            self.selected_monster = Some(index);
                        }
                    }
                });
        }
    }

    // Dessine les actions disponibles avant le prochain combat.
    fn preparation(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.combat.as_ref() else {
            self.screen = Screen::Map;
            return;
        };
        ui.heading("Préparation du combat");
        ui.label("Tous les membres de l'équipe sont contrôlés par toi.");
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.heading(format!(
                "{} · niveau {}",
                s.encounter.character.name(),
                s.encounter.character.level()
            ));
            ui.label(format!(
                "PV {} · ATQ {} · DÉF {} · VIT {}",
                s.encounter.character.hp(),
                s.encounter.character.stats().attack,
                s.encounter.character.stats().defense,
                s.encounter.character.stats().speed
            ));
            ui.label(format!(
                "Technique spéciale : {}",
                s.encounter.special_move.name
            ));
        });
        ui.horizontal(|ui| {
            if ui.button("Annuler").clicked() {
                self.combat = None;
                self.screen = Screen::Map;
            }
            if ui
                .add_sized([200.0, 40.0], egui::Button::new("Engager le combat"))
                .clicked()
            {
                self.start_combat();
            }
        });
    }

    // Dessine l’état du combat, les combattants et les commandes disponibles.
    fn combat_screen(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.combat.as_ref() else {
            self.screen = Screen::Map;
            return;
        };
        let (enemy, level, hp, max_hp, round, current) = (
            s.encounter.character.name().to_owned(),
            s.encounter.character.level(),
            s.encounter.character.hp(),
            s.encounter.character.stats().max_hp,
            s.round,
            s.current,
        );
        ui.horizontal(|ui| {
            ui.heading(format!("Combat · tour {round}"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label("L'ordre dépend de la vitesse");
            });
        });
        egui::Frame::group(ui.style())
            .fill(Color32::from_rgb(54, 38, 43))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.heading(format!("Adversaire · {enemy}"));
                    ui.label(format!("Niveau {level}"));
                });
                ui.add(
                    egui::ProgressBar::new(hp.max(0) as f32 / max_hp.max(1) as f32)
                        .text(format!("PV {hp}/{max_hp}"))
                        .fill(Color32::from_rgb(190, 70, 70)),
                );
            });

        let initiative: Vec<_> = self
            .combat
            .as_ref()
            .map(|state| {
                state
                    .order
                    .iter()
                    .map(|actor| (*actor, self.actor_name(*actor)))
                    .collect()
            })
            .unwrap_or_default();
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.strong("Ordre d'action");
            for (position, (actor, name)) in initiative.iter().enumerate() {
                let active = Some(*actor) == current;
                let label = if active {
                    format!("▶ {}. {name}", position + 1)
                } else {
                    format!("{}. {name}", position + 1)
                };
                ui.label(if active {
                    RichText::new(label)
                        .color(Color32::from_rgb(255, 205, 115))
                        .strong()
                } else {
                    RichText::new(label).color(Color32::LIGHT_GRAY)
                });
            }
        });

        let mut command = None;
        if let Some(Actor::Party(index)) = current {
            let can_protect = self
                .member(index)
                .is_some_and(|member| member.has_class(Class::Warrior))
                && (0..self.party_count()).any(|other| {
                    other != index && self.member(other).is_some_and(Character::is_alive)
                });
            let actor_name = self.actor_name(Actor::Party(index));
            let actor_speed = self
                .member(index)
                .map(|member| member.stats().speed)
                .unwrap_or(0);
            let enemy_speed = self
                .combat
                .as_ref()
                .map(|state| state.encounter.character.stats().speed)
                .unwrap_or(0);
            let flee_chance = escape_chance(actor_speed, enemy_speed);
            let show_skills = self.combat.as_ref().is_some_and(|state| state.show_skills);
            let show_items = self.combat.as_ref().is_some_and(|state| state.show_items);
            let style = ui.style().clone();
            ui.add_space(8.0);
            ui.columns(2, |columns| {
                egui::Frame::group(&style)
                    .fill(Color32::from_rgb(39, 44, 52))
                    .show(&mut columns[0], |ui| {
                        ui.heading(format!("Action de {actor_name}"));
                        ui.label("Choisis une action pour ce tour.");
                        ui.add_space(6.0);
                        egui::Grid::new("combat-action-grid")
                            .num_columns(2)
                            .spacing([8.0, 8.0])
                            .show(ui, |ui| {
                                if ui
                                    .add_sized([145.0, 48.0], egui::Button::new("Attaquer"))
                                    .clicked()
                                {
                                    command = Some(CombatCommand::Attack(index));
                                }
                                let skills_button_fill = if show_skills {
                                    Color32::from_rgb(18, 106, 88)
                                } else {
                                    Color32::from_rgb(43, 59, 75)
                                };
                                let skills_button_stroke = if show_skills {
                                    Color32::from_rgb(112, 225, 194)
                                } else {
                                    Color32::from_rgb(104, 128, 149)
                                };
                                if ui
                                    .add_sized(
                                        [145.0, 48.0],
                                        egui::Button::new(
                                            RichText::new("Compétences")
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(skills_button_fill)
                                        .stroke(egui::Stroke::new(1.5, skills_button_stroke)),
                                    )
                                    .clicked()
                                {
                                    let state = self.combat.as_mut().expect("combat");
                                    state.show_skills = !state.show_skills;
                                    state.show_items = false;
                                }
                                ui.end_row();
                                let items_button_fill = if show_items {
                                    Color32::from_rgb(18, 106, 88)
                                } else {
                                    Color32::from_rgb(43, 59, 75)
                                };
                                let items_button_stroke = if show_items {
                                    Color32::from_rgb(112, 225, 194)
                                } else {
                                    Color32::from_rgb(104, 128, 149)
                                };
                                if ui
                                    .add_sized(
                                        [145.0, 48.0],
                                        egui::Button::new(
                                            RichText::new("Objets").strong().color(Color32::WHITE),
                                        )
                                        .fill(items_button_fill)
                                        .stroke(egui::Stroke::new(1.5, items_button_stroke)),
                                    )
                                    .clicked()
                                {
                                    let state = self.combat.as_mut().expect("combat");
                                    state.show_items = !state.show_items;
                                    state.show_skills = false;
                                }
                                if ui
                                    .add_sized([145.0, 48.0], egui::Button::new("Défendre"))
                                    .clicked()
                                {
                                    command = Some(CombatCommand::Defend(index));
                                }
                                ui.end_row();
                                if can_protect
                                    && ui
                                        .add_sized(
                                            [145.0, 48.0],
                                            egui::Button::new("Protéger l'équipe"),
                                        )
                                        .clicked()
                                {
                                    command = Some(CombatCommand::Protect(index));
                                }
                                if ui
                                    .add_sized(
                                        [145.0, 48.0],
                                        egui::Button::new(format!(
                                            "Tenter de fuir · {flee_chance} %"
                                        )),
                                    )
                                    .clicked()
                                {
                                    command = Some(CombatCommand::Flee(index));
                                }
                            });
                        if show_skills {
                            ui.separator();
                            if let Some(skill) = self.skill_panel(ui, index) {
                                command = Some(skill);
                            }
                        }
                        if show_items {
                            ui.separator();
                            if let Some(item) = self.item_panel(ui, index) {
                                command = Some(item);
                            }
                        }
                    });

                egui::Frame::group(&style)
                    .fill(Color32::from_rgb(35, 40, 48))
                    .show(&mut columns[1], |ui| {
                        ui.heading("Journal du combat");
                        ui.label("Les actions et les effets apparaissent ici.");
                        ui.separator();
                        let messages: Vec<_> = self
                            .combat
                            .as_ref()
                            .map(|state| state.log.iter().rev().take(12).cloned().collect())
                            .unwrap_or_default();
                        ScrollArea::vertical()
                            .id_salt("combat-journal-list")
                            .max_height(410.0)
                            .show(ui, |ui| {
                                for line in messages.into_iter().rev() {
                                    ui.label(line);
                                }
                            });
                    });
            });
        } else {
            ui.add_space(20.0);
            ui.label(RichText::new("Le monstre agit…").size(18.0).strong());
        }
        if let Some(command) = command {
            match command {
                CombatCommand::Attack(i) => self.perform_attack(i),
                CombatCommand::Defend(i) => self.perform_defend(i),
                CombatCommand::Protect(i) => self.perform_protect(i),
                CombatCommand::Flee(i) => self.attempt_flee(i),
                CombatCommand::Item(i, item) => self.perform_item(i, item),
                CombatCommand::Skill(i, skill, target) => self.perform_skill(i, skill, target),
            }
        }
    }

    // Affiche les compétences du combattant et permet de choisir une cible.
    fn skill_panel(&mut self, ui: &mut egui::Ui, actor: usize) -> Option<CombatCommand> {
        let member = self.member(actor)?;
        let current_mp = member.mp();
        let skills: Vec<_> = member
            .available_skills()
            .into_iter()
            .map(|(i, s)| {
                (
                    i,
                    s.name().to_owned(),
                    s.job().name(),
                    s.mana_cost(),
                    s.kind(),
                    s.level(),
                    s.rank_progress(),
                    s.mana_cost() <= current_mp,
                )
            })
            .collect();
        let mut selected = None;
        ui.group(|ui| {
            ui.label(format!("Compétences · {current_mp} PM disponibles"));
            if skills.is_empty() {
                ui.label("Aucune compétence débloquée pour ce personnage.");
            }
            ScrollArea::vertical()
                .id_salt("combat-skills-list")
                .max_height(170.0)
                .show(ui, |ui| {
                    for (i, name, job, cost, kind, rank, progress, can_use) in skills {
                        let mut label = format!("{name} · {job} · {cost} PM · rang {rank}");
                        if let Some((n, max)) = progress {
                            label.push_str(&format!(" · {n}/{max}"));
                        }
                        if !can_use {
                            label.push_str(" · PM insuffisants");
                        }
                        let fill = if can_use {
                            Color32::from_rgb(34, 49, 64)
                        } else {
                            Color32::from_rgb(35, 39, 45)
                        };
                        let stroke = if can_use {
                            Color32::from_rgb(75, 99, 119)
                        } else {
                            Color32::from_rgb(70, 77, 85)
                        };
                        let text_color = if can_use {
                            Color32::from_rgb(238, 244, 247)
                        } else {
                            Color32::from_rgb(150, 158, 168)
                        };
                        let skill_button =
                            egui::Button::new(RichText::new(label).color(text_color))
                                .fill(fill)
                                .stroke(egui::Stroke::new(1.0, stroke));
                        if ui.add_enabled(can_use, skill_button).clicked() {
                            selected = Some((i, kind));
                        }
                    }
                });
            ui.horizontal(|ui| {
                ui.label("Cible");
                let mut target = self.combat.as_ref().map(|s| s.target).unwrap_or(actor);
                let target_name = self
                    .member(target)
                    .map(Character::name)
                    .unwrap_or("Allié")
                    .to_owned();
                let targets: Vec<_> = (0..self.party_count())
                    .filter_map(|i| self.member(i).map(|member| (i, member.name().to_owned())))
                    .collect();
                egui::ComboBox::from_id_salt("combat-target")
                    .selected_text(&target_name)
                    .show_ui(ui, |ui| {
                        for (i, name) in targets {
                            ui.selectable_value(&mut target, i, name);
                        }
                    });
                self.combat.as_mut().expect("combat").target = target;
            });
        });
        selected.map(|(skill, kind)| {
            let target = self.combat.as_ref().map(|s| s.target).unwrap_or(actor);
            let targeted = matches!(
                kind,
                SkillKind::Heal
                    | SkillKind::RestoreAlly
                    | SkillKind::RestoreMana
                    | SkillKind::Shield
            );
            CombatCommand::Skill(actor, skill, if targeted { target } else { actor })
        })
    }

    // Affiche les objets utilisables pendant ce tour.
    fn item_panel(&self, ui: &mut egui::Ui, actor: usize) -> Option<CombatCommand> {
        let items: Vec<_> = self
            .member(actor)?
            .usable_items()
            .into_iter()
            .map(|(i, item)| {
                (
                    i,
                    item.name().to_owned(),
                    item.quantity(),
                    item.category().label(),
                )
            })
            .collect();
        let mut selected = None;
        ui.group(|ui| {
            ui.label("Objets utilisables par ce personnage");
            if items.is_empty() {
                ui.label("Aucun objet utilisable dans son sac.");
            }
            for (i, name, quantity, category) in items {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!("{name} ×{quantity} · {category}"))
                                .color(Color32::from_rgb(238, 244, 247)),
                        )
                        .fill(Color32::from_rgb(34, 49, 64))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(75, 99, 119))),
                    )
                    .clicked()
                {
                    selected = Some(i);
                }
            }
        });
        selected.map(|i| CombatCommand::Item(actor, i))
    }

    // Dessine le résumé des récompenses du combat gagné.
    fn victory(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            ui.heading(
                RichText::new("Victoire !")
                    .size(34.0)
                    .color(Color32::LIGHT_GREEN),
            );
            let rewards = self
                .combat
                .as_ref()
                .map(|s| s.rewards.clone())
                .unwrap_or_default();
            for reward in rewards {
                ui.label(reward);
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if ui.button("Continuer l'aventure").clicked() {
                    self.combat = None;
                    self.start_adventure();
                }
                if ui.button("Retour à la carte").clicked() {
                    self.combat = None;
                    self.screen = Screen::Map;
                }
            });
        });
    }

    // Dessine l’écran de défaite après un combat perdu.
    fn defeat(&mut self, ui: &mut egui::Ui) {
        let price = self
            .hero
            .as_ref()
            .map(|hero| {
                let fallen = (0..self.party_count())
                    .filter(|index| self.member(*index).is_some_and(|member| !member.is_alive()))
                    .count();
                church::price(hero.level(), fallen)
            })
            .unwrap_or(0);
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.heading(
                RichText::new("L'équipe est tombée")
                    .size(32.0)
                    .color(Color32::LIGHT_RED),
            );
            ui.label("L'église peut ranimer l'équipe contre paiement.");
            ui.label(format!(
                "Bourse : {} or · Résurrection complète : {price} or",
                self.hero.as_ref().map(Character::gold).unwrap_or(0)
            ));
            if ui.button("Tenter la résurrection à l'église").clicked() {
                self.combat = None;
                self.screen = Screen::Church;
            }
        });
    }

    // Dessine l’écran de fin quand aucun personnage ne peut être ranimé.
    fn game_over(&mut self, ui: &mut egui::Ui) {
        let hero_name = self.hero.as_ref().map(Character::name).unwrap_or("Héros");
        let gold = self.hero.as_ref().map(Character::gold).unwrap_or(0);
        let price = self
            .hero
            .as_ref()
            .map(|hero| {
                let fallen = (0..self.party_count())
                    .filter(|index| self.member(*index).is_some_and(|member| !member.is_alive()))
                    .count();
                church::price(hero.level(), fallen)
            })
            .unwrap_or(0);
        ui.vertical_centered(|ui| {
            ui.add_space(70.0);
            let style = ui.style().clone();
            egui::Frame::group(&style)
                .fill(Color32::from_rgb(44, 25, 32))
                .inner_margin(egui::Margin::same(34))
                .show(ui, |ui| {
                    ui.set_min_width(560.0);
                    ui.heading(
                        RichText::new("FIN DE PARTIE")
                            .size(36.0)
                            .color(Color32::from_rgb(244, 117, 127)),
                    );
                    ui.add_space(12.0);
                    ui.label(format!("{hero_name} est K.O. : aucune résurrection par l'église ni plume de phénix n'est disponible."));
                    ui.label(format!("Or disponible : {gold} · Résurrection nécessaire : {price}"));
                    ui.add_space(22.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized([240.0, 48.0], egui::Button::new("Créer une nouvelle partie"))
                            .clicked()
                        {
                            self.screen = Screen::NewGame;
                        }
                        if ui
                            .add_sized([160.0, 48.0], egui::Button::new("Quitter"))
                            .clicked()
                        {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
        });
    }
}

#[derive(Clone, Copy)]
enum CombatCommand {
    Attack(usize),
    Defend(usize),
    Protect(usize),
    Flee(usize),
    Item(usize, usize),
    Skill(usize, usize, usize),
}

impl DesktopApp {
    // Dessine les options de repos partiel de l’auberge.
    fn inn(&mut self, ui: &mut egui::Ui) {
        let Some(hero) = self.hero.as_ref() else {
            return;
        };
        let price = inn::price(hero.level());
        let injured_members = (0..self.party_count())
            .filter_map(|index| self.member(index))
            .filter(|member| {
                member.is_alive()
                    && (member.hp() < member.stats().max_hp || member.mp() < member.stats().max_mp)
            })
            .count();
        let fallen = (0..self.party_count())
            .filter(|index| self.member(*index).is_some_and(|member| !member.is_alive()))
            .count();
        self.village_back(ui, "Auberge du Vieux Pont");
        ui.label("Repos variable : 25–50 % des PV manquants et 80–100 % des PM manquants.");
        ui.label("Les K.O. ne sont pas ranimés ici et les états ne sont pas soignés.");
        ui.label(format!(
            "Personnages à reposer : {injured_members} · K.O. : {fallen} · Coût : {price} or."
        ));
        if injured_members == 0 {
            ui.label(
                "Aucun membre debout n'a besoin de repos. Pour les K.O., rends-toi à l'église.",
            );
        }
        if ui
            .add_enabled(
                injured_members > 0,
                egui::Button::new(format!("Repos partiel · {price} or")),
            )
            .clicked()
        {
            if let Err(error) = self.hero.as_mut().expect("hero").spend_gold(price) {
                self.notice = format!("Impossible de payer : {error}.");
            } else {
                let mut hp_restored = 0;
                let mut mp_restored = 0;
                let rng = &mut self.rng;
                for member in self.hero.iter_mut().chain(self.companions.iter_mut()) {
                    let (_, _, hp, mp) = inn::recover_member(member, rng);
                    hp_restored += hp;
                    mp_restored += mp;
                }
                self.notice = format!("Repos : +{hp_restored} PV, +{mp_restored} PM.");
                self.persist();
            }
        }
    }

    // Dessine les soins complets et les options de résurrection de l’église.
    fn church(&mut self, ui: &mut egui::Ui) {
        let Some(hero) = self.hero.as_ref() else {
            return;
        };
        let hero_alive = hero.is_alive();
        let hero_gold = hero.gold();
        let fallen = (0..self.party_count())
            .filter(|index| self.member(*index).is_some_and(|member| !member.is_alive()))
            .count();
        let price = church::price(hero.level(), fallen);
        if !hero_alive && hero_gold < price {
            self.screen = self.screen_after_dead_hero();
            if self.screen == Screen::GameOver {
                self.game_over(ui);
            }
            return;
        }
        let needs_recovery = (0..self.party_count()).any(|index| {
            self.member(index).is_some_and(|member| {
                !member.is_alive()
                    || member.hp() < member.stats().max_hp
                    || member.mp() < member.stats().max_mp
            })
        });
        if hero_alive {
            self.village_back(ui, "Église de Valdorne");
        } else {
            ui.heading("Église de Valdorne");
        }
        ui.label("Les prêtres restaurent tous les PV et les PM, et raniment les personnages K.O.");
        ui.label(format!(
            "Membres à ranimer : {fallen} · Coût du service complet : {price} or."
        ));
        if !needs_recovery {
            ui.label("Toute l'équipe est déjà en pleine forme.");
        }
        if ui
            .add_enabled(
                needs_recovery,
                egui::Button::new(format!("Soigner et ranimer tout le groupe · {price} or")),
            )
            .clicked()
        {
            if let Err(error) = self.hero.as_mut().expect("hero").spend_gold(price) {
                self.notice = format!("Soins impossibles : {error}.");
            } else {
                for member in self.hero.iter_mut().chain(self.companions.iter_mut()) {
                    member.revive_and_restore();
                }
                self.notice =
                    format!("L'équipe est entièrement rétablie; {fallen} membre(s) ranime(s).");
                self.persist();
            }
        }
    }

    // Dessine les articles disponibles et leur achat pour un membre.
    fn shop(&mut self, ui: &mut egui::Ui) {
        self.village_back(ui, "Boutique");
        let level = self.hero.as_ref().map(Character::level).unwrap_or(1);
        ui.label(format!(
            "Bourse commune : {} or · achats pour le membre sélectionné",
            self.hero.as_ref().map(Character::gold).unwrap_or(0)
        ));
        let offers: Vec<_> = item_catalog()
            .iter()
            .copied()
            .filter(|item| item.sold_in_shop() && item.required_level() <= level)
            .collect();
        let mut purchase = None;
        ScrollArea::vertical()
            .id_salt("shop-offers-list")
            .show(ui, |ui| {
                for offer in offers {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(format!(
                                "{} · {} · niv. {}",
                                offer.name(),
                                offer.category().label(),
                                offer.required_level()
                            ));
                            ui.label(RichText::new(offer.effect_summary()).small().weak());
                        });
                        if ui
                            .button(format!("Acheter · {} or", offer.price()))
                            .clicked()
                        {
                            purchase = Some((offer, offer.name()));
                        }
                    });
                }
            });
        if let Some((offer, name)) = purchase {
            let result = self.hero.as_mut().expect("hero").spend_gold(offer.price());
            match result {
                Ok(()) => {
                    if let Some(member) = self.member_mut(self.selected_member) {
                        member.add_item(offer.create_item());
                    }
                    self.notice = format!(
                        "{name} acheté pour {}.",
                        self.member(self.selected_member)
                            .map(Character::name)
                            .unwrap_or("le membre")
                    );
                    self.persist();
                }
                Err(error) => self.notice = format!("Achat impossible : {error}."),
            }
        }
    }

    // Dessine les candidats recrutables et leur coût.
    fn tavern(&mut self, ui: &mut egui::Ui) {
        self.village_back(ui, "Taverne des voyageurs");
        ui.label(format!(
            "Compagnons : {}/3 · Tous les personnages sont joués manuellement.",
            self.companions.len()
        ));
        if self.companions.len() >= 3 {
            ui.label("Le groupe est complet.");
            return;
        }
        let hero_level = self.hero.as_ref().map(Character::level).unwrap_or(1);
        let hero_name = self
            .hero
            .as_ref()
            .map(Character::name)
            .unwrap_or("")
            .to_owned();
        let available: Vec<_> = TAVERN_CANDIDATES
            .iter()
            .copied()
            .filter(|candidate| {
                candidate.name != hero_name
                    && self
                        .companions
                        .iter()
                        .all(|member| member.name() != candidate.name)
            })
            .collect();
        for candidate in available {
            self.draw_candidate(ui, candidate, hero_level);
        }
    }

    // Affiche un candidat de la taverne et son option de recrutement.
    fn draw_candidate(&mut self, ui: &mut egui::Ui, candidate: TavernCandidate, level: u32) {
        let price = tavern::recruitment_price(&candidate, level);
        let mut recruit = false;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.strong(format!("{} · {}", candidate.name, candidate.class.name()));
                    ui.label(candidate.role);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    recruit = ui.button(format!("Recruter · {price} or")).clicked();
                });
            });
        });
        if recruit {
            match self.hero.as_mut().expect("hero").spend_gold(price) {
                Err(error) => self.notice = format!("Recrutement impossible : {error}."),
                Ok(()) => {
                    let mut member = Character::new(candidate.name, self.profile(candidate.class));
                    let target_level = self
                        .hero
                        .as_ref()
                        .expect("hero")
                        .level()
                        .saturating_sub(2)
                        .max(1);
                    while member.level() < target_level {
                        let missing = member.experience_to_next_level();
                        member.gain_experience(missing);
                    }
                    Self::starter_kit(&mut member);
                    self.companions.push(member);
                    self.notice = format!("{} rejoint le groupe.", candidate.name);
                    self.persist();
                }
            }
        }
    }

    // Dessine les services de la guilde.
    fn guild(&mut self, ui: &mut egui::Ui) {
        self.village_back(ui, "Guilde des aventuriers");
        ui.label("Équipe, équipements, compétences de soutien, métiers et transfert d'objets.");
        ui.horizontal(|ui| {
            ui.label("Personnage");
            let members: Vec<_> = (0..self.party_count())
                .filter_map(|i| self.member(i).map(|member| (i, member.name().to_owned())))
                .collect();
            let selected_name = self
                .member(self.selected_member)
                .map(Character::name)
                .unwrap_or("—")
                .to_owned();
            egui::ComboBox::from_id_salt("guild-selected-member")
                .selected_text(selected_name)
                .show_ui(ui, |ui| {
                    for (index, name) in members {
                        ui.selectable_value(&mut self.selected_member, index, name);
                    }
                });
        });
        ui.separator();

        let equipment: Vec<_> = self
            .member(self.selected_member)
            .map(|member| {
                member
                    .equippable_items()
                    .into_iter()
                    .map(|(index, item)| {
                        (
                            index,
                            item.name().to_owned(),
                            item.category().label(),
                            item.quantity(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        ui.heading("Équipement");
        let mut equip = None;
        for (index, name, category, quantity) in equipment {
            ui.horizontal(|ui| {
                ui.label(format!("{name} ×{quantity} · {category}"));
                if ui.button("Équiper").clicked() {
                    equip = Some((index, name));
                }
            });
        }
        if let Some((index, name)) = equip
            && let Some(member) = self.member_mut(self.selected_member)
        {
            self.notice = match member.equip_item(index) {
                Ok(()) => format!("{name} équipé."),
                Err(error) => format!("Équipement impossible : {error}."),
            };
            self.persist();
        }

        self.secondary_job(ui);
        self.guild_support_skills(ui);
        self.transfer_items(ui);
    }

    // Dessine le choix de métier secondaire débloqué.
    fn secondary_job(&mut self, ui: &mut egui::Ui) {
        let Some(member) = self.member(self.selected_member) else {
            return;
        };
        let level = member.level();
        let primary = member.class();
        let current = member.secondary_class();
        let unlocked = member.unlocked_advanced_jobs().to_vec();
        ui.separator();
        ui.heading("Métier secondaire");
        if level < 10 {
            ui.label(format!("Disponible au niveau 10 · niveau actuel {level}."));
            return;
        }
        let options: Vec<_> = Class::ALL
            .into_iter()
            .filter(|job| *job != primary && (!job.is_advanced() || unlocked.contains(job)))
            .collect();
        let mut change = None;
        egui::ComboBox::from_id_salt("secondary-job")
            .selected_text(current.map(Class::name).unwrap_or("Aucun"))
            .show_ui(ui, |ui| {
                if ui.selectable_label(current.is_none(), "Aucun").clicked() {
                    change = Some(None);
                }
                for job in options {
                    if ui
                        .selectable_label(current == Some(job), job.name())
                        .clicked()
                    {
                        change = Some(Some(job));
                    }
                }
            });
        if let Some(job) = change
            && let Some(member) = self.member_mut(self.selected_member)
        {
            self.notice = match member.change_secondary_class(job) {
                Ok(()) => format!("Métier secondaire mis à jour."),
                Err(error) => format!("Changement impossible : {error}."),
            };
            self.persist();
        }
        let available: Vec<_> = Class::ADVANCED
            .into_iter()
            .filter(|job| {
                job.advanced_license()
                    .is_some_and(|required| required <= level)
                    && !unlocked.contains(job)
            })
            .collect();
        for job in available {
            if ui
                .button(format!(
                    "Débloquer la licence {} (niv. {})",
                    job.name(),
                    job.advanced_license().unwrap_or(0)
                ))
                .clicked()
                && let Some(member) = self.member_mut(self.selected_member)
            {
                self.notice = match member.unlock_advanced_job(job) {
                    Ok(()) => format!("Licence de {} obtenue.", job.name()),
                    Err(error) => format!("Impossible : {error}."),
                };
                self.persist();
            }
        }
    }

    // Dessine la configuration des compétences de soutien.
    fn guild_support_skills(&mut self, ui: &mut egui::Ui) {
        let Some(member) = self.member(self.selected_member) else {
            return;
        };
        let unlocked = member.unlocked_support_skills().to_vec();
        let equipped = member.equipped_support_skills().to_vec();
        ui.separator();
        ui.heading(format!(
            "Compétences de soutien · {}/4 équipées",
            equipped.len()
        ));
        if unlocked.is_empty() {
            ui.label("Elles se débloquent avec les niveaux.");
        }
        for skill in unlocked {
            ui.horizontal(|ui| {
                ui.label(format!("{skill:?}"));
                if equipped.contains(&skill) {
                    if ui.button("Retirer").clicked()
                        && let Some(member) = self.member_mut(self.selected_member)
                    {
                        member.unequip_support_skill(skill);
                        self.persist();
                    }
                } else if ui.button("Équiper").clicked()
                    && let Some(member) = self.member_mut(self.selected_member)
                {
                    self.notice = match member.equip_support_skill(skill) {
                        Ok(()) => "Compétence de soutien équipée.".to_owned(),
                        Err(error) => format!("Impossible : {error}."),
                    };
                    self.persist();
                }
            });
        }
    }

    // Dessine les options de transfert d’objets entre les membres.
    fn transfer_items(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.heading("Transférer un objet entre membres");
        if self.party_count() < 2 {
            ui.label("Recrute un compagnon pour transférer des objets.");
            return;
        }
        let mut source = self.selected_member;
        let mut destination = if source == 0 { 1 } else { 0 };
        ui.horizontal(|ui| {
            ui.label("Depuis");
            egui::ComboBox::from_id_salt("transfer-from")
                .selected_text(self.member(source).map(Character::name).unwrap_or("—"))
                .show_ui(ui, |ui| {
                    for i in 0..self.party_count() {
                        ui.selectable_value(
                            &mut source,
                            i,
                            self.member(i).map(Character::name).unwrap_or("—"),
                        );
                    }
                });
            ui.label("Vers");
            egui::ComboBox::from_id_salt("transfer-to")
                .selected_text(self.member(destination).map(Character::name).unwrap_or("—"))
                .show_ui(ui, |ui| {
                    for i in 0..self.party_count() {
                        if i != source {
                            ui.selectable_value(
                                &mut destination,
                                i,
                                self.member(i).map(Character::name).unwrap_or("—"),
                            );
                        }
                    }
                });
        });
        let items: Vec<_> = self
            .member(source)
            .map(|member| {
                member
                    .inventory()
                    .iter()
                    .enumerate()
                    .map(|(i, item)| (i, item.name().to_owned(), item.quantity()))
                    .collect()
            })
            .unwrap_or_default();
        let mut transfer = None;
        for (index, name, quantity) in items {
            if ui
                .button(format!("Transférer {name} ×{quantity}"))
                .clicked()
            {
                transfer = Some((index, name));
            }
        }
        if let Some((index, name)) = transfer
            && source != destination
        {
            let result = with_party_member_pair_mut(
                self.hero.as_mut().expect("hero"),
                &mut self.companions,
                source,
                destination,
                |from, to| from.transfer_item_to(to, index),
            );
            self.notice = match result {
                Ok(()) => format!("{name} transféré."),
                Err(error) => format!("Impossible : {error}."),
            };
            self.persist();
        }
    }

    // Ajoute la commande pour revenir au village depuis un bâtiment.
    fn village_back(&mut self, ui: &mut egui::Ui, title: &str) {
        ui.horizontal(|ui| {
            if ui.button("← Village").clicked() {
                self.screen = Screen::Village;
            }
            ui.heading(title);
        });
        ui.separator();
    }
}

impl eframe::App for DesktopApp {
    // Dessine l’écran courant à chaque mise à jour de la fenêtre.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.spacing_mut().interact_size.y = 40.0;
        if matches!(
            self.screen,
            Screen::Home | Screen::NewGame | Screen::GameOver
        ) {
            match self.screen {
                Screen::Home => self.home(ui),
                Screen::NewGame => self.new_game(ui),
                Screen::GameOver => self.game_over(ui),
                _ => {}
            }
            return;
        }
        self.draw_header(ui);
        ui.separator();
        let content_height = ui.available_height();
        let sidebar_width = (250.0 * ui.ctx().zoom_factor()).clamp(250.0, 360.0);
        let style = ui.style().clone();
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(sidebar_width, content_height),
                Layout::top_down(Align::Min),
                |sidebar| {
                    egui::Frame::group(&style)
                        .fill(Color32::from_rgb(25, 33, 43))
                        .inner_margin(egui::Margin::same(12))
                        .show(sidebar, |sidebar| self.draw_party_sidebar(sidebar));
                },
            );
            ui.add_space(10.0);
            ui.vertical(|content| {
                egui::Frame::group(&style)
                    .fill(Color32::from_rgb(22, 29, 38))
                    .inner_margin(egui::Margin::same(16))
                    .show(content, |content| {
                        content.set_min_width(content.available_width());
                        ScrollArea::vertical()
                            .id_salt("main-screen-content")
                            .auto_shrink([false, false])
                            .show(content, |ui| match self.screen {
                                Screen::Map => self.map(ui),
                                Screen::Village => self.village(ui),
                                Screen::Team => self.team(ui),
                                Screen::Inventory => self.inventory(ui),
                                Screen::Guild => self.guild(ui),
                                Screen::Church => self.church(ui),
                                Screen::Inn => self.inn(ui),
                                Screen::Shop => self.shop(ui),
                                Screen::Tavern => self.tavern(ui),
                                Screen::Arena => self.arena(ui),
                                Screen::Preparation => self.preparation(ui),
                                Screen::Combat => self.combat_screen(ui),
                                Screen::Victory => self.victory(ui),
                                Screen::Defeat => self.defeat(ui),
                                Screen::Home | Screen::NewGame | Screen::GameOver => {}
                            });
                    });
            });
        });
    }
}

// Convertit le résultat d’une attaque en message lisible.
fn attack_text(outcome: AttackOutcome) -> String {
    match outcome {
        AttackOutcome::Missed => "raté !".to_owned(),
        AttackOutcome::Blocked { damage } => format!("bloqué, {damage} dégâts."),
        AttackOutcome::Hit { damage } => format!("{damage} dégâts."),
        AttackOutcome::Critical { damage } => format!("coup critique, {damage} dégâts !"),
    }
}

// Renvoie les dégâts effectivement causés par le résultat de l’attaque.
fn outcome_damage(outcome: AttackOutcome) -> i32 {
    match outcome {
        AttackOutcome::Missed => 0,
        AttackOutcome::Blocked { damage }
        | AttackOutcome::Hit { damage }
        | AttackOutcome::Critical { damage } => damage,
    }
}

// Convertit l’effet d’une compétence en message lisible.
fn skill_text(effect: SkillEffect) -> String {
    match effect {
        SkillEffect::Attack(o) => attack_text(o),
        SkillEffect::Heal(n) => format!("{n} PV récupérés"),
        SkillEffect::Analyzed { hp, max_hp } => format!("{hp}/{max_hp} PV chez l'ennemi"),
        SkillEffect::HpDrained { outcome, restored }
        | SkillEffect::AttackAndHeal { outcome, restored } => {
            format!("{} · {restored} PV récupérés", attack_text(outcome))
        }
        SkillEffect::MpDrained { outcome, restored }
        | SkillEffect::AttackAndRestoreMana { outcome, restored } => {
            format!("{} · {restored} PM récupérés", attack_text(outcome))
        }
        SkillEffect::Restored { hp, mp } | SkillEffect::AllyRestored { hp, mp } => {
            format!("{hp} PV et {mp} PM récupérés")
        }
        SkillEffect::ManaRestored(n) => format!("{n} PM récupérés"),
        SkillEffect::GoldCollected(n) => format!("{n} or trouvés"),
        SkillEffect::AttackAndCollectedGold { outcome, amount } => {
            format!("{} · {amount} or trouvés", attack_text(outcome))
        }
        SkillEffect::Guarded { reduction_percent }
        | SkillEffect::Shielded { reduction_percent } => {
            format!("dégâts réduits de {reduction_percent}%")
        }
        SkillEffect::Marked { bonus_percent } => {
            format!("prochaine attaque amplifiée de {bonus_percent}%")
        }
    }
}

// Point d’extension réservé à l’affichage détaillé des actions propres aux monstres.
#[allow(dead_code)]
fn monster_move_documentation(_move: MonsterMove) {}
