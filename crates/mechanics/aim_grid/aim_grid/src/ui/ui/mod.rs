use bevy::prelude::*;

pub mod cursor;
pub mod grid;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((cursor::plugin, grid::plugin));
}
