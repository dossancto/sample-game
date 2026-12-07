use aim_grid_gateway::utils::grid_point::GridPoint;
use bevy::prelude::*;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct EnemyPosition {
    pub position: GridPoint,
}
