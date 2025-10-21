// An action spawns one or more Projectiles, or other things (not yet implemented).
use macroquad::{prelude::*, rand::gen_range};

use crate::projectile::{Projectile, ProjectileType};

pub enum ActionType {
    BasicAttack,
    SpreadAttack
}

pub struct Action {
    action_type: ActionType,
    pub name: &'static str,
    damage: u32,
    speed: f32,
    projectile_ct: u32,
    pub cd: f32,
    cd_reset: f32, // The "max" cd, where cd will be reset to when fired
}

impl Action {
    pub fn new(action_type: ActionType) -> Action {
        match action_type {
            ActionType::BasicAttack => Action {
                action_type,
                name: "Basic",
                damage: 12,
                speed: 750.,
                projectile_ct: 1,
                cd: 0.2,
                cd_reset: 0.2,
            },
            ActionType::SpreadAttack => Action {
                action_type,
                name: "Spread",
                damage: 7,
                speed: 600.,
                projectile_ct: 7,
                cd: 0.6,
                cd_reset: 0.6,
            }
        }
    }

    /// Angle in degrees, most likely the player's current angle.
    /// Will return an empty vec if the cooldown has not elapsed yet.
    pub fn get_projectiles(&mut self, position: Vec2, target: Vec2, delta: f32) -> Vec<Projectile> {
        // Cooldown management (reducing cd is handled by player.update)
        if self.cd > 0. {
            return Vec::new();
        }
        self.cd = self.cd_reset;

        // Generate the projectiles
        let dir = -(position - target).normalize();
        match self.action_type {
            ActionType::BasicAttack => {
                Vec::from([Projectile::new(ProjectileType::Player, position, dir)])
            },
            ActionType::SpreadAttack => {
                let polar_dir = cartesian_to_polar(dir); // assume it's (rho/length, theta/angle)
                let spread = 0.02;
                let mut projs: Vec<Projectile> = Vec::new();
                for i in -(self.projectile_ct as i32)/2..(self.projectile_ct as i32)/2 {
                    projs.push(
                        Projectile::new_custom(
                            ProjectileType::Player,
                            position,
                            polar_to_cartesian(polar_dir.x, polar_dir.y + (i as f32) * (spread + gen_range(-spread/1.5, spread/1.5))),
                            self.damage,
                            self.speed,
                        ));
                }
                projs
            }
        }
    }
}

// This is only here as a reminder that I may need to update these to provide animations and whatnot
// impl Updatable for Attack {
//     fn update(&mut self, delta: f32) {

//     }
// }
