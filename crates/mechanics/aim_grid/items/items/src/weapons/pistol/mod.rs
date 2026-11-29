use bevy::prelude::*;

mod usage;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((usage::plugin,));
}
