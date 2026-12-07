use bevy::prelude::*;

pub mod hit_detection;
pub mod render;
pub mod spawn;

pub fn plugin(app: &mut App) {
    app.add_plugins((spawn::plugin, render::plugin, hit_detection::plugin));
}
