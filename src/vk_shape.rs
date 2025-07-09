use macroquad::prelude::*;
use std::f64::consts::PI;
// struct Vertex {
//     point: Vec2,
// }

pub(crate) struct Shape { // perhaps the center vec2 should be moved to player, and then draw() would take it as a parameter
    verticies: Vec<Vec2>,
    num_sides: i8,
    pub center: Vec2,
    pub rotation: f32,
    size: f32,
}
impl Shape {
    pub(crate) fn new(center: Vec2, sides: i8, size: f32, rotation: f32) -> Self {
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

    pub(crate) fn new_vx(center: Vec2, verticies: Vec<Vec2>, size: f32, rotation: f32) -> Self {
        Shape {
            center,
            num_sides: -1,
            verticies,
            size,
            rotation,
        }
    }

    pub(crate) fn is_colliding(&self, other: &Self) -> bool {
        // Handle circle vs circle
        if self.num_sides == 0 && other.num_sides == 0 {
            let distance = (self.center - other.center).length();
            let sum_radii = self.size + other.size;
            return distance < sum_radii;
        }

        // Handle circle vs polygon
        if self.num_sides == 0 {
            // self is a circle, other is a polygon
            return check_circle_polygon_collision(self, other);
        }
        if other.num_sides == 0 {
            // other is a circle, self is a polygon
            return check_circle_polygon_collision(other, self);
        }

        // Both are polygons: use SAT
        let axes = self.get_axes();
        let other_axes = other.get_axes();
        let all_axes: Vec<Vec2> = [axes, other_axes].concat();

        for axis in all_axes {
            let (min_a, max_a) = project_shape(self, &axis);
            let (min_b, max_b) = project_shape(other, &axis);

            // check if the intervals overlap
            if !(max_a >= min_b && max_b >= min_a) {
                return false;
            }
        }

        true
    }

    fn get_axes(&self) -> Vec<Vec2> {
        let mut axes = Vec::new();
        let vertices = &self.verticies;
        if vertices.len() < 3 {
            return axes;
        }
        let n = vertices.len();
        for i in 0..n {
            let v0 = vertices[i];
            let v1 = vertices[(i + 1) % n];
            let edge = v1 - v0;
            let normal = Vec2::new(-edge.y, edge.x);
            axes.push(normal);
        }
        axes
    }
}

fn project_shape(shape: &Shape, axis: &Vec2) -> (f32, f32) {
    let vertices = &shape.verticies;
    let mut min_proj = f32::INFINITY;
    let mut max_proj = -f32::INFINITY;

    for &v in vertices {
        let proj = v.dot(*axis);
        min_proj = min_proj.min(proj);
        max_proj = max_proj.max(proj);
    }

    (min_proj, max_proj)
}

fn check_circle_polygon_collision(circle: &Shape, polygon: &Shape) -> bool {
    // Approximate polygon as circle
    let center_dist = (circle.center - polygon.center).length();
    if center_dist <= circle.size + polygon.size {
        return true;
    }

    // Check more accurately
    let center = circle.center;
    let mut min_dist = f32::INFINITY;
    let vertices = &polygon.verticies;
    let n = vertices.len();

    for i in 0..n {
        let v0 = vertices[i];
        let v1 = vertices[(i + 1) % n];
        let edge = v1 - v0;
        let normal = Vec2::new(-edge.y, edge.x);
        let dist = (v0 - center).dot(normal) / normal.length();
        min_dist = min_dist.min(dist.abs());
    }

    min_dist <= circle.size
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
            let rot_vx: Vec<Vec2> = self.verticies.iter().map(|&p| rotate_point(p, self.rotation.to_radians())).collect();

            // Triangulate the polygon using fan triangulation from center
            if rot_vx.len() >= 3 {
                for i in 0..rot_vx.len() {
                    let next_i = (i + 1) % rot_vx.len();

                    let v1 = Vec2 {
                        x: rot_vx[i].x * self.size + self.center.x,
                        y: rot_vx[i].y * self.size + self.center.y,
                    };
                    let v2 = Vec2 {
                        x: rot_vx[next_i].x * self.size + self.center.x,
                        y: rot_vx[next_i].y * self.size + self.center.y,
                    };
                    let center = self.center;

                    draw_triangle(center, v1, v2, color);
                }
            }
            return;
        }


        match self.num_sides {
            0 => draw_circle(
                self.center.x,
                self.center.y,
                self.size,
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

    pub fn draw_lines(&self, color: Color) {
        if self.num_sides < 0 && !self.verticies.is_empty() {
            let rot_vx: Vec<Vec2> = self.verticies.iter().map(|&p| rotate_point(p, self.rotation.to_radians())).collect();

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
            0 => draw_circle_lines(
                self.center.x,
                self.center.y,
                self.verticies[0].x - self.center.x,
                1.,
                color,
            ),
            3..=12 => draw_poly_lines(
                self.center.x,
                self.center.y,
                self.num_sides as u8,
                self.size,
                self.rotation,
                1.,
                color,
            ),
            _ => println!("Invalid Shape!"),
        }
    }
}
