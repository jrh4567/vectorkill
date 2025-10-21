// This file will mostly handle map generation. Could probably be in entity_manager,
// but I want to keep it seperate because the complexity will probably be pretty high.
use macroquad::prelude::*;
use crate::enemy::Enemy;
use crate::entity_manager::{EntityManager};
use crate::Wall;

pub struct Level {
    walls: Vec<Wall>,
    enemies: Vec<Enemy>,
    player_spawn: Vec2,
    title: String,
}

impl Level {
    pub fn new(title: String) -> Self {
        Level { walls: vec![], enemies: vec![], player_spawn: Vec2::ZERO, title: title }
    }
}
