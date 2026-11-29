use bevy::prelude::*;

#[derive(Component)]
pub struct GunItemDamage {
    pub damage: f32,
}

#[derive(Component)]
pub struct GunItemDistance {
    pub distance: f32,
}
