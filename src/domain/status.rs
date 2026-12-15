//! États temporaires appliqués pendant un combat.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Poison,
    Burning,
    Stunned,
}

impl StatusKind {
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
    pub fn kind(self) -> StatusKind {
        self.kind
    }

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
    pub fn kind(self) -> Option<StatusKind> {
        match self {
            Self::None => None,
            Self::Damage { kind, .. } => Some(kind),
            Self::Stunned => Some(StatusKind::Stunned),
        }
    }
}
