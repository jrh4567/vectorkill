use macroquad::prelude::*;
use std::f64::consts::PI;
// struct Vertex {
//     point: Vec2,
// }

pub struct Shape {
    verticies: Vec<Vec2>,
    num_sides: i8,
    center: Vec2,
    rotation: f32,
    size: f32,
}

pub(crate) fn create_shape(center: Vec2, sides: i8, size: f32, rotation: f32) -> Shape {
    // put <sides> points <size> away from the center,
    // distributed <sides>/360 degrees apart

    if sides == 0 {
        // is a circle
        return Shape {
            center,
            num_sides: sides,
            size,
            rotation,
            verticies: vec![Vec2 {
                x: (size + center.x),
                y: center.y,
            }],
        };
    }

    let mut verticies = vec![Vec2 { x: 0.0, y: 0.0 }; sides as usize];

    let dtheta = (2. * PI) / (sides as f64);
    for i in 0..(sides as usize) {
        verticies[i] = Vec2 {
            x: size * (rotation.to_radians() + (i as f32 * dtheta as f32)).cos() + center.x,
            y: size * (rotation.to_radians() + (i as f32 * dtheta as f32)).sin() + center.y,
        }
    }

    let shape = Shape {
        center,
        num_sides: sides,
        verticies,
        size,
        rotation,
    };
    return shape;
}

pub(crate) fn create_shape_vx(center: Vec2, verticies: Vec<Vec2>, size: f32, rotation: f32) -> Shape {
    let shape = Shape {
        center,
        num_sides: -1,
        verticies,
        size,
        rotation,
    };
    return shape;
}

fn rotate_point(p: Vec2, angle_rad: f32) -> Vec2 {
    let cos_theta = angle_rad.cos();
    let sin_theta = angle_rad.sin();

    Vec2 {
        x: p.x * cos_theta - p.y * sin_theta,
        y: p.x * sin_theta + p.y * cos_theta,
    }
}

impl Shape {
    pub fn draw(&self, color: Color) {
        if self.num_sides < 0 && !self.verticies.is_empty() {
            let rot_vx: Vec<Vec2<>> = self.verticies.iter().map(|&p| rotate_point(p, self.rotation.to_radians())).collect();

            for i in 0..rot_vx.len() {
                let v2: Vec2 = if (i < rot_vx.len()-1) {rot_vx[i+1]} else {rot_vx[0]};
                draw_line(
                        rot_vx[i].x * self.size + self.center.x,
                        rot_vx[i].y * self.size + self.center.y,
                        v2.x * self.size + self.center.x,
                        v2.y * self.size + self.center.y,
                        1., color );
            }
            return;
        }

        match self.num_sides {
            0 => draw_circle(
                self.center.x,
                self.center.y,
                self.verticies[0].x - self.center.x,
                color,
            ),
            3..=12 => draw_poly(
                self.center.x,
                self.center.y,
                self.num_sides as u8,
                self.size,
                self.rotation,
                color,
            ),
            _ => println!("Invalid Shape!"),
        }
        // draw_circle(self.center.x, self.center.y, 10., RED);
    }
}
