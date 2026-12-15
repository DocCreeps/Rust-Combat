#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub max_hp: i32,
    pub max_mp: i32,
    pub attack: i32,
    pub defense: i32,
    pub healing: i32,
    pub speed: i32,
}

impl Stats {
    pub(crate) fn add(&mut self, other: Self) {
        self.max_hp += other.max_hp;
        self.max_mp += other.max_mp;
        self.attack += other.attack;
        self.defense += other.defense;
        self.healing += other.healing;
        self.speed += other.speed;
    }

    pub(crate) fn add_portion(&mut self, other: Self, percent: i32) {
        self.max_hp += other.max_hp * percent / 100;
        self.max_mp += other.max_mp * percent / 100;
        self.attack += other.attack * percent / 100;
        self.defense += other.defense * percent / 100;
        self.healing += other.healing * percent / 100;
        self.speed += other.speed * percent / 100;
    }
}
