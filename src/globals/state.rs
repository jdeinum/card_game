use bevy::ecs::{entity::Entity, resource::Resource, system::ResMut};

#[derive(Resource)]
pub struct TurnState {
    pub current_player: Entity,
    pub turn_number: u32,
}

fn next_turn_system(mut turn_state: ResMut<TurnState>) {
    turn_state.turn_number += 1;
}

#[derive(Resource, Debug, PartialEq, Eq)]
pub struct GamePhase {
    pub current: Phase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Start,
    Draw,
    Main,
    End,
}

#[derive(Resource)]
pub struct CardDatabase {
    pub cards: Entity,
}
