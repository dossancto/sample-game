use bevy::prelude::*;

#[derive(Component)]
pub struct ShotgunItem {
    pub slugs: u32,
    pub slug_damage_reduction: f32,
}
