use aim_grid_gateway::components::hand_status::{LeftHandCurrentCell, RightHandCurrentCell};
use bevy::prelude::*;
use bevy_enhanced_input::action::events::Start;
use items_gateway::{
    actions::{LeftItemActivation, RightItemActivation},
    components::{LeftArmActiveItem, RightArmActiveItem},
    items::weapons::{guns_stats::GunItemDamage, shotgun::ShotgunItem},
};
use level_gateway::Screen;
use rand::seq::SliceRandom;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(activate_left_arm);
    app.add_observer(activate_right_arm);

    app.add_systems(OnEnter(Screen::Gameplay), debug_spawn);
}

fn debug_spawn(mut commands: Commands) {
    commands.spawn((
        ShotgunItem {
            slugs: 2,
            slug_damage_reduction: 0.3,
        },
        LeftArmActiveItem,
        GunItemDamage { damage: 10f32 },
    ));

    info!("Gun spawned");
}

fn activate_left_arm(
    _on: On<Start<LeftItemActivation>>,
    shotgun: Single<(&ShotgunItem, &GunItemDamage), With<LeftArmActiveItem>>,
    left_hand_current_cell: Single<&LeftHandCurrentCell>,
) {
    let (shotgun, damage) = shotgun.into_inner();

    let mut nearby_points = left_hand_current_cell.current_cell.nearby_points();

    let mut rnd = rand::rng();

    nearby_points.shuffle(&mut rnd);

    for point in nearby_points.iter().take(shotgun.slugs as usize) {
        let dmg = damage.damage * shotgun.slug_damage_reduction;

        info!("With dmg: {} Nearby point: {}x{}", dmg, point.x, point.y);
    }

    info!(
        "Shotgun Damage: {} at {}x{}",
        damage.damage, left_hand_current_cell.current_cell.x, left_hand_current_cell.current_cell.y
    );
}

fn activate_right_arm(
    _on: On<Start<RightItemActivation>>,
    shotgun: Single<(&ShotgunItem, &GunItemDamage), With<RightArmActiveItem>>,
    right_hand_current_cell: Single<&RightHandCurrentCell>,
) {
    let (shotgun, damage) = shotgun.into_inner();

    let mut nearby_points = right_hand_current_cell.current_cell.nearby_points();

    let mut rnd = rand::rng();

    nearby_points.shuffle(&mut rnd);

    for point in nearby_points.iter().take(shotgun.slugs as usize) {
        let dmg = damage.damage * shotgun.slug_damage_reduction;

        info!("With dmg: {} Nearby point: {}x{}", dmg, point.x, point.y);
    }

    info!(
        "Shotgun Damage: {} at {}x{}",
        damage.damage,
        right_hand_current_cell.current_cell.x,
        right_hand_current_cell.current_cell.y
    );
}
