use bevy::prelude::*;

mod pistol;
mod shotgun;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((pistol::plugin, shotgun::plugin));
}
