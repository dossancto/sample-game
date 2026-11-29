use aim_grid_gateway::components::hand_status::{LeftHandCurrentCell, RightHandCurrentCell};
use bevy::prelude::*;
use bevy_enhanced_input::action::events::Start;
use items_gateway::{
    actions::{LeftItemActivation, RightItemActivation},
    components::{LeftArmActiveItem, RightArmActiveItem},
    items::weapons::{guns_stats::GunItemDamage, pistol::PistolItem},
};
use level_gateway::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(activate_left_arm);
    app.add_observer(activate_right_arm);

    app.add_systems(OnEnter(Screen::Gameplay), debug_spawn_pistol);
}

fn debug_spawn_pistol(mut commands: Commands) {
    commands.spawn((
        PistolItem,
        RightArmActiveItem,
        GunItemDamage { damage: 10f32 },
    ));

    info!("Gun spawned");
}

fn activate_left_arm(
    _on: On<Start<LeftItemActivation>>,
    pistol: Single<(&PistolItem, &GunItemDamage), With<LeftArmActiveItem>>,
    left_hand_current_cell: Single<&LeftHandCurrentCell>,
) {
    let (_pistol, damage) = pistol.into_inner();

    info!(
        "Damage: {} at {}x{}",
        damage.damage, left_hand_current_cell.current_cell.x, left_hand_current_cell.current_cell.y
    );
}

fn activate_right_arm(
    _on: On<Start<RightItemActivation>>,
    pistol: Single<(&PistolItem, &GunItemDamage), With<RightArmActiveItem>>,
    right_hand_current_cell: Single<&RightHandCurrentCell>,
) {
    let (_pistol, damage) = pistol.into_inner();

    info!(
        "Damage: {} at {}x{}",
        damage.damage,
        right_hand_current_cell.current_cell.x,
        right_hand_current_cell.current_cell.y
    );
}
