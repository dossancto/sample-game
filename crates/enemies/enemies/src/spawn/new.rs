use bevy::prelude::*;
use enemies_gateway::{
    enemy::{Enemy, EnemyPosition},
    spawn::SpawnEnemyAtGridPoint,
};

pub(super) fn plugin(app: &mut App) {
    app.add_observer(handle_spawn_enemies);
}

fn handle_spawn_enemies(on: On<SpawnEnemyAtGridPoint>, mut commands: Commands) {
    commands.spawn((
        Enemy,
        EnemyPosition {
            position: on.point.clone(),
        },

        Name::new("Enemy"),
        Text::new("O"),

        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
    ));
}
