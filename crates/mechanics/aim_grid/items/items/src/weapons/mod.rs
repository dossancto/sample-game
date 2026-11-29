use bevy::prelude::*;

mod pistol;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((pistol::plugin,));
}
