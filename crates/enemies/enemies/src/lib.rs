use bevy::prelude::*;

pub mod spawn;

pub fn plugin(app: &mut App) {
    app.add_plugins((spawn::plugin,));
}
