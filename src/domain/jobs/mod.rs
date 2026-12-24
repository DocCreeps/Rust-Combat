//! Compétences et données propres à chaque métier jouable.

mod apothecary;
mod arcanist;
mod armsmaster;
mod cleric;
mod conjurer;
mod dancer;
mod hunter;
mod inventor;
mod merchant;
mod scholar;
mod thief;
mod warrior;

use crate::{Class, Skill, Stats, SupportSkill};

// Sélectionne les compétences correspondant à la classe demandée.
pub(super) fn skill_book(class: Class) -> Vec<Skill> {
    match class {
        Class::Warrior => warrior::skills(),
        Class::Cleric => cleric::skills(),
        Class::Dancer => dancer::skills(),
        Class::Merchant => merchant::skills(),
        Class::Scholar => scholar::skills(),
        Class::Thief => thief::skills(),
        Class::Apothecary => apothecary::skills(),
        Class::Hunter => hunter::skills(),
        Class::Inventor => inventor::skills(),
        Class::Armsmaster => armsmaster::skills(),
        Class::Arcanist => arcanist::skills(),
        Class::Conjurer => conjurer::skills(),
    }
}

// Renvoie les statistiques de départ propres à ce métier.
pub(super) fn starting_stats(class: Class) -> Stats {
    match class {
        Class::Warrior => warrior::starting_stats(),
        Class::Cleric => cleric::starting_stats(),
        Class::Dancer => dancer::starting_stats(),
        Class::Merchant => merchant::starting_stats(),
        Class::Scholar => scholar::starting_stats(),
        Class::Thief => thief::starting_stats(),
        Class::Apothecary => apothecary::starting_stats(),
        Class::Hunter => hunter::starting_stats(),
        Class::Inventor => inventor::starting_stats(),
        Class::Armsmaster => armsmaster::starting_stats(),
        Class::Arcanist => arcanist::starting_stats(),
        Class::Conjurer => conjurer::starting_stats(),
    }
}

// Renvoie les compétences de soutien associées à cette classe.
pub(super) fn support_skills(class: Class) -> &'static [SupportSkill] {
    match class {
        Class::Warrior => warrior::SUPPORT_SKILLS,
        Class::Cleric => cleric::SUPPORT_SKILLS,
        Class::Dancer => dancer::SUPPORT_SKILLS,
        Class::Merchant => merchant::SUPPORT_SKILLS,
        Class::Scholar => scholar::SUPPORT_SKILLS,
        Class::Thief => thief::SUPPORT_SKILLS,
        Class::Apothecary => apothecary::SUPPORT_SKILLS,
        Class::Hunter => hunter::SUPPORT_SKILLS,
        Class::Inventor => inventor::SUPPORT_SKILLS,
        Class::Armsmaster => armsmaster::SUPPORT_SKILLS,
        Class::Arcanist => arcanist::SUPPORT_SKILLS,
        Class::Conjurer => conjurer::SUPPORT_SKILLS,
    }
}
