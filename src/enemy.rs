use macroquad::prelude::*;
use crate::{entity::Updatable, entity::Drawable, vk_shape::Shape};

pub(crate) enum EnemyType {
    Basic,
    Spawner,
}

pub(crate) struct Enemy {
    enemy_type: EnemyType,
    shape: Shape,
    health: u32,
    max_health: u32,
    speed: f32,
}

impl Enemy {
    // pub fn new(enemy_type: EnemyType, position: Vec2) -> Self {
    //     match enemy_type {
    //         EnemyType::Basic => {
    //             Enemy {
    //                 enemy_type,
    //                 shape,
    //                 health,
    //                 max_health,
    //                 speed,
    //             }
    //         }
    //         EnemyType::Spawner => { //temporary
    //             let shape = Shape::Circle(position, 10.0);
    //             let health = 100;
    //             let max_health = 100;
    //             let speed = 100.0;
    //             Enemy {
    //                 enemy_type,
    //                 shape,
    //                 health,
    //                 max_health,
    //                 speed,
    //             }
    //         }
    //     }
    // }
}
