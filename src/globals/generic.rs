use crate::cards::Card;
use bevy::{ecs::entity::Entity, prelude::Component};
use rand::prelude::*;
use std::collections::VecDeque;

// Things have names
#[derive(Component, Clone)]
pub struct Name(String);

/// Every action has a cost associated to it
#[derive(Component, Clone)]
pub struct Cost(u64);

/// Rarity describes how rare the given entity is
#[derive(Component, Clone)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    VeryRare,
    Mythical,
}

/// Card color defines the "class" of an object
#[derive(Component, Clone)]
pub enum Color {
    Red,
    Green,
    Blue,
    Purple,
    White,
}

/// A deck, which contains a number of cards
#[derive(Component, Clone)]
pub struct Deck {
    deck: VecDeque<Card>,
}

impl Deck {
    pub fn draw(&mut self) -> Option<Card> {
        self.deck.pop_front()
    }

    pub fn shuffle(&mut self, rng: &mut impl Rng) {
        self.deck.make_contiguous().shuffle(rng);
    }

    pub fn insert_card(&mut self, pos: usize, card: Card) {
        let x = if pos > self.deck.len() {
            self.deck.len()
        } else {
            pos
        };
        self.deck.insert(x, card);
    }

    pub fn insert_card_at_bottom(&mut self, card: Card) {
        self.deck.push_back(card);
    }

    pub fn is_empty(&self) -> bool {
        self.deck.is_empty()
    }

    pub fn take_n(&mut self, n: usize) -> Vec<Card> {
        let cards: Vec<Card> = self.deck.iter().take(n).cloned().collect();
        for _ in 0..cards.len() {
            self.deck.pop_front();
        }
        cards
    }
}

/// A players current hand
#[derive(Component)]
pub struct Hand;

/// A player, which has a set of items, a health pool, an energy pool, a hand, and a deck of cards
#[derive(Component)]
pub struct Player {
    pub name: Name,
    pub health: usize,
    pub energy: usize,
    pub hand: Hand,
    pub deck: Deck,
}
