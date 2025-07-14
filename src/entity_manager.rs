// The entity manager will:
// 1. Use the quadtree algo to spacially partiton world space, making it easier to
// 2. Use the Seperating Axis Theo to check collisions between shapes
// (though this will be implemented in vk_shape.rs)
// 3. Provide a way to update and draw all entities, likely using the qt to figure out which
//    entity updates can be multithreaded bc there's no way they'll collide, surely.
// _wait, am I just building an ECS?_

use macroquad::prelude::*;
use crate::{enemy::Enemy, player::Player, vk_shape};

pub(crate) trait Updatable {
    fn update(&mut self, delta: f32);
}

pub(crate) trait Drawable {
    fn draw(&self);
}

pub(crate) struct EntityManager {
    entities: Vec<Box<dyn Updatable>>,
    pub enemies: Vec<Enemy>,
    pub player: Player,
}

impl EntityManager {
    pub(crate) fn new(player: Player) -> Self {
        Self {
            entities: Vec::new(),
            enemies: Vec::new(),
            player,
        }
    }

    pub(crate) fn add_entity(&mut self, entity: Box<dyn Updatable>) {
        self.entities.push(entity);
    }

    pub(crate) fn add_enemy(&mut self, enemy: Enemy) {
        self.enemies.push(enemy);
    }

    pub(crate) fn update_all(&mut self, cam: &Camera2D) {
        let delta: f32 = get_frame_time();

        let mouse_pos = {
            let mpos = mouse_position();
            let mv = Vec2 {
                x: mpos.0,
                y: mpos.1,
            };
            cam.screen_to_world(mv)
        };

        self.player.update_angle(mouse_pos);
        self.player.update(delta);

        // Do enemy updates
        let mut new_enemies = Vec::with_capacity(self.enemies.len());
        let mut spawned_enemies = Vec::new();
        
        for mut e in self.enemies.drain(..) {
            let mut is_alive = true;

            // Check collison with projectiles
            // Remove projectiles that collide, and apply damage
            self.player.projectiles.retain(|p| {
                if is_alive && e.shape.is_colliding(&p.shape) {
                    e.take_damage(p.damage);
                    if e.health <= 0 {
                        is_alive = false;
                    }
                    false // remove projectile
                } else {
                    true // keep projectile
                }
            });

            // Check collision with player
            if is_alive && e.shape.is_colliding(&self.player.shape) {
                self.player.take_damage(e.health);
                is_alive = false;
            }

            if is_alive {
                // if it survived, give it updates and move it along
                e.update_target(Some(self.player.get_pos()));
                e.update(delta);
                
                // Check if this enemy should spawn more enemies
                if let Some(new_enemy) = e.check_spawn() {
                    spawned_enemies.push(new_enemy);
                }
                
                new_enemies.push(e);
            } else {
                // optionally do something with the defeated enemy
                // e.g., self.score += e.points;
            }
        }

        self.enemies = new_enemies;
        self.enemies.extend(spawned_enemies);
    }

    pub(crate) fn draw_all(&self) {

        for e in self.enemies.iter() {
            e.draw();
        }

        self.player.draw();
    }
}

// struct QTNode {
//     parent: Option<QTNode>,
//     children: [Option<QTNode>; 4],
//     bounding_box: [Vec2; 4],
// }
