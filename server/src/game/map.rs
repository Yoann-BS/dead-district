use serde::Serialize;

use super::types::{Door, DoorState, Position};

#[derive(Clone, Debug, Serialize)]
pub struct Map {
    pub width: i32,
    pub height: i32,
    pub blocked: Vec<Position>,
    pub doors: Vec<Door>,
}

impl Map {
    pub fn demo() -> Self {
        Self {
            width: 10,
            height: 8,
            blocked: vec![
                Position { x: 2, y: 3 },
                Position { x: 3, y: 3 },
                Position { x: 4, y: 3 },
            ],
            doors: vec![
                Door {
                    position: Position { x: 4, y: 2 },
                    state: DoorState::Closed,
                },
                Door {
                    position: Position { x: 7, y: 5 },
                    state: DoorState::Barricaded { resistance: 3 },
                },
            ],
        }
    }

    pub fn door_at(&self, position: Position) -> Option<&Door> {
        self.doors.iter().find(|door| door.position == position)
    }

    pub fn is_walkable(&self, position: Position) -> bool {
        let inside_map = position.x >= 0
            && position.x < self.width
            && position.y >= 0
            && position.y < self.height;

        if !inside_map || self.blocked.contains(&position) {
            return false;
        }

        match self.door_at(position) {
            Some(door) => matches!(&door.state, DoorState::Open | DoorState::Broken),
            None => true,
        }
    }

    fn blocks_visibility(&self, position: Position) -> bool {
        if self.blocked.contains(&position) {
            return true;
        }

        match self.door_at(position) {
            Some(door) => matches!(
                &door.state,
                DoorState::Closed | DoorState::Barricaded { .. }
            ),
            None => false,
        }
    }

    pub fn has_line_of_sight(&self, from: Position, to: Position) -> bool {
        if from == to {
            return true;
        }

        let same_column = from.x == to.x;
        let same_row = from.y == to.y;

        if !same_column && !same_row {
            return false;
        }

        let step_x = (to.x - from.x).signum();
        let step_y = (to.y - from.y).signum();

        let mut current = Position {
            x: from.x + step_x,
            y: from.y + step_y,
        };

        while current != to {
            if self.blocks_visibility(current) {
                return false;
            }

            current = Position {
                x: current.x + step_x,
                y: current.y + step_y,
            };
        }

        true
    }
}
