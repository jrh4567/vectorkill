use macroquad::prelude::*;
use std::f64::consts::PI;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shape { // perhaps the center vec2 should be moved to player, and then draw() would take it as a parameter
    pub verticies: Vec<Vec2>,
    pub num_sides: i8,
    pub center: Vec2,
    pub rotation: f32,
    pub size: f32,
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
        match self.is_colliding_mtv(other) {
            Some(vec) => {
                draw_line(self.center.x, self.center.y, self.center.x + vec.x, self.center.y + vec.y, 2., BLUE);
                true
            },
            None => {false}
        }
    }

    pub(crate) fn is_colliding_mtv(&self, other: &Self) -> Option<Vec2> {
        // Handle circle vs circle
        if self.num_sides == 0 && other.num_sides == 0 {
            let distance_vector = other.center - self.center;
            let distance = distance_vector.length();
            let sum_radii = self.size + other.size;

            if distance < sum_radii {
                let overlap = sum_radii - distance;
                if distance == 0.0 {
                    // Centers are the same, return arbitrary direction
                    return Some(Vec2::new(overlap, 0.0));
                }
                let mtv = distance_vector.normalize() * overlap;
                return Some(mtv);
            }
            return None;
        }

        // Handle circle vs polygon
        if self.num_sides == 0 {
            // self is a circle, other is a polygon
            return check_circle_polygon_collision_mtv(self, other);
        }
        if other.num_sides == 0 {
            // other is a circle, self is a polygon
            return check_circle_polygon_collision_mtv(other, self).map(|mtv| -mtv);
        }

        // Both are polygons: use SAT
        let self_vertices = self.get_vertices();
        let other_vertices = other.get_vertices();

        let axes = get_polygon_axes(&self_vertices);
        let other_axes = get_polygon_axes(&other_vertices);
        let all_axes: Vec<Vec2> = [axes, other_axes].concat();

        let mut min_overlap = f32::INFINITY;
        let mut mtv_axis = Vec2::ZERO;

        for axis in all_axes {
            let normalized_axis = axis.normalize();
            let (min_a, max_a) = project_vertices(&self_vertices, &normalized_axis);
            let (min_b, max_b) = project_vertices(&other_vertices, &normalized_axis);

            // check if the intervals overlap
            if max_a < min_b || max_b < min_a {
                return None; // No collision
            }

            // Calculate overlap
            let overlap = (max_a.min(max_b) - min_a.max(min_b)).abs();

            if overlap < min_overlap {
                min_overlap = overlap;
                mtv_axis = normalized_axis;

                // Ensure MTV points from self to other
                let center_diff = other.center - self.center;
                if center_diff.dot(mtv_axis) < 0.0 {
                    mtv_axis = -mtv_axis;
                }
            }
        }

        Some(mtv_axis * min_overlap)
    }

    // Necessary so that player gets sized properly,
    // and so that polygon verticies get moved properly
    pub(crate) fn get_vertices(&self) -> Vec<Vec2> {
        if self.num_sides == 0 {
            // For circles, return empty as they use a different collision method
            return Vec::new();
        }

        if self.num_sides < 0 {
            // Custom shape with pre-defined vertices
            let rot_vx: Vec<Vec2> = self.verticies.iter()
                .map(|&p| rotate_point(p, self.rotation.to_radians()))
                .collect();

            return rot_vx.iter()
                .map(|&v| Vec2::new(
                    v.x * self.size + self.center.x,
                    v.y * self.size + self.center.y
                ))
                .collect();
        }

        // Regular polygon - use the existing vertices
        // let rot_vx: Vec<Vec2> = self.verticies.iter().map(|&p| rotate_point(p, self.rotation.to_radians()) + self.center).collect();
        // rot_vx

        let mut verticies = vec![Vec2 { x: 0.0, y: 0.0 }; self.num_sides as usize];

        let dtheta = (2. * PI) / (self.num_sides as f64);
        for i in 0..(self.num_sides as usize) {
            verticies[i] = Vec2 {
                x: self.size * (self.rotation.to_radians() + (i as f32 * dtheta as f32)).cos() + self.center.x,
                y: self.size * (self.rotation.to_radians() + (i as f32 * dtheta as f32)).sin() + self.center.y,
            }
        }
        verticies
    }
}

fn project_vertices(vertices: &[Vec2], axis: &Vec2) -> (f32, f32) {
    let mut min_proj = f32::INFINITY;
    let mut max_proj = -f32::INFINITY;

    for &v in vertices {
        let proj = v.dot(*axis);
        min_proj = min_proj.min(proj);
        max_proj = max_proj.max(proj);
    }

    (min_proj, max_proj)
}

fn get_polygon_axes(vertices: &[Vec2]) -> Vec<Vec2> {
    let mut axes = Vec::new();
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

fn check_circle_polygon_collision_mtv(circle: &Shape, polygon: &Shape) -> Option<Vec2> {
    let circle_center = circle.center;
    let circle_radius = circle.size;
    let polygon_vertices = polygon.get_vertices();

    // First check if circle center is inside polygon
    if point_in_polygon(circle_center, &polygon_vertices) {
        // Find the closest edge and calculate MTV to push circle out
        let mut min_distance = f32::INFINITY;
        let mut closest_normal = Vec2::ZERO;

        for i in 0..polygon_vertices.len() {
            let v0 = polygon_vertices[i];
            let v1 = polygon_vertices[(i + 1) % polygon_vertices.len()];
            let edge = v1 - v0;
            let normal = Vec2::new(-edge.y, edge.x).normalize();

            // Distance from circle center to edge (signed)
            let to_center = circle_center - v0;
            let distance = to_center.dot(normal).abs();

            if distance < min_distance {
                min_distance = distance;
                closest_normal = normal;
                // Ensure normal points away from polygon center
                let polygon_center = polygon.center;
                let center_to_circle = circle_center - polygon_center;
                if center_to_circle.dot(normal) < 0.0 {
                    closest_normal = -normal;
                }
            }
        }

        let penetration = circle_radius + min_distance;
        return Some(closest_normal * penetration);
    }

    // Check distance from circle center to each edge of the polygon
    let mut min_distance = f32::INFINITY;
    let mut closest_point = Vec2::ZERO;

    for i in 0..polygon_vertices.len() {
        let v0 = polygon_vertices[i];
        let v1 = polygon_vertices[(i + 1) % polygon_vertices.len()];

        let closest_point_on_edge = closest_point_on_line_segment(circle_center, v0, v1);
        let distance = (circle_center - closest_point_on_edge).length();

        if distance < min_distance {
            min_distance = distance;
            closest_point = closest_point_on_edge;
        }
    }

    if min_distance <= circle_radius {
        let overlap = circle_radius - min_distance;
        let direction = (circle_center - closest_point).normalize();
        return Some(direction * overlap);
    }

    None
}

pub(crate) fn point_in_polygon(point: Vec2, vertices: &[Vec2]) -> bool {
    let mut inside = false;
    let n = vertices.len();

    for i in 0..n {
        let j = (i + 1) % n;
        let vi = vertices[i];
        let vj = vertices[j];

        if ((vi.y > point.y) != (vj.y > point.y)) &&
           (point.x < (vj.x - vi.x) * (point.y - vi.y) / (vj.y - vi.y) + vi.x) {
            inside = !inside;
        }
    }

    inside
}

fn distance_point_to_line_segment(point: Vec2, line_start: Vec2, line_end: Vec2) -> f32 {
    let line_vec = line_end - line_start;
    let point_vec = point - line_start;

    let line_length_squared = line_vec.dot(line_vec);

    if line_length_squared == 0.0 {
        // Line segment is actually a point
        return (point - line_start).length();
    }

    let t = (point_vec.dot(line_vec) / line_length_squared).clamp(0.0, 1.0);
    let projection = line_start + line_vec * t;

    (point - projection).length()
}

fn closest_point_on_line_segment(point: Vec2, line_start: Vec2, line_end: Vec2) -> Vec2 {
    let line_vec = line_end - line_start;
    let point_vec = point - line_start;

    let line_length_squared = line_vec.dot(line_vec);

    if line_length_squared == 0.0 {
        // Line segment is actually a point
        return line_start;
    }

    let t = (point_vec.dot(line_vec) / line_length_squared).clamp(0.0, 1.0);
    line_start + line_vec * t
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
                    // let mut newcolor = color;
                    // newcolor.a = (i as f32 / rot_vx.len() as f32) * 0.7 + 0.3;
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
                let v2: Vec2 = if i < rot_vx.len()-1 {rot_vx[i+1]} else {rot_vx[0]};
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
