use bevy::prelude::*;

#[derive(Resource)]
pub struct GameCellGrid {
    pub width: u8,
    pub height: u8,
}

impl Default for GameCellGrid {
    fn default() -> Self {
        Self {
            width: 5,
            height: 4,
        }
    }
}

#[derive(Component)]
pub struct GridCell {
    pub row: usize,
    pub col: usize,
}
