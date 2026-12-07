use aim_grid_gateway::trigger::hit::HitCellEvent;
use bevy::prelude::*;
use enemies_gateway::enemy::{Enemy, EnemyPosition, events::EnemyHit};
use general::components::health::Health;

pub mod types;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((types::plugin,));
    app.add_observer(detect_hit);
}

fn detect_hit(
    on: On<HitCellEvent>,
    mut enemies_q: Query<(Entity, &mut Health, &EnemyPosition), With<Enemy>>,
    mut commands: Commands,
) {
    for (hitted_entity, mut health, _) in enemies_q
        .iter_mut()
        .filter(|(_, _, en)| en.position.equal(&on.grid_point))
    {
        health.decrease(on.damage);

        info!("Deal {} damage, new life: {}", on.damage, health.value);

        if health.is_alive() == false {
            commands.entity(hitted_entity).despawn();
        }

        let event = EnemyHit {
            entity: hitted_entity,
            grid_point: on.grid_point.clone(),
            damage: on.damage,
        };

        commands.trigger(event);
    }
}
