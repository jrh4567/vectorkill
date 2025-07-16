use macroquad::{prelude::*, window};
use std::collections::HashSet;

mod vk_shape;
mod action;
mod entity_manager;
mod player;
mod enemy;
mod projectile;
mod wall;
use entity_manager::{EntityManager, Updatable, Drawable};
use player::{Player};
use enemy::{Enemy, EnemyType};
use vk_shape::Shape;

use crate::wall::Wall;

#[cfg(test)]
mod vk_shape_tests;

const PLAYER_SPEED: f32 = 200.;
const WINDOW_HEIGHT: i32 = 800;
const WINDOW_WIDTH: i32 = (WINDOW_HEIGHT as f32 * 1.777) as i32;

const FONT_ARGON_REG: &[u8] = include_bytes!("../assets/fonts/monaspace-argon/MonaspaceArgon-Regular.otf");
const FONT_DIGIT9_REG: &[u8] = include_bytes!("../assets/fonts/digit-tech/DigitTech9-Regular.ttf");

fn vc_conf() -> Conf {
    Conf {
        window_title: "Vectorkill".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        high_dpi: true,
        sample_count: 2,
        ..Default::default()
    }
}

#[macroquad::main(vc_conf)]
async fn main() {
    let center = Vec2::new(screen_width() / 2., screen_height() / 2.);

    let font_argon_reg = load_ttf_font_from_bytes(FONT_ARGON_REG).unwrap();
    let font_digit9_reg = load_ttf_font_from_bytes(FONT_DIGIT9_REG).unwrap();

    // let color = Color::default();
    let s1 = Shape::new(center, 5, 100., 0.);
    let s2 = Shape::new(center, 0, 25., 0.);


    // let mut player = Player::new(center, 100, PLAYER_SPEED);

    let mut em = EntityManager::new(Player::new(center, 100, PLAYER_SPEED));

    let test_enemy = Enemy::new(EnemyType::Basic, Vec2::new(125., 125.));

    em.add_enemy(test_enemy);
    em.add_enemy(Enemy::new_spawner(Vec2::new(125., 125.)));
    // em.add_enemy(Enemy::new(EnemyType::TestTarget, Vec2::new(300., 300.)));
    // em.add_enemy(Enemy::new(EnemyType::TestTarget, Vec2::new(700., 300.)));
    // em.enemies[1].shape.rotation = 45.;

    // Create "map"
    em.add_wall(Wall::new_rect(0., 0., 1200., 5.));
    em.add_wall(Wall::new_rect(1200., 0., 5., 700.));
    em.add_wall(Wall::new_rect(0., 0., 5., 700.));
    em.add_wall(Wall::new_rect(0., 700., 1205., 5.));

    let mut cam = Camera2D {
        target: center,
        zoom: Vec2 {
            x: (2. / screen_width()),
            y: 2. / screen_height(),
        },
        ..Default::default()
    };

    // let mut mouse_pos: Vec2;

    loop {
        cam.target = em.player.get_pos();
        // cam.target = Vec2::ZERO;
        set_camera(&cam);
        clear_background(BLANK);

        // Check for command-Q to quit
        if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::Q) {
            break;
        }

        // Drawing to world space
        s1.draw(BLUE);
        s2.draw(BLACK);

        em.update_all(&cam);
        em.draw_all();

        set_default_camera(); // Drawing to screen space

        // HUD
        em.player.draw_hud(&font_argon_reg, &font_digit9_reg);

        // draw_text(format!("i:\tx\ty\tdx\tdy\ts").as_str(), 10., 30., 10., RED);
        // for (i, projectile) in em.player.projectiles.iter().enumerate() {
        //     draw_text(format!("{}:\t{}\t{}\t{}\t{}\t{}", i, projectile.shape.center.x, projectile.shape.center.y, projectile.direction.x, projectile.direction.y, projectile.speed).as_str(), 10., (i*15+50) as f32, 10., RED);
        // }

        next_frame().await
    }
}
