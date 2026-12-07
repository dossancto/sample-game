// This file contains debug Behaviors to test enemies
// Should not be included on the final build

use aim_grid_gateway::utils::grid_point::GridPoint;
use bevy::prelude::*;
use enemies_gateway::spawn::SpawnEnemyAtGridPoint;
use level_gateway::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Gameplay), spawn_test_enemy);
}

fn spawn_test_enemy(mut commands: Commands) {
    let info = SpawnEnemyAtGridPoint {
        point: GridPoint::new(2, 1),
    };

    commands.trigger(info);
}
