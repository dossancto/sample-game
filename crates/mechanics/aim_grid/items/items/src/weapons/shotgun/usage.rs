use aim_grid_gateway::{
    components::hand_status::{LeftHandCurrentCell, RightHandCurrentCell},
    trigger::hit::HitCellEvent,
    utils::grid_point::GridPoint,
};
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
    commands: Commands,
) {
    let (shotgun, damage) = shotgun.into_inner();

    active_gun(
        shotgun,
        damage,
        &left_hand_current_cell.current_cell,
        commands,
    );
}

fn activate_right_arm(
    _on: On<Start<RightItemActivation>>,
    shotgun: Single<(&ShotgunItem, &GunItemDamage), With<RightArmActiveItem>>,
    right_hand_current_cell: Single<&RightHandCurrentCell>,
    commands: Commands,
) {
    let (shotgun, damage) = shotgun.into_inner();

    active_gun(
        shotgun,
        damage,
        &right_hand_current_cell.current_cell,
        commands,
    );
}

fn active_gun(
    shotgun: &ShotgunItem,
    _damage: &GunItemDamage,
    current_cell: &GridPoint,
    mut commands: Commands,
) {
    let mut nearby_points = current_cell.nearby_points();

    let mut rnd = rand::rng();

    nearby_points.shuffle(&mut rnd);

    for point in nearby_points.iter().take(shotgun.slugs as usize) {
        // let dmg = damage.damage * shotgun.slug_damage_reduction;

        commands.trigger(HitCellEvent {
            grid_point: point.clone(),
        });
    }

    commands.trigger(HitCellEvent {
        grid_point: current_cell.clone(),
    });
}
