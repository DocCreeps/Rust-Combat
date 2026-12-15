use combat::Class;

#[derive(Clone, Copy)]
pub(in crate::game) struct TavernCandidate {
    pub(in crate::game) name: &'static str,
    pub(in crate::game) class: Class,
    pub(in crate::game) price: u32,
    pub(in crate::game) role: &'static str,
}

pub(in crate::game) const TAVERN_CANDIDATES: [TavernCandidate; 8] = [
    TavernCandidate {
        name: "Bran",
        class: Class::Warrior,
        price: 50,
        role: "résistant, peut attirer les attaques",
    },
    TavernCandidate {
        name: "Yseult",
        class: Class::Cleric,
        price: 60,
        role: "soigne les alliés",
    },
    TavernCandidate {
        name: "Sile",
        class: Class::Thief,
        price: 45,
        role: "rapide et offensif",
    },
    TavernCandidate {
        name: "Nara",
        class: Class::Scholar,
        price: 60,
        role: "attaques magiques",
    },
    TavernCandidate {
        name: "Mira",
        class: Class::Dancer,
        price: 55,
        role: "renforce l'équipe",
    },
    TavernCandidate {
        name: "Bastian",
        class: Class::Merchant,
        price: 55,
        role: "protection et soutien",
    },
    TavernCandidate {
        name: "Edda",
        class: Class::Apothecary,
        price: 60,
        role: "soins et robustesse",
    },
    TavernCandidate {
        name: "Rowan",
        class: Class::Hunter,
        price: 55,
        role: "marque et attaque à distance",
    },
];
