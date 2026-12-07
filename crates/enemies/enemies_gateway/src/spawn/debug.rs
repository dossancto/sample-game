use aim_grid_gateway::utils::grid_point::GridPoint;
use bevy::prelude::*;

#[derive(Event)]
pub struct DebugSpawnEnemy {
    pub point: GridPoint,
}

