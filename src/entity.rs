// This file associates a vk_shape with other health values and
// provides the impl to update it. this should probably be replaced with
// seperate Player and Enemy files, and then an EntityManager file
// to handle the update queue.

use macroquad::prelude::*;
use crate::action;
use crate::vk_shape;

pub(crate) enum EntityClass {
    Player, Enemy
}

// Either the player or an enemy.
pub(crate) struct Entity {
    pub class: EntityClass,
    pub shape: vk_shape::Shape,
    actions: [action::Action; 5],
    pub health: u32,
    pub max_health: u32,
    pub speed: f32,
}

impl Entity {
    pub fn new(class: EntityClass, shape: vk_shape::Shape, max_health: u32, speed: f32) -> Entity {
        Entity {
            class,
            shape,
            actions: [action::create_action(); 5],
            health: max_health,
            max_health,
            speed,
        }
    }
}

pub(crate) trait Updatable {
    fn update(&mut self, delta: f32);
}

pub(crate) trait Drawable {
    fn draw(&self);
}

impl Updatable for Entity {
    fn update(&mut self, delta: f32) {
        match self.class {
            EntityClass::Player => {
                // Get kb/mouse input and update shape
                let mut player_vel = Vec2 { x: 0.0, y: 0.0 };

                if is_key_down(KeyCode::W) {
                    player_vel.y -= self.speed;
                }
                if is_key_down(KeyCode::S) {
                    player_vel.y += self.speed;
                }
                if is_key_down(KeyCode::D) {
                    player_vel.x += self.speed;
                }
                if is_key_down(KeyCode::A) {
                    player_vel.x -= self.speed;
                }
                // if this check isn't here, pos gets set to NaN, NaN
                if player_vel != (Vec2::ZERO) {
                    player_vel = player_vel.normalize();
                    player_vel *= self.speed;
                    self.shape.center += player_vel * delta;
                }

            }
            EntityClass::Enemy => {}
        }
    }
}
