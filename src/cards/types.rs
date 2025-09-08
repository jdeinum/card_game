use crate::globals;
use bevy::prelude::Component;

/// The current selection that cards may have
#[derive(Component, Clone)]
pub enum CardType {
    Attack,
    Defend,
    Spell,
    World,
}

/// A card, which always has a color, rarity, and type
#[derive(Component, Clone)]
pub struct Card {
    pub color: globals::Color,
    pub rarity: globals::Rarity,
    pub cost: globals::Cost,
    pub ctype: CardType,
}
