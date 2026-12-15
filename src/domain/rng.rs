use std::time::{SystemTime, UNIX_EPOCH};

/// Petit générateur pseudo-aléatoire déterministe, initialisé depuis l'horloge du jeu.
#[derive(Debug, Clone)]
pub struct GameRng {
    state: u64,
}

impl GameRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn from_entropy() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0xA076_1D64_78BD_642F);
        Self::new(seed)
    }

    pub fn range(&mut self, minimum: u32, maximum: u32) -> u32 {
        assert!(minimum <= maximum, "invalid random range");
        let value = self.next_u64();
        minimum + (value % (u64::from(maximum - minimum) + 1)) as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }
}
