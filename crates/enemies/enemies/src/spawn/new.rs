use bevy::prelude::*;
use enemies_gateway::{
    enemy::{Enemy, EnemyPosition, types::runaway::EnemyRunAway},
    spawn::SpawnEnemyAtGridPoint,
};
use general::components::health::Health;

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
        Health::new(50.),
        EnemyRunAway::default(),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
    ));
}
