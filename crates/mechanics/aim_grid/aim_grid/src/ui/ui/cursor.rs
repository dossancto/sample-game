use aim_grid_gateway::{
    components::{
        configuration::GameCellGrid,
        hand_status::{LeftHandCurrentCell, RightHandCurrentCell},
    },
    utils::screen_space::ScreenCalc,
};
use bevy::{prelude::*, window::PrimaryWindow};
use level_gateway::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Gameplay), setup_aim_point);
    app.add_systems(Update, update_point_place);
}

#[derive(Component)]
struct SelectedLeftHandGridIndicatorText;

#[derive(Component)]
struct SelectedRightHandGridIndicatorText;

fn setup_aim_point(mut commands: Commands) {
    commands.spawn((
        Name::new("Selected Left hand grid point"),
        Text::new("|"),
        SelectedLeftHandGridIndicatorText,
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
    ));

    commands.spawn((
        Name::new("Selected Right hand grid point"),
        Text::new("-"),
        SelectedRightHandGridIndicatorText,
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
    ));
}

fn update_point_place(
    left_hand_current_cell: Single<&LeftHandCurrentCell>,
    right_hand_current_cell: Single<&RightHandCurrentCell>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut left_hand_node: Single<
        &mut Node,
        (
            With<SelectedLeftHandGridIndicatorText>,
            Without<SelectedRightHandGridIndicatorText>,
        ),
    >,
    mut right_hand_node: Single<
        &mut Node,
        (
            With<SelectedRightHandGridIndicatorText>,
            Without<SelectedLeftHandGridIndicatorText>,
        ),
    >,
    grid_config: Res<GameCellGrid>,
) {
    let screen = ScreenCalc::new(
        window.into_inner(),
        grid_config.into_inner()
    );

    let left_hand = screen.calc_position_on_screen(&left_hand_current_cell.current_cell);
    let right_hand = screen.calc_position_on_screen(&right_hand_current_cell.current_cell);

    left_hand_node.top = px(left_hand.y);
    left_hand_node.left = px(left_hand.x);

    right_hand_node.top = px(right_hand.y);
    right_hand_node.left = px(right_hand.x);
}
