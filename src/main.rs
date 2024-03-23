#![allow(non_snake_case)]
use macroquad::prelude::*;
use std::cmp;
use std::f32::consts::FRAC_PI_4;
use std::f32::consts::PI;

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
// 		entity_data: EntityData { pos: Vec2::new(500., 500.),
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
	
	let mut game: Game = Game {entities: vec![] };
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
fn is_colliding_cr(circle: Hitbox, rect: Hitbox) -> bool {
	const circle_n: i32 = 8;
	let rad_interval = (2. * PI) / circle_n as f32;
	let mut pt: Vec2;
	for i in 0..circle_n {
		pt = polar_to_cartesian(circle.size, rad_interval + i as f32) + circle.orig;
		if is_pt_in_box_c(pt, rect.orig.x, rect.orig.y, rect.size) { return true; }
	}
	return false;
}

struct Game {
// 	entities: Vec<Box<dyn Entity>>
	player_entities: Vec<Box<dyn Entity>>
	enemy_entities: Vec<Box<dyn Entity>>
}

impl Game {
	fn new() -> Game {
		Game {player_entities: vec![],
			  enemy_entities: vec![] };
	}

	fn tick_all(&mut self) {
		for e in self.entities.iter_mut() {
			e.tick();
		}
		
		self.entities.retain(|e| {
			e.is_alive()
		});
	}
	
	//if adding a circle, add to beginning, if it's a square, add to end? or keep them in separate lists?
	fn add_entity(&mut self, e: impl Entity + 'static) {
		self.entities.push(Box::new(e));
	}
	
	fn entity_ct(&self) -> i32 { self.entities.len() as i32 }
	
	/*
	when going through, if the hitbox is a circle, hash the outer points at some resolution
		hash> pt: entity
	if it's a square, get range of points that are within the square, and check them against the hash
	*/
}

struct EntityData {
	pos: Vec2,
	vel: Vec2,
	health: i32,
	max_health: i32
}

impl EntityData {
	fn new(pos: Vec2, health: i32) -> EntityData {
		return EntityData {pos: pos, vel: Vec2::new(0.,0.), health: health, max_health: health};
	}
}

struct AttackData {
	last_attack: f64,
	cooldown: f64,
	damage: i32,
}

// struct Rectangle {orig: Vec2, size: f32}
// struct Circle {orig: Vec2, radius: f32}
enum HitboxType {
	Rectangle, 
	Circle
}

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

struct StandardEnemy {
	entity_data: EntityData,
	hitbox: Hitbox
}

impl StandardEnemy {
	fn new(pos: Vec2) -> StandardEnemy {
		return StandardEnemy {
			entity_data: EntityData::new(pos, 30),
			hitbox: Hitbox {hitbox_type: HitboxType::Rectangle, orig: pos, size: 30., thickness: 3.}
		};
	}
}

// the projectile "health" is how much damage it does
struct Projectile {
	entity_data: EntityData,
	hitbox: Hitbox
}

impl Projectile {
	fn new(pos: Vec2, vel: Vec2, damage: i32) -> Projectile {
		return Projectile {
			entity_data: EntityData {pos: pos, vel: vel, health: damage, max_health: damage},
			hitbox: Hitbox {hitbox_type: HitboxType::Circle, orig: pos, size: damage as f32, thickness: 0.}
		};
	}
}

fn handle_collision(mut e1: impl Entity, mut e2: impl Entity) {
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
	
	fn entitydata(&mut self) -> &mut EntityData;
	
	fn is_alive(&self) -> bool;
// 	fn handle_collision(&mut self, other: &mut dyn Entity);
}

macro_rules! entity_def_impl {
	() => {
		fn entitydata(&mut self) -> &mut EntityData {
			return &mut self.entity_data
		}
		
		fn is_alive(&self) -> bool {
			self.entity_data.health > 0
		}
	};
}

impl Entity for StandardEnemy {
	fn tick(&mut self) {
		self.entity_data.pos += self.entity_data.vel;
		self.hitbox.size = cmp::max(self.entity_data.health * 2, 20) as f32;
		self.hitbox.draw(RED);
		draw_text(format!("{}",self.entity_data.health).as_str(), self.entity_data.pos.x - self.hitbox.size/2., self.entity_data.pos.y + self.hitbox.size/4., 17., RED);
	}
	
	entity_def_impl!();
}

impl Entity for Projectile {
	fn tick(&mut self) {
		self.entity_data.pos += self.entity_data.vel;
		self.hitbox.orig = self.entity_data.pos;
		
		if self.hitbox.offscreen() {
			self.entity_data.health = 0;
		}
		
		self.hitbox.draw(YELLOW);
	}
	
	entity_def_impl!();
}

// fn tick_all_entities(entity_list: &mut Vec<&mut Box<&dyn Entity>>) {
// 	for e in entity_list.iter_mut() {
// 		e.tick();
// 	}
// }