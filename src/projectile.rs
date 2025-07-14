// Lightweight projectile class for player and enemies

use macroquad::prelude::*;
use crate::{entity_manager::Updatable, entity_manager::Drawable, vk_shape::Shape};

#[derive(Debug, Clone, PartialEq, Copy)]
pub(crate) enum ProjectileType {
    Player
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Projectile {
    projectile_type: ProjectileType,
    pub shape: Shape,
    pub damage: u32,
    pub speed: f32,
    pub direction: Vec2,
}

impl Projectile {
    pub(crate) fn new(proj_type: ProjectileType, position: Vec2, direction: Vec2) -> Projectile {
        Projectile {
            projectile_type: proj_type,
            shape: Shape::new(position, 0, 3., 0.),
            damage: 10,
            speed: 700.0,
            direction,
        }
    }

    pub(crate) fn new_custom(proj_type: ProjectileType, position: Vec2, direction: Vec2, damage: u32, speed: f32) -> Projectile {
        Projectile {
            projectile_type: proj_type,
            shape: Shape::new(position, 0, 3., 0.),
            damage: 10,
            speed: 700.0,
            direction,
        }
    }
}

impl Updatable for Projectile {
    fn update(&mut self, delta: f32) {
        self.shape.center += self.direction * self.speed * delta;
    }
}

impl Drawable for Projectile {
    fn draw(&self) {
        self.shape.draw(PURPLE);
        // draw_line(self.shape.center.x, self.shape.center.y, self.shape.center.x + self.direction.x * 10., self.shape.center.y + self.direction.y * 10., 2., RED);
    }
}
