use aim_grid_gateway::components::configuration::GameCellGrid;
use bevy::prelude::*;
use enemies_gateway::enemy::{EnemyPosition, events::EnemyHit, types::runaway::EnemyRunAway};

use crate::hit_detection::types::utils::get_random_position_to_move;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(move_when_hit);
}

fn move_when_hit(
    on: On<EnemyHit>,
    mut enemy_details_q: Query<&mut EnemyPosition, With<EnemyRunAway>>,
    grid_config: Res<GameCellGrid>,
) {
    let Ok(mut enemy) = enemy_details_q.get_mut(on.entity) else {
        return;
    };

    enemy
        .position
        .add_mut(&get_random_position_to_move(), &grid_config);
}
