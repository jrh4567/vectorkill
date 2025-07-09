use macroquad::prelude::*;
mod vk_shape;
mod action;
mod entity_manager;
mod player;
mod enemy;
mod projectile;
use entity_manager::{Updatable, Drawable};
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

    let mut player = Player::new(center, 100, PLAYER_SPEED);

    let mut test_enemy = Enemy::new(EnemyType::Basic, Vec2::new(125., 125.));

    let mut cam = Camera2D {
        target: center,
        zoom: Vec2 {
            x: (2. / screen_width()),
            y: 2. / screen_height(),
        },
        ..Default::default()
    };

    let mut mouse_pos: Vec2;

    loop {
        cam.target = player.get_pos();
        set_camera(&cam);
        clear_background(BLANK);

        // Check for command-Q to quit
        if is_key_down(KeyCode::LeftSuper) && is_key_pressed(KeyCode::Q) {
            break;
        }

        // Drawing to world space

        //set_camera(&Camera2D::default());

        mouse_pos = {
            let mpos = mouse_position();
            let mv = Vec2 {
                x: mpos.0,
                y: mpos.1,
            };
            cam.screen_to_world(mv)
        };

        player.update_angle(mouse_pos);
        player.update(get_frame_time());

        // test_enemy.update_target(Some(player.get_pos()));
        // test_enemy.update(get_frame_time());

        s1.draw(BLUE);
        s2.draw(BLACK);

        player.draw();

        test_enemy.draw();

        set_default_camera(); // Drawing to screen space

        draw_text(
            format!(
                "FPS: {fps:0>3}",
                fps = get_fps(),
            ).as_str(),
            0.,
            16.,
            32.,
            GRAY,
        );
        next_frame().await
    }
}
