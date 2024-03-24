#![allow(non_snake_case)]
use macroquad::prelude::*;
use std::cmp;
use std::f32::consts::FRAC_PI_4;
use std::f32::consts::PI;
use std::hash::{Hash, Hasher};


fn vc_conf() -> Conf {
	Conf {
		window_title: "Vectorkill".to_owned(),
// 		window_width: 1920,
// 		window_height: 1080,
		high_dpi: true,
		sample_count: 1,
		.. Default::default()
	}
}

#[macroquad::main(vc_conf)]
async fn main() {
	let playerVec = Vec2 { x: 40., y: 40. };
	
	let mut player = Player { pos: playerVec, 
							speed: 3.0, 
							health: 40, 
							max_health: 40, 
							attack_cooldown: 0.27f64, 
							last_attack: 0.0 };

	let mut projectile_list: Vec<Projectile> = Vec::new();
	let mut mouse_pos: Vec2;
	let mut curr_time: f64;
	let mut cam = Camera2D {
		target: playerVec,
		zoom: Vec2 { x: (2./screen_width()), y: 2./screen_height() },
		.. Default::default()
	};
// 	cam.target(playerVec);
	
// 	let mut entity_list: Vec<&mut Box<&dyn Entity>> = vec![];
	let mut std1 = StandardEnemy::new(Vec2::new(500., 500.));
// 	let std1 = StandardEnemy { 
// 		basic_entity: BasicEntity { pos: Vec2::new(500., 500.),
// 								vel: Vec2::new(0., 0.),
// 								health: 40,
// 								max_health: 40 },
// 		hitbox: Hitbox { hitbox_type: HitboxType::Rectangle,
// 						orig: Vec2::new(500., 500.),
// 						size: 40.,
// 						thickness: 3.}
// 	};
// 	let mut ebox = Box::new(std1);
// 	entity_list.push(&mut ebox);
	
	let mut game: Game = Game::new();
	game.add_entity(std1);
	
    loop {
    	cam.target = player.pos;
    	set_camera(&cam);
        clear_background(BLANK);
//         set_camera(&Camera2D::default());
		
		mouse_pos = {
			let mpos = mouse_position();
			let mv = Vec2 {x:mpos.0, y:mpos.1};
			cam.screen_to_world(mv)
		};
		
		curr_time = get_time();
		
		player.tick();
		
		
//         draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
//         draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);
//         draw_circle(player.pos.0, player.pos.1, 20.0, BLUE);
		player.draw(mouse_pos);
		if is_mouse_button_down(MouseButton::Left) {
// 			draw_attack(player.pos, mouse_pos);
			player.attack(mouse_pos, 7., 5, curr_time, &mut game);
		}
// 		tick_all_projectiles(&mut projectile_list);
// 		tick_all_entities(&mut entity_list);
		game.tick_all();
		
		draw_rectangle_lines(0.,0.,screen_width(), screen_height(), 3., YELLOW);
		
		//draw HUD to screen space
		set_default_camera();
// 		draw_circle(0.,0.,25.,RED);
		draw_hud(&player, screen_width()/2., 5.);
        draw_text(format!("FPS: {fps:0>3} E: {p}", fps=get_fps(), p=game.entity_ct()).as_str(), 0., 16., 32., GRAY);
        
        //check to see if game over
        if player.health <= 0 {
        	loop {
        		draw_text("GAME OVER", screen_width()/2., screen_height()/2., 45., RED);
        		
        		next_frame().await
        	}
        }
        
        next_frame().await
    }
}

struct Player {
	pos: Vec2,
	speed: f32,
	max_health: i32,
	health: i32,
	attack_cooldown: f64,
	last_attack: f64
}

impl Player {
	fn tick(&mut self) {
		let mut player_vel = Vec2 {x:0.0,y:0.0};
		
		if is_key_down(KeyCode::W) {
			player_vel.y -= self.speed;
		}
		if is_key_down(KeyCode::S) {
			player_vel.y += self.speed;
		}
		if is_key_down(KeyCode::D) {
			player_vel.x += self.speed;
		}
		if is_key_down(KeyCode::A) {
			player_vel.x -= self.speed;
		}
		// if this check isn't here, pos gets set to NaN, NaN
		if player_vel != (Vec2 {x:0.0,y:0.0}) {
			player_vel = player_vel.normalize();
			player_vel *= self.speed;
			self.pos += player_vel;		
		}
		
	}
	
	fn draw(&self, mousePos: Vec2) {
		draw_circle(self.pos.x, self.pos.y, 20.0, BLUE);
	// 	playerVec = DVec2 { x: playerPos.0, y: playerPos.1 };
// 		let mouseVec = Vec2 { x: mousePos.0, y: mousePos.1 };
		let sub = self.pos - mousePos;
		let norm = -sub.normalize();
		let tx = self.pos.x + 10f32 * norm.x;
		let ty = self.pos.y + 10f32 * norm.y;
		draw_circle(tx, ty, 5.0, RED)
	}
	
	fn attack(&mut self, target: Vec2, speed: f32, damage: i32, time: f64, game: &mut Game) {
		if time < self.last_attack + self.attack_cooldown {
			return;
		}
		let norm = -(self.pos - target).normalize();
		let vel = Vec2 { x: norm.x * speed, y: norm.y * speed };
// 		projList.push(Projectile { pos: self.pos, vel: vel, size: 5., damage: damage } );
		game.add_entity(Projectile::new(self.pos, vel, 5));
		self.last_attack = time;
	}

}

fn draw_attack(playerVec: Vec2, mousePos: Vec2) {
	draw_circle(playerVec.x, playerVec.y, 20.0, BLUE);
// 	playerVec = Vec2 { x: playerPos.0, y: playerPos.1 };
// 	let mouseVec = Vec2 { x: mousePos.0, y: mousePos.1 };
	let sub = playerVec - mousePos;
	let norm = -sub.normalize();
	let tx = playerVec.x + 10000. * norm.x;
	let ty = playerVec.y + 10000. * norm.y;
	draw_line(playerVec.x, playerVec.y, tx, ty, 3.0, RED);
}

fn draw_hud(player: &Player, x: f32, y: f32) {
	let mult = 5;
	let max = (player.max_health * mult) as f32;
	let actual = (player.health * mult) as f32;
	draw_rectangle(x - max / 2., y, max, 20., GRAY);
	draw_rectangle(x - max / 2., y, actual, 20., RED);
}

// ------- COLLISION HELPERS -------

macro_rules! COLLISION_RESOLUTION {
	() => {
		8i32
	}
}
// box defined by origin (upper left corner) + s (side length)
fn is_pt_in_box(pt: Vec2, org_x: f32, org_y: f32, s: f32) -> bool {
// 	draw_circle(pt.x, pt.y, 3., GREEN);
// 	draw_rectangle_lines(org_x, org_y, s, s, 1., GREEN);
	return pt.x >= org_x && pt.x <= org_x + s && pt.y >= org_y && pt.y <= org_y + s;
}

//`c` stands for "center"
fn is_pt_in_box_c(pt: Vec2, cx: f32, cy: f32, s: f32) -> bool {
	let org_x = cx - s/2.;
	let org_y = cy - s/2.;
	return is_pt_in_box(pt, org_x, org_y, s);
}

// is_colliding between a circle and a rectangle
// fn is_colliding_cr(circle: Hitbox, rect: Hitbox) -> bool {
// 	const circle_n: i32 = 8;
// 	let rad_interval = (2. * PI) / circle_n as f32;
// 	let mut pt: Vec2;
// 	for i in 0..circle_n {
// 		pt = polar_to_cartesian(circle.size, rad_interval + i as f32) + circle.orig;
// 		if is_pt_in_box_c(pt, rect.orig.x, rect.orig.y, rect.size) { return true; }
// 	}
// 	return false;
// }

// fn get_collision_entity(e: &dyn Entity) -> (Box<&'static mut dyn Entity>, [Vec2;8]) {
// 	const circle_n: i32 = COLLISION_RESOLUTION!();
// 	let rad_interval = (2. * PI) / circle_n as f32;
// 	let mut pt: Vec2;
// 	let mut pt_arr = [Vec2::new(0.,0.); circle_n as usize];
// 	for i in 0..circle_n {
// 		pt = polar_to_cartesian(e.entitydata().size, rad_interval + i as f32) + e.entitydata().pos;
// 		pt_arr[i as usize] = pt;
// 	}
// 	return (Box::new(e), pt_arr)
// }

fn get_collision_pts(e: &dyn Entity) -> [Vec2;8] {
	const circle_n: i32 = COLLISION_RESOLUTION!();
	let rad_interval = (2. * PI) / circle_n as f32;
	let mut pt: Vec2;
	let mut pt_arr = [Vec2::new(0.,0.); circle_n as usize];
	for i in 0..circle_n {
		pt = polar_to_cartesian(e.entitydatanm().size, rad_interval + i as f32) + e.entitydatanm().pos;
		pt_arr[i as usize] = pt;
	}
	return pt_arr
}

struct Game {
// 	entities: Vec<Box<dyn Entity>>
	player_entities: Vec<Box<dyn Entity>>,
	enemy_entities: Vec<Box<dyn Entity>>
}

// struct CollisionEntity<'a> {
// 	entity: &'a mut dyn Entity,
// 	collision_pts: [Vec2; 8]
// }
// 
// impl CollisionEntity {
// 	fn new(e: Box<&mut impl Entity + ?Sized>, pts: &[Vec2; 8]) -> Self {
// 		CollisionEntity {entity: *e, collision_pts: pt_arr}
// 	}
// }

impl Game {
	fn new() -> Game {
		Game {player_entities: vec![],
			  enemy_entities: vec![] }
	}

	fn tick_all(&mut self) {
		// loop through player entities, ticking and updating hash 
		// loop through enemy entities, ticking and checking for collisions
		let mut collision_pts: Vec<[Vec2;8]> = vec![];
		let mut collision_entities: Vec<(Box<&mut dyn Entity>, [Vec2;8])> = vec![];
		
// 		for e in self.player_entities.iter_mut() {
// 			e.tick();
// 			collision_pts.push(get_collision_entity(e));
// 		}
		
		self.player_entities.retain_mut(|e| {
			e.tick();
// 			collision_entities.push(get_collision_entity(**e));
			collision_pts.push(get_collision_pts(&**e));
			e.is_alive() && !e.entitydata().offscreen()
		});
		
// 		for e in self.enemy_entities.iter_mut() {
// 			e.tick();
// 			for pt in collision_entities.iter_mut() {
// 				if is_pt_in_box_c(pt, e.basic_entity.pos, e.basic_entity.size) {
// 					other = 
// 					handle_collision(e, other);
// 				}
// 			}
// 		}
		
		// self.enemy_entities.retain_mut(|e| {
// 			e.tick();
// 			collision_entities.retain_mut(|ce| {
// 				for pt in ce.1 {
// 					if is_pt_in_box_c(pt, e.entitydata().pos.x, e.entitydata().pos.y, e.entitydata().size) {
// 						handle_collision(&mut **e, *ce.0);
// 						break;
// 					}
// 				}
// 				ce.0.is_alive()
// 			});
// 			e.is_alive()
// 		});

		self.enemy_entities.retain_mut(|e| {
			e.tick();
			let mut pts: [Vec2;8];
			for i in 0..self.player_entities.len() {
				let mut ce = &mut self.player_entities[i];
				pts = collision_pts[i];
				for pt in pts {
					if is_pt_in_box_c(pt, e.entitydata().pos.x, e.entitydata().pos.y, e.entitydata().size) {
						handle_collision(&mut **e, &mut **ce);
						break;
					}
				}
				
			}
			e.is_alive()
		});
// 		player_entities.retain(|&k, &v| !k.is_offscreen && v.is_alive());
	}
	
	fn add_entity(&mut self, mut e: impl Entity + 'static) {
// 		self.entities.push(Box::new(e));
		match e.entitydata().hitbox_type {
			HitboxType::Rectangle => self.player_entities.push(Box::new(e)),
			HitboxType::Circle => self.enemy_entities.push(Box::new(e))
		}
	}
	
	fn entity_ct(&self) -> i32 {
		self.player_entities.len() as i32 + self.enemy_entities.len() as i32
	}

	
	/*
	when going through, if the hitbox is a circle, hash the outer points at some resolution
		hash> pt: entity
	if it's a square, get range of points that are within the square, and check them against the hash
	*/
	/* 
	when going through player entities, update hash
	when going through enemy entities, 
	*/
}


// impl PartialEq for Vec2 {
// 	fn eq(&self, other: &Vec2) -> bool {
// 		self.x as i32 == other.x as i32 && self.y as f32 == other.y as f32
// 	}
// }
// impl Eq for Vec2 {}
// 
// impl Hash for Vec2 {
// 	fn hash<H: Hasher>(&self, state: &mut H) {
// 		(self.x as i32).hash(state);
// 		(self.y as i32).hash(state);
// 	}
// }

struct BasicEntity {
	pos: Vec2,
	vel: Vec2,
	health: i32,
	max_health: i32,
	hitbox_type: HitboxType,
	size: f32,
	thickness: f32,
	color: Color
}

impl BasicEntity {
	fn new(pos: Vec2, health: i32, shape: HitboxType, size: f32, thickness: f32, color: Color) -> BasicEntity {
		return BasicEntity {pos: pos,
							vel: Vec2::new(0.,0.),
							health: health,
							max_health: health,
							hitbox_type: shape,
							size: size,
							thickness: thickness,
							color: color };
	}
	
	fn draw(&self) {
		if self.thickness > 0. {
			match self.hitbox_type {
				HitboxType::Rectangle => draw_rectangle_lines(self.pos.x - self.size/2., self.pos.y - self.size/2., self.size, self.size, self.thickness, self.color),
				HitboxType::Circle => draw_circle_lines(self.pos.x, self.pos.y, self.size, self.thickness, self.color)
			}
		} else {
			match self.hitbox_type {
				HitboxType::Rectangle => draw_rectangle(self.pos.x - self.size/2., self.pos.y - self.size/2., self.size, self.size, self.color),
				HitboxType::Circle => draw_circle(self.pos.x, self.pos.y, self.size, self.color)
			}
		}
	}
	
	fn offscreen(&self) -> bool {
		if self.pos.x - self.size < 0. ||
		   self.pos.x + self.size > screen_width() ||
		   self.pos.y - self.size < 0. ||
		   self.pos.y + self.size > screen_height() {
		   	    return true;
		   } else {
		   		return false;
		   }
	}
}

// struct Rectangle {orig: Vec2, size: f32}
// struct Circle {orig: Vec2, radius: f32}
enum HitboxType {
	Rectangle, 
	Circle
}

/*
struct Hitbox {
	hitbox_type: HitboxType,
	orig: Vec2,
	size: f32,
	thickness: f32
}

impl Hitbox {
	fn draw(&self, color: Color) {		
		if self.thickness > 0. {
			match self.hitbox_type {
				HitboxType::Rectangle => draw_rectangle_lines(self.orig.x - self.size/2., self.orig.y - self.size/2., self.size, self.size, self.thickness, color),
				HitboxType::Circle => draw_circle_lines(self.orig.x, self.orig.y, self.size, self.thickness, color)
			}
		} else {
			match self.hitbox_type {
				HitboxType::Rectangle => draw_rectangle(self.orig.x - self.size/2., self.orig.y - self.size/2., self.size, self.size, color),
				HitboxType::Circle => draw_circle(self.orig.x, self.orig.y, self.size, color)
			}
		}
	}
	
	// could implement as ! is circle in box, but this is 
	// probably more efficient while the map is just a square
	fn offscreen(&self) -> bool {
		if self.orig.x - self.size < 0. ||
		   self.orig.x + self.size > screen_width() ||
		   self.orig.y - self.size < 0. ||
		   self.orig.y + self.size > screen_height() {
		   	    return true;
		   } else {
		   		return false;
		   }
	}
}
*/
struct StandardEnemy {
	basic_entity: BasicEntity
}

impl StandardEnemy {
	fn new(pos: Vec2) -> StandardEnemy {
		return StandardEnemy {
			basic_entity: BasicEntity::new(pos, 30, HitboxType::Rectangle, 30., 3., RED)
		};
	}
}

// the projectile "health" is how much damage it does
struct Projectile {
	basic_entity: BasicEntity
}

impl Projectile {
	fn new(pos: Vec2, vel: Vec2, damage: i32) -> Projectile {
		return Projectile {
			basic_entity: BasicEntity {pos: pos,
						vel: vel,
						health: damage,
						max_health: damage,
						hitbox_type: HitboxType::Circle,
						size: damage as f32,
						thickness: 0.,
						color: YELLOW }
		};
	}
}

fn handle_collision(e1: &mut (impl Entity + ?Sized), e2: &mut (impl Entity + ?Sized)) {
	if e1.entitydata().health > e2.entitydata().health {
		e1.entitydata().health -= e2.entitydata().health;
		e2.entitydata().health = 0;
	} else if e1.entitydata().health == e2.entitydata().health {
		e1.entitydata().health = 0;
		e2.entitydata().health = 0;
	} else {
		e2.entitydata().health -= e1.entitydata().health;
		e1.entitydata().health = 0;
	}
}

trait Entity {
	fn tick(&mut self);
	
	fn entitydata(&mut self) -> &mut BasicEntity;
	
	fn entitydatanm(&self) -> &BasicEntity;
	
	fn is_alive(&self) -> bool;
// 	fn handle_collision(&mut self, other: &mut dyn Entity);
}

macro_rules! entity_def_impl {
	() => {
		fn entitydata(&mut self) -> &mut BasicEntity {
			return &mut self.basic_entity
		}
		
		fn entitydatanm(&self) -> &BasicEntity {
			return &self.basic_entity
		}
		
		fn is_alive(&self) -> bool {
			self.basic_entity.health > 0
		}
	};
}

impl Entity for StandardEnemy {
	fn tick(&mut self) {
		self.basic_entity.pos += self.basic_entity.vel;
		self.basic_entity.size = cmp::max(self.basic_entity.health * 2, 20) as f32;
		self.basic_entity.draw();
		draw_text(format!("{}",self.basic_entity.health).as_str(), self.basic_entity.pos.x - self.basic_entity.size/2., self.basic_entity.pos.y + self.basic_entity.size/4., 17., RED);
	}
	
	entity_def_impl!();
}

impl Entity for Projectile {
	fn tick(&mut self) {
		self.basic_entity.pos += self.basic_entity.vel;
		
		if self.basic_entity.offscreen() {
			self.basic_entity.health = 0;
		}
		
		self.basic_entity.draw();
	}
	
	entity_def_impl!();
}

// fn tick_all_entities(entity_list: &mut Vec<&mut Box<&dyn Entity>>) {
// 	for e in entity_list.iter_mut() {
// 		e.tick();
// 	}
// }