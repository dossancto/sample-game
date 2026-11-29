use aim_grid_gateway::trigger::hit::HitCellEvent;
use bevy::prelude::*;

pub mod grid;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((grid::plugin,));
    app.add_observer(debug_print_hit);
}

fn debug_print_hit(on: On<HitCellEvent>) {
    info!("Hit the cell: {}x{}", on.grid_point.x, on.grid_point.y);
}
