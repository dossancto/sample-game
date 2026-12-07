use bevy::prelude::*;

mod debug;
mod new;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((debug::plugin, new::plugin));
}
