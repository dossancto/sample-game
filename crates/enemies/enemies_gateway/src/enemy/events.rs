use aim_grid_gateway::utils::grid_point::GridPoint;
use bevy::prelude::*;

#[derive(Event)]
pub struct EnemyHit {
    pub entity: Entity,
    pub grid_point: GridPoint,
    pub damage: f32
}
