//! États temporaires appliqués pendant un combat.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Poison,
    Burning,
    Stunned,
}

impl StatusKind {
    // Renvoie le libellé français de cette altération de statut.
    pub fn name(self) -> &'static str {
        match self {
            Self::Poison => "empoisonné",
            Self::Burning => "brûlé",
            Self::Stunned => "étourdi",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveStatus {
    pub(crate) kind: StatusKind,
    pub(crate) turns_remaining: u8,
}

impl ActiveStatus {
    // Renvoie le type d’altération contenu dans cette valeur.
    pub fn kind(self) -> StatusKind {
        self.kind
    }

    // Renvoie le nombre de tours restant avant la fin de cette altération.
    pub fn turns_remaining(self) -> u8 {
        self.turns_remaining
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnStatus {
    None,
    Damage { kind: StatusKind, amount: i32 },
    Stunned,
}

impl TurnStatus {
    // Renvoie le type d’altération porté par cet effet de tour, ou `None` si aucun effet n’est présent.
    pub fn kind(self) -> Option<StatusKind> {
        match self {
            Self::None => None,
            Self::Damage { kind, .. } => Some(kind),
            Self::Stunned => Some(StatusKind::Stunned),
        }
    }
}
