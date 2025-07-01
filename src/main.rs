use entity::create_entity;
use macroquad::prelude::*;
mod vk_shape;
mod action;
mod entity;

fn vc_conf() -> Conf {
    Conf {
        window_title: "Vectorkill".to_owned(),
        window_width: 1920,
        window_height: 1080,
        high_dpi: true,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(vc_conf)]
async fn main() {
    let center = Vec2::new(screen_width() / 2., screen_height() / 2.);

    // let color = Color::default();
    let s1 = vk_shape::create_shape(center, 5, 100., 0.);
    let s2 = vk_shape::create_shape(center, 0, 25., 0.);

    let player_vx: Vec<Vec2> = vec![
    	Vec2::new(0., -1.),
        Vec2::new(-0.5, 1.),
        Vec2::new(0., 0.3),
        Vec2::new(0.5, 1.),
    ];

    let mut player = create_entity(
        entity::EntityClass::Player,
        vk_shape::create_shape_vx(center, player_vx, 100., 90.),
        100,
        100.);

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
        cam.target = player.shape.center;
        set_camera(&cam);
        clear_background(BLANK);

        // Drawing to world space

        //         set_camera(&Camera2D::default());

        mouse_pos = {
            let mpos = mouse_position();
            let mv = Vec2 {
                x: mpos.0,
                y: mpos.1,
            };
            cam.screen_to_world(mv)
        };

        // it's werid to do this here but it would be weirder
        // to do it in update() bc then I would have to pass in the
        // mouse pos
        let rotvx = -(player.shape.center - mouse_pos).normalize();
        player.shape.rotation = rotvx.y.atan2(rotvx.x).to_degrees() + 90.;
        player.update(get_frame_time());

        s1.draw(BLUE);
        s2.draw(BLACK);

        player.shape.draw(PURPLE);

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
