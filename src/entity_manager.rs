// The entity manager will:
// 1. Use the quadtree algo to spacially partiton world space, making it easier to
// 2. Use the Seperating Axis Theo to check collisions between shapes
// (though this will be implemented in vk_shape.rs)
// 3. Provide a way to update and draw all entities, likely using the qt to figure out which
//    entity updates can be multithreaded bc there's no way they'll collide, surely.
// _wait, am I just building an ECS?_

use macroquad::prelude::*;
use crate::vk_shape;

pub(crate) trait Updatable {
    fn update(&mut self, delta: f32);
}

pub(crate) trait Drawable {
    fn draw(&self);
}

pub(crate) struct EntityManger {
    entities: Vec<Box<dyn Updatable>>,

}

// struct QTNode {
//     parent: Option<QTNode>,
//     children: [Option<QTNode>; 4],
//     bounding_box: [Vec2; 4],
// }
