use bevy::prelude::*;

use crate::utils::grid_point::GridPoint;

#[derive(Event)]
pub struct HitCellEvent {
    pub grid_point: GridPoint,
    pub damage: f32
}
