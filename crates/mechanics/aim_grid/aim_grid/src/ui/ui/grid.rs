use aim_grid_gateway::components::configuration::GameCellGrid;
use bevy::prelude::*;
use level_gateway::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Gameplay), spawn_4x3_overlay);
}

#[derive(Component)]
pub struct GridCell {
    pub row: usize,
    pub col: usize,
}

fn spawn_4x3_overlay(mut commands: Commands, grid_config: Res<GameCellGrid>) {
    let width_percent = 100.0 / grid_config.width as f32;
    let height_percent = 100.0 / grid_config.height as f32;

    let grid_columns = vec![
        GridTrack::fr(1.0),
        GridTrack::fr(1.0),
        GridTrack::fr(1.0),
        GridTrack::fr(1.0),
    ];

    let grid_rows = vec![
        GridTrack::fr(1.0),
        GridTrack::fr(1.0),
        GridTrack::fr(1.0),
    ];

    commands
        .spawn(Node {
            display: Display::Grid,
            width: percent(width_percent),
            height: percent(height_percent),
            grid_template_columns: grid_columns,
            grid_template_rows: grid_rows,
            ..default()
        })
        .with_children(|parent| {
            for row in 0..grid_config.height as usize {
                for col in 0..grid_config.width as usize {
                    parent.spawn((
                        Node {
                            width: percent(100.0),
                            height: percent(100.0),
                            border: UiRect::all(px(0.6)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.25)),
                        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.05)),
                        GridCell { row, col },
                    ));
                }
            }
        });
}
