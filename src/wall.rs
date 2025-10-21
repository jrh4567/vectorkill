// This is mostly just boilerplate atm bc it was the easiest solution I could think of.
// This will probably expand to include doors, other map elements, etc.
use macroquad::prelude::*;
use crate::{entity_manager::Updatable, entity_manager::Drawable, vk_shape::Shape};

pub struct Wall {
    pub shape: Shape,
}

impl Wall {
    pub fn new(shape: Shape) -> Self {
        Wall { shape }
    }

    /// Construct a rectangular wall, given the top left corner, xidth and yeight
    pub fn new_rect(x: f32, y: f32, w: f32, h: f32) -> Self {
        let center = Vec2::new(x + w/2., y + h/2.);
        let vx: Vec<Vec2> = vec![
            Vec2::new(-w/2., -h/2.),
            Vec2::new(-w/2., h/2.),
            Vec2::new(w/2., h/2.),
            Vec2::new(w/2., -h/2.),
        ];
        println!("{}\n{:?}", center, vx);
        Wall {
            shape: Shape::new_vx(center, vx, 1., 0.)
        }
    }

    /// creates four Walls with the specified external dimensions.
    /// x,y are the top left corner, xidth, yeight, and thickness going inwards.
    pub fn create_box(x: f32, y: f32, w: f32, h: f32, t: f32) -> Vec<Wall> {
        vec![
            Wall::new_rect(x, y, w, t),
            Wall::new_rect(x, y, t, h),
            Wall::new_rect(x + w - t, y, t, h),
            Wall::new_rect(x, y + h - t, w, t),
        ]

    }
}

impl Drawable for Wall {
    fn draw(&self) {
        self.shape.draw(GREEN);
    }
}
