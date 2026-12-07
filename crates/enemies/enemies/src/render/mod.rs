// This file renders the enemy on page

use aim_grid_gateway::{components::configuration::GameCellGrid, utils::screen_space::ScreenCalc};
use bevy::{prelude::*, window::PrimaryWindow};
use enemies_gateway::enemy::{Enemy, EnemyPosition};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, render_enemies_on_grid);
}

fn render_enemies_on_grid(
    mut enemies_q: Query<(&EnemyPosition, &mut Node), With<Enemy>>,
    window: Single<&Window, With<PrimaryWindow>>,
    grid_config: Res<GameCellGrid>,
) {
    let screen = ScreenCalc::new(window.into_inner(), grid_config.into_inner());

    for (enemy, mut node) in enemies_q.iter_mut() {
        let position = screen.calc_position_on_screen(&enemy.position);

        node.top = px(position.y);
        node.left = px(position.x);
    }
}
