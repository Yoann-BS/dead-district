use super::{
    errors::{AttackError, BarricadeError, DoorError, EquipError, MoveError, ShootError},
    state::GameState,
    types::{DoorState, GameEvent, Noise, Position, Weapon},
};

impl GameState {
    pub fn create_noise(&mut self, position: Position, intensity: u8) {
        self.noises.push(Noise {
            position,
            intensity,
        });

        self.record_event(GameEvent::NoiseCreated {
            position,
            intensity,
        });
    }

    pub fn move_survivor(
        &mut self,
        survivor_id: u32,
        destination: Position,
    ) -> Result<(), MoveError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(MoveError::SurvivorNotFound)?;

        let current_position = self.survivors[survivor_index].position;

        let distance_x = (destination.x - current_position.x).abs();
        let distance_y = (destination.y - current_position.y).abs();

        if distance_x + distance_y != 1 {
            return Err(MoveError::DestinationTooFar);
        }

        if self.survivors[survivor_index].action_points == 0 {
            return Err(MoveError::NoActionPoints);
        }

        if destination.x < 0
            || destination.x >= self.map.width
            || destination.y < 0
            || destination.y >= self.map.height
        {
            return Err(MoveError::OutsideMap);
        }

        if let Some(door) = self.map.door_at(destination) {
            match &door.state {
                DoorState::Closed => {
                    return Err(MoveError::DoorClosed);
                }
                DoorState::Barricaded { .. } => {
                    return Err(MoveError::Barricaded);
                }
                DoorState::Open | DoorState::Broken => {}
            }
        }

        if !self.map.is_walkable(destination) {
            return Err(MoveError::BlockedCell);
        }

        {
            let survivor = &mut self.survivors[survivor_index];

            survivor.position = destination;
            survivor.action_points -= 1;
        }

        self.record_event(GameEvent::SurvivorMoved {
            survivor_id,
            from: current_position,
            to: destination,
        });

        Ok(())
    }

    pub fn open_door(
        &mut self,
        survivor_id: u32,
        door_position: Position,
    ) -> Result<(), DoorError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(DoorError::SurvivorNotFound)?;

        let door_index = self
            .map
            .doors
            .iter()
            .position(|door| door.position == door_position)
            .ok_or(DoorError::DoorNotFound)?;

        let survivor_position = self.survivors[survivor_index].position;

        if Self::distance(survivor_position, door_position) != 1 {
            return Err(DoorError::TooFar);
        }

        if self.survivors[survivor_index].action_points == 0 {
            return Err(DoorError::NoActionPoints);
        }

        match &self.map.doors[door_index].state {
            DoorState::Open => return Err(DoorError::AlreadyOpen),
            DoorState::Barricaded { .. } => {
                return Err(DoorError::Barricaded);
            }
            DoorState::Broken => return Err(DoorError::Broken),
            DoorState::Closed => {}
        }

        self.map.doors[door_index].state = DoorState::Open;
        self.survivors[survivor_index].action_points -= 1;

        self.record_event(GameEvent::DoorOpened {
            position: door_position,
        });

        self.create_noise(door_position, 1);

        Ok(())
    }

    pub fn close_door(
        &mut self,
        survivor_id: u32,
        door_position: Position,
    ) -> Result<(), DoorError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(DoorError::SurvivorNotFound)?;

        let door_index = self
            .map
            .doors
            .iter()
            .position(|door| door.position == door_position)
            .ok_or(DoorError::DoorNotFound)?;

        let survivor_position = self.survivors[survivor_index].position;

        if Self::distance(survivor_position, door_position) != 1 {
            return Err(DoorError::TooFar);
        }

        if self.survivors[survivor_index].action_points == 0 {
            return Err(DoorError::NoActionPoints);
        }

        match &self.map.doors[door_index].state {
            DoorState::Closed => return Err(DoorError::AlreadyClosed),
            DoorState::Barricaded { .. } => {
                return Err(DoorError::Barricaded);
            }
            DoorState::Broken => return Err(DoorError::Broken),
            DoorState::Open => {}
        }

        self.map.doors[door_index].state = DoorState::Closed;
        self.survivors[survivor_index].action_points -= 1;

        self.record_event(GameEvent::DoorClosed {
            position: door_position,
        });

        Ok(())
    }

    pub fn barricade_door(
        &mut self,
        survivor_id: u32,
        door_position: Position,
    ) -> Result<(), BarricadeError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(BarricadeError::SurvivorNotFound)?;

        let door_index = self
            .map
            .doors
            .iter()
            .position(|door| door.position == door_position)
            .ok_or(BarricadeError::DoorNotFound)?;

        let survivor_position = self.survivors[survivor_index].position;

        if Self::distance(survivor_position, door_position) != 1 {
            return Err(BarricadeError::TooFar);
        }

        if self.survivors[survivor_index].action_points < 2 {
            return Err(BarricadeError::NoActionPoints);
        }

        match &self.map.doors[door_index].state {
            DoorState::Open => return Err(BarricadeError::DoorOpen),
            DoorState::Barricaded { .. } => {
                return Err(BarricadeError::AlreadyBarricaded);
            }
            DoorState::Broken => return Err(BarricadeError::Broken),
            DoorState::Closed => {}
        }

        let resistance = 3;

        self.map.doors[door_index].state = DoorState::Barricaded { resistance };

        self.survivors[survivor_index].action_points -= 2;

        self.record_event(GameEvent::DoorBarricaded {
            position: door_position,
            resistance,
        });

        Ok(())
    }

    pub fn equip_weapon(&mut self, survivor_id: u32, weapon: Weapon) -> Result<(), EquipError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(EquipError::SurvivorNotFound)?;

        if !self.survivors[survivor_index].inventory.equip(&weapon) {
            return Err(EquipError::WeaponNotOwned);
        }

        self.record_event(GameEvent::WeaponEquipped {
            survivor_id,
            weapon,
        });

        Ok(())
    }

    pub fn attack_zombie(&mut self, survivor_id: u32, zombie_id: u32) -> Result<(), AttackError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(AttackError::SurvivorNotFound)?;

        let zombie_index = self
            .zombies
            .iter()
            .position(|zombie| zombie.id == zombie_id)
            .ok_or(AttackError::ZombieNotFound)?;

        let weapon = self.survivors[survivor_index]
            .inventory
            .equipped()
            .cloned()
            .ok_or(AttackError::NoMeleeWeapon)?;

        if !weapon.is_melee() {
            return Err(AttackError::NoMeleeWeapon);
        }

        let survivor_position = self.survivors[survivor_index].position;
        let zombie_position = self.zombies[zombie_index].position;

        if Self::distance(survivor_position, zombie_position) != 1 {
            return Err(AttackError::TargetTooFar);
        }

        if self.survivors[survivor_index].action_points == 0 {
            return Err(AttackError::NoActionPoints);
        }

        let damage = weapon.damage();

        self.survivors[survivor_index].action_points -= 1;

        self.record_event(GameEvent::SurvivorAttacked {
            survivor_id,
            zombie_id,
            weapon,
            damage,
        });

        let remaining_health = self.zombies[zombie_index].health.saturating_sub(damage);

        if remaining_health == 0 {
            self.zombies.remove(zombie_index);

            self.record_event(GameEvent::ZombieKilled { zombie_id });
        } else {
            self.zombies[zombie_index].health = remaining_health;

            self.record_event(GameEvent::ZombieDamaged {
                zombie_id,
                damage,
                remaining_health,
            });
        }

        Ok(())
    }

    pub fn shoot_zombie(&mut self, survivor_id: u32, zombie_id: u32) -> Result<(), ShootError> {
        let survivor_index = self
            .survivors
            .iter()
            .position(|survivor| survivor.id == survivor_id)
            .ok_or(ShootError::SurvivorNotFound)?;

        let zombie_index = self
            .zombies
            .iter()
            .position(|zombie| zombie.id == zombie_id)
            .ok_or(ShootError::ZombieNotFound)?;

        let weapon = self.survivors[survivor_index]
            .inventory
            .equipped()
            .cloned()
            .ok_or(ShootError::NoRangedWeapon)?;

        if !weapon.is_ranged() {
            return Err(ShootError::NoRangedWeapon);
        }

        let survivor_position = self.survivors[survivor_index].position;
        let zombie_position = self.zombies[zombie_index].position;

        let distance = Self::distance(survivor_position, zombie_position);

        if distance == 0 || distance > weapon.range() {
            return Err(ShootError::TargetOutOfRange);
        }

        if !self
            .map
            .has_line_of_sight(survivor_position, zombie_position)
        {
            return Err(ShootError::NoLineOfSight);
        }

        if self.survivors[survivor_index].action_points == 0 {
            return Err(ShootError::NoActionPoints);
        }

        self.survivors[survivor_index].action_points -= 1;

        self.record_event(GameEvent::ShotFired {
            survivor_id,
            zombie_id,
            weapon: weapon.clone(),
        });

        let damage = weapon.damage();

        let remaining_health = self.zombies[zombie_index].health.saturating_sub(damage);

        if remaining_health == 0 {
            self.zombies.remove(zombie_index);

            self.record_event(GameEvent::ZombieKilled { zombie_id });
        } else {
            self.zombies[zombie_index].health = remaining_health;

            self.record_event(GameEvent::ZombieDamaged {
                zombie_id,
                damage,
                remaining_health,
            });
        }

        self.create_noise(survivor_position, weapon.noise_intensity());

        Ok(())
    }

    pub fn end_turn(&mut self) {
        self.play_zombie_phase();

        self.noises.clear();

        self.turn += 1;

        for survivor in &mut self.survivors {
            survivor.action_points = 4;
        }

        self.record_event(GameEvent::TurnEnded { turn: self.turn });
    }
}
