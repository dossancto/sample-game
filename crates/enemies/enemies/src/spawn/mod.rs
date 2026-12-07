use bevy::prelude::*;

mod debug;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((debug::plugin,));
}
