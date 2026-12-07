use bevy::prelude::*;

use crate::{components::configuration::GameCellGrid, utils::grid_point::GridPoint};

/// Use this class to calculate the position in pixels of Screen elements
/// It takes Screen and the GameCellGrid config as context.
///
/// Then have a method to calculate the pixel position
pub struct ScreenCalc {
    window_width: f32,
    window_height: f32,

    max_x_grid: f32,
    max_y_grid: f32,
}

pub struct PixelCoordinate {
    pub x: f32,
    pub y: f32,
}

impl ScreenCalc {
    pub fn new(window: &Window, grid_config: &GameCellGrid) -> Self {
        Self {
            window_width: window.width(),
            window_height: window.height(),

            max_x_grid: grid_config.width as f32,
            max_y_grid: grid_config.height as f32,
        }
    }

    pub fn calc_position_on_screen(self: &Self, current_cell: &GridPoint) -> PixelCoordinate {
        let cell_width = self.window_width / self.max_x_grid;
        let cell_height = self.window_height / self.max_y_grid;

        let x_offset = cell_width * current_cell.x as f32;
        let y_offset = cell_height * current_cell.y as f32;

        let x_pixels = x_offset + (cell_width / 2.);
        let y_pixels = y_offset + (cell_height / 2.);

        PixelCoordinate {
            x: x_pixels,
            y: y_pixels,
        }
    }
}
