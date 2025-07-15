use macroquad::prelude::*;
use crate::{entity_manager::Updatable, entity_manager::Drawable, vk_shape::Shape};
use crate::projectile::{Projectile, ProjectileType};
use crate::action::{ActionType, Action};
use crate::FONT_ARGON_REG;

const DASH_MULTIPLIER: f32 = 3.3;
const DASH_DURATION: f32 = 0.2;
const DASH_COOLDOWN: f32 = 0.7;

pub(crate) struct Player {
    pub shape: Shape,
    pub health: u32,
    pub max_health: u32,
    speed: f32,
    velocity: Vec2,
    acceleration: f32,
    friction: f32,
    pub projectiles: Vec<Projectile>,
    target: Vec2, // stores where the mouse is in world space vs the player
    actions: Vec<Action>,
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
            projectiles: Vec::new(),
            actions: vec![Action::new(ActionType::BasicAttack), Action::new(ActionType::SpreadAttack)],
            target: Vec2::ZERO,
            dash_cooldown: DASH_COOLDOWN,
            dash_cooldown_timer: 0.0,
            dashing_since: 0.0,
        }
    }

    pub(crate) fn get_pos(&self) -> Vec2 {
        self.shape.center
    }

    pub(crate) fn get_action_cd(&self) -> f32 {
        self.actions[0].cd
    }

    // Takes in the mouse position in world space and updates fields
    pub(crate) fn update_angle(&mut self, mouse_pos: Vec2) {
        let rotvx = -(self.shape.center - mouse_pos).normalize();
        self.shape.rotation = rotvx.y.atan2(rotvx.x).to_degrees() + 90.;
        self.target = mouse_pos;
    }

    pub(crate) fn take_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }

    pub(crate) fn draw_hud(&self, font: &Font, digit_font: &Font) {
        let tp = TextParams {
            font: Some(font),
            font_size: 15,
            color: PURPLE,
            ..Default::default()
        };

        // TODO: animate health bar
        draw_rectangle(5., 5., self.max_health as f32 * 2., 20., DARKGRAY);
        draw_rectangle(5., 6., self.health as f32 * 2., 20., PURPLE);

        draw_text_ex(
            format!(
                "{h}/{hmax}",
                h = self.health,
                hmax = self.max_health,
            ).as_str(),
            6.,
            24.,
            TextParams { font: Some(digit_font), font_size: 15, color: BLACK, ..Default::default() }
        );

        // Draw inventory
        for (i, a) in self.actions.iter().enumerate() {
            draw_text_ex(a.name, 5., 15. * (i as f32) + 45., tp.clone());
        }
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

        // Handle action cooldowns
        for a in self.actions.iter_mut() {
            a.cd -= delta;
        }

        // Left click attacks
        if is_mouse_button_pressed(MouseButton::Left) {
            // let norm = -(self.shape.center - self.target).normalize();
            // self.projectiles.push(Projectile::new(ProjectileType::PlayerBasic, self.shape.center, norm));
            let new_projectiles = self.actions[0].get_projectiles(self.shape.center, self.target, delta);
            self.projectiles.extend(new_projectiles);
        }

        // Right click attacks
        if is_mouse_button_pressed(MouseButton::Right) {
            let new_projectiles = self.actions[1].get_projectiles(self.shape.center, self.target, delta);
            self.projectiles.extend(new_projectiles);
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

        // Update projectiles
        for projectile in &mut self.projectiles {
            projectile.update(delta);
        }
        // Has to be done in two passes to appease borrow checker
        self.projectiles.retain(|p| {
            !((self.shape.center - p.shape.center).length() > 2000.)
        });
    }
}

impl Drawable for Player {
    fn draw(&self) {
        self.shape.draw(PURPLE);

        // let mouse_target = Shape::new(self.target, 0, 10., 0.);
        // mouse_target.draw(RED);
        // draw_line(self.shape.center.x, self.shape.center.y, self.target.x, self.target.y, 2., RED);

        // Draw projectiles
        // draw_text(format!("i:\tx\ty\tdx\tdy\ts").as_str(), 10., 30., 10., RED);
        for (i, projectile) in self.projectiles.iter().enumerate() {
            projectile.draw();
            // draw_text(format!("{}:\t{}\t{}\t{}\t{}\t{}", i, projectile.shape.center.x, projectile.shape.center.y, projectile.direction.x, projectile.direction.y, projectile.speed).as_str(), 10., (i*25+50) as f32, 10., RED);
        }
    }
}
