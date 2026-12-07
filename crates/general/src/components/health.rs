use bevy::prelude::*;

#[derive(Component)]
pub struct Health {
    pub value: f32,
    pub max_life: f32,
}

impl Health {
    pub fn new(life: f32) -> Self {
        Self {
            value: life,
            max_life: life,
        }
    }

    pub fn decrease(&mut self, value: f32) {
        self.value -= value;
        self.value = self.value.clamp(0., f32::MAX);
    }

    pub fn is_alive(&self) -> bool {
        self.value > 0.
    }
}
