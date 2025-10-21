// The entity manager will:
// 1. Use the quadtree algo to spacially partiton world space, making it easier to
// 2. Provide a way to update and draw all entities, likely using the qt to figure out which
//    entity updates can be multithreaded bc there's no way they'll collide, surely.
// _wait, am I just building an ECS?_

use macroquad::{prelude::*};
use crate::{enemy::Enemy, player::Player, wall::Wall};

pub(crate) trait Updatable {
    fn update(&mut self, delta: f32);
}

pub(crate) trait Drawable {
    fn draw(&self);
}

pub(crate) struct EntityManager {
    pub walls: Vec<Wall>,
    pub enemies: Vec<Enemy>,
    pub player: Player,
}

impl EntityManager {
    pub(crate) fn new(player: Player) -> Self {
        Self {
            walls: Vec::new(),
            enemies: Vec::new(),
            player,
        }
    }

    pub(crate) fn add_wall(&mut self, wall: Wall) {
        self.walls.push(wall);
    }

    pub(crate) fn add_walls(&mut self, walls: Vec<Wall>) {
        for w in walls {
            self.add_wall(w);
        }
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

                // if it lived, check collision with walls
                // man I really need a spacial partitioning algorithm this is getting excessive
                for w in self.walls.iter() {
                    let mtv = e.shape.is_colliding_mtv(&w.shape).unwrap_or(Vec2::ZERO);
                    e.shape.center -= mtv;
                }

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

        // Check player and projectile wall collision
        for w in self.walls.iter() {
            let mtv = self.player.shape.is_colliding_mtv(&w.shape).unwrap_or(Vec2::ZERO);
            self.player.shape.center -= mtv;
        }

        self.player.projectiles.retain(|p| {
            for w in self.walls.iter() {
                if p.shape.is_colliding(&w.shape) {
                    return false; // Remove projectile if it collides with any wall
                }
            }
            true // Keep projectile if it doesn't collide with any wall
        });
    }

    pub(crate) fn draw_all(&self) {
        for e in self.enemies.iter() {
            e.draw();
        }

        for w in self.walls.iter() {
            w.draw();
        }

        self.player.draw();
    }
}

// struct QTNode {
//     parent: Option<QTNode>,
//     children: [Option<QTNode>; 4],
//     bounding_box: [Vec2; 4],
// }
