use macroquad::prelude::*;
use std::collections::HashSet;

mod vk_shape;
mod action;
mod entity_manager;
mod player;
mod enemy;
mod projectile;
use entity_manager::{EntityManager, Updatable, Drawable};
use player::{Player};
use enemy::{Enemy, EnemyType};
use vk_shape::Shape;

#[cfg(test)]
mod vk_shape_tests;

const PLAYER_SPEED: f32 = 200.;

fn vc_conf() -> Conf {
    Conf {
        window_title: "Vectorkill".to_owned(),
        // window_width: 1920,
        // window_height: 1080,
        high_dpi: true,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(vc_conf)]
async fn main() {
    let center = Vec2::new(screen_width() / 2., screen_height() / 2.);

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

        // draw_test_circle_polygon_collision();
        // test_player_square_collision();

        set_default_camera(); // Drawing to screen space

        draw_text(
            format!(
                "FPS: {fps:0>3}",
                fps = get_fps(),
            ).as_str(),
            0.,
            25.,
            32.,
            GRAY,
        );

        draw_text(
            format!(
                "d: {d}",
                d = get_frame_time(),
            ).as_str(),
            0.,
            45.,
            32.,
            GRAY,
        );

        draw_text(
            format!(
                "{h}/{hmax}",
                h = em.player.health,
                hmax = em.player.max_health,
            ).as_str(),
            200.,
            25.,
            32.,
            PURPLE,
        );

        draw_text(
            format!(
                "A1: {cd}",
                cd = em.player.get_action_cd(),
            ).as_str(),
            200.,
            50.,
            32.,
            PURPLE,
        );

        // draw_text(format!("i:\tx\ty\tdx\tdy\ts").as_str(), 10., 30., 10., RED);
        // for (i, projectile) in em.player.projectiles.iter().enumerate() {
        //     draw_text(format!("{}:\t{}\t{}\t{}\t{}\t{}", i, projectile.shape.center.x, projectile.shape.center.y, projectile.direction.x, projectile.direction.y, projectile.speed).as_str(), 10., (i*15+50) as f32, 10., RED);
        // }

        next_frame().await
    }
}

fn draw_test_circle_polygon_collision() {
    // Create a square (4 sides) centered at (0,0) with radius 20
    let square = Shape::new(Vec2::new(0.0, 0.0), 4, 20.0, 45.0);
	square.draw_lines(RED);

    // Circle inside the square
    let circle_inside = Shape::new(Vec2::new(0.0, 0.0), 0, 10.0, 0.0);
    // assert!(circle_inside.is_colliding(&square), "Circle inside square should collide");
	circle_inside.draw_lines(GREEN);

    // Circle near the edge
    let circle_near = Shape::new(Vec2::new(20.0, 0.0), 0, 10.0, 0.0);
    // assert!(circle_near.is_colliding(&square), "Circle near edge should collide");
	circle_near.draw_lines(GREEN);

    let circle_near_2 = Shape::new(Vec2::new(21.0, 0.0), 0, 10.0, 0.0);
    // assert!(!circle_near_2.is_colliding(&square), "Circle near edge should not collide");
	circle_near_2.draw_lines(GREEN);

    let circle_near_3 = Shape::new(Vec2::new(19.0, 0.0), 0, 10.0, 0.0);
    // assert!(circle_near_3.is_colliding(&square), "Circle near edge should collide");
	circle_near_3.draw_lines(GREEN);

    // Circle far away
    let circle_far = Shape::new(Vec2::new(50.0, 0.0), 0, 10.0, 0.0);
    // assert!(!circle_far.is_colliding(&square), "Circle far away should not collide");
	circle_far.draw_lines(GREEN);


	let square1 = Shape::new(Vec2::new(0.0, 50.0), 4, 20.0, 45.0);
    let square2 = Shape::new(Vec2::new(10.0, 50.0), 4, 20.0, 45.0);
    square1.draw_lines(RED);
    square2.draw_lines(RED);
    // Create two non-overlapping squares
    let square3 = Shape::new(Vec2::new(50.0, 50.0), 4, 20.0, 45.0);
    square3.draw_lines(RED);
}

fn test_player_square_collision() {
    // generate a grid of squares
    let mut sqs: Vec<Shape> = Vec::new();
    let n = 7;
    let sq_size = 10;
    let pad = 5;
    for i in 0..n {
        for j in 0..n {
            sqs.push(Shape::new(Vec2::new((i * (sq_size + pad)) as f32, (j * (sq_size + pad)) as f32), 4, (sq_size as f32), 45.));
        }
    }

    let player = Player::new(Vec2::new(((n-1) * (sq_size + pad)) as f32 / 2., ((n-1) * (sq_size + pad)) as f32 / 2.), 100, 0.);

    let intersections: HashSet<usize> = HashSet::from([9, 16, 23, 30, 17, 24, 31, 38, 11, 18, 25]);

    // for (i,s) in sqs.iter().enumerate() {
    //     if intersections.contains(&i) {
    //         assert!(s.is_colliding(&player.shape), "Box {} isn't colliding and should be", i)
    //     } else {
    //         assert!(!s.is_colliding(&player.shape), "Box {} is colliding and shouldn't be", i)
    //     }
    // }

    player.draw();
    for (i,s) in sqs.iter().enumerate() {
        if intersections.contains(&i) {
            if s.is_colliding(&player.shape) {
                s.draw_lines(GREEN);
            } else {
                s.draw_lines(ORANGE);
            }
        } else {
            if !s.is_colliding(&player.shape) {
                s.draw_lines(RED);
            } else {
                s.draw_lines(ORANGE);
            }
        }
        draw_text(format!("{}",i).as_str(), s.center.x - (sq_size as f32 / 2.), s.center.y, 8., RED);
    }
}
