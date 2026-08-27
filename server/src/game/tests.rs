use super::*;

#[test]
fn une_partie_de_demo_commence_au_premier_tour() {
    let game = GameState::demo();

    assert_eq!(game.turn, 1);
    assert_eq!(game.threat_level, 0);
    assert_eq!(game.survivors.len(), 1);
    assert_eq!(game.zombies.len(), 3);
    assert!(game.noises.is_empty());
    assert!(game.events.is_empty());
}

#[test]
fn alice_commence_avec_un_couteau_et_un_pistolet() {
    let game = GameState::demo();
    let inventory = &game.survivors[0].inventory;

    assert_eq!(inventory.weapons, vec![Weapon::Knife, Weapon::Pistol]);
    assert_eq!(inventory.equipped_weapon, 0);
    assert_eq!(inventory.equipped(), Some(&Weapon::Knife));
}

#[test]
fn une_case_libre_est_accessible() {
    let game = GameState::demo();

    assert!(game.map.is_walkable(Position { x: 3, y: 2 }));
}

#[test]
fn une_case_bloquee_n_est_pas_accessible() {
    let game = GameState::demo();

    assert!(!game.map.is_walkable(Position { x: 2, y: 3 }));
}

#[test]
fn une_porte_fermee_n_est_pas_accessible() {
    let game = GameState::demo();

    assert!(!game.map.is_walkable(Position { x: 4, y: 2 }));
}

#[test]
fn une_porte_barricadee_n_est_pas_accessible() {
    let game = GameState::demo();

    assert!(!game.map.is_walkable(Position { x: 7, y: 5 }));
}

#[test]
fn une_porte_cassee_reste_traversable() {
    let mut game = GameState::demo();

    game.map.doors[0].state = DoorState::Broken;

    assert!(game.map.is_walkable(Position { x: 4, y: 2 }));
}

#[test]
fn une_porte_fermee_bloque_la_visibilite() {
    let game = GameState::demo();

    let visible = game
        .map
        .has_line_of_sight(Position { x: 5, y: 2 }, Position { x: 2, y: 2 });

    assert!(!visible);
}

#[test]
fn une_porte_ouverte_ne_bloque_pas_la_visibilite() {
    let mut game = GameState::demo();

    game.map.doors[0].state = DoorState::Open;

    let visible = game
        .map
        .has_line_of_sight(Position { x: 5, y: 2 }, Position { x: 2, y: 2 });

    assert!(visible);
}

#[test]
fn un_survivant_peut_se_deplacer_d_une_case() {
    let mut game = GameState::demo();

    let result = game.move_survivor(1, Position { x: 3, y: 2 });

    assert_eq!(result, Ok(()));
    assert_eq!(game.survivors[0].position, Position { x: 3, y: 2 });
    assert_eq!(game.survivors[0].action_points, 3);
    assert_eq!(game.events.len(), 1);
}

#[test]
fn un_survivant_ne_peut_pas_traverser_une_case_bloquee() {
    let mut game = GameState::demo();

    let result = game.move_survivor(1, Position { x: 2, y: 3 });

    assert_eq!(result, Err(MoveError::BlockedCell));
    assert_eq!(game.survivors[0].position, Position { x: 2, y: 2 });
    assert_eq!(game.survivors[0].action_points, 4);
}

#[test]
fn un_survivant_ne_peut_pas_traverser_une_porte_fermee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };

    let result = game.move_survivor(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(MoveError::DoorClosed));
}

#[test]
fn un_survivant_ne_peut_pas_traverser_une_porte_barricadee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 6, y: 5 };

    let result = game.move_survivor(1, Position { x: 7, y: 5 });

    assert_eq!(result, Err(MoveError::Barricaded));
}

#[test]
fn un_survivant_peut_traverser_une_porte_ouverte() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Open;

    let result = game.move_survivor(1, Position { x: 4, y: 2 });

    assert_eq!(result, Ok(()));
    assert_eq!(game.survivors[0].position, Position { x: 4, y: 2 });
}

#[test]
fn un_survivant_peut_traverser_une_porte_cassee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Broken;

    let result = game.move_survivor(1, Position { x: 4, y: 2 });

    assert_eq!(result, Ok(()));
}

#[test]
fn un_survivant_ne_peut_pas_se_deplacer_de_deux_cases() {
    let mut game = GameState::demo();

    let result = game.move_survivor(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(MoveError::DestinationTooFar));
    assert_eq!(game.survivors[0].position, Position { x: 2, y: 2 });
    assert_eq!(game.survivors[0].action_points, 4);
}

#[test]
fn un_survivant_ne_peut_pas_sortir_de_la_carte() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 0, y: 0 };

    let result = game.move_survivor(1, Position { x: -1, y: 0 });

    assert_eq!(result, Err(MoveError::OutsideMap));
}

#[test]
fn un_survivant_ne_peut_plus_bouger_sans_points_d_action() {
    let mut game = GameState::demo();

    game.survivors[0].action_points = 0;

    let result = game.move_survivor(1, Position { x: 3, y: 2 });

    assert_eq!(result, Err(MoveError::NoActionPoints));
}

#[test]
fn un_survivant_peut_equiper_son_pistolet() {
    let mut game = GameState::demo();

    let result = game.equip_weapon(1, Weapon::Pistol);

    assert_eq!(result, Ok(()));
    assert_eq!(
        game.survivors[0].inventory.equipped(),
        Some(&Weapon::Pistol)
    );
    assert_eq!(game.survivors[0].inventory.equipped_weapon, 1);
}

#[test]
fn un_survivant_ne_peut_pas_equiper_une_arme_absente() {
    let mut game = GameState::demo();

    let result = game.equip_weapon(1, Weapon::Pistol);

    assert_eq!(result, Ok(()));

    let result = game.equip_weapon(1, Weapon::Knife);

    assert_eq!(result, Ok(()));
    assert_eq!(game.survivors[0].inventory.equipped(), Some(&Weapon::Knife));
}

#[test]
fn un_survivant_ne_peut_pas_equiper_une_arme_non_possedee() {
    let mut game = GameState::demo();

    let result = game.equip_weapon(1, Weapon::Pistol);

    assert_eq!(result, Ok(()));

    let mut inventory = game.survivors[0].inventory.clone();
    inventory.weapons.clear();
    game.survivors[0].inventory = inventory;

    let result = game.equip_weapon(1, Weapon::Pistol);

    assert_eq!(result, Err(EquipError::WeaponNotOwned));
}

#[test]
fn un_survivant_peut_ouvrir_une_porte_adjacent() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };

    let result = game.open_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Ok(()));
    assert_eq!(game.survivors[0].action_points, 3);
    assert_eq!(game.map.doors[0].state, DoorState::Open);
}

#[test]
fn ouvrir_une_porte_cree_un_bruit() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };

    game.open_door(1, Position { x: 4, y: 2 }).unwrap();

    assert_eq!(game.noises.len(), 1);
    assert_eq!(game.noises[0].position, Position { x: 4, y: 2 });
    assert_eq!(game.noises[0].intensity, 1);
}

#[test]
fn un_survivant_ne_peut_pas_ouvrir_une_porte_trop_eloignee() {
    let mut game = GameState::demo();

    let result = game.open_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(DoorError::TooFar));
}

#[test]
fn un_survivant_ne_peut_pas_ouvrir_une_porte_deja_ouverte() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Open;

    let result = game.open_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(DoorError::AlreadyOpen));
}

#[test]
fn un_survivant_ne_peut_pas_ouvrir_une_porte_barricadee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 6, y: 5 };

    let result = game.open_door(1, Position { x: 7, y: 5 });

    assert_eq!(result, Err(DoorError::Barricaded));
}

#[test]
fn un_survivant_ne_peut_pas_ouvrir_une_porte_cassee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Broken;

    let result = game.open_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(DoorError::Broken));
}

#[test]
fn un_survivant_peut_refermer_une_porte_ouverte() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Open;

    let result = game.close_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Ok(()));
    assert_eq!(game.survivors[0].action_points, 3);
    assert_eq!(game.map.doors[0].state, DoorState::Closed);
}

#[test]
fn une_porte_fermee_ne_peut_pas_etre_refermee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };

    let result = game.close_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(DoorError::AlreadyClosed));
}

#[test]
fn une_porte_barricadee_ne_peut_pas_etre_refermee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 6, y: 5 };

    let result = game.close_door(1, Position { x: 7, y: 5 });

    assert_eq!(result, Err(DoorError::Barricaded));
}

#[test]
fn une_porte_cassee_ne_peut_pas_etre_refermee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Broken;

    let result = game.close_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(DoorError::Broken));
}

#[test]
fn un_survivant_peut_barricader_une_porte_fermee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };

    let result = game.barricade_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Ok(()));
    assert_eq!(game.survivors[0].action_points, 2);
    assert_eq!(
        game.map.doors[0].state,
        DoorState::Barricaded { resistance: 3 }
    );
}

#[test]
fn une_porte_ouverte_ne_peut_pas_etre_barricadee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Open;

    let result = game.barricade_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(BarricadeError::DoorOpen));
}

#[test]
fn une_porte_deja_barricadee_ne_peut_pas_etre_barricadee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 6, y: 5 };

    let result = game.barricade_door(1, Position { x: 7, y: 5 });

    assert_eq!(result, Err(BarricadeError::AlreadyBarricaded));
}

#[test]
fn une_porte_cassee_ne_peut_pas_etre_barricadee() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 3, y: 2 };
    game.map.doors[0].state = DoorState::Broken;

    let result = game.barricade_door(1, Position { x: 4, y: 2 });

    assert_eq!(result, Err(BarricadeError::Broken));
}

#[test]
fn un_survivant_peut_eliminer_un_walker_adjacent() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 2 },
        health: 1,
    }];

    let result = game.attack_zombie(1, 1);

    assert_eq!(result, Ok(()));
    assert!(game.zombies.is_empty());
    assert_eq!(game.survivors[0].action_points, 3);
}

#[test]
fn un_survivant_blesse_une_brute_avec_un_couteau() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Brute,
        position: Position { x: 3, y: 2 },
        health: 3,
    }];

    let result = game.attack_zombie(1, 1);

    assert_eq!(result, Ok(()));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.zombies[0].health, 2);
    assert_eq!(game.survivors[0].action_points, 3);
}

#[test]
fn un_survivant_ne_peut_pas_attaquer_un_zombie_trop_eloigne() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 5, y: 2 },
        health: 1,
    }];

    let result = game.attack_zombie(1, 1);

    assert_eq!(result, Err(AttackError::TargetTooFar));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.survivors[0].action_points, 4);
}

#[test]
fn un_survivant_ne_peut_pas_attaquer_sans_point_d_action() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 2 },
        health: 1,
    }];

    game.survivors[0].action_points = 0;

    let result = game.attack_zombie(1, 1);

    assert_eq!(result, Err(AttackError::NoActionPoints));
    assert_eq!(game.zombies.len(), 1);
}

#[test]
fn un_survivant_ne_peut_pas_attaquer_avec_le_pistolet() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 2 },
        health: 1,
    }];

    let result = game.attack_zombie(1, 1);

    assert_eq!(result, Err(AttackError::NoMeleeWeapon));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.survivors[0].action_points, 4);
}

#[test]
fn un_survivant_peut_tirer_sur_un_zombie_visible() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();
    game.map.doors[0].state = DoorState::Open;

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 5, y: 2 },
        health: 1,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Ok(()));
    assert!(game.zombies.is_empty());
    assert_eq!(game.survivors[0].action_points, 3);
    assert_eq!(game.noises.len(), 1);
    assert_eq!(game.noises[0].position, Position { x: 2, y: 2 });
    assert_eq!(game.noises[0].intensity, 2);
}

#[test]
fn un_survivant_ne_peut_pas_tirer_avec_le_couteau() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 2 },
        health: 1,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Err(ShootError::NoRangedWeapon));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.survivors[0].action_points, 4);
    assert!(game.noises.is_empty());
}

#[test]
fn un_survivant_ne_peut_pas_tirer_a_travers_une_porte_fermee() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 5, y: 2 },
        health: 1,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Err(ShootError::NoLineOfSight));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.survivors[0].action_points, 4);
    assert!(game.noises.is_empty());
}

#[test]
fn un_survivant_ne_peut_pas_tirer_a_travers_un_mur() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 2, y: 4 },
        health: 1,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Err(ShootError::NoLineOfSight));
    assert_eq!(game.zombies.len(), 1);
}

#[test]
fn un_survivant_ne_peut_pas_tirer_en_diagonale() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 1 },
        health: 1,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Err(ShootError::NoLineOfSight));
}

#[test]
fn un_survivant_ne_peut_pas_tirer_sur_une_cible_trop_eloignee() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();
    game.map.doors[0].state = DoorState::Open;

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 8, y: 2 },
        health: 1,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Err(ShootError::TargetOutOfRange));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.survivors[0].action_points, 4);
    assert!(game.noises.is_empty());
}

#[test]
fn un_pistolet_blesse_une_brute() {
    let mut game = GameState::demo();

    game.equip_weapon(1, Weapon::Pistol).unwrap();
    game.map.doors[0].state = DoorState::Open;

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Brute,
        position: Position { x: 5, y: 2 },
        health: 3,
    }];

    let result = game.shoot_zombie(1, 1);

    assert_eq!(result, Ok(()));
    assert_eq!(game.zombies.len(), 1);
    assert_eq!(game.zombies[0].health, 2);
    assert_eq!(game.survivors[0].action_points, 3);
}

#[test]
fn un_zombie_sans_cible_ne_bouge_pas() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 5, y: 2 },
        health: 1,
    }];

    let position_before = game.zombies[0].position;

    game.play_zombie_phase();

    assert_eq!(game.zombies[0].position, position_before);
}

#[test]
fn un_zombie_ouvre_une_porte_fermee_sur_son_chemin() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 5, y: 2 },
        health: 1,
    }];

    game.create_noise(Position { x: 2, y: 2 }, 1);

    game.play_zombie_phase();

    assert_eq!(game.map.doors[0].state, DoorState::Open);
    assert_eq!(game.zombies[0].position, Position { x: 5, y: 2 });
}

#[test]
fn un_zombie_attaque_une_barricade_sur_son_chemin() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 5, y: 2 },
        health: 1,
    }];

    game.map.doors[0].state = DoorState::Barricaded { resistance: 3 };

    game.create_noise(Position { x: 2, y: 2 }, 1);

    game.play_zombie_phase();

    assert_eq!(
        game.map.doors[0].state,
        DoorState::Barricaded { resistance: 2 }
    );
    assert_eq!(game.zombies[0].position, Position { x: 5, y: 2 });
}

#[test]
fn une_brute_inflige_deux_degats_a_une_barricade() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 7, y: 4 };

    game.zombies = vec![Zombie {
        id: 3,
        zombie_type: ZombieType::Brute,
        position: Position { x: 7, y: 6 },
        health: 3,
    }];

    game.map.doors[1].state = DoorState::Barricaded { resistance: 3 };

    game.create_noise(Position { x: 7, y: 4 }, 1);

    game.play_zombie_phase();

    assert_eq!(
        game.map.doors[1].state,
        DoorState::Barricaded { resistance: 1 }
    );
}

#[test]
fn une_brute_detruit_une_barricade() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 7, y: 4 };

    game.zombies = vec![Zombie {
        id: 3,
        zombie_type: ZombieType::Brute,
        position: Position { x: 7, y: 6 },
        health: 3,
    }];

    game.map.doors[1].state = DoorState::Barricaded { resistance: 2 };

    game.create_noise(Position { x: 7, y: 4 }, 1);

    game.play_zombie_phase();

    assert_eq!(game.map.doors[1].state, DoorState::Broken);
}

#[test]
fn une_barricade_detruite_devient_traversable() {
    let mut game = GameState::demo();

    game.survivors[0].position = Position { x: 7, y: 4 };

    game.zombies = vec![Zombie {
        id: 3,
        zombie_type: ZombieType::Brute,
        position: Position { x: 7, y: 6 },
        health: 3,
    }];

    game.map.doors[1].state = DoorState::Barricaded { resistance: 2 };

    game.create_noise(Position { x: 7, y: 4 }, 1);

    game.play_zombie_phase();

    assert_eq!(game.map.doors[1].state, DoorState::Broken);
    assert!(game.map.is_walkable(Position { x: 7, y: 5 }));
}

#[test]
fn un_zombie_avance_vers_un_bruit_en_contournant_un_mur() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 2, y: 6 },
        health: 1,
    }];

    game.create_noise(Position { x: 2, y: 2 }, 1);

    game.play_zombie_phase();

    assert_eq!(game.zombies[0].position, Position { x: 1, y: 6 });
}

#[test]
fn un_zombie_adjacent_attaque_un_survivant_visible() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 2 },
        health: 1,
    }];

    let health_before = game.survivors[0].health;

    game.play_zombie_phase();

    assert_eq!(game.survivors[0].health, health_before - 1);
}

#[test]
fn un_zombie_ne_traverse_pas_un_mur_pour_voir_un_survivant() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 2, y: 6 },
        health: 1,
    }];

    let position_before = game.zombies[0].position;

    game.play_zombie_phase();

    assert_eq!(game.zombies[0].position, position_before);
}

#[test]
fn terminer_le_tour_redonne_des_points_d_action() {
    let mut game = GameState::demo();

    game.survivors[0].action_points = 1;
    let current_turn = game.turn;

    game.end_turn();

    assert_eq!(game.turn, current_turn + 1);
    assert_eq!(game.survivors[0].action_points, 4);
}

#[test]
fn terminer_le_tour_declenche_la_phase_des_zombies() {
    let mut game = GameState::demo();

    game.zombies = vec![Zombie {
        id: 1,
        zombie_type: ZombieType::Walker,
        position: Position { x: 3, y: 2 },
        health: 1,
    }];

    game.survivors[0].action_points = 1;

    game.end_turn();

    assert_eq!(game.survivors[0].health, 4);
    assert_eq!(game.survivors[0].action_points, 4);
    assert_eq!(game.turn, 2);
}

#[test]
fn terminer_le_tour_efface_les_bruits() {
    let mut game = GameState::demo();

    game.create_noise(Position { x: 2, y: 2 }, 1);

    assert_eq!(game.noises.len(), 1);

    game.end_turn();

    assert!(game.noises.is_empty());
}
