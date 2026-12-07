use aim_grid_gateway::utils::grid_point::GridPoint;
use bevy::prelude::*;

pub mod events;
pub mod types;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct EnemyPosition {
    pub position: GridPoint,
}
