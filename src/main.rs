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
	
	let basicEnemy = BasicEnemy { pos: Vec2 { x: 500., y: 500. },
						vel: Vec2 { x:0.0,y:0.0 },
						health: 40,
						max_health: 40 };
	
	let spawner = Spawner { pos: Vec2::new(400., 400.),
								cooldown: 5f64,
								last_spawn: 0f64,
								health: 80,
								max_health: 80 };
	
	let mut projectile_list = Vec::new();
	let mut enemy_list = Vec::new();
	enemy_list.push(basicEnemy);
	let mut spawner_list = Vec::new();
	spawner_list.push(spawner);
	let mut mouse_pos: Vec2;
	let mut curr_time: f64;
	let mut cam = Camera2D {
		target: playerVec,
		zoom: Vec2 { x: (2./screen_width()), y: 2./screen_height() },
		.. Default::default()
	};
// 	cam.target(playerVec);
	
// 	let mut entity_list: Vec<&mut Box<&dyn Entity>> = vec![];
// 	let mut std1 = StandardEnemy::new(Vec2::new(500., 500.));
	let std1 = StandardEnemy { 
		entity_data: EntityData { pos: Vec2::new(500., 500.),
								vel: Vec2::new(0., 0.),
								health: 40,
								max_health: 40 },
		hitbox: Hitbox { hitbox_type: HitboxType::Rectangle,
						orig: Vec2::new(500., 500.),
						size: 40.,
						thickness: 3.}
	};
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
			player.attack(mouse_pos, 7., 5, curr_time, &mut projectile_list);
		}
		tick_all_projectiles(&mut projectile_list);
		tick_all_enemies(&mut player, &mut enemy_list, &mut projectile_list);
		tick_all_spawners(curr_time, &mut player, &mut enemy_list, &mut spawner_list, &mut projectile_list);

// 		tick_all_entities(&mut entity_list);
		game.tick_all();
		
		draw_rectangle_lines(0.,0.,screen_width(), screen_height(), 3., YELLOW);
		
		//draw HUD to screen space
		set_default_camera();
// 		draw_circle(0.,0.,25.,RED);
		draw_hud(&player, screen_width()/2., 5.);
        draw_text(format!("FPS: {fps:0>3} P: {p}", fps=get_fps(), p=projectile_list.len()).as_str(), 0., 16., 32., GRAY);
        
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
	
	fn attack(&mut self, target: Vec2, speed: f32, damage: i32, time: f64, projList: &mut Vec<Projectile>) {
		if time < self.last_attack + self.attack_cooldown {
			return;
		}
		let norm = -(self.pos - target).normalize();
		let vel = Vec2 { x: norm.x * speed, y: norm.y * speed };
		projList.push(Projectile { pos: self.pos, vel: vel, size: 5., damage: damage } );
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

struct Projectile {
	pos: Vec2,
	vel: Vec2,
	size: f32,
	damage: i32
}

impl Projectile {
	
	fn offscreen(&self) -> bool {
		if self.pos.x < 0. ||
		   self.pos.x > screen_width() ||
		   self.pos.y < 0. ||
		   self.pos.y > screen_height() {
		   	    return true;
		   } else {
		   		return false;
		   }
	}
	
	fn tick(&mut self) {
		self.pos += self.vel;
	}
	
	fn draw(&self) {
		draw_circle(self.pos.x, self.pos.y, self.size, YELLOW);
	}
}

fn tick_all_projectiles(list: &mut Vec<Projectile>) {
	// remove all offscreen projectiles
	list.retain(|proj| {
		!proj.offscreen()
	});
	
	for proj in list {
		proj.tick();
		proj.draw();
	}
}

struct BasicEnemy {
	pos: Vec2,
	vel: Vec2,
	health: i32,
	max_health: i32,
}

impl BasicEnemy {
	fn draw(&self) {
		let s = cmp::max(self.health * 2, 20) as f32;
		draw_rectangle_lines(self.pos.x - s/2.,
							self.pos.y - s/2.,
							s, 
							s,
							2., RED);
		draw_text(format!("{}",self.health).as_str(), self.pos.x - s/2., self.pos.y + s/4., 17., RED);
	}
	
	fn tick(&mut self, target: Vec2) {
		// move enemy
		let speed = cmp::min(self.max_health/self.health, 2) as f32;
		let norm = -(self.pos - target).normalize();
		self.vel = Vec2 { x: norm.x * speed, y: norm.y * speed };
		self.pos += self.vel;
	}
	
	fn handle_projectile_collision(&mut self, proj_list: &mut Vec<Projectile>) {
		proj_list.retain(|proj| {
			! self.is_proj_colliding(proj)
		});
	}
	
	fn is_proj_colliding(&mut self, proj: &Projectile) -> bool {
		// for every point along the outside of the proj, is it within the area of self?
		// for projetiles, can simplify to just be the center point bc they're so small
		let s = cmp::max(self.health * 2, 20) as f32;
		let result = is_pt_in_box_c(proj.pos, self.pos.x, self.pos.y, s);
		if result {
			self.health -= proj.damage;
		}
		return result;
	}
	
	fn is_player_colliding(&mut self, player: &mut Player) -> bool {
		let _sp = self.pos;
		let pp = player.pos;
		let pr = 20.; //player radius
		let s = cmp::max(self.health * 2, 20) as f32;
		let pt_arr: [Vec2; 4] = [ Vec2 {x:pp.x+pr,y:pp.y},
								Vec2 {x:pp.x-pr,y:pp.y},
								Vec2 {x:pp.x,y:pp.y+pr},
								Vec2 {x:pp.x,y:pp.y-pr}];
		for pt in pt_arr {
			if is_pt_in_box_c(pt, self.pos.x, self.pos.y, s) {
				player.health -= self.health;
				self.health = 0;
				return true;
			}
		}
		return false;
	}
}

fn tick_all_enemies(player: &mut Player, enemy_list: &mut Vec<BasicEnemy>, proj_list: &mut Vec<Projectile>) {
	for e in &mut *enemy_list {
		e.handle_projectile_collision(proj_list);
		e.is_player_colliding(player);
	}
	
	enemy_list.retain(|e| {
		e.health > 0
	});
	
	for e in enemy_list {
		e.tick(player.pos);
		e.draw();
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

struct Spawner {
	pos: Vec2,
	cooldown: f64,
	last_spawn: f64,
	health: i32,
	max_health: i32
}

//Spawner is a red square, but animates by rotating 90 at cooldown/2 and again at cooldown
impl Spawner {
	fn tick(&mut self, time: f64, enemy_list: &mut Vec<BasicEnemy>) {
		// handle spawns + animation
		let cd_time = time-self.last_spawn;
		if cd_time > self.cooldown {
			self.draw(0.);
			self.spawn(enemy_list);
			self.last_spawn = time;
		} else if cd_time >= self.cooldown/2. {
			self.draw(FRAC_PI_4);
		} else {
			self.draw(0.);
		}
	}
	
	fn draw(&self, rot: f32) {
		let s = 40.;
		let params = DrawRectangleParams { offset: Vec2::new(0.5,0.5),
										   rotation: rot,
										   color: RED };
		draw_rectangle_ex(self.pos.x - s/2.,
							self.pos.y - s/2.,
							s, 
							s,
							params);
// 		draw_rectangle_lines(self.pos.x - s/2., self.pos.y - s/2., s, s, 3., GREEN);
		draw_text(format!("{}",self.health).as_str(), self.pos.x - s/2., self.pos.y + s/4., 17., RED);
	}
	
	fn spawn(&self, enemy_list: &mut Vec<BasicEnemy>) {
		enemy_list.push( BasicEnemy {pos: self.pos-40., vel: Vec2::new(0.,0.), health: 20, max_health: 20});
	}

	fn handle_projectile_collision(&mut self, proj_list: &mut Vec<Projectile>) {
		proj_list.retain(|proj| {
			! self.is_proj_colliding(proj)
		});
	}
	
	fn is_proj_colliding(&mut self, proj: &Projectile) -> bool{
		let s = 40.;
		let result = is_pt_in_box(proj.pos, self.pos.x-s, self.pos.y-s, 40.);
		if result {
			self.health -= proj.damage;
		}
		return result;
	}
	
	fn is_player_colliding(&mut self, player: &mut Player) -> bool {
		let _sp = self.pos;
		let pp = player.pos;
		let pr = 20.; //player radius
		let s = 40.;
		let pt_arr: [Vec2; 4] = [ Vec2 {x:pp.x+pr,y:pp.y},
								Vec2 {x:pp.x-pr,y:pp.y},
								Vec2 {x:pp.x,y:pp.y+pr},
								Vec2 {x:pp.x,y:pp.y-pr}];
		for pt in pt_arr {
			if is_pt_in_box(pt, self.pos.x-s, self.pos.y-s, s) {
				player.health -= self.health;
				self.health = 0;
				return true;
			}
		}
		return false;
	}
}

fn tick_all_spawners(time: f64, player: &mut Player, enemy_list: &mut Vec<BasicEnemy>, spanwer_list: &mut Vec<Spawner>, proj_list: &mut Vec<Projectile>) {
	for e in &mut *spanwer_list {
		e.handle_projectile_collision(proj_list);
		e.is_player_colliding(player);
	}
	
	spanwer_list.retain(|e| {
		e.health > 0
	});
	
	for e in spanwer_list {
		e.tick(time, enemy_list);
	}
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
	entities: Vec<Box<dyn Entity>>
}

impl Game {
	fn tick_all(&mut self) {
		for e in self.entities.iter_mut() {
			e.tick();
		}
	}
	
	fn add_entity(&mut self, e: impl Entity + 'static) {
		self.entities.push(Box::new(e));
	}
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
	fn draw(&self) {
		//TODO: add param for thickness, if 0, do draw_shape instead of draw_shape_lines
		match self.hitbox_type {
			HitboxType::Rectangle => draw_rectangle_lines(self.orig.x - self.size/2., self.orig.y - self.size/2., self.size, self.size, self.thickness, RED),
			HitboxType::Circle => draw_circle_lines(self.orig.x, self.orig.y, self.size, self.thickness, RED)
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

trait Entity {
	fn tick(&mut self);
	
	fn handle_collided(other: &mut dyn Entity);
}

impl Entity for StandardEnemy {
	fn tick(&mut self) {
		self.entity_data.pos += self.entity_data.vel;
		self.hitbox.size = cmp::max(self.entity_data.health * 2, 20) as f32;
		self.hitbox.draw();
		draw_text(format!("{}",self.entity_data.health).as_str(), self.entity_data.pos.x - self.hitbox.size/2., self.entity_data.pos.y + self.hitbox.size/4., 17., RED);
	}
	
	fn handle_collision(other: &mut dyn Entity) {
		
	}
}

// fn tick_all_entities(entity_list: &mut Vec<&mut Box<&dyn Entity>>) {
// 	for e in entity_list.iter_mut() {
// 		e.tick();
// 	}
// }