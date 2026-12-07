use aim_grid_gateway::utils::grid_point::GridPoint;
use bevy::prelude::*;

pub mod debug;

#[derive(Event)]
pub struct SpawnEnemyAtGridPoint {
    pub point: GridPoint,
}

impl SpawnEnemyAtGridPoint {
    pub fn new(point: GridPoint) -> Self {
        Self { point: point }
    }

    // TODO: Impl the random one
    // pub fn random() -> Self {
    //     let rnd
    //     Self::new()
    // }
}
