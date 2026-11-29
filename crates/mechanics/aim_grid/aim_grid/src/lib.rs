use aim_grid_gateway::components::configuration::GameCellGrid;
use bevy::prelude::*;

pub mod moviment;
pub mod ui;
pub mod hit;

pub fn plugin(app: &mut App) {
    app.init_resource::<GameCellGrid>();
    app.add_plugins((moviment::plugin, ui::plugin, hit::plugin));
}
