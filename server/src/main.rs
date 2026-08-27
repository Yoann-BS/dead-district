mod game;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::{net::TcpListener, sync::Mutex};
use tower_http::services::ServeDir;
use tracing::info;

type SharedGame = Arc<Mutex<game::GameState>>;

#[derive(Debug, Deserialize)]
struct MoveRequest {
    survivor_id: u32,
    destination: game::Position,
}

#[derive(Debug, Deserialize)]
struct OpenDoorRequest {
    survivor_id: u32,
    door_position: game::Position,
}

#[derive(Debug, Deserialize)]
struct BarricadeDoorRequest {
    survivor_id: u32,
    door_position: game::Position,
}

#[derive(Debug, Deserialize)]
struct EquipRequest {
    survivor_id: u32,
    weapon: game::Weapon,
}

#[derive(Debug, Deserialize)]
struct AttackRequest {
    survivor_id: u32,
    zombie_id: u32,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let game = Arc::new(Mutex::new(game::GameState::demo()));

    let app = Router::new()
        .route("/health", get(health))
        .route("/game", get(get_game))
        .route("/game/actions/move", post(move_survivor))
        .route("/game/actions/open-door", post(open_door))
        .route("/game/actions/barricade-door", post(barricade_door))
        .route("/game/actions/close-door", post(close_door))
        .route("/game/actions/end-turn", post(end_turn))
        .route("/game/actions/attack", post(attack_zombie))
        .route("/game/actions/shoot", post(shoot_zombie))
        .route("/game/actions/equip", post(equip_weapon))
        .with_state(game)
        .fallback_service(ServeDir::new("../web"));

    let address = "127.0.0.1:3000";
    let listener = TcpListener::bind(address)
        .await
        .expect("Impossible de démarrer le serveur");

    info!("Serveur démarré sur http://{address}");

    axum::serve(listener, app)
        .await
        .expect("Erreur pendant l'exécution du serveur");
}

async fn health() -> &'static str {
    "ok"
}

async fn get_game(State(game): State<SharedGame>) -> Json<game::GameState> {
    let game = game.lock().await;
    Json(game.clone())
}

async fn move_survivor(
    State(game): State<SharedGame>,
    Json(request): Json<MoveRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::MoveError>)> {
    let mut game = game.lock().await;

    game.move_survivor(request.survivor_id, request.destination)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}

async fn open_door(
    State(game): State<SharedGame>,
    Json(request): Json<OpenDoorRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::DoorError>)> {
    let mut game = game.lock().await;

    game.open_door(request.survivor_id, request.door_position)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}

async fn barricade_door(
    State(game): State<SharedGame>,
    Json(request): Json<BarricadeDoorRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::BarricadeError>)> {
    let mut game = game.lock().await;

    game.barricade_door(request.survivor_id, request.door_position)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}

async fn close_door(
    State(game): State<SharedGame>,
    Json(request): Json<OpenDoorRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::DoorError>)> {
    let mut game = game.lock().await;

    game.close_door(request.survivor_id, request.door_position)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}

async fn end_turn(State(game): State<SharedGame>) -> Json<game::GameState> {
    let mut game = game.lock().await;

    game.end_turn();

    Json(game.clone())
}

async fn attack_zombie(
    State(game): State<SharedGame>,
    Json(request): Json<AttackRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::AttackError>)> {
    let mut game = game.lock().await;

    game.attack_zombie(request.survivor_id, request.zombie_id)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}

async fn shoot_zombie(
    State(game): State<SharedGame>,
    Json(request): Json<AttackRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::ShootError>)> {
    let mut game = game.lock().await;

    game.shoot_zombie(request.survivor_id, request.zombie_id)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}

async fn equip_weapon(
    State(game): State<SharedGame>,
    Json(request): Json<EquipRequest>,
) -> Result<Json<game::GameState>, (StatusCode, Json<game::EquipError>)> {
    let mut game = game.lock().await;

    game.equip_weapon(request.survivor_id, request.weapon)
        .map_err(|error| (StatusCode::BAD_REQUEST, Json(error)))?;

    Ok(Json(game.clone()))
}
