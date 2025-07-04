use macroquad::prelude::*;
use crate::{entity::Updatable, entity::Drawable, vk_shape::Shape};

const DASH_MULTIPLIER: f32 = 3.3;
const DASH_DURATION: f32 = 0.2;
const DASH_COOLDOWN: f32 = 0.7;

pub(crate) struct Player {
    shape: Shape,
    health: u32,
    max_health: u32,
    speed: f32,
    velocity: Vec2,
    acceleration: f32,
    friction: f32,
    dash_cooldown: f32,
    dash_cooldown_timer: f32,
    dashing_since: f32,
}

impl Player {
    pub(crate) fn new(position: Vec2, health: u32, speed: f32) -> Self {
        let player_vx: Vec<Vec2> = vec![
        	Vec2::new(0., -1.),
            Vec2::new(-0.5, 1.),
            Vec2::new(0., 0.3),
            Vec2::new(0.5, 1.),
        ];

        Player {
            shape: Shape::new_vx(position, player_vx, 33., 90.),
            health,
            max_health: health,
            speed,
            velocity: Vec2::ZERO,
            acceleration: 1000.0, // pixels per second squared
            friction: 0.85, // velocity multiplier for deceleration
            dash_cooldown: DASH_COOLDOWN,
            dash_cooldown_timer: 0.0,
            dashing_since: 0.0,
        }
    }

    pub(crate) fn get_pos(&self) -> Vec2 {
        self.shape.center
    }

    pub(crate) fn update_angle(&mut self, mouse_pos: Vec2) {
        let rotvx = -(self.shape.center - mouse_pos).normalize();
        self.shape.rotation = rotvx.y.atan2(rotvx.x).to_degrees() + 90.;
    }
}

impl Updatable for Player {
    fn update(&mut self, delta: f32) {
        // Update dash cooldown timer
        if self.dash_cooldown_timer > 0.0 {
            self.dash_cooldown_timer -= delta;
        }

        // Update dashing timer
        if self.dashing_since > 0.0 {
            self.dashing_since -= delta;
        }

        // Get kb/mouse input and calculate desired direction
        let mut input_direction = Vec2::ZERO;

        if is_key_down(KeyCode::W) {
            input_direction.y -= 1.0;
        }
        if is_key_down(KeyCode::S) {
            input_direction.y += 1.0;
        }
        if is_key_down(KeyCode::D) {
            input_direction.x += 1.0;
        }
        if is_key_down(KeyCode::A) {
            input_direction.x -= 1.0;
        }

        // Handle dash input
        if is_key_pressed(KeyCode::Space) && self.dash_cooldown_timer <= 0.0 && input_direction != Vec2::ZERO {
            self.dashing_since = DASH_DURATION; // Set dash duration
            self.dash_cooldown_timer = self.dash_cooldown;
            // println!("DASH! Starting dash for {} seconds", self.dashing_since);
        }

        // Apply acceleration in the input direction
        if input_direction != Vec2::ZERO {
            input_direction = input_direction.normalize();
            let current_acceleration = if self.dashing_since > 0.0 {
                self.acceleration * DASH_MULTIPLIER  // Double acceleration while dashing
            } else {
                self.acceleration
            };
            let acceleration_force = input_direction * current_acceleration * delta;
            self.velocity += acceleration_force;
        } else {
            // Apply friction when no input is pressed
            self.velocity *= self.friction;

            // Stop very small velocities to prevent jittering
            if self.velocity.length() < 1.0 {
                self.velocity = Vec2::ZERO;
            }
        }

        // Cap velocity and handle smooth deceleration
        if self.dashing_since > 0.0 {
            // While dashing, allow 2x speed
            if self.velocity.length() > self.speed * DASH_MULTIPLIER {
                self.velocity = self.velocity.normalize() * self.speed * DASH_MULTIPLIER;
            }
        } else {
            // Smooth deceleration from dash speed to normal speed
            if self.velocity.length() > self.speed {
                let decel_factor = 0.95; // Smooth deceleration rate
                self.velocity *= decel_factor;
                if self.velocity.length() <= self.speed {
                    self.velocity = self.velocity.normalize() * self.speed;
                }
            } else {
                // Normal speed cap
                if self.velocity.length() > self.speed {
                    self.velocity = self.velocity.normalize() * self.speed;
                }
            }
        }

        // Update position based on velocity
        self.shape.center += self.velocity * delta;
    }
}

impl Drawable for Player {
    fn draw(&self) {
        self.shape.draw(PURPLE);
    }
}
