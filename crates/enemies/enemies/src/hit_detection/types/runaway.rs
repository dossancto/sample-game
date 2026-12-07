use aim_grid_gateway::{components::configuration::GameCellGrid, utils::grid_point::GridPoint};
use bevy::prelude::*;
use enemies_gateway::enemy::{EnemyPosition, events::EnemyHit, types::runaway::EnemyRunAway};
use rand::RngExt;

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

    let new_position = enemy
        .position
        .add(&get_random_position_to_move(), &grid_config);

    enemy.position = new_position;
}

/// Get a random position to move the enemy over the grid
fn get_random_position_to_move() -> GridPoint {
    // I think this is not the best way of doing random,
    // it don't seems to random to me.
    // But that's ok for now
    let num = rand::rng().random_range(0..4);

    if num == 0 {
        return GridPoint {
            x: 1,
            ..Default::default()
        };
    }

    if num == 1 {
        return GridPoint {
            x: -1,
            ..Default::default()
        };
    }

    if num == 2 {
        return GridPoint {
            y: 1,
            ..Default::default()
        };
    }

    GridPoint {
        y: -1,
        ..Default::default()
    }
}
