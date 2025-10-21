// File to handle different enemy types. Eventually I would prefer this be generated somewhat
// dynamically, pulling in enemy configs from a yaml file, but they will just be hardcoded for now.

use macroquad::prelude::*;
use crate::{entity_manager::{Drawable, Updatable}, vk_shape::Shape};

#[derive(Debug, PartialEq)]
pub(crate) enum EnemyType {
    Basic,
    Spawner {
        spawn_cd: f32,
        spawn_cd_max: f32,
    },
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
            EnemyType::Spawner { spawn_cd: _, spawn_cd_max: _ } => { // this is weird syntax. idk if i like this.
                // Don't use this!
                Enemy {
                    enemy_type: EnemyType::Spawner { spawn_cd: 5., spawn_cd_max: 5. },
                    shape: Shape::new(position, 4, 50., 0.),
                    health: 150,
                    max_health: 150,
                    speed: 100.,
                    target: None,
                }
            },
            EnemyType::TestTarget => { //"temporary"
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

    pub fn new_spawner(position: Vec2) -> Self {
        Enemy {
            enemy_type: EnemyType::Spawner { spawn_cd: 5., spawn_cd_max: 5. },
            shape: Shape::new(position, 4, 50., 0.),
            health: 150,
            max_health: 50,
            speed: 0.,
            target: None,
        }
    }

    pub fn update_target(&mut self, target: Option<Vec2>) {
        self.target = target;
    }

    pub fn take_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
        if self.enemy_type == EnemyType::Basic {
            self.shape.size = clamp((self.health as f32 / self.max_health as f32) * 37., 17., 37.);
            self.speed = clamp(100. + (self.max_health as f32 - self.health as f32) * 2., 100., 400.);
        }
    }

    pub fn check_spawn(&mut self) -> Option<Enemy> {
        if let EnemyType::Spawner { ref mut spawn_cd, spawn_cd_max } = self.enemy_type {
            if *spawn_cd <= 0. {
                let new_enemy = Enemy::new(EnemyType::Basic, self.shape.center);
                *spawn_cd = spawn_cd_max;
                return Some(new_enemy);
            }
        }
        None
    }
}

impl Updatable for Enemy {
    fn update(&mut self, delta: f32) {
        match self.enemy_type {
            EnemyType::Basic => {
                //TODO: This will need to become A* at some point to navigate around obstacles
                if let Some(target) = self.target {
                    if (target - self.shape.center).length() < 700. {
                        let direction = (target - self.shape.center).normalize();
                        self.shape.center += direction * self.speed * delta;
                        self.shape.rotation = direction.y.atan2(direction.x).to_degrees() + 45.;
                    }
                }
            }
            EnemyType::Spawner { ref mut spawn_cd, ref spawn_cd_max } => {
                *spawn_cd -= delta;
                // slightly inefficient, but not enough to matter
                // TODO: make this an animation (will potentially require making the whole draw call an animation)
                if *spawn_cd < spawn_cd_max/2. {
                    self.shape.rotation = 0.
                } else {
                    self.shape.rotation = 45.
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
