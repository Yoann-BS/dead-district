use super::{
    map::Map,
    types::{GameEvent, Inventory, Noise, Position, Survivor, Weapon, Zombie, ZombieType},
};

#[derive(Clone, Debug, serde::Serialize)]
pub struct GameState {
    pub map: Map,
    pub turn: u32,
    pub threat_level: u32,
    pub survivors: Vec<Survivor>,
    pub zombies: Vec<Zombie>,
    pub noises: Vec<Noise>,
    pub events: Vec<GameEvent>,
}

impl GameState {
    pub fn demo() -> Self {
        Self {
            map: Map::demo(),
            turn: 1,
            threat_level: 0,
            survivors: vec![Survivor {
                id: 1,
                name: String::from("Alice"),
                position: Position { x: 2, y: 2 },
                action_points: 4,
                health: 5,
                inventory: Inventory::new(vec![Weapon::Knife, Weapon::Pistol]),
            }],
            zombies: vec![
                Zombie {
                    id: 1,
                    zombie_type: ZombieType::Walker,
                    position: Position { x: 5, y: 2 },
                    health: 1,
                },
                Zombie {
                    id: 2,
                    zombie_type: ZombieType::Runner,
                    position: Position { x: 6, y: 4 },
                    health: 1,
                },
                Zombie {
                    id: 3,
                    zombie_type: ZombieType::Brute,
                    position: Position { x: 8, y: 6 },
                    health: 3,
                },
            ],
            noises: Vec::new(),
            events: Vec::new(),
        }
    }

    pub(crate) fn record_event(&mut self, event: GameEvent) {
        self.events.push(event);
    }
}
