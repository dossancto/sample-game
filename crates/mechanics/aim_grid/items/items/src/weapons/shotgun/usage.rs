use aim_grid_gateway::{
    components::{configuration::GameCellGrid, hand_status::{LeftHandCurrentCell, RightHandCurrentCell}}, trigger::hit::HitCellEvent, utils::grid_point::GridPoint,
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
    grid_config: Res<GameCellGrid>
) {
    let (shotgun, damage) = shotgun.into_inner();

    active_gun(
        shotgun,
        damage,
        &left_hand_current_cell.current_cell,
        commands,
        grid_config
    );
}

fn activate_right_arm(
    _on: On<Start<RightItemActivation>>,
    shotgun: Single<(&ShotgunItem, &GunItemDamage), With<RightArmActiveItem>>,
    right_hand_current_cell: Single<&RightHandCurrentCell>,
    commands: Commands,
    grid_config: Res<GameCellGrid>
) {
    let (shotgun, damage) = shotgun.into_inner();

    active_gun(
        shotgun,
        damage,
        &right_hand_current_cell.current_cell,
        commands,
        grid_config
    );
}

fn active_gun(
    shotgun: &ShotgunItem,
    gun_damage: &GunItemDamage,
    current_cell: &GridPoint,
    mut commands: Commands,
    grid_config: Res<GameCellGrid>
) {
    let mut nearby_points = current_cell.nearby_points(&grid_config);

    let mut rnd = rand::rng();

    nearby_points.shuffle(&mut rnd);

    for point in nearby_points.iter().take(shotgun.slugs as usize) {
        let dmg = gun_damage.damage * shotgun.slug_damage_reduction;

        commands.trigger(HitCellEvent {
            grid_point: point.clone(),
            damage: dmg
        });
    }

    commands.trigger(HitCellEvent {
        grid_point: current_cell.clone(),
        damage: gun_damage.damage
    });
}
