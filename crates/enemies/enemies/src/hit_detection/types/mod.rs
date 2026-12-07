use bevy::prelude::*;

pub mod runaway;
pub mod utils;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((runaway::plugin,));
}
