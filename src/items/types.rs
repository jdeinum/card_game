use crate::globals;
use bevy::prelude::Component;

/// A slot that can optionally have an item equipped within it
#[derive(Component)]
pub enum Slot {
    MainHand,
    OffHand,
    Helmet,
    Chest,
    Cape,
    Legs,
    Boots,
    Ring1,
    Ring2,
    Amulet,
}

/// An item that can be equipped in a slot, and has an associated rarity
#[derive(Component)]
pub struct Item {
    pub color: globals::Color,
    pub rarity: globals::Rarity,
}
