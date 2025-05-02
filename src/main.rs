use macroquad::prelude::*;
mod vk_shape;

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

    let color = Color::default();
    let s1 = vk_shape::create_shape(center, 5, 100., 36.);
    let s2 = vk_shape::create_shape(center, 0, 25., 0.);

    let player_vx: Vec<Vec2> = vec![
    	Vec2::new(0., -1.),
        Vec2::new(-0.5, 1.),
        Vec2::new(0., 0.3),
        Vec2::new(0.5, 1.),
    ];
    let player = vk_shape::create_shape_vx(center, player_vx, 100., 90.);

    loop {
        s1.draw(BLUE);
        s2.draw(BLACK);
        player.draw(PURPLE);
        next_frame().await
    }
}
