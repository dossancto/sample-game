use bevy::prelude::*;

#[derive(Component)]
pub struct InventoryControll {}

pub struct Inventory {}

pub struct InventoryItem {
    pub required_slots: SlotGrid,

    pub max_stack: u8,
}

pub struct SlotGrid {
    pub width: u8,
    pub height: u8,
}
