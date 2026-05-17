use particles::{worlds::get_spiral, *};
use macroquad::prelude::*;

#[macroquad::main("particles")]
async fn main() {
    let mut world = get_spiral(100);

    loop {
        step(&mut world);

        clear_background(BLACK);
        for a in &world.particles {
            let color = Color::new(0.3, 0.7, 1.0, 0.8);
            let wh = xy_to_wh(a.pos);
            draw_circle(wh.x as f32, wh.y as f32, 8.0, color);
        }

        next_frame().await;
    }
}

fn xy_to_wh(xy: vec2::Vec2) -> vec2::Vec2{
    vec2::Vec2{ x: (xy.x + 1.0)*(screen_width() as f64)/2.0,  y: (xy.y + 1.0)*(screen_height() as f64)/2.0}
}