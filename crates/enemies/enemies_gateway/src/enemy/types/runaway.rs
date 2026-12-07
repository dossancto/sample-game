use bevy::prelude::*;

#[derive(Component)]
pub struct EnemyRunAway;

impl Default for EnemyRunAway {
    fn default() -> Self {
        Self {}
    }
}
