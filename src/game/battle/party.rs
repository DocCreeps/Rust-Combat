use combat::Character;

// Renvoie un emprunt immuable du membre demandé, avec une durée de vie liée à l’équipe.
pub(in crate::game) fn party_member<'a>(
    hero: &'a Character,
    companions: &'a [Character],
    index: usize,
) -> &'a Character {
    if index == 0 {
        hero
    } else {
        &companions[index - 1]
    }
}

// Renvoie un emprunt mutable du membre demandé, avec une durée de vie liée à l’équipe.
pub(in crate::game) fn party_member_mut<'a>(
    hero: &'a mut Character,
    companions: &'a mut [Character],
    index: usize,
) -> &'a mut Character {
    if index == 0 {
        hero
    } else {
        &mut companions[index - 1]
    }
}
// Sépare les emprunts mutables de deux membres pour que le compilateur sache qu’ils ne se chevauchent pas.
pub(in crate::game) fn with_party_member_pair_mut<T>(
    hero: &mut Character,
    companions: &mut [Character],
    actor_index: usize,
    target_index: usize,
    use_pair: impl FnOnce(&mut Character, &mut Character) -> T,
) -> T {
    match (actor_index, target_index) {
        (0, 0) => unreachable!("same-member targets are handled before borrowing a pair"),
        (0, target) => use_pair(hero, &mut companions[target - 1]),
        (actor, 0) => use_pair(&mut companions[actor - 1], hero),
        (actor, target) if actor < target => {
            let (before_target, target_and_after) = companions.split_at_mut(target - 1);
            use_pair(&mut before_target[actor - 1], &mut target_and_after[0])
        }
        (actor, target) => {
            let (before_actor, actor_and_after) = companions.split_at_mut(actor - 1);
            use_pair(&mut actor_and_after[0], &mut before_actor[target - 1])
        }
    }
}
// Renvoie le nom du membre indiqué, ou un libellé de remplacement si l’indice est invalide.
pub(in crate::game) fn group_member_name(
    index: usize,
    hero: &Character,
    companions: &[Character],
) -> String {
    if index == 0 {
        hero.name().to_owned()
    } else {
        companions[index - 1].name().to_owned()
    }
}
