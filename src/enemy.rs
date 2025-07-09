// File to handle different enemy types. Eventually I would prefer this be generated somewhat
// dynamically, pulling in enemy configs from a yaml file, but they will just be hardcoded for now.

use macroquad::prelude::*;
use crate::{entity_manager::Updatable, entity_manager::Drawable, vk_shape::Shape};

pub(crate) enum EnemyType {
    Basic,
    Spawner,
    TestTarget,
}

pub(crate) struct Enemy {
    enemy_type: EnemyType,
    pub shape: Shape,
    pub health: u32,
    max_health: u32,
    speed: f32,
    target: Option<Vec2>,
}

impl Enemy {
    pub fn new(enemy_type: EnemyType, position: Vec2) -> Self {
        match enemy_type {
            EnemyType::Basic => {
                Enemy {
                    enemy_type,
                    shape: Shape::new(position, 4, 37., 0.),
                    health: 50,
                    max_health: 50,
                    speed: 100.,
                    target: None,
                }
            }
            EnemyType::Spawner => { //temporary
                Enemy {
                    enemy_type,
                    shape: Shape::new(position, 5, 100., 0.),
                    health: 50,
                    max_health: 50,
                    speed: 100.,
                    target: None,
                }
            },
            EnemyType::TestTarget => { //temporary
                Enemy {
                    enemy_type,
                    shape: Shape::new(position, 4, 100., 0.),
                    health: 500,
                    max_health: 500,
                    speed: 0.,
                    target: None,
                }
            }
        }
    }

    pub fn update_target(&mut self, target: Option<Vec2>) {
        self.target = target;
    }

    pub fn take_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }
}

impl Updatable for Enemy {
    fn update(&mut self, delta: f32) {
        //TODO: add color and size scaling
        match self.enemy_type {
            EnemyType::Basic => {
                if let Some(target) = self.target {
                    let direction = (target - self.shape.center).normalize();
                    self.shape.center += direction * self.speed * delta;
                    self.shape.rotation = direction.y.atan2(direction.x).to_degrees() + 45.;
                }
            }
            EnemyType::Spawner => {
                if let Some(target) = self.target {
                    let direction = (target - self.shape.center).normalize();
                    self.shape.center += direction * self.speed * delta;
                    self.shape.rotation = direction.y.atan2(direction.x).to_degrees() + 45.;
                }
            }
            EnemyType::TestTarget => {
                // Do nothing
            }
        }
    }
}

impl Drawable for Enemy {
    fn draw(&self) {
        self.shape.draw_lines(RED);
        draw_text(&format!("{}", self.health), self.shape.center.x - 7., self.shape.center.y + 10., 20., RED);
    }
}
