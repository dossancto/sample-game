use bevy::prelude::*;

pub mod inventory;
pub mod weapons;

pub fn plugin(app: &mut App) {
    app.add_plugins((weapons::plugin,));
}
