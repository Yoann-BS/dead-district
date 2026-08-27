use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum MoveError {
    SurvivorNotFound,
    DestinationTooFar,
    NoActionPoints,
    OutsideMap,
    BlockedCell,
    DoorClosed,
    Barricaded,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum DoorError {
    SurvivorNotFound,
    DoorNotFound,
    TooFar,
    NoActionPoints,
    AlreadyOpen,
    AlreadyClosed,
    Barricaded,
    Broken,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum BarricadeError {
    SurvivorNotFound,
    DoorNotFound,
    TooFar,
    NoActionPoints,
    DoorOpen,
    AlreadyBarricaded,
    Broken,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum AttackError {
    SurvivorNotFound,
    ZombieNotFound,
    TargetTooFar,
    NoActionPoints,
    NoMeleeWeapon,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum ShootError {
    SurvivorNotFound,
    ZombieNotFound,
    TargetOutOfRange,
    NoLineOfSight,
    NoActionPoints,
    NoRangedWeapon,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum EquipError {
    SurvivorNotFound,
    WeaponNotOwned,
}
