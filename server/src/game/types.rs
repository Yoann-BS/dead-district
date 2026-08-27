use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub enum DoorState {
    Closed,
    Open,
    Barricaded { resistance: u8 },
    Broken,
}

#[derive(Clone, Debug, Serialize)]
pub struct Door {
    pub position: Position,
    pub state: DoorState,
}

#[derive(Clone, Debug, Serialize)]
pub struct Noise {
    pub position: Position,
    pub intensity: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Weapon {
    Knife,
    Pistol,
}

impl Weapon {
    pub fn damage(&self) -> u8 {
        match self {
            Weapon::Knife => 1,
            Weapon::Pistol => 1,
        }
    }

    pub fn range(&self) -> i32 {
        match self {
            Weapon::Knife => 1,
            Weapon::Pistol => 5,
        }
    }

    pub fn noise_intensity(&self) -> u8 {
        match self {
            Weapon::Knife => 0,
            Weapon::Pistol => 2,
        }
    }

    pub fn is_melee(&self) -> bool {
        matches!(self, Weapon::Knife)
    }

    pub fn is_ranged(&self) -> bool {
        matches!(self, Weapon::Pistol)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Inventory {
    pub weapons: Vec<Weapon>,
    pub equipped_weapon: usize,
}

impl Inventory {
    pub fn new(weapons: Vec<Weapon>) -> Self {
        Self {
            weapons,
            equipped_weapon: 0,
        }
    }

    pub fn equipped(&self) -> Option<&Weapon> {
        self.weapons.get(self.equipped_weapon)
    }

    pub fn equip(&mut self, weapon: &Weapon) -> bool {
        let Some(index) = self.weapons.iter().position(|item| item == weapon) else {
            return false;
        };

        self.equipped_weapon = index;
        true
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Survivor {
    pub id: u32,
    pub name: String,
    pub position: Position,
    pub action_points: u8,
    pub health: u8,
    pub inventory: Inventory,
}

#[derive(Clone, Debug, Serialize)]
pub enum ZombieType {
    Walker,
    Runner,
    Brute,
}

#[derive(Clone, Debug, Serialize)]
pub struct Zombie {
    pub id: u32,
    pub zombie_type: ZombieType,
    pub position: Position,
    pub health: u8,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum GameEvent {
    SurvivorMoved {
        survivor_id: u32,
        from: Position,
        to: Position,
    },

    WeaponEquipped {
        survivor_id: u32,
        weapon: Weapon,
    },

    DoorOpened {
        position: Position,
    },

    DoorClosed {
        position: Position,
    },

    DoorBarricaded {
        position: Position,
        resistance: u8,
    },

    NoiseCreated {
        position: Position,
        intensity: u8,
    },

    SurvivorAttacked {
        survivor_id: u32,
        zombie_id: u32,
        weapon: Weapon,
        damage: u8,
    },

    ShotFired {
        survivor_id: u32,
        zombie_id: u32,
        weapon: Weapon,
    },

    ZombieDamaged {
        zombie_id: u32,
        damage: u8,
        remaining_health: u8,
    },

    ZombieKilled {
        zombie_id: u32,
    },

    SurvivorDamaged {
        survivor_id: u32,
        damage: u8,
        remaining_health: u8,
    },

    ZombieMoved {
        zombie_id: u32,
        from: Position,
        to: Position,
    },

    ZombieOpenedDoor {
        zombie_id: u32,
        position: Position,
    },

    BarricadeDamaged {
        zombie_id: u32,
        position: Position,
        damage: u8,
        remaining_resistance: u8,
    },

    BarricadeDestroyed {
        zombie_id: u32,
        position: Position,
    },

    TurnEnded {
        turn: u32,
    },
}
