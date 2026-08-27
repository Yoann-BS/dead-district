use super::{
    state::GameState,
    types::{DoorState, GameEvent, Position, ZombieType},
};

impl GameState {
    pub fn play_zombie_phase(&mut self) {
        for zombie_index in 0..self.zombies.len() {
            let zombie_id = self.zombies[zombie_index].id;
            let zombie_position = self.zombies[zombie_index].position;

            let visible_target_index = self.visible_survivor(zombie_position);

            let target_position = match visible_target_index {
                Some(target_index) => self.survivors[target_index].position,
                None => {
                    let Some(noise_position) = self.closest_noise(zombie_position) else {
                        continue;
                    };

                    noise_position
                }
            };

            let distance = Self::distance(zombie_position, target_position);

            if let Some(target_index) = visible_target_index
                && distance == 1
            {
                let remaining_health = {
                    let survivor = &mut self.survivors[target_index];

                    survivor.health = survivor.health.saturating_sub(1);

                    survivor.health
                };

                let survivor_id = self.survivors[target_index].id;

                self.record_event(GameEvent::SurvivorDamaged {
                    survivor_id,
                    damage: 1,
                    remaining_health,
                });

                continue;
            }

            let Some(destination) = self.next_step_towards(zombie_position, target_position) else {
                continue;
            };

            if let Some(door_index) = self
                .map
                .doors
                .iter()
                .position(|door| door.position == destination)
            {
                let door_state = self.map.doors[door_index].state.clone();

                match door_state {
                    DoorState::Closed => {
                        self.map.doors[door_index].state = DoorState::Open;

                        self.record_event(GameEvent::ZombieOpenedDoor {
                            zombie_id,
                            position: destination,
                        });

                        continue;
                    }

                    DoorState::Barricaded { .. } => {
                        self.damage_barricade(zombie_index, door_index);

                        continue;
                    }

                    DoorState::Open | DoorState::Broken => {}
                }
            }

            let occupied_by_survivor = self
                .survivors
                .iter()
                .any(|survivor| survivor.position == destination);

            let occupied_by_zombie = self
                .zombies
                .iter()
                .enumerate()
                .any(|(index, zombie)| index != zombie_index && zombie.position == destination);

            if self.map.is_walkable(destination) && !occupied_by_survivor && !occupied_by_zombie {
                self.zombies[zombie_index].position = destination;

                self.record_event(GameEvent::ZombieMoved {
                    zombie_id,
                    from: zombie_position,
                    to: destination,
                });
            }
        }
    }

    fn damage_barricade(&mut self, zombie_index: usize, door_index: usize) {
        let zombie_id = self.zombies[zombie_index].id;
        let door_position = self.map.doors[door_index].position;

        let damage: u8 = match &self.zombies[zombie_index].zombie_type {
            ZombieType::Walker => 1,
            ZombieType::Runner => 1,
            ZombieType::Brute => 2,
        };

        let resistance = match &self.map.doors[door_index].state {
            DoorState::Barricaded { resistance } => *resistance,
            _ => return,
        };

        if resistance <= damage {
            self.map.doors[door_index].state = DoorState::Broken;

            self.record_event(GameEvent::BarricadeDestroyed {
                zombie_id,
                position: door_position,
            });
        } else {
            let remaining_resistance = resistance - damage;

            self.map.doors[door_index].state = DoorState::Barricaded {
                resistance: remaining_resistance,
            };

            self.record_event(GameEvent::BarricadeDamaged {
                zombie_id,
                position: door_position,
                damage,
                remaining_resistance,
            });
        }
    }

    fn visible_survivor(&self, zombie_position: Position) -> Option<usize> {
        self.survivors
            .iter()
            .enumerate()
            .filter(|(_, survivor)| {
                self.map
                    .has_line_of_sight(zombie_position, survivor.position)
            })
            .min_by_key(|(_, survivor)| Self::distance(zombie_position, survivor.position))
            .map(|(index, _)| index)
    }

    fn closest_noise(&self, zombie_position: Position) -> Option<Position> {
        use std::cmp::Reverse;

        self.noises
            .iter()
            .max_by_key(|noise| {
                (
                    noise.intensity,
                    Reverse(Self::distance(zombie_position, noise.position)),
                )
            })
            .map(|noise| noise.position)
    }

    fn next_step_towards(&self, start: Position, target: Position) -> Option<Position> {
        use std::collections::{HashMap, VecDeque};

        let mut queue = VecDeque::new();
        let mut previous: HashMap<Position, Option<Position>> = HashMap::new();

        queue.push_back(start);
        previous.insert(start, None);

        while let Some(current) = queue.pop_front() {
            if current == target {
                break;
            }

            for neighbor in Self::neighbors(current) {
                let inside_map = neighbor.x >= 0
                    && neighbor.x < self.map.width
                    && neighbor.y >= 0
                    && neighbor.y < self.map.height;

                if !inside_map {
                    continue;
                }

                if self.map.blocked.contains(&neighbor) {
                    continue;
                }

                if previous.contains_key(&neighbor) {
                    continue;
                }

                previous.insert(neighbor, Some(current));
                queue.push_back(neighbor);
            }
        }

        if !previous.contains_key(&target) {
            return None;
        }

        let mut current = target;

        loop {
            let parent = previous.get(&current).copied().flatten();

            match parent {
                Some(parent) if parent == start => {
                    return Some(current);
                }
                Some(parent) => {
                    current = parent;
                }
                None => {
                    return None;
                }
            }
        }
    }

    fn neighbors(position: Position) -> [Position; 4] {
        [
            Position {
                x: position.x - 1,
                y: position.y,
            },
            Position {
                x: position.x + 1,
                y: position.y,
            },
            Position {
                x: position.x,
                y: position.y - 1,
            },
            Position {
                x: position.x,
                y: position.y + 1,
            },
        ]
    }

    pub(crate) fn distance(first: Position, second: Position) -> i32 {
        (first.x - second.x).abs() + (first.y - second.y).abs()
    }
}
