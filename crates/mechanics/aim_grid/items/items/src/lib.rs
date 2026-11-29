use bevy::prelude::*;

pub mod weapons;
pub mod inventory;

pub fn plugin(app: &mut App) {
    app.add_plugins((weapons::plugin,));
}
